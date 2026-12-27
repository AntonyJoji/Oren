use std::fmt;
use std::num::NonZeroIsize;

use bytemuck::{Pod, Zeroable};
use oren_shared::{FramingMode, Rotation};
use raw_window_handle::{
    RawDisplayHandle, RawWindowHandle, Win32WindowHandle, WindowsDisplayHandle,
};

use crate::video::VideoFrame;

/// Active wallpaper rendering pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperMode {
    /// Phase 2 animated procedural WGSL shader.
    Shader,
    /// Phase 3 hardware-decoded NV12 MP4 video playback.
    Video,
}

/// Result of presenting a single frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStatus {
    Rendered,
    /// Swapchain was unavailable (`Occluded` or `Timeout`); caller should sleep briefly.
    Skipped,
}

/// Errors returned during renderer initialization.
#[derive(Debug)]
pub enum RendererError {
    InvalidWindowHandle,
    CreateSurface(wgpu::CreateSurfaceError),
    RequestAdapter(wgpu::RequestAdapterError),
    RequestDevice(wgpu::RequestDeviceError),
    UnsupportedSurface,
}

impl fmt::Display for RendererError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWindowHandle => write!(f, "invalid Win32 HWND (null)"),
            Self::CreateSurface(e) => write!(f, "failed to create wgpu surface: {e}"),
            Self::RequestAdapter(e) => write!(f, "failed to request GPU adapter: {e}"),
            Self::RequestDevice(e) => write!(f, "failed to request GPU device: {e}"),
            Self::UnsupportedSurface => {
                write!(f, "no supported surface format found for DX12 adapter")
            }
        }
    }
}

impl std::error::Error for RendererError {}

/// Uniform buffer payload for the procedural shader pipeline.
/// `_pad` sits between `time` and `resolution` so `vec2<f32>` stays 8-byte aligned in WGSL.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Uniforms {
    pub time: f32,
    pub _pad: f32,
    pub resolution: [f32; 2],
}

/// Uniform buffer payload for the video playback pipeline (32 bytes, 16-byte aligned).
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct VideoUniforms {
    screen_size: [f32; 2],
    video_size: [f32; 2],
    framing_mode: u32,
    rotation: u32,
    _pad0: u32,
    _pad1: u32,
}

struct VideoResources {
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    y_texture: wgpu::Texture,
    uv_texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    width: u32,
    height: u32,
    has_frame: bool,
}

pub struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    shader_pipeline: wgpu::RenderPipeline,
    shader_uniform_buffer: wgpu::Buffer,
    shader_bind_group: wgpu::BindGroup,
    video: Option<VideoResources>,
    mode: WallpaperMode,
    framing: FramingMode,
    rotation: Rotation,
    adapter_name: String,
    backend: wgpu::Backend,
}

