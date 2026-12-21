// The eye's adaptation (render/adapt.rs): how bright the frame is, as the
// log of its mean luminance over a grid of taps, eased toward from what the
// eye was adapted to last frame. One pixel; the post pass reads it from the
// grade (post.wgsl, `gd.f.w`).

@group(0) @binding(0) var hdr: texture_2d<f32>;
@group(0) @binding(1) var prev: texture_2d<f32>;
// x = the share of the way to go this frame while the view brightens,
// y = while it darkens, z = 1 to take the frame's value at once (the first
// frame, or after the camera jumps).
@group(0) @binding(2) var<uniform> u: vec4<f32>;

@vertex
fn vs_adapt(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((vi << 1u) & 2u), f32(vi & 2u)) * 2.0 - 1.0;
    return vec4<f32>(p, 0.0, 1.0);
}

// Taps across and down. The middle counts more than the edges: what the
// eye looks at sets its opening more than what is at the side.
const NX: i32 = 24;
const NY: i32 = 14;

@fragment
fn fs_adapt() -> @location(0) vec4<f32> {
    let dims = vec2<f32>(textureDimensions(hdr));
    var sum = 0.0;
    var weight = 0.0;
    for (var j = 0; j < NY; j = j + 1) {
        for (var i = 0; i < NX; i = i + 1) {
            let uv = (vec2<f32>(f32(i), f32(j)) + 0.5) / vec2<f32>(f32(NX), f32(NY));
            let c = min(textureLoad(hdr, vec2<i32>(uv * dims), 0).rgb, vec3<f32>(16.0));
            let lum = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
            let off = length((uv - 0.5) * vec2<f32>(1.6, 1.0));
            let w = mix(1.0, 0.35, smoothstep(0.15, 0.75, off));
            sum = sum + log(lum + 1e-4) * w;
            weight = weight + w;
        }
    }
    let now = sum / weight;
    let was = textureLoad(prev, vec2<i32>(0, 0), 0).r;
    if (u.z > 0.5) {
        return vec4<f32>(now, 0.0, 0.0, 1.0);
    }
    let k = select(u.y, u.x, now > was);
    return vec4<f32>(mix(was, now, k), 0.0, 0.0, 1.0);
}
