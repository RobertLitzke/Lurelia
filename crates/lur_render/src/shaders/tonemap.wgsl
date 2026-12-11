// From the scene's HDR colour to the screen's. It writes linear colour, so
// the target must be an sRGB one.

@group(0) @binding(0) var hdr: texture_2d<f32>;
// x = exposure, y = how many pixels wide each pixel of the picture is,
// z = how much bloom is added (bloom.wgsl), w = how much grade (below).
@group(0) @binding(1) var<uniform> u: vec4<f32>;
@group(0) @binding(2) var glow: texture_2d<f32>;
@group(0) @binding(3) var glow_samp: sampler;

@vertex
fn vs_tonemap(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((vi << 1u) & 2u), f32(vi & 2u)) * 2.0 - 1.0;
    return vec4<f32>(p, 0.0, 1.0);
}

fn aces(x: vec3<f32>) -> vec3<f32> {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

// A painterly finish: a little more contrast and colour, the shadows cooled
// and the lights warmed, and the corners darkened. `c` is linear, 0 to 1.
fn grade(c: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    // Contrast about a mid grey, in a perceptual space.
    var s = pow(c, vec3<f32>(1.0 / 2.2));
    s = clamp((s - 0.5) * 1.12 + 0.5, vec3<f32>(0.0), vec3<f32>(1.0));
    var o = pow(s, vec3<f32>(2.2));
    let lo = dot(o, vec3<f32>(0.2126, 0.7152, 0.0722));
    o = max(mix(vec3<f32>(lo), o, 0.94), vec3<f32>(0.0));
    let split = smoothstep(0.02, 0.5, l);
    o *= mix(vec3<f32>(0.94, 0.98, 1.08), vec3<f32>(1.05, 1.0, 0.92), split);
    let d = uv - 0.5;
    o *= 1.0 - dot(d, d) * 0.55;
    return o;
}

@fragment
fn fs_tonemap(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(i32(u.y), 1);
    let p = (vec2<i32>(pos.xy) / k) * k + k / 2;
    let hi = vec2<i32>(textureDimensions(hdr)) - 1;
    var c = textureLoad(hdr, min(p, hi), 0).rgb;
    if (u.z > 0.0) {
        let uv = (vec2<f32>(p) + 0.5) / vec2<f32>(textureDimensions(hdr));
        c += textureSampleLevel(glow, glow_samp, uv, 0.0).rgb * u.z;
    }
    var o = aces(c * u.x * 0.6);
    if (u.w > 0.0) {
        o = mix(o, grade(o, vec2<f32>(p) / vec2<f32>(textureDimensions(hdr))), u.w);
    }
    return vec4<f32>(o, 1.0);
}
