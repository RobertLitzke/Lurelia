// ---- particles (fx/, render/particles.rs) --------------------------------
// Built on scene.wgsl for its lighting and fog. One instance per particle,
// six vertices each. Solid shapes (chips, leaves) are drawn first, writing
// depth, and lit per pixel like a sign board; soft ones (puffs, streaks) are
// drawn after the water, blended far to near, and lit once per particle so
// a big puff costs one shadow tap rather than one per pixel it covers.

struct Particle {
    pos: vec4<f32>,    // xyz, w = radius (m)
    vel: vec4<f32>,    // xyz m/s, w = spin (radians)
    color: vec4<f32>,  // linear rgb (a multiply on the material's colour where it has one), a = opacity
    info: vec4<u32>,   // x = shape, y = material (0 none), z = seed, w = 1 gives its own light
};
@group(3) @binding(0) var<storage, read> parts: array<Particle>;

const P_PUFF: u32 = 0u;
const P_CHIP: u32 = 1u;
const P_STREAK: u32 = 2u;
const P_LEAF: u32 = 3u;
// A leaf drawn as cloth (fx `cloth`): a sheet rolling slowly, in folds.
const P_SHEET: u32 = 4u;

struct PartOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) world: vec3<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) normal: vec3<f32>,
    // x = shape, y = 1 for its own light
    @location(4) @interpolate(flat) kind: vec2<u32>,
    // The light on a soft particle, worked out once here.
    @location(5) @interpolate(flat) lit: vec3<f32>,
    // A sheet's billow: x = phase, y = seed.
    @location(6) @interpolate(flat) fold: vec2<f32>,
};

