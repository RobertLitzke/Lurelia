// Plain light: one sun with shadows, a sky that fills them, and fog. A game
// can ask for clouds (sky_zenith.w) and for haze in place of fog
// (sky_horizon.w); with neither it is as plain as it was.

struct Surface {
    albedo: vec3<f32>,
    world: vec3<f32>,
    normal: vec3<f32>,
    // Light the surface gives off, as a multiple of its colour.
    glow: f32,
};

// ---- lamps --------------------------------------------------------------------
// Point lights for a moment, such as a flash of gunfire (SceneRenderer::
// set_lamps). Shaded as Lurelia's lamps are: a smooth fall to nothing at the
// reach, and some light even facing away, which stands in for the bounce.

struct PlainLamp {
    pos: vec4<f32>,   // xyz, w = reach (m)
    color: vec4<f32>, // linear rgb, w = strength
    dir: vec4<f32>,   // unused here
};
@group(0) @binding(1) var<storage, read> plain_lamps: array<PlainLamp>;

// What the lamps add at `world`, facing `n`; with `n` zero, from every way
// alike (smoke).
fn lamp_light(world: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    let count = u32(g.ground_color.w);
    for (var i = 0u; i < count; i++) {
        let l = plain_lamps[i];
        let d = l.pos.xyz - world;
        let dist = length(d);
        if (dist >= l.pos.w) {
            continue;
        }
        let k = 1.0 - dist / l.pos.w;
        var wrap = 0.7;
        if (dot(n, n) > 0.0) {
            wrap = max(dot(n, d / max(dist, 1e-4)) * 0.5 + 0.5, 0.0);
            wrap *= wrap;
        }
        sum += l.color.rgb * (l.color.w * k * k * wrap);
    }
    return sum;
}

// Which way the view runs through a point. With no perspective every point is
// seen from the same way, wherever the camera stands.
fn view_dir(world: vec3<f32>) -> vec3<f32> {
    if (g.focus.w > 0.5) {
        return g.cam_fwd.xyz;
    }
    return normalize(world - g.cam_pos.xyz);
}

// ---- clouds -------------------------------------------------------------------
// A layer of cloud on a plane CLOUD_Y up. The sky and the shadows on the
// ground read the same field, so a shadow belongs to a cloud you can see.

const CLOUD_Y: f32 = 900.0;
// How much of the sun a thick cloud takes.
const CLOUD_SHADE: f32 = 0.55;

fn cloud_hash(p: vec2<i32>, k: i32) -> f32 {
    var h = u32(p.x) * 374761393u + u32(p.y) * 668265263u + u32(k) * 2246822519u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h & 1023u) / 1023.0;
}

fn cloud_fbm(p: vec2<f32>, octaves: i32) -> f32 {
    // They drift slowly with the wind.
    let t = g.cam_pos.w;
    var q = (p + vec2<f32>(t * 2.0, t * 0.7)) * 0.0018;
    var sum = 0.0;
    var amp = 0.5;
    for (var i = 0; i < octaves; i++) {
        let iq = vec2<i32>(floor(q));
        let f = fract(q);
        let u = f * f * (3.0 - 2.0 * f);
        let a = cloud_hash(iq, i);
        let b = cloud_hash(iq + vec2<i32>(1, 0), i);
        let c = cloud_hash(iq + vec2<i32>(0, 1), i);
        let d = cloud_hash(iq + vec2<i32>(1, 1), i);
        sum += mix(mix(a, b, u.x), mix(c, d, u.x), u.y) * amp;
        amp *= 0.5;
        q = q * 2.03 + vec2<f32>(5.2, 1.3);
    }
    return sum;
}

// How much cloud covers a point on the plane. More cover moves the edges down
// the same field, so a cloudier sky has the same clouds, grown.
fn cloud_cover(p: vec2<f32>, soft: f32) -> f32 {
    let w = g.sky_zenith.w;
    let lo = 0.66 - w * 0.3;
    let hi = 0.86 - w * 0.3;
    return smoothstep(lo - soft, hi + soft, cloud_fbm(p, 5));
}

// How much sun reaches `world` through the clouds.
fn cloud_shadow(world: vec3<f32>) -> f32 {
    if (g.sky_zenith.w <= 0.0) {
        return 1.0;
    }
    let s = g.sun_dir.xyz;
    let p = world.xz + s.xz * ((CLOUD_Y - world.y) / max(s.y, 0.08));
    return 1.0 - cloud_cover(p, 0.06) * CLOUD_SHADE * smoothstep(0.05, 0.25, s.y);
}

// ---- sky and haze -------------------------------------------------------------

