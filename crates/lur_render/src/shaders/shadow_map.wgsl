// Reads the shadow maps. Set `shadow_kind` first unless the surface is the
// default kind. The comments about terrain and entities are Lurelia's.

@group(1) @binding(0) var shadow_map: texture_depth_2d_array;
@group(1) @binding(1) var shadow_samp: sampler_comparison;

// Where world point p falls in shadow map `m`: uv, depth, and whether inside.
struct ShadowPos {
    uv: vec2<f32>,
    z: f32,
    inside: bool,
};

fn shadow_pos(m: mat4x4<f32>, p: vec3<f32>) -> ShadowPos {
    let lp = m * vec4<f32>(p, 1.0);
    var out: ShadowPos;
    out.uv = lp.xy * vec2<f32>(0.5, -0.5) + 0.5;
    out.z = lp.z;
    out.inside = all(out.uv >= vec2<f32>(0.0)) && all(out.uv <= vec2<f32>(1.0)) && lp.z <= 1.0;
    return out;
}

// Cascade ci's older and newer map (matrix index, layer) and the blend; for
// cascade 0 both are the one map.
fn cascade_maps(ci: u32) -> vec4<f32> {
    if (ci == 0u) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    let k = ci - 1u;
    return vec4<f32>(g.shadow_layers[2u * k], g.shadow_layers[2u * k + 1u], select(g.shadow_blend.x, g.shadow_blend.y, k == 1u), f32(2u * k + 1u));
}

// How much shadow bias the surface being lit needs (cascade_shadow), set
// by fs_terrain and fs_entity before they call light().
// SHADOW_TIGHT: a voxel face turned toward the sun, or an entity's face:
// the shadow maps hold only faces turned from the sun (render back_dirs,
// and p_shadow_entity culls front faces), so it is compared against the
// far side of its own solid and needs almost no bias.
// SHADOW_VOXEL: a voxel of clearance (0.24 m) for terrain that is in the map
// itself or casts from other geometry: a face turned away that a smoothed
// normal still lights sits at its own depth in the map; rounded trees cast
// from their square voxels and faceted rock from facets that lean off them
// (both striped a cliff with the tight bias, 2026-11-21); a sloped quad
// where the sun grazes it leans off its voxel face; tubes are drawn along
// their own line, off their voxels.
// SHADOW_LEGACY: leaves, and everything not drawn as terrain or entities
// (foliage cards, particles, water, signs).
const SHADOW_LEGACY: u32 = 0u;
const SHADOW_TIGHT: u32 = 1u;
const SHADOW_VOXEL: u32 = 2u;
var<private> shadow_kind: u32 = SHADOW_LEGACY;

// The shadow maps alone: 1 wherever they do not reach.
fn cascade_shadow(world: vec3<f32>, n: vec3<f32>) -> f32 {
    if (g.sun_dir.w < 0.5) {
        return 1.0;
    }
    // Cascades are squares around the focus, so pick by distance, not view depth.
    let depth = length(world - g.focus.xyz);
    var ci = 0u;
    if (depth > g.splits.x) { ci = 1u; }
    if (depth > g.splits.y) { ci = 2u; }
    if (depth > g.splits.z) { return 1.0; }
    let texel = g.shadow_texel[ci];
    // The calm style spreads the filter wider for softer shadow edges.
    // A world may spread it wider still (world.json sun.shadow_soft).
    let spread = select(1.0, 1.8, g.style.x > 0.5) * max(g.shadow_texel.w, 1.0);
    let inv = spread / SHADOW_SIZE;
    let ndl = clamp(dot(n, g.sun_dir.xyz), 0.02, 1.0);
    let tanl = min(sqrt(1.0 - ndl * ndl) / ndl, 4.0);
    // The legacy bias (VOXEL_SHADOW_BIAS=legacy): 0.24 m along the light,
    // 0.54 m saturated so voxel-scale relief cast no shadow, plus a texel
    // of slope (the map spans 600 m of depth). Surfaces that are in the map
    // themselves or cast from other geometry (SHADOW_VOXEL) keep the 0.24 m
    // in both styles: a voxel of clearance.
    var p = world + n * texel * 1.2;
    let flat_bias = select(select(0.0004, 0.0009, g.style.x > 0.5), 0.0004, shadow_kind == SHADOW_VOXEL && !SHADOW_BIAS_LEGACY);
    var bias = flat_bias + texel * tanl * max(g.shadow_texel.w, 1.0) / 600.0;
    if (shadow_kind == SHADOW_TIGHT && !SHADOW_BIAS_LEGACY) {
        // The map holds only faces turned from the sun (render back_dirs),
        // so a sunlit face is compared against the far side of its own
        // solid, at least a voxel behind it, and needs next to no bias to
        // stay out of its own shadow. A fixed bias along the light is
        // instead a slab of light under every caster: with 0.54 m of it the
        // top half metre of a post under a canopy, the foot of a wall under
        // its eaves and the ground beside a log all came out lit
        // (2026-11-21, Redrock). So the bias is a texel and a half of
        // depth, and the reach a grazing sun needs comes from pushing the
        // sample out along the normal instead, as far as the filter spreads
        // (sin of the angle off the sun times the filter's texels). Off the
        // normal, a point beside a caster moves away from the surface, not
        // toward the light, so contact shadows stay shut.
        let sinl = sqrt(1.0 - ndl * ndl);
        p = world + n * texel * (1.0 + 1.5 * spread * sinl);
        bias = texel * (1.5 + 0.5 * tanl) * spread / 600.0;
    }
    var s = 1.0;
    if (ci == 0u) {
        let sp = shadow_pos(g.shadow_mats[0], p);
        if (!sp.inside) {
            return 1.0;
        }
        var sum = 0.0;
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                sum += textureSampleCompareLevel(shadow_map, shadow_samp, sp.uv + vec2<f32>(f32(x), f32(y)) * inv, 0, sp.z - bias);
            }
        }
        s = sum / 9.0;
    } else {
        // Cascades 1 and 2 blend from their older map to their newer one as
        // the next is drawn (see render SLICES). Four filtered taps a map,
        // spread as wide as the nine of cascade 0.
        let cm = cascade_maps(ci);
        let mi = u32(cm.w);
        var sa = 1.0;
        var sb = 1.0;
        if (cm.z < 0.99) {
            sa = shadow_pcf4(g.shadow_mats[mi], i32(cm.x), p, inv * 1.5, bias);
        }
        if (cm.z > 0.01) {
            sb = shadow_pcf4(g.shadow_mats[mi + 1u], i32(cm.y), p, inv * 1.5, bias);
        }
        s = mix(sa, sb, cm.z);
    }
    // Fade out at the far edge of the last cascade.
    if (ci == 2u) {
        s = mix(s, 1.0, smoothstep(g.splits.z * 0.85, g.splits.z, depth));
    }
    return s;
}

fn shadow_pcf4(m: mat4x4<f32>, layer: i32, p: vec3<f32>, spread: f32, bias: f32) -> f32 {
    let sp = shadow_pos(m, p);
    if (!sp.inside) {
        return 1.0;
    }
    var sum = 0.0;
    for (var i = 0; i < 4; i++) {
        let o = vec2<f32>(f32(i & 1) - 0.5, f32(i >> 1u) - 0.5) * spread;
        sum += textureSampleCompareLevel(shadow_map, shadow_samp, sp.uv + o, layer, sp.z - bias);
    }
    return sum * 0.25;
}
