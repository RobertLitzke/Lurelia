struct MeshOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) alpha: f32,
    // How much grain the surface has (MeshData::grain).
    @location(4) grain: f32,
};

// ---- grain --------------------------------------------------------------------
// Light and dark and warm and cool in patches at three sizes, laid over a
// surface's colour where it is in the world, so a wide plain face such as a
// meadow is not one flat colour. The finest fades out with distance before it
// can shimmer.

fn grain_hash(p: vec2<i32>, k: u32) -> f32 {
    var h = u32(p.x) * 374761393u + u32(p.y) * 668265263u + k * 2246822519u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h & 4095u) / 4095.0;
}

// Value noise, 0 to 1.
fn grain_noise(p: vec2<f32>, k: u32) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = grain_hash(i, k);
    let b = grain_hash(i + vec2<i32>(1, 0), k);
    let c = grain_hash(i + vec2<i32>(0, 1), k);
    let d = grain_hash(i + vec2<i32>(1, 1), k);
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// One octave of grain, -0.5 to 0.5, gone where its patches would be under
// about four pixels across (`px` is the metres one pixel covers).
fn grain_octave(p: vec2<f32>, size: f32, px: f32, k: u32) -> f32 {
    return (grain_noise(p / size, k) - 0.5) * (1.0 - smoothstep(size * 0.12, size * 0.3, px));
}

// Tufts `size` across, -0.5 to 0.5: each cell holds one at a random spot,
// domed, lit on the side toward the sun and dark between them, as a sward of
// grass looks from above. Gone where a tuft would be under about four pixels.
fn grain_tufts(p: vec2<f32>, size: f32, px: f32, k: u32) -> f32 {
    let fade = 1.0 - smoothstep(size * 0.12, size * 0.3, px);
    if (fade <= 0.0) {
        return 0.0;
    }
    let q = p / size;
    let base = vec2<i32>(floor(q));
    let lean = normalize(g.sun_dir.xz + vec2<f32>(0.001, 0.0)) * 0.18;
    var best = 9.0;
    var lit = 0.0;
    var shade = 0.6;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let c = base + vec2<i32>(i, j);
            let at = vec2<f32>(c) + vec2<f32>(grain_hash(c, k), grain_hash(c, k + 7u)) * 0.8 + 0.1;
            let d = length(q - at);
            if (d < best) {
                best = d;
                // Brighter on the sun's side of the tuft.
                lit = clamp(dot(q - at, lean) * 4.0, -0.5, 0.5);
                shade = grain_hash(c, k + 13u);
            }
        }
    }
    let dome = smoothstep(0.75, 0.15, best);
    return ((dome * (0.55 + 0.45 * shade) + lit * dome) - 0.45) * fade;
}

// What to multiply a colour by.
fn grain(world: vec3<f32>, amount: f32, px: f32) -> vec3<f32> {
    // Upright faces take it too, along their height.
    let p = world.xz + world.y * vec2<f32>(0.71, -0.43);
    var v = grain_octave(p, 23.0, px, 1u) * 0.45 + grain_octave(p, 5.3, px, 2u) * 0.45 + grain_octave(p, 1.6, px, 3u) * 0.4;
    // Tufts are thick in some places and hardly there in others.
    let sward = smoothstep(0.3, 0.7, grain_noise(p / 3.1 + vec2<f32>(5.0, 9.0), 7u));
    v += (grain_tufts(p, 0.34, px, 5u) * (0.15 + 0.3 * sward) + grain_tufts(p + vec2<f32>(0.21, 0.37), 0.13, px, 6u) * 0.3);
    let warm = smoothstep(0.25, 0.75, grain_noise(p / 37.0 + vec2<f32>(17.0, 3.0), 4u));
    let hue = mix(vec3<f32>(0.93, 1.0, 1.03), vec3<f32>(1.07, 1.01, 0.88), warm);
    return mix(vec3<f32>(1.0), hue * max(1.0 + v * 0.55, 0.2), amount);
}

@vertex
fn vs_mesh(v: MeshIn) -> MeshOut {
    var out: MeshOut;
    out.world = mesh_world(v);
    out.pos = g.view_proj * vec4<f32>(out.world, 1.0);
    out.normal = mesh_normal(v);
    out.color = vec4<f32>(v.color.rgb * v.tint_swing.rgb, v.color.a);
    out.alpha = v.scale_alpha.w;
    out.grain = select(0.0, v.uv.y, v.uv.x == 0.0);
    return out;
}

@fragment
fn fs_mesh(in: MeshOut) -> @location(0) vec4<f32> {
    var albedo = in.color.rgb;
    // Worked out outside the branch, where derivatives are allowed.
    let px = length(fwidth(in.world));
    if (in.grain > 0.0) {
        albedo *= grain(in.world, in.grain, px);
    }
    let col = shade(Surface(albedo, in.world, in.normal, in.color.a));
    // Never over 1: a game may use alpha over 1 for something of its own, as
    // Lurelia marks mirrors with it.
    return vec4<f32>(col, clamp(in.alpha, 0.0, 1.0));
}