// The sky with no clouds in it, which the haze takes its colour from.
fn clear_sky(dir: vec3<f32>) -> vec3<f32> {
    let up = clamp(dir.y, 0.0, 1.0);
    if (g.sky_horizon.w <= 0.0) {
        return mix(g.sky_horizon.rgb, g.sky_zenith.rgb, pow(up, 0.6));
    }
    // With haze the blue comes in faster above a pale band, and the low sky
    // warms toward the sun, so haze and sky agree.
    var c = mix(g.sky_horizon.rgb, g.sky_zenith.rgb, pow(up, 0.45));
    let st = max(dot(dir, g.sun_dir.xyz), 0.0);
    let low = 1.0 - smoothstep(0.0, 0.4, up);
    c *= mix(vec3<f32>(1.0), vec3<f32>(1.08, 1.0, 0.86), low * (0.4 + 0.6 * st));
    return c;
}

// Light from the haze itself where it stands in front of the sun.
fn inscatter(dir: vec3<f32>) -> vec3<f32> {
    let st = max(dot(dir, g.sun_dir.xyz), 0.0);
    return g.sun_color.rgb * (pow(st, 5.0) * 0.22 + pow(st, 24.0) * 0.3);
}

fn sky_color(dir: vec3<f32>) -> vec3<f32> {
    var sky = clear_sky(dir);
    let toward = max(dot(dir, g.sun_dir.xyz), 0.0);
    if (g.sky_horizon.w > 0.0) {
        sky += inscatter(dir) * 0.6;
    }
    if (g.sky_zenith.w > 0.0 && dir.y > 0.01) {
        // Where the ray meets the cloud plane, from where the camera is.
        let p = g.cam_pos.xz + dir.xz / dir.y * max(CLOUD_Y - g.cam_pos.y, 60.0);
        let cover = cloud_cover(p, 0.0) * smoothstep(0.01, 0.15, dir.y);
        // Thick cloud is lit grey-white with a warm edge toward the sun; thin
        // edges glow.
        let thick = smoothstep(0.62, 0.95, cloud_fbm(p, 5));
        let lit = g.sun_color.rgb * g.sun_color.w * 0.3 + g.sky_ambient.rgb * 0.55;
        let cloud = mix(lit * 1.05, lit * 0.78 + g.sky_zenith.rgb * 0.1, thick) + g.sun_color.rgb * pow(toward, 6.0) * 0.5;
        // Far off they sink into the haze at the horizon.
        sky = mix(sky, cloud, cover * mix(0.55, 0.95, smoothstep(0.02, 0.3, dir.y)));
    }
    return sky + g.sun_color.rgb * (pow(toward, 1200.0) * 12.0 + pow(toward, 24.0) * 0.12);
}

// How much air a ray to `world` passes through, per metre, with the air
// thinning over `scale` metres above height 0. Integrated along the ray
// exactly, so a view down onto the land is clear and the distance is not.
fn air_depth(world: vec3<f32>, scale: f32) -> f32 {
    let h0 = max(g.cam_pos.y, 0.0) / scale;
    let h1 = max(world.y, 0.0) / scale;
    let x = h1 - h0;
    if (abs(x) < 0.001) {
        return exp(-h0);
    }
    return (exp(-h0) - exp(-h1)) / x;
}

fn apply_air(col: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    if (g.fog.x <= 0.0) {
        return col;
    }
    if (g.sky_horizon.w <= 0.0 || g.focus.w > 0.5) {
        let dist = length(world - g.focus.xyz);
        // Toward the horizon's colour, without the sun's disc.
        return mix(g.sky_horizon.rgb, col, exp(-dist * g.fog.x));
    }
    let d = world - g.cam_pos.xyz;
    let dist = length(d);
    let dir = d / max(dist, 0.001);
    let f = 1.0 - exp(-pow(dist * air_depth(world, g.sky_horizon.w) * g.fog.x, 1.4));
    let haze = mix(clear_sky(dir), clear_sky(dir) * vec3<f32>(1.02, 0.96, 0.84), 0.4) + inscatter(dir);
    return mix(col, haze, clamp(f, 0.0, 1.0));
}

fn shade(s: Surface) -> vec3<f32> {
    let n = normalize(s.normal);
    let ndl = max(dot(n, g.sun_dir.xyz), 0.0);
    var sh = 1.0;
    if (ndl > 0.0) {
        // Meshes cast from the faces turned from the sun (mesh.rs).
        shadow_kind = SHADOW_TIGHT;
        sh = cascade_shadow(s.world, n) * cloud_shadow(s.world);
    }
    let ambient = mix(g.ground_color.rgb, g.sky_ambient.rgb, n.y * 0.5 + 0.5);
    var col = s.albedo * (g.sun_color.rgb * (g.sun_color.w * ndl * sh) + ambient + s.glow);
    if (g.ground_color.w > 0.0) {
        col += s.albedo * lamp_light(s.world, n);
    }
    return apply_air(col, s.world);
}
