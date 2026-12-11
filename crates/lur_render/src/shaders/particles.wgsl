// Particles (particles.rs): one quad per particle, six vertices each, read
// from a list the game fills each frame. Solid ones (chips of dirt) are drawn
// with the solid things and write depth; soft ones (puffs of smoke, flashes)
// are blended, far to near, after everything solid.

struct Particle {
    pos: vec4<f32>,    // xyz, w = radius (m)
    vel: vec4<f32>,    // xyz m/s, w = spin (radians)
    color: vec4<f32>,  // linear rgb, a = opacity
    info: vec4<u32>,   // x = shape, y unused, z = seed, w = 1 gives its own light
};
@group(2) @binding(0) var<storage, read> parts: array<Particle>;

const P_PUFF: u32 = 0u;
const P_CHIP: u32 = 1u;
const P_STREAK: u32 = 2u;

struct PartOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) world: vec3<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    // x = shape, y = 1 for its own light, z = seed
    @location(3) @interpolate(flat) kind: vec3<u32>,
    // The sun on a puff, worked out once at its middle (0 to 1).
    @location(4) @interpolate(flat) sun: f32,
    // The sun's way across the puff, in its own right and up.
    @location(5) @interpolate(flat) toward: vec3<f32>,
};

fn quad_corner(vi: u32) -> vec2<f32> {
    var cu = array<f32, 6>(-1.0, 1.0, 1.0, -1.0, 1.0, -1.0);
    var cv = array<f32, 6>(-1.0, -1.0, 1.0, -1.0, 1.0, 1.0);
    return vec2<f32>(cu[vi % 6u], cv[vi % 6u]);
}

fn part_hash(p: vec3<i32>) -> f32 {
    var h = u32(p.x) * 374761393u + u32(p.y) * 668265263u + u32(p.z) * 2246822519u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h & 1023u) / 1023.0;
}

fn part_noise(p: vec2<f32>, k: i32) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = part_hash(vec3<i32>(i, k));
    let b = part_hash(vec3<i32>(i + vec2<i32>(1, 0), k));
    let c = part_hash(vec3<i32>(i + vec2<i32>(0, 1), k));
    let d = part_hash(vec3<i32>(i + vec2<i32>(1, 1), k));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

@vertex
fn vs_particle(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> PartOut {
    let corner = quad_corner(vi);
    let p = parts[ii];
    let shape = p.info.x;
    let pos = p.pos.xyz;
    var size = p.pos.w;
    let to_cam = g.cam_pos.xyz - pos;
    let dist = max(length(to_cam), 1e-3);
    let f = to_cam / dist;
    var right = cross(vec3<f32>(0.0, 1.0, 0.0), f);
    if (dot(right, right) < 1e-6) {
        right = vec3<f32>(1.0, 0.0, 0.0);
    }
    right = normalize(right);
    var up = cross(f, right);
    // Turned in the view's plane by its spin, so puffs don't all match.
    let c = cos(p.vel.w);
    let s = sin(p.vel.w);
    let r2 = right * c + up * s;
    up = up * c - right * s;
    right = r2;
    if (shape == P_CHIP) {
        size = max(size, dist * 0.0012);
    } else if (shape == P_STREAK) {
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
        size = min(size, dist * 0.5);
    }
    var out: PartOut;
    out.corner = corner;
    out.color = p.color;
    out.kind = vec3<u32>(shape, p.info.w, p.info.z);
    let world = pos + (right * corner.x + up * corner.y) * size;
    out.world = world;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    shadow_kind = SHADOW_TIGHT;
    out.sun = cascade_shadow(pos, vec3<f32>(0.0, 1.0, 0.0)) * cloud_shadow(pos);
    let sd = g.sun_dir.xyz;
    out.toward = vec3<f32>(dot(sd, normalize(right)), dot(sd, normalize(up)), dot(sd, f));
    return out;
}

// Chips: solid, square, lit as if facing partly up, writing depth.
@fragment
fn fs_particle_solid(in: PartOut) -> @location(0) vec4<f32> {
    if (max(abs(in.corner.x), abs(in.corner.y)) > 0.8) {
        discard;
    }
    let n = normalize(g.cam_pos.xyz - in.world + vec3<f32>(0.0, 3.0, 0.0));
    return vec4<f32>(shade(Surface(in.color.rgb, in.world, n, 0.0)), 1.0);
}

// Puffs, streaks and flashes: blended, soft to the edge.
@fragment
fn fs_particle_soft(in: PartOut) -> @location(0) vec4<f32> {
    let c = in.corner;
    let d = dot(c, c);
    if (d > 1.0) {
        discard;
    }
    if (in.kind.x == P_STREAK) {
        let a = in.color.a * (1.0 - abs(c.x)) * (1.0 - c.y * c.y);
        return vec4<f32>(in.color.rgb, max(a, 0.0));
    }
    // A billow: the round edge broken by noise that is the puff's own.
    let k = i32(in.kind.z & 255u);
    let wob = part_noise(c * 2.2 + vec2<f32>(f32(k) * 1.7, 0.0), k) * 0.6 + part_noise(c * 5.0, k + 1) * 0.4;
    let edge = 1.0 - smoothstep(0.35 + wob * 0.45, 1.0, sqrt(d));
    var a = in.color.a * edge * (0.65 + 0.35 * wob);
    if (in.kind.y == 1u) {
        // Its own light: a flash is as bright as its colour says.
        return vec4<f32>(in.color.rgb, a);
    }
    // Lit as a ball: brighter on the side toward the sun, the far side in
    // the sky's light only.
    let n = vec3<f32>(c, sqrt(max(1.0 - d, 0.0)));
    let face = clamp(dot(n, in.toward) * 0.6 + 0.45, 0.0, 1.0);
    var lit = g.sun_color.rgb * g.sun_color.w * face * (0.25 + 0.75 * in.sun) * 0.45 + g.sky_ambient.rgb * (0.5 + 0.25 * wob);
    if (g.ground_color.w > 0.0) {
        // Smoke lit from inside by a flash glows.
        lit += lamp_light(in.world, vec3<f32>(0.0)) * 1.4;
    }
    return vec4<f32>(apply_air(in.color.rgb * lit, in.world), max(a, 0.0));
}
