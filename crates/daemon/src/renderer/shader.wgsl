struct Uniforms {
    time: f32,
    _pad: f32,
    resolution: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    // Fullscreen triangle covering clip space without any vertex buffer.
    let x = f32((vertex_index << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vertex_index & 2u) * 2.0 - 1.0;

    var out: VertexOutput;
    out.position = vec4<f32>(x, y, 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    let res = max(uniforms.resolution, vec2<f32>(1.0, 1.0));
    let uv = frag_coord.xy / res;
    let aspect = res.x / res.y;
    let p = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);

    let t = uniforms.time * 0.22;

    // Calm deep teal/navy base matching Oren's aesthetic.
    let base_top = vec3<f32>(0.015, 0.032, 0.055);
    let base_bottom = vec3<f32>(0.032, 0.085, 0.115);
    var color = mix(base_bottom, base_top, clamp(uv.y * 1.1, 0.0, 1.0));

    // Gently drifting layered aurora ribbons (square directly to avoid NaN in pow(neg, 2.0) on DX12).
    let wave1 = sin(p.x * 2.3 + t * 1.1 + sin(p.x * 1.1 - t * 0.7) * 0.9) * 0.14;
    let d1 = (p.y - wave1 + 0.08) * 5.2;
    let band1 = exp(-(d1 * d1));
    let aurora_teal = vec3<f32>(0.04, 0.42, 0.48);

    let wave2 = sin(p.x * 1.8 - t * 0.85 + cos(p.x * 0.9 + t * 0.6) * 0.8) * 0.18;
    let d2 = (p.y - wave2 - 0.10) * 4.4;
    let band2 = exp(-(d2 * d2));
    let aurora_emerald = vec3<f32>(0.05, 0.46, 0.34);

    let wave3 = cos(p.x * 1.4 + t * 0.55) * 0.22;
    let d3 = (p.y - wave3 + 0.02) * 3.1;
    let band3 = exp(-(d3 * d3));
    let aurora_indigo = vec3<f32>(0.10, 0.16, 0.42);

    // Subtle shimmer pulse so motion stays smooth and unmistakable.
    let shimmer = 0.88 + 0.12 * sin(p.x * 3.0 + t * 1.8);
    color += aurora_teal * band1 * 0.42 * shimmer;
    color += aurora_emerald * band2 * 0.30;
    color += aurora_indigo * band3 * 0.32;

    // Soft vignette to keep desktop icons readable around edges.
    let vig = 1.0 - smoothstep(0.45, 1.25, length(p * vec2<f32>(0.85, 1.0)));
    color *= mix(0.62, 1.0, vig);

    // Lightweight ordered-hash dither to prevent 8-bit gradient banding.
    let dither = fract(sin(dot(frag_coord.xy, vec2<f32>(12.9898, 78.233))) * 43758.5453) - 0.5;
    color += dither * (1.0 / 255.0);

    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
