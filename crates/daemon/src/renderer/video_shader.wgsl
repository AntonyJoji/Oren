struct VideoUniforms {
    screen_size: vec2<f32>,
    video_size: vec2<f32>,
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
    let screen_aspect = max(uniforms.screen_size.x, 1.0) / max(uniforms.screen_size.y, 1.0);
    let video_aspect = max(uniforms.video_size.x, 1.0) / max(uniforms.video_size.y, 1.0);

    // Aspect-ratio-preserving `cover` crop (no stretching).
    var uv = in.uv;
    if (screen_aspect > video_aspect) {
        let scale = video_aspect / screen_aspect;
        uv.y = (uv.y - 0.5) * scale + 0.5;
    } else {
        let scale = screen_aspect / video_aspect;
        uv.x = (uv.x - 0.5) * scale + 0.5;
    }

    // Limited-range BT.709 NV12 -> sRGB.
    let y = (textureSample(y_tex, video_sampler, uv).r - 16.0 / 255.0) * (255.0 / 219.0);
    let uv_sample = textureSample(uv_tex, video_sampler, uv).rg;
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