impl Renderer {
    /// Initializes a DX12 `wgpu` renderer targeting an existing Win32 `HWND`.
    ///
    /// # Safety
    /// The caller must ensure `hwnd` stays valid for the lifetime of this `Renderer`
    /// (drop `Renderer` before destroying `WorkerWHost`).
    pub unsafe fn new(
        hwnd: isize,
        hinstance: isize,
        width: u32,
        height: u32,
    ) -> Result<Self, RendererError> {
        let width = width.max(1);
        let height = height.max(1);

        let nz_hwnd = NonZeroIsize::new(hwnd).ok_or(RendererError::InvalidWindowHandle)?;
        let mut win_handle = Win32WindowHandle::new(nz_hwnd);
        win_handle.hinstance = NonZeroIsize::new(hinstance);

        let raw_window_handle = RawWindowHandle::Win32(win_handle);
        let raw_display_handle = RawDisplayHandle::Windows(WindowsDisplayHandle::new());

        let mut instance_desc = wgpu::InstanceDescriptor::new_without_display_handle();
        instance_desc.backends = wgpu::Backends::DX12;
        instance_desc.flags = wgpu::InstanceFlags::empty();

        let instance = wgpu::Instance::new(instance_desc);

        let surface = instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(raw_display_handle),
                raw_window_handle,
            })
            .map_err(RendererError::CreateSurface)?;

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .map_err(RendererError::RequestAdapter)?;

        let adapter_info = adapter.get_info();

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("oren-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            default_queue: wgpu::QueueDescriptor {
                label: Some("oren-queue"),
            },
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            trace: wgpu::Trace::Off,
        }))
        .map_err(RendererError::RequestDevice)?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| {
                matches!(
                    f,
                    wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb
                )
            })
            .or_else(|| caps.formats.first().copied())
            .ok_or(RendererError::UnsupportedSurface)?;

        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::AutoVsync) {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::Fifo
        };

        let alpha_mode = if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::Opaque)
        {
            wgpu::CompositeAlphaMode::Opaque
        } else {
            caps.alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto)
        };

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: Vec::new(),
        };
        surface.configure(&device, &config);

        let shader_uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oren-uniforms"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let shader_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("oren-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<Uniforms>() as u64),
                },
                count: None,
            }],
        });

        let shader_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("oren-bg"),
            layout: &shader_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: shader_uniform_buffer.as_entire_binding(),
            }],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("oren-aurora-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let shader_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("oren-pipeline-layout"),
                bind_group_layouts: &[Some(&shader_bgl)],
                immediate_size: 0,
            });

        let shader_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("oren-pipeline"),
            layout: Some(&shader_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        Ok(Self {
            surface,
            device,
            queue,
            config,
            shader_pipeline,
            shader_uniform_buffer,
            shader_bind_group,
            video: None,
            mode: WallpaperMode::Shader,
            framing: FramingMode::Fill,
            rotation: Rotation::Deg0,
            adapter_name: adapter_info.name,
            backend: adapter_info.backend,
        })
    }

    /// Allocates reusable NV12 GPU textures and switches the renderer into `WallpaperMode::Video`.
    pub fn enable_video_mode(&mut self, video_width: u32, video_height: u32) {
        let video_width = video_width.max(1);
        let video_height = video_height.max(1);
        let uv_width = video_width.div_ceil(2);
        let uv_height = video_height.div_ceil(2);

        let uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oren-video-uniforms"),
            size: std::mem::size_of::<VideoUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let y_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("oren-video-y"),
            size: wgpu::Extent3d {
                width: video_width,
                height: video_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            texture_binding_view_dimension: None,
            view_formats: &[],
        });

        let uv_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("oren-video-uv"),
            size: wgpu::Extent3d {
                width: uv_width,
                height: uv_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            texture_binding_view_dimension: None,
            view_formats: &[],
        });

        let y_view = y_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let uv_view = uv_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("oren-video-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let bgl = self
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("oren-video-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(
                                std::mem::size_of::<VideoUniforms>() as u64,
                            ),
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("oren-video-bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&y_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&uv_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let shader = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("oren-video-shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!("video_shader.wgsl").into()),
            });

        let pipeline_layout =
            self.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("oren-video-pipeline-layout"),
                    bind_group_layouts: &[Some(&bgl)],
                    immediate_size: 0,
                });

        let pipeline = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("oren-video-pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None,
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.config.format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });

        self.video = Some(VideoResources {
            pipeline,
            uniform_buffer,
            y_texture,
            uv_texture,
            bind_group,
            width: video_width,
            height: video_height,
            has_frame: false,
        });
        self.mode = WallpaperMode::Video;
    }

    /// Uploads a decoded NV12 frame into the reusable GPU textures (zero reallocation unless
    /// the video stream resolution changes mid-playback).
    pub fn upload_video_frame(&mut self, frame: &VideoFrame<'_>) {
        if self
            .video
            .as_ref()
            .is_none_or(|v| v.width != frame.width || v.height != frame.height)
        {
            self.enable_video_mode(frame.width, frame.height);
        }

        let Some(video) = self.video.as_mut() else {
            return;
        };

        let uv_width = frame.width.div_ceil(2);
        let uv_height = frame.height.div_ceil(2);

        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &video.y_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            frame.y_plane,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(frame.y_stride),
                rows_per_image: Some(frame.height),
            },
            wgpu::Extent3d {
                width: frame.width,
                height: frame.height,
                depth_or_array_layers: 1,
            },
        );

        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &video.uv_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            frame.uv_plane,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(frame.uv_stride),
                rows_per_image: Some(uv_height),
            },
            wgpu::Extent3d {
                width: uv_width,
                height: uv_height,
                depth_or_array_layers: 1,
            },
        );

        video.has_frame = true;
    }

    /// Switches back to the procedural WGSL shader and frees video GPU textures.
    pub fn set_shader_mode(&mut self) {
        self.video = None;
        self.mode = WallpaperMode::Shader;
    }

    /// Updates framing and rotation applied to rendered video frames.
    pub fn set_display_options(&mut self, framing: FramingMode, rotation: Rotation) {
        self.framing = framing;
        self.rotation = rotation;
    }

    /// Returns the active GPU adapter name.
    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    /// Returns the active `wgpu` backend.
    pub fn backend(&self) -> wgpu::Backend {
        self.backend
    }

    /// Returns the active rendering mode.
    pub fn mode(&self) -> WallpaperMode {
        self.mode
    }

    /// Reconfigures the swapchain when the host window or monitor resolution changes.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if self.config.width == width && self.config.height == height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    /// Updates uniforms and presents one frame. Performs zero heap allocations on the hot path.
    pub fn render(&mut self, elapsed_secs: f32) -> FrameStatus {
        let use_video =
            self.mode == WallpaperMode::Video && self.video.as_ref().is_some_and(|v| v.has_frame);

        if use_video {
            if let Some(video) = self.video.as_ref() {
                let uniforms = VideoUniforms {
                    screen_size: [self.config.width as f32, self.config.height as f32],
                    video_size: [video.width as f32, video.height as f32],
                    framing_mode: self.framing.as_shader_id(),
                    rotation: self.rotation.as_shader_id(),
                    _pad0: 0,
                    _pad1: 0,
                };
                self.queue
                    .write_buffer(&video.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
            }
        } else {
            let uniforms = Uniforms {
                time: elapsed_secs,
                _pad: 0.0,
                resolution: [self.config.width as f32, self.config.height as f32],
            };
            self.queue.write_buffer(
                &self.shader_uniform_buffer,
                0,
                bytemuck::bytes_of(&uniforms),
            );
        }

        let (frame, reconfigure_after) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => (frame, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return FrameStatus::Skipped;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                return FrameStatus::Skipped;
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("oren-frame-encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("oren-main-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if use_video {
                if let Some(video) = self.video.as_ref() {
                    pass.set_pipeline(&video.pipeline);
                    pass.set_bind_group(0, &video.bind_group, &[]);
                }
            } else {
                pass.set_pipeline(&self.shader_pipeline);
                pass.set_bind_group(0, &self.shader_bind_group, &[]);
            }
            pass.draw(0..3, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);

        if reconfigure_after {
            self.surface.configure(&self.device, &self.config);
        }

        FrameStatus::Rendered
    }
}
