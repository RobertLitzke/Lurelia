// Bloom: the bright parts of the picture spread into a soft glow. The
// picture is taken down a chain of smaller and smaller copies (fs_down), the
// first keeping only what is bright, then built back up, each copy added
// into the one above it (fs_up). The tone map adds the top one.

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
// a: xy = one texel of what is read, zw = one texel of what is drawn.
// b: x = the brightness kept from (0 = all of it, for every copy after the
//    first), y = how softly it starts.
struct BloomPass {
    a: vec4<f32>,
    b: vec4<f32>,
};
@group(0) @binding(2) var<uniform> u: BloomPass;

@vertex
fn vs_bloom(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((vi << 1u) & 2u), f32(vi & 2u)) * 2.0 - 1.0;
    return vec4<f32>(p, 0.0, 1.0);
}

fn tap(uv: vec2<f32>, dx: f32, dy: f32) -> vec3<f32> {
    // The sun's disc is far brighter than anything else; held down, it
    // glows without throwing a hard square of light.
    return min(textureSampleLevel(src, samp, uv + vec2<f32>(dx, dy) * u.a.xy, 0.0).rgb, vec3<f32>(24.0));
}

@fragment
fn fs_down(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pos.xy * u.a.zw;
    // Thirteen taps, as four overlapping boxes and one in the middle, so
    // that a small bright thing doesn't flicker as it moves.
    var c = (tap(uv, -1.0, -1.0) + tap(uv, 1.0, -1.0) + tap(uv, -1.0, 1.0) + tap(uv, 1.0, 1.0)) * 0.125;
    c += (tap(uv, -2.0, -2.0) + tap(uv, 2.0, -2.0) + tap(uv, -2.0, 2.0) + tap(uv, 2.0, 2.0)) * 0.03125;
    c += (tap(uv, 0.0, -2.0) + tap(uv, -2.0, 0.0) + tap(uv, 2.0, 0.0) + tap(uv, 0.0, 2.0)) * 0.0625;
    c += tap(uv, 0.0, 0.0) * 0.125;
    if (u.b.x > 0.0) {
        let l = max(c.r, max(c.g, c.b));
        let knee = max(u.b.y, 1e-4);
        var soft = clamp(l - u.b.x + knee, 0.0, 2.0 * knee);
        soft = soft * soft / (4.0 * knee);
        c *= max(soft, l - u.b.x) / max(l, 1e-4);
    }
    return vec4<f32>(c, 1.0);
}

@fragment
fn fs_up(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pos.xy * u.a.zw;
    // A tent of nine taps, added into what is already there.
    var c = tap(uv, 0.0, 0.0) * 4.0;
    c += (tap(uv, 0.0, -1.0) + tap(uv, -1.0, 0.0) + tap(uv, 1.0, 0.0) + tap(uv, 0.0, 1.0)) * 2.0;
    c += tap(uv, -1.0, -1.0) + tap(uv, 1.0, -1.0) + tap(uv, -1.0, 1.0) + tap(uv, 1.0, 1.0);
    return vec4<f32>(c / 16.0, 1.0);
}
