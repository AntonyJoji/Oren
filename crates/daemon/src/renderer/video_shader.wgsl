struct VideoUniforms {
    screen_size: vec2<f32>,
    video_size: vec2<f32>,
    framing_mode: u32, // 0=Fill, 1=Fit, 2=Stretch, 3=Center
    rotation: u32,     // 0=0, 1=90, 2=180, 3=270
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0)
var<uniform> uniforms: VideoUniforms;

@group(0) @binding(1)
var y_tex: texture_2d<f32>;

@group(0) @binding(2)
var uv_tex: texture_2d<f32>;

@group(0) @binding(3)
var video_sampler: sampler;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    // Fullscreen triangle covering clip space without a vertex buffer.
    let x = f32((vertex_index << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vertex_index & 2u) * 2.0 - 1.0;

    var out: VertexOutput;
    out.position = vec4<f32>(x, y, 0.0, 1.0);
    // Flip Y so top-left video origin maps to top-left screen origin.
    out.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let screen = max(uniforms.screen_size, vec2<f32>(1.0, 1.0));
    let raw_video = max(uniforms.video_size, vec2<f32>(1.0, 1.0));

    // Swap effective video dimensions when rotated by 90 or 270 degrees.
    let is_quarter_turn = (uniforms.rotation == 1u) || (uniforms.rotation == 3u);
    let video = select(raw_video, vec2<f32>(raw_video.y, raw_video.x), is_quarter_turn);

    let screen_aspect = screen.x / screen.y;
    let video_aspect = video.x / video.y;

    var uv = in.uv;
    if (uniforms.framing_mode == 0u) {
        // Fill (Cover): crop excess dimension while preserving aspect ratio.
        if (screen_aspect > video_aspect) {
            let scale = video_aspect / screen_aspect;
            uv.y = (uv.y - 0.5) * scale + 0.5;
        } else {
            let scale = screen_aspect / video_aspect;
            uv.x = (uv.x - 0.5) * scale + 0.5;
        }
    } else if (uniforms.framing_mode == 1u) {
        // Fit (Contain): preserve full frame with black bars where needed.
        if (screen_aspect > video_aspect) {
            let scale = screen_aspect / video_aspect;
            uv.x = (uv.x - 0.5) * scale + 0.5;
        } else {
            let scale = video_aspect / screen_aspect;
            uv.y = (uv.y - 0.5) * scale + 0.5;
        }
    } else if (uniforms.framing_mode == 3u) {
        // Center: map at native video pixel dimensions centered on screen.
        let scale = screen / video;
        uv = (uv - vec2<f32>(0.5, 0.5)) * scale + vec2<f32>(0.5, 0.5);
    }
    // Framing mode 2u (Stretch) leaves UV as [0..1, 0..1].

    // Black bars for Fit / Center modes when outside the video frame.
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }

    // Apply requested rotation around frame center.
    let centered = uv - vec2<f32>(0.5, 0.5);
    var rotated = centered;
    if (uniforms.rotation == 1u) {
        rotated = vec2<f32>(centered.y, -centered.x);
    } else if (uniforms.rotation == 2u) {
        rotated = -centered;
    } else if (uniforms.rotation == 3u) {
        rotated = vec2<f32>(-centered.y, centered.x);
    }
    let sample_uv = clamp(rotated + vec2<f32>(0.5, 0.5), vec2<f32>(0.0), vec2<f32>(1.0));

    // Limited-range BT.709 NV12 -> sRGB.
    let y = (textureSample(y_tex, video_sampler, sample_uv).r - 16.0 / 255.0) * (255.0 / 219.0);
    let uv_sample = textureSample(uv_tex, video_sampler, sample_uv).rg;
    let u = (uv_sample.r - 128.0 / 255.0) * (255.0 / 224.0);
    let v = (uv_sample.g - 128.0 / 255.0) * (255.0 / 224.0);

    let r = y + 1.5748 * v;
    let g = y - 0.1873 * u - 0.4681 * v;
    let b = y + 1.8556 * u;
    let srgb = clamp(vec3<f32>(r, g, b), vec3<f32>(0.0), vec3<f32>(1.0));

    // Convert sRGB to linear for sRGB swapchain attachment.
    let linear = pow(srgb, vec3<f32>(2.2));
    return vec4<f32>(linear, 1.0);
}