@vertex
fn vs_particle(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> PartOut {
    let corner = quad_corner(vi);
    let p = parts[ii];
    let shape = p.info.x;
    let pos = p.pos.xyz;
    var size = p.pos.w;
    let to_cam_v = g.cam_pos.xyz - pos;
    let dist = max(length(to_cam_v), 1e-3);
    let f = to_cam_v / dist;
    let fb = billboard(f);
    var right = fb.right;
    var up = fb.up;
    var normal = f;
    let spin = p.vel.w;
    if (shape == P_CHIP) {
        // A square turning in the view's plane, never under about a pixel.
        let c = cos(spin);
        let s = sin(spin);
        let r = right * c + up * s;
        up = up * c - right * s;
        right = r;
        size = max(size, dist * 0.0010);
        // Lit as if facing partly up, so grit on the ground isn't black.
        normal = normalize(f + vec3<f32>(0.0, 0.8, 0.0));
    } else if (shape == P_LEAF) {
        // Tumbling: its face swings about an axis fixed by its seed.
        let h = f32(p.info.z & 1023u) / 1023.0 * 6.2831853;
        let axis = vec3<f32>(cos(h), 0.0, sin(h));
        let side = vec3<f32>(-axis.z, 0.0, axis.x);
        let n = normalize(vec3<f32>(0.0, 1.0, 0.0) * cos(spin) + side * sin(spin));
        right = axis;
        up = normalize(cross(n, axis));
        normal = select(-n, n, dot(n, f) > 0.0);
        size = max(size, dist * 0.0010);
    } else if (shape == P_SHEET) {
        // Lying open, near level, the way wind carries a sheet: it heels
        // over and back about its long side and turns slowly as it rolls.
        let h = f32(p.info.z & 1023u) / 1023.0 * 6.2831853 + spin * 0.6;
        let axis = vec3<f32>(cos(h), 0.0, sin(h));
        let side = vec3<f32>(-axis.z, 0.0, axis.x);
        let heel = 0.7 * sin(spin * 1.7) + 0.55;
        let n = normalize(vec3<f32>(0.0, 1.0, 0.0) * cos(heel) + side * sin(heel));
        right = axis;
        up = normalize(cross(n, axis)) * 0.78;
        normal = n;
        size = max(size, dist * 0.0015);
    } else if (shape == P_STREAK) {
        // Stretched along its flight as it shows on screen.
        let v = p.vel.xyz;
        let speed = length(v);
        let along = select(up, v / max(speed, 1e-4), speed > 0.05);
        var w = cross(along, f);
        if (dot(w, w) < 1e-6) {
            w = right;
        }
        right = normalize(w) * max(size, dist * 0.0012);
        up = along * (size + speed * 0.022);
        size = 1.0;
    } else {
        // A puff never grows past half its distance, so one at your feet
        // can't fill the screen.
        size = min(size, dist * 0.5);
    }
    // The material's own colour, from the smallest mip of its side.
    var rgb = p.color.rgb;
    if (p.info.y != 0u) {
        rgb *= textureSampleLevel(tex, samp, vec2<f32>(0.5), i32(mats[p.info.y].y), 16.0).rgb;
    }
    var out: PartOut;
    out.corner = corner;
    out.color = vec4<f32>(rgb, p.color.a);
    out.normal = normal;
    out.kind = vec2<u32>(shape, p.info.w);
    out.fold = vec2<f32>(spin * 4.0, f32(p.info.z & 4095u) / 4095.0 * 6.2831853);
    let world = pos + (right * corner.x + up * corner.y) * size;
    out.world = world;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    // Soft particles: sun and sky at the particle's middle, once.
    out.lit = vec3<f32>(1.0);
    if (shape == P_PUFF || shape == P_STREAK) {
        let sh = shadow_factor(pos, vec3<f32>(0.0, 1.0, 0.0));
        // About what a lit surface gets: a puff is matter, not a light.
        out.lit = g.sun_color.rgb * g.sun_color.w * (0.2 + 0.6 * sh) * 0.5 + g.sky_ambient.rgb * 0.9;
    }
    return out;
}

// Chips and leaves: solid, cut to their outline, writing depth.
@fragment
fn fs_particle_solid(in: PartOut) -> @location(0) vec4<f32> {
    let c = in.corner;
    if (in.kind.x == P_SHEET) {
        // A hemmed rectangle whose edges ripple, lit through moving folds
        // that run across it; both faces are cloth.
        let ph = in.fold.x;
        let sd = in.fold.y;
        let edge_x = 0.96 - 0.05 * (1.0 + sin(c.y * 7.0 + ph * 1.3 + sd));
        let edge_y = 0.96 - 0.05 * (1.0 + sin(c.x * 6.0 - ph + sd * 2.0));
        if (abs(c.x) > edge_x || abs(c.y) > edge_y) {
            discard;
        }
        let wave = c.x * 3.6 + sin(c.y * 2.2 + sd) * 1.2 - ph;
        let wave2 = c.y * 4.3 + c.x * 1.1 + ph * 0.7 + sd;
        let n0 = normalize(in.normal);
        let t0 = normalize(cross(n0, vec3<f32>(0.0, 0.0, 1.0) + n0.yzx * 0.01));
        let b0 = cross(n0, t0);
        var nn = normalize(n0 + t0 * 0.55 * cos(wave) + b0 * 0.3 * cos(wave2));
        let to_eye = g.cam_pos.xyz - in.world;
        if (dot(nn, to_eye) < 0.0) {
            nn = -nn;
        }
        // The deep of each fold a little darker, and a hem line round it.
        let shade = 0.86 + 0.14 * (0.5 + 0.5 * sin(wave));
        let hem = select(1.0, 0.9, abs(c.x) > edge_x - 0.05 || abs(c.y) > edge_y - 0.05);
        // Thin cotton: the sun shows through it, so its shaded face glows
        // rather than going dark against the sky.
        let alb = in.color.rgb * shade * hem;
        let col = light(alb, in.world, nn, 2.6, 0.0) + alb * g.sun_color.rgb * g.sun_color.w * 0.18;
        return vec4<f32>(apply_fog(col, in.world), 1.0);
    }
    if (in.kind.x == P_LEAF) {
        // An oval drawn to a point at each end.
        let w = 0.55 * (1.0 - c.y * c.y * 0.6);
        if (abs(c.x) > w || abs(c.y) > 0.98) {
            discard;
        }
    } else if (max(abs(c.x), abs(c.y)) > 0.85) {
        discard;
    }
    // Mottled a little, so a pile of grit isn't one flat colour.
    let n = 0.88 + 0.24 * f32((hash3u(vec3<i32>(i32(c.x * 3.0), i32(c.y * 3.0), i32(in.kind.x))) & 255u)) / 255.0;
    let col = light(in.color.rgb * n, in.world, normalize(in.normal), 2.6, 0.0);
    return vec4<f32>(apply_fog(col, in.world), 1.0);
}

// Puffs and streaks: blended, soft to the edge.
@fragment
fn fs_particle_soft(in: PartOut) -> @location(0) vec4<f32> {
    let d = dot(in.corner, in.corner);
    if (d > 1.0) {
        discard;
    }
    var a: f32;
    if (in.kind.x == P_STREAK) {
        a = in.color.a * (1.0 - abs(in.corner.x)) * (1.0 - in.corner.y * in.corner.y);
    } else {
        a = in.color.a * (exp(-d * 3.0) - 0.05) / 0.95;
    }
    var col = in.color.rgb * in.lit;
    if (in.kind.y == 1u) {
        // Its own light: sparks are as bright as their colour says.
        col = in.color.rgb;
    }
    return vec4<f32>(apply_fog(col, in.world), max(a, 0.0));
}
