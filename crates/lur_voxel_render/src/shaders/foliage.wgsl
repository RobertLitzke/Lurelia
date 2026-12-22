// Sprites: grass tufts, flowers and leaf clusters (records: see mesh/sprites.rs).
// Built after common.wgsl and scene.wgsl, whose lighting, fog and tints it uses.

@group(3) @binding(0) var sprite_tex: texture_2d_array<f32>;
@group(3) @binding(1) var sprite_samp: sampler;
// Grass pressed flat round the camera (render/foliage.rs trample_texels): r
// how flat, g and b the way it was laid.
@group(3) @binding(2) var trample_tex: texture_2d<f32>;
// The part of each layer's card its art fills (sprite_tex.rs `card_fit`):
// its sides at the foot (x, y) and at the top (z, w), and the top (up.x).
struct CardFit { sides: vec4<f32>, up: vec4<f32> };
@group(3) @binding(3) var<storage, read> card_fits: array<CardFit>;

// How far round the legs grass parts, metres.
const PART_M: f32 = 1.1;

// How trampled the ground at `p` is: x how flat (0 to 1), yz the way it was
// laid. Nothing outside the map round the camera.
fn trampled(p: vec3<f32>) -> vec3<f32> {
    let span = TRAMPLE_N * TRAMPLE_CELL;
    let origin = floor(g.cam_pos.xz / TRAMPLE_STEP) * TRAMPLE_STEP - vec2<f32>(span * 0.5);
    let uv = (p.xz - origin) / span;
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return vec3<f32>(0.0);
    }
    let t = textureSampleLevel(trample_tex, sprite_samp, uv, 0.0);
    return vec3<f32>(t.r, t.g * 2.0 - 1.0, t.b * 2.0 - 1.0);
}

// Sprites are lit and fogged per vertex: a card is small, and the fragment
// shader only reads the texture. Lit per pixel they cost 1.4 to 2.3 ms at
// 1440p in a forest, from many overlapping cards each paying for shadows,
// mist and fog.
struct SpriteOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) layer: u32,
    // The albedo multiplier: the ground block's colour and patch tint, or 1.
    @location(2) @interpolate(flat) tint: vec3<f32>,
    // Light (sun, shadow, sky, light through the leaves) times the share of
    // the colour the fog leaves; then what the fog adds.
    @location(3) light: vec3<f32>,
    @location(4) fog_add: vec3<f32>,
    @location(5) sheen: f32,
    // 1 for grass cards, whose bases shade toward the understory colour.
    @location(6) @interpolate(flat) grass: f32,
    // What the weather has left on it (world/damp.rs): x = frost here, held
    // on in the shade; y = how wet it is; z = snow lying at its root.
    @location(7) @interpolate(flat) damp: vec3<f32>,
};

// Thinning with distance: past about 15 m (25 m for leaves) half the grass
// (40% of leaves) shrinks away, each sprite at its own distance so none pop,
// and the rest grow a little wider to keep the cover. x = size, y = width.
fn thinning(root: vec3<f32>, dist: f32, leafy: bool) -> vec2<f32> {
    let r = f32(hash3u(vec3<i32>(floor(root * 16.0))) & 1023u) / 1023.0;
    let near = select(15.0, 25.0, leafy);
    let far = select(38.0, 60.0, leafy);
    let share = select(0.5, 0.4, leafy);
    var size = 1.0;
    if (r < share) {
        let d0 = mix(near, far, r / share);
        size = 1.0 - smoothstep(d0, d0 + 6.0, dist);
    }
    let wide = 1.0 + select(0.3, 0.25, leafy) * smoothstep(near, far, dist);
    return vec2<f32>(size, select(1.0, wide, r >= share));
}

// A card grows out of the ground as you walk up to it, its height following
// how far in it has faded. Straight, that spends most of the growth in the
// last few metres, where the card is big on screen and it reads as grass
// pushing up out of the dirt in front of you. This curve spends it the other
// way round: nearly all of the height arrives while the card is still far
// off and small, and the last of it comes in slowly. GROW_CURVE=1 is the old
// straight ramp.
fn grow(f: f32) -> f32 {
    return pow(clamp(f, 0.0, 1.0), GROW_CURVE);
}

// One shadow tap at a vertex, the light falling on it, and the light through
// it when the camera looks toward the sun.
fn sprite_light(world: vec3<f32>, n: vec3<f32>, leaf: bool) -> vec3<f32> {
    let sun = g.sun_dir.xyz;
    let ndl = max(dot(n, sun), 0.0);
    var sh = 1.0;
    if (ndl > 0.0) {
        sh = shadow_tap(world + n * 0.05);
        if (leaf) {
            sh = leaf_shadow(sh);
        }
    }
    let direct = g.sun_color.rgb * g.sun_color.w * ndl * sh;
    let view = normalize(world - g.cam_pos.xyz);
    let back = pow(max(dot(view, sun), 0.0), 4.0);
    var ambient = hemi_ambient(n);
    if (exp_on(EXP_SPRITE_SKY)) {
        // The sky a valley floor or a cliff foot sees less of, as the
        // ground under the card has it (scene.wgsl light).
        ambient *= sky_openness(world);
    }
    return direct + ambient + g.sun_color.rgb * g.sun_color.w * back * 0.35;
}

// Grass and leaf colour patches, as fs_terrain draws them, so tufts match the
// ground they stand on.
fn veg_tint(albedo: vec3<f32>, mat: u32, world: vec3<f32>) -> vec3<f32> {
    if (g.style.x > 0.5) {
        return calm_tint(albedo, mat, world);
    }
    if ((mats[mat].w & M_CLASSIC_PATCH) != 0u || drift_of(mat, 1u).on) {
        return classic_patch(albedo, mat, world);
    }
    return albedo;
}

// GRASS_FADE, LEAF_FADE and FILL_FADE (the distances over which each kind
// shrinks away) come from the prelude, set in render/foliage.rs.

// The level a kelp canopy floats at, at `xz`: on the sea as it is drawn now
// (`sea_plane` of `fog.y`, which the tide moves, lifted by the same swell
// vs_water lifts it by, with the sea's own depth and shelter), a couple of
// centimetres proud of it. The water's opacity comes from the depth to the
// bed, not to what is in it, so a canopy even a hand under the surface was
// hidden; and a canopy held level while the swell ran over it showed and
// vanished in bands as each crest passed.
fn kelp_top(xz: vec2<f32>) -> f32 {
    let sea = sea_plane(g.fog.y);
    let sw = swell(xz, g.cam_pos.w, g.fog.y - ground_height(xz), 0.0, shore_at(xz).y).x;
    return sea + 0.03 + sw;
}

// Kelp (mesh/sprites.rs STRAND): where a strand `len` metres long from a
// holdfast at `root`, heading `angle`, is a share `tt` of the way along, in
// the sea as it stands now (`fog.y`, which the tide moves). Where the water
// is deeper than the strand it stands up through it, bowing a little at the
// top. Where it is shallower the stipe leans out and curves over into the
// surface, and the rest of its length lies along the surface, drifting: so
// a falling tide lays more of it on the water instead of lifting it into
// the air. The surge rocks the whole of it slowly.
fn kelp_at(root: vec3<f32>, len: f32, angle: f32, tt: f32, time: f32) -> vec3<f32> {
    let head = vec3<f32>(cos(angle), 0.0, sin(angle));
    let d = max(sea_plane(g.fog.y) - root.y, 0.1);
    let dv = min(d, len * 0.97);
    // 0 standing free under the surface, 1 reaching it with a metre to spare.
    let ks = smoothstep(0.0, 1.0, len - d);
    let slack = max(len - dv, 0.0);
    let xr = min(0.12 * dv + 0.4 * slack, 0.75 * dv);
    let a = min(length(vec2<f32>(dv, xr)) * (1.0 + 0.08 * ks), len);
    let s = tt * len;
    let ph = dot(root.xz, vec2<f32>(0.11, 0.07)) + angle;
    let surge = vec3<f32>(0.8, 0.0, 0.6) * (sin(time * 0.55 + ph) * 0.5 + sin(time * 1.3 + angle * 3.0) * 0.08) * min(dv, 8.0) * 0.12;
    let uu = min(s / max(a, 1e-3), 1.0);
    let y = dv * mix(uu, uu * (2.0 - uu), ks);
    let x = xr * mix(uu * uu, uu, ks);
    var p = root + vec3<f32>(0.0, y, 0.0) + head * x + surge * uu * uu;
    if (s > a) {
        // Past the bend: on along the surface, wandering, or (standing free)
        // straight on up.
        let r = s - a;
        // On the surface a bed's strands are combed the same way by the
        // current (the way the swell runs, else the wind): each turns from
        // its own heading into it within a metre and a half, then lies
        // within about 20 degrees of it, wandering slowly. A kelp bed seen
        // from a boat, not loose sticks lying every way.
        let flow = select(vec2<f32>(WIND.x, WIND.y), g.swell.xy, dot(g.swell.xy, g.swell.xy) > 1e-4);
        let fan = (fract(sin(angle * 12.9898 + dot(root.xz, vec2<f32>(0.37, 0.71))) * 43758.547) - 0.5) * 0.7;
        let turn = atan2(flow.y, flow.x) + fan + 0.2 * sin(time * 0.07 + ph) + 0.15 * sin(r * 0.45 + angle * 5.0);
        let way = vec3<f32>(cos(turn), 0.0, sin(turn));
        let m = mix(head, way, smoothstep(0.0, 1.5, r));
        let run = select(way, normalize(m), dot(m, m) > 0.04);
        p += mix(vec3<f32>(0.0, r, 0.0), run * r, ks);
    }
    p.y = min(p.y, kelp_top(p.xz));
    return p;
}

// Stipe segments in a strand (sprites.rs `kelp_segs`, the same).
fn kelp_segs(len: f32) -> f32 {
    return clamp(ceil(len / 0.8), 2.0, 40.0);
}

// Where a card's corner (u, v) goes when only the part its art fills is drawn.
// Every corner of a whole card is at v 0 or 1, so as long as the card's shape
// is even in u and v (a bend goes with v, not its square) nothing in the
// picture moves. Left whole: a card `tall` metres high too far off for the
// fit, which shows a coarser mip than that was made for, and one at the
// camera's feet, which leans out of the way unevenly.
fn fitted(layer: u32, u: f32, v: f32, root: vec3<f32>, tall: f32, dist: f32) -> vec2<f32> {
    let away = root.xz - g.cam_pos.xz;
    if (tall * length(transpose(g.view_proj)[1].xyz) < 0.04 * dist || dot(away, away) < PART_M * PART_M) {
        return vec2<f32>(u, v);
    }
    let fit = card_fits[layer];
    let left = select(fit.sides.x, fit.sides.z, v > 0.5);
    let right = select(fit.sides.y, fit.sides.w, v > 0.5);
    return vec2<f32>(select(left, right, u > 0.5), v * fit.up.x);
}

@vertex
fn vs_sprite(@builtin(vertex_index) vi: u32) -> SpriteOut {
    // Drawn indexed, four vertices a sprite (see render QUAD_INDEX).
    let q = quads[vi / 4u];
    var cu = array<f32, 4>(0.0, 1.0, 1.0, 0.0);
    var cv = array<f32, 4>(0.0, 0.0, 1.0, 1.0);
    var u = cu[vi % 4u];
    var v = cv[vi % 4u];
    let ch = chunks[(q.y >> 16u) * 2u];
    let s = ch.w;
    let local = vec3<f32>(f32(q.x & 1023u), f32((q.x >> 20u) & 2047u), f32((q.x >> 10u) & 1023u)) / 16.0 - vec3<f32>(0.0, 2.0, 0.0);
    let root = ch.xyz + local * s;
    let kind = (q.y >> 8u) & 255u;
    let tint = chunk_mat(q.y >> 16u, q.y & 255u);
    let angle = f32(q.z & 255u) / 256.0 * 6.2831853;
    let w0 = f32((q.z >> 8u) & 255u) / 8.0 * s;
    let h = f32((q.z >> 16u) & 255u) / 8.0 * s;
    let seed = f32((q.z >> 24u) & 255u);
    let layer = q.w & 255u;
    let dir = (q.w >> 8u) & 7u;
    let t = g.cam_pos.w;
    let dist = length(root - g.cam_pos.xyz);
    // Cards with the leaf fade class (big plants) thin like leaves; long grass
    // (a big texture layer too) thins like grass.
    // Far grass patches (fade class 3) never thin: each stands for a whole cell.
    // Litter (kind 6) thins like grass.
    var thin = thinning(root, dist, (kind != 0u && kind != 6u) || ((q.w >> 18u) & 3u) == 2u);
    if (kind == 0u && ((q.w >> 18u) & 3u) == 3u) {
        thin = vec2<f32>(1.0);
    }
    let w = w0 * thin.y;
    let gs = gust(root.xz, t);
    let wind3 = vec3<f32>(WIND.x, 0.0, WIND.y);
    var world: vec3<f32>;
    var normal = vec3<f32>(0.0, 1.0, 0.0);
    if (kind == 0u) {
        // Card: stands on the root, turned by `angle`; the top bends downwind.
        // Word3 bits 18-19 say how far it shows (sprites.rs FADE_*): grass,
        // near-only fill grass, or as far as leaves (big plants).
        let fade_class = (q.w >> 18u) & 3u;
        // Word3 bit 20 (sprites.rs STILL): stiff stalks that don't bend in the wind.
        let still = ((q.w >> 20u) & 1u) == 1u;
        // FILL REACH (render/exp.rs) pulls the fill tufts' fade in.
        var fade = select(select(GRASS_FADE, FILL_FADE * exp_val(EXP_FILL_REACH), fade_class == 1u), LEAF_FADE, fade_class == 2u);
        if (still) {
            fade = STALK_FADE;
        }
        // Word3 bit 24 (sprites.rs REACH): a sapling's leader.
        if (((q.w >> 24u) & 1u) == 1u) {
            fade = REACH_FADE;
        }
        var fd = 1.0 - smoothstep(fade.x, fade.y, dist);
        if (fade_class <= 1u && !still) {
            // Each tuft ends at its own distance, spread from well inside the
            // fade to its far end and weighted outward, so the grass thins
            // over twenty-odd metres. With one fade for all, the half that
            // outlasted the thinning went at once and drew a line across a
            // meadow 35-45 m out.
            let r = f32(hash3u(vec3<i32>(floor(root * 16.0)) + vec3<i32>(71, 13, 5)) & 1023u) / 1023.0;
            let end = mix(fade.x * 0.6, fade.y, sqrt(r));
            fd = 1.0 - smoothstep(end - 4.0, end, dist);
        }
        if (fade_class == 3u) {
            // The far cover grows in as the tufts shrink away, and then
            // stays: it is the ground's cover from here to the world's edge.
            fd = smoothstep(PATCH_FADE.x, PATCH_FADE.y, dist);
        }
        // Stalks skip the thinning, which shrinks some plants away from 25 m
        // out: a 3 m stalk shrinking reads as one growing out of the ground
        // as you walk up. They shrink only at the far leaf fade.
        // Under the sea only plants standing in it (sawgrass, cattails: big
        // plants and stalks) grow; grass doesn't, unless it is a drowned
        // meadow that says so (sprites.rs WET: eelgrass and its like).
        // With a tide that is high water: nothing that needs dry feet grows
        // on what the sea covers twice a day (world/tide.rs).
        let wet = ((q.w >> 21u) & 1u) == 1u;
        let high = select(g.fog.y, max(g.fog.y, g.tide.z), g.tide.w > 0.5);
        let drowned = root.y < high && fade_class != 2u && !still && !wet;
        let f = grow(fd) * select(1.0, 0.0, drowned) * select(thin.x, 1.0, still);
        var across = vec3<f32>(cos(angle), 0.0, sin(angle));
        var upright = vec3<f32>(0.0, 1.0, 0.0);
        if (fade_class == 3u) {
            // A far patch is one wide card standing in for a whole cell of
            // blades pointing every way, so it has no heading of its own to
            // keep. On a fixed heading, and being much wider than it is
            // tall, it flattens into a dark smear lying on the ground as
            // soon as you look down a slope at it rather than along it.
            // Face it at the camera and let it lean back as well, so it
            // keeps its whole face from any angle; it still stands on its
            // own root, so it never floats.
            let d = normalize(root - g.cam_pos.xyz);
            var r = cross(d, vec3<f32>(0.0, 1.0, 0.0));
            r = select(vec3<f32>(1.0, 0.0, 0.0), normalize(r), dot(r, r) > 1e-6);
            across = r;
            upright = normalize(cross(r, d));
        }
        var hh = h * f;
        var wf = w * f;
        if (fade_class == 3u && exp_on(EXP_COVER_BLEND)) {
            // COVER BLEND (render/exp.rs): toward the edge of its level,
            // three cards in four shrink away and the fourth grows to the
            // size the next level's cards are, so the cover is already the
            // next level's when the swap comes.
            let lvl = round(log2(max(s, 0.25) / 0.25));
            let edge = select(g.levels.y * exp2(lvl - 1.0), g.levels.x, lvl < 0.5);
            let t = smoothstep(edge * 0.75, edge, length((root - g.cam_pos.xyz).xz));
            if ((hash3u(vec3<i32>(floor(root * 8.0)) + vec3<i32>(17, 3, 29)) & 3u) == 0u) {
                wf *= 1.0 + t;
                hh *= 1.0 + 0.414 * t;
            } else {
                wf *= 1.0 - t;
                hh *= 1.0 - t;
            }
        }
        let flutter = sin(t * 2.6 + seed * 0.37 + dot(root.xz, vec2<f32>(0.9, 0.4))) * 0.035
            + sin(t * 4.1 + seed) * 0.015;
        let side = vec3<f32>(-WIND.y, 0.0, WIND.x) * sin(t * 1.7 + seed * 0.11) * 0.025;
        var bend = select((wind3 * (0.05 * wind_scale() + 0.28 * gs + flutter) + side) * hh, vec3<f32>(0.0), still);
        if (wet && root.y < g.fog.y - 0.3) {
            // Under the sea the wind does nothing; the swell's surge rocks
            // the blades slowly back and forth instead, in long waves.
            let ph = dot(root.xz, vec2<f32>(0.11, 0.07));
            bend = vec3<f32>(0.8, 0.0, 0.6) * (sin(t * 0.55 + ph) * 0.32 + sin(t * 1.4 + seed) * 0.04) * hh;
        }
        // A wet card can fold along the surface partway up, so it stays whole.
        if (!wet) {
            let at = fitted(layer, u, v, root, hh, dist);
            u = at.x;
            v = at.y;
        }
        let k = v;
        world = root + across * (u - 0.5) * wf + upright * (v * hh) + bend * k;
        // Keep the blade's length roughly as it bends.
        world.y -= dot(bend, bend) / max(hh, 1e-3) * 0.5 * k;
        let lid = sea_plane(g.fog.y) - 0.04;
        if (wet && root.y < lid && world.y > lid) {
            // Water shallower than the blade is long (a tide part way out):
            // the rest of it floats along under the surface, not through it.
            let over = world.y - lid;
            let lie = normalize(vec3<f32>(cos(seed * 1.3 + angle) + 0.8, 0.0, sin(seed * 1.3 + angle) + 0.6));
            world = vec3<f32>(world.x, lid, world.z) + lie * over;
        }
        if (wet && g.tide.w > 0.5 && root.y > g.fog.y - 0.05 && root.y < g.tide.z + 0.05) {
            // Left out of the water by the tide (world/tide.rs): the blades
            // lie down on the wet sand, each its own way.
            let lie = vec3<f32>(cos(seed * 1.3 + angle), 0.0, sin(seed * 1.3 + angle));
            world = root + across * (u - 0.5) * w * f + lie * (v * hh * 0.9) + vec3<f32>(0.0, v * hh * 0.12 + 0.02, 0.0);
        }
    } else if (kind == 6u) {
        // Litter (sprites.rs LITTER): leaves, stones, shells lying on the
        // ground, or low plants standing on it. It shrinks away like grass,
        // each piece at its own distance.
        let r = f32(hash3u(vec3<i32>(floor(root * 16.0)) + vec3<i32>(71, 13, 5)) & 1023u) / 1023.0;
        let end = mix(GRASS_FADE.x * 0.6, GRASS_FADE.y, sqrt(r));
        let wet = ((q.w >> 24u) & 1u) == 1u;
        let high = select(g.fog.y, max(g.fog.y, g.tide.z), g.tide.w > 0.5);
        let f = grow(1.0 - smoothstep(end - 4.0, end, dist)) * thin.x * select(1.0, 0.0, root.y < high && !wet);
        let across = vec3<f32>(cos(angle), 0.0, sin(angle));
        if (((q.w >> 8u) & 1u) == 1u) {
            // Standing: a card on its root, the top bending downwind if it sways.
            let sway = select(0.0, 1.0, ((q.w >> 9u) & 1u) == 1u);
            let flutter = sin(t * 2.6 + seed * 0.37 + dot(root.xz, vec2<f32>(0.9, 0.4))) * 0.035;
            let bend = wind3 * (0.04 * wind_scale() + 0.22 * gs + flutter) * h * f * sway;
            world = root + across * (u - 0.5) * w * f + vec3<f32>(0.0, v * h * f, 0.0) + bend * v * v;
        } else {
            // Flat: lying on the ground's slope (rise per metre along x and
            // z), turned by `angle`. The root is already lifted a hair off
            // the ground, so it never flickers into it.
            let sx = (f32((q.w >> 10u) & 127u) - 64.0) / 16.0;
            let sz = (f32((q.w >> 17u) & 127u) - 64.0) / 16.0;
            let along = vec3<f32>(-across.z, 0.0, across.x);
            let off = across * (u - 0.5) * w * f + along * (v - 0.5) * h * f;
            world = root + off + vec3<f32>(0.0, off.x * sx + off.z * sz, 0.0);
            normal = normalize(vec3<f32>(-sx, 1.0, -sz));
        }
    } else if (kind == 5u) {
        // Kelp: a stipe segment, a blade or a float on a strand shaped by
        // `kelp_at`. Sizes are in metres here, not voxels: `h` is the
        // strand's length.
        let f = 1.0 - smoothstep(LEAF_FADE.x, LEAF_FADE.y, dist);
        let len = f32((q.z >> 16u) & 255u) / 8.0;
        let part = (q.w >> 8u) & 3u;
        let index = f32((q.w >> 10u) & 255u);
        let eye = normalize(root - g.cam_pos.xyz);
        if (part == 0u) {
            // A length of stipe from one joint to the next, a ribbon turned
            // to the camera, overlapping its neighbours a little.
            let n = kelp_segs(len);
            let p0 = kelp_at(root, len, angle, index / n, t);
            let p1 = kelp_at(root, len, angle, (index + 1.0) / n, t);
            let dv = normalize(p1 - p0 + vec3<f32>(0.0, 1e-4, 0.0));
            var across = cross(dv, eye);
            across = select(vec3<f32>(1.0, 0.0, 0.0), normalize(across), dot(across, across) > 1e-6);
            let ext = w * 0.3;
            world = mix(p0 - dv * ext, p1 + dv * ext, v) + across * (u - 0.5) * w * f;
            normal = normalize(vec3<f32>(0.0, 1.0, 0.0) - eye * 0.6);
        } else if (part == 1u) {
            // A blade at `index`/255 along the strand, turned by its seed.
            // Under water it rises along the stipe and out to its side,
            // fluttering; on the surface it lies flat, trailing with the
            // canopy. Never above the water.
            let tb = index / 255.0;
            let bl = f32((q.w >> 18u) & 63u) * 0.25;
            let pa = kelp_at(root, len, angle, tb, t);
            let pb = kelp_at(root, len, angle, max(tb - 0.03, 0.0), t);
            let tan = normalize(pa - pb + vec3<f32>(0.0, 1e-4, 0.0));
            let az = seed / 256.0 * 6.2831853;
            let out_dir = vec3<f32>(cos(az), 0.0, sin(az));
            let head = vec3<f32>(cos(angle), 0.0, sin(angle));
            let side = vec3<f32>(-head.z, 0.0, head.x);
            let flutter = sin(t * 0.9 + seed * 0.37 + tb * 6.0) * 0.3;
            let flat = 1.0 - smoothstep(0.15, 0.7, kelp_top(pa.xz) + 0.06 - pa.y);
            let under = normalize(tan * 0.8 + out_dir * 0.4 + side * flutter);
            // Lying on the surface a blade trails along its strand there.
            let along = select(head, normalize(vec3<f32>(tan.x, 0.0, tan.z)), tan.x * tan.x + tan.z * tan.z > 0.04);
            let lying = normalize(vec3<f32>(out_dir.x * 0.15 + along.x + side.x * flutter, 0.0, out_dir.z * 0.15 + along.z + side.z * flutter));
            let dir = normalize(mix(under, lying, flat));
            var across = mix(cross(dir, eye), cross(dir, vec3<f32>(0.0, 1.0, 0.0)), flat);
            across = select(vec3<f32>(1.0, 0.0, 0.0), normalize(across), dot(across, across) > 1e-6);
            let wave = across * sin(v * 5.0 + t * 1.4 + seed) * 0.12 * v * bl;
            world = pa + (dir * v * bl + across * (u - 0.5) * w + wave) * f;
            world.y = min(world.y, kelp_top(world.xz));
            normal = normalize(mix(normalize(vec3<f32>(0.0, 1.0, 0.0) - eye * 0.6), vec3<f32>(0.0, 1.0, 0.0), flat));
        } else {
            // The float on the strand's end, a bulb facing the camera, its
            // top just breaking the surface when it reaches it.
            var pe = kelp_at(root, len, angle, 1.0, t);
            pe.y = min(pe.y, kelp_top(pe.xz) - w * 0.1);
            var right = cross(eye, vec3<f32>(0.0, 1.0, 0.0));
            right = select(vec3<f32>(1.0, 0.0, 0.0), normalize(right), dot(right, right) > 1e-6);
            let up = cross(right, eye);
            world = pe + (right * (u - 0.5) + up * (v - 0.5)) * w * f;
            normal = normalize(vec3<f32>(0.0, 1.0, 0.0) - eye * 0.5);
        }
    } else if (kind == 4u) {
        // Pad: a floating leaf lying flat on the water over the bed it
        // roots in, turned by `angle`, lifting and tilting a little on the
        // swell. Its root is already at the water's own surface, sea or
        // river or lake (sprites.rs FLOAT), so there is no level to look up
        // here.
        let f = 1.0 - smoothstep(LEAF_FADE.x, LEAF_FADE.y, dist);
        let ph = seed * 0.37 + dot(root.xz, vec2<f32>(0.21, 0.33));
        // Small and always above the water: a pad that dipped under the
        // surface flickered against it (z-fighting), worst on a still lake.
        let swell = 0.02 * sin(t * 0.9 + ph) + 0.012 * sin(t * 1.7 + ph * 2.3);
        let across = vec3<f32>(cos(angle), 0.0, sin(angle));
        let along = vec3<f32>(-across.z, 0.0, across.x);
        let cu = (u - 0.5) * w * f;
        let cv = (v - 0.5) * h * f;
        world = vec3<f32>(root.x, root.y + 0.075 + swell, root.z) + across * cu + along * cv;
        // The rim rides the swell a touch later than the middle, so a patch
        // of pads ripples instead of sliding as one sheet.
        world.y += 0.012 * sin(t * 1.3 + ph + (cu + cv) * 0.8);
        normal = vec3<f32>(0.0, 1.0, 0.0);
    } else if (kind == 3u) {
        // Arch: a fern frond lying flat, rising from the root at `droop` and
        // curving over so its tip ends near the ground. The tip nods in gusts.
        let f = grow(1.0 - smoothstep(GRASS_FADE.x + 10.0, GRASS_FADE.y + 14.0, dist)) * thin.x;
        let rise = f32((q.w >> 12u) & 63u) * 1.5 * 0.0174533;
        let head = vec3<f32>(cos(angle), 0.0, sin(angle));
        let side = vec3<f32>(-head.z, 0.0, head.x);
        let bob = sin(t * 1.6 + seed * 0.41 + dot(root.xz, vec2<f32>(0.6, 0.8))) * 0.5 + 0.5 + gs;
        // The frond leaves the root at `rise` above level, stays stiff near the
        // root and curls over toward the tip (angle falls with v squared), so it
        // stands up, then arches out to a tip that hangs below level.
        let curl = 2.3 + 0.3 * sin(seed);
        var along_out = 0.0;
        var along_up = 0.0;
        let steps = 8;
        for (var k = 0; k < steps; k++) {
            let vm = (f32(k) + 0.5) / f32(steps) * v;
            let ak = rise - curl * vm * vm;
            along_out += cos(ak) * v / f32(steps) * h;
            along_up += sin(ak) * v / f32(steps) * h;
        }
        along_up -= 0.03 * bob * v * v * h;
        let a_tip = rise - curl * v * v;
        let tip = wind3 * (0.02 * wind_scale() + 0.07 * gs) * h * v * v;
        // Each half of the blade tilts up a little from the rachis, a shallow V.
        let across = (u - 0.5) * w;
        world = root + (head * along_out + side * across + vec3<f32>(0.0, along_up + abs(across) * 0.2, 0.0) + tip) * f;
        // Mostly up, leaning only partly with the frond: a thin frond is lit
        // through from both sides, and the full turn made upright fronds black
        // beside neon tips.
        let frond_n = vec3<f32>(0.0, 1.0, 0.0) * cos(a_tip) - head * sin(a_tip);
        normal = normalize(vec3<f32>(0.0, 1.0, 0.0) + frond_n * 0.45);
    } else if (kind == 2u) {
        // Spray: a conifer branch from the root out along heading `angle`,
        // drooping; plane 0 lies flat, plane 1 stands upright. The tip bobs.
        // Bit 24 (sprites.rs REACH): a sapling's, which lasts to REACH_FADE.
        let reach = select(LEAF_FADE, REACH_FADE, ((q.w >> 24u) & 1u) == 1u);
        let f = grow(1.0 - smoothstep(reach.x, reach.y, dist)) * thin.x;
        let droop = f32((q.w >> 12u) & 63u) * 1.5 * 0.0174533;
        let head = vec3<f32>(cos(angle), 0.0, sin(angle));
        let along = head * cos(droop) - vec3<f32>(0.0, sin(droop), 0.0);
        let flat_side = vec3<f32>(-head.z, 0.0, head.x);
        var across = flat_side;
        if (((q.w >> 11u) & 1u) == 1u) {
            across = normalize(cross(along, flat_side));
        }
        let bob = sin(t * 1.9 + seed * 0.3 + dot(root.xz, vec2<f32>(0.7, 0.3))) * 0.5 + gs;
        let tip = (wind3 * (0.015 * wind_scale() + 0.05 * gs) - vec3<f32>(0.0, 0.025 * bob, 0.0)) * h;
        let at = fitted(layer, u, v, root, h * f, dist);
        u = at.x;
        v = at.y;
        world = root + (across * (u - 0.5) * w + along * v * h + tip * v) * f;
        normal = normalize(vec3<f32>(0.0, 0.8, 0.0) + head * 0.5);
    } else {
        // Billboard: centred on the root, facing the camera, fluttering a little.
        // Bit 24 (sprites.rs REACH): a sapling's, which lasts to REACH_FADE.
        let reach = select(LEAF_FADE, REACH_FADE, ((q.w >> 24u) & 1u) == 1u);
        let f = grow(1.0 - smoothstep(reach.x, reach.y, dist)) * thin.x;
        let d = normalize(root - g.cam_pos.xyz);
        var right = cross(d, vec3<f32>(0.0, 1.0, 0.0));
        if (dot(right, right) < 1e-6) {
            right = vec3<f32>(1.0, 0.0, 0.0);
        }
        right = normalize(right);
        let up = cross(right, d);
        let roll = angle + sin(t * 2.3 + seed) * 0.06 * (0.4 + gs);
        let r2 = right * cos(roll) + up * sin(roll);
        let u2 = -right * sin(roll) + up * cos(roll);
        let sway = (wind3 * (0.01 * wind_scale() + 0.03 * gs) + vec3<f32>(0.0, 0.01, 0.0) * sin(t * 3.3 + seed * 0.7)) * (1.0 + sin(t * 1.3 + seed));
        let at = fitted(layer, u, v, root, h * f, dist);
        u = at.x;
        v = at.y;
        // As tall as it is wide, unless it says otherwise (a glow-worm's
        // strand hangs twice its width): `h` over `w0` keeps the thinning.
        world = root + (r2 * (u - 0.5) + u2 * (v - 0.5) * (h / w0)) * w * f + sway * f;
        if (dir == 3u) {
            // A card under a crown faces down, and the sky-and-ground ambient
            // gave it the ground's colour alone: in a forest's shade, near
            // black, and a tree fern's fronds seen from below went to black
            // spikes. Seen from under a canopy a leaf is lit through, by the
            // sky above it: light it as one tilted up and toward the eye.
            normal = normalize(vec3<f32>(-d.x, 0.0, -d.z) * 0.9 + vec3<f32>(0.0, 0.45, 0.0));
        } else if (dir < 6u) {
            normal = normalize(dir_normal(dir) + vec3<f32>(0.0, 0.6, 0.0));
        }
    }
    // Trampled (creatures/sign.rs): grass and low plants pressed down and
    // laid over the way whatever went through was going. A leaf cluster up
    // in a tree is out of reach of any foot.
    let tr = trampled(root);
    if (kind != 5u && kind != 6u && tr.x > 0.004 && root.y - ground_height(root.xz) < 1.2) {
        let up = max(world.y - root.y, 0.0);
        world = vec3<f32>(world.x, root.y + up * (1.0 - 0.85 * tr.x), world.z) + vec3<f32>(tr.y, 0.0, tr.z) * up * 0.45 * tr.x;
    }
    // Parted round whoever is looking: standing or walking in it at eye
    // height, grass and low plants lean out of the way of the legs and close
    // again behind. From higher up (flying, a vehicle's camera) nothing does.
    let out_of = root.xz - g.cam_pos.xz;
    let eye_up = g.cam_pos.y - root.y;
    if (kind != 5u && kind != 6u && dot(out_of, out_of) < PART_M * PART_M && eye_up > 0.4 && eye_up < 2.3) {
        let d = max(length(out_of), 0.02);
        let k = 1.0 - smoothstep(0.25, PART_M, d);
        let up = max(world.y - root.y, 0.0);
        world += vec3<f32>(out_of.x / d, -0.35, out_of.y / d) * min(up, 1.2) * 0.8 * k;
    }
    var out: SpriteOut;
    // Flat litter is drawn pulled a little toward the eye, along the line of
    // sight so it stays where it is on screen, each card by its own share:
    // two that overlap (a leaf spot over its neighbour's, twigs on leaves)
    // then never share a depth and flicker as the camera moves.
    var drawn = world;
    if (kind == 6u && ((q.w >> 8u) & 1u) == 0u) {
        let k = f32(hash3u(vec3<i32>(floor(root * 16.0)) + vec3<i32>(i32(seed), 29, 83)) & 255u) / 255.0;
        drawn = world + (g.cam_pos.xyz - world) * (0.001 + 0.002 * k);
    }
    out.clip = g.view_proj * vec4<f32>(drawn, 1.0);
    out.uv = vec2<f32>(u, 1.0 - v);
    out.layer = layer;
    var tc = vec3<f32>(1.0);
    // Litter's tint is the ground under it, which colours its shade light
    // rather than the litter itself.
    var under_hue = vec3<f32>(1.0);
    if (tint != 0u) {
        // The block's own average colour (its smallest mip).
        let base = textureSampleLevel(tex, samp, vec2<f32>(0.5), i32(mats[tint].x), 16.0).rgb;
        if (kind == 6u) {
            under_hue = base / max(max(base.r, base.g), max(base.b, 1e-3));
        } else {
            tc = veg_tint(base * 1.3, tint, root);
        }
    }
    if (kind == 5u && world.y > kelp_top(world.xz) - 0.15) {
        // Kelp lying on the surface is wet and dark, an olive brown, not
        // the golden blade seen lit from below.
        tc *= vec3<f32>(0.26, 0.22, 0.13);
    }
    out.tint = tc;
    let fog = fog_terms(world);
    // Leaf billboards and big plants' cards count as leaves; grass does not.
    // Litter lies on the ground and is lit like it.
    let leaf_card = (kind != 0u && kind != 6u) || ((q.w >> 18u) & 3u) == 2u;
    // Litter lies a few centimetres over the ground, inside the shadow
    // map's bias, so the ground it lies on would shade it: take its shadow
    // from a little above it.
    let lit_at = select(world, world + normal * 0.35, kind == 6u);
    out.light = sprite_light(lit_at, normal, leaf_card) * fog.a;
    if (kind == 6u) {
        // There is no bounce light, so in shade litter had only the blue
        // sky, and grey stones and twigs went navy on warm sand. Its
        // ambient keeps the sky's brightness, a third more, in the ground's
        // hue: the light the ground round it would throw back up.
        let sky = hemi_ambient(normal);
        let lum = dot(sky, vec3<f32>(0.2126, 0.7152, 0.0722));
        out.light += (under_hue * lum * 1.35 - sky) * fog.a;
    }
    if (leaf_card) {
        // The canopy's broad clumps of sun and shade and each crown's own
        // tint (scene.wgsl), the same fields the voxels behind the cards take.
        out.light *= canopy_dapple(root) * crown_tint(root);
    }
    if (exp_on(EXP_SPRITE_LAMPS)) {
        // Lamps light the cards as they light the ground (common.wgsl
        // lamp_light): unshadowed, not dappled.
        out.light += lamp_light(lit_at, normal) * fog.a;
    }
    if (layer == L_GLOW_THREADS || layer == L_GLOW_STRANDS || layer == L_GLOW_MOSS) {
        // Glow-worm threads and glowing moss give their own light.
        out.light = max(out.light, vec3<f32>(0.9) * fog.a);
    }
    out.fog_add = fog.rgb;
    // Bent over, a blade shows its paler side.
    out.sheen = gs * v * 0.6 + tr.x * 0.9;
    // -1 for litter lying on the ground, which the season leaves alone: a
    // fallen leaf or a shell has no year left to turn.
    out.grass = select(0.0, 1.0, UNDER_ON && kind == 0u && tint != 0u && (mats[tint].w & M_UNDERSTORY) != 0u && ((q.w >> 18u) & 3u) != 2u);
    if (kind == 6u && ((q.w >> 8u) & 1u) == 0u) {
        out.grass = -1.0;
        out.sheen = 0.0;
    }
    // Frost lasts where the sun has not reached (scene.wgsl damp_ground):
    // one shadow tap at the root picks the shade's amount or the sun's.
    var rime = 0.0;
    if (g.damp.z > 0.01 && !leaf_card) {
        var lit = 0.0;
        if (g.air_sun.w < 0.5) {
            lit = shadow_tap(root + vec3<f32>(0.0, 0.1, 0.0));
        }
        rime = mix(g.damp.z, g.damp.w, lit);
    }
    // Snow lying at the root (scene.wgsl terrain_shade): patchy as on the
    // ground, and only where the land is near level, off the trees.
    var snow = 0.0;
    if (exp_on(EXP_SPRITE_SNOW)) {
        let cover = snow_cover(root.xz);
        if (cover > 0.01) {
            let lie = vnoise2(root.xz * 1.7 + vec2<f32>(root.y * 0.9, 0.0)) * 0.55 + vnoise2(root.xz * 6.0) * 0.25;
            snow = smoothstep(1.05 - cover, 1.25 - cover, lie + 0.35);
            if (!leaf_card) {
                snow *= smoothstep(0.82, 0.95, land_normal(root.xz).y);
            }
        }
    }
    out.damp = vec3<f32>(rime, g.damp.x, snow);
    return out;
}

fn sprite_shade(in: SpriteOut, tx: vec4<f32>) -> vec3<f32> {
    // Bent blades show their paler sides as a gust passes.
    // Grass darkens toward its base into the understory painted on the ground.
    let base = mix(vec3<f32>(1.0), UNDERSTORY * 0.82, max(in.grass, 0.0) * (1.0 - smoothstep(0.0, 0.4, 1.0 - in.uv.y)));
    // The season, on everything growing (world/season.rs): grass goes over
    // to straw, a leaf only takes the year's colour. A glow-worm's thread is
    // not a plant and keeps its own.
    var c = tx.rgb * in.tint;
    if (in.layer != L_GLOW_THREADS && in.layer != L_GLOW_STRANDS && in.layer != L_GLOW_MOSS) {
        if (in.grass > -0.5) {
            c = select(seasoned(c), strawed(c), in.grass > 0.5);
        }
        // Wet blades and leaves go a little darker and deeper; frost greys
        // a blade from its tip down (uv.y is 0 at the tip).
        // Dry and frost-free, which is most of the time, both leave it alone.
        if (in.damp.x > 0.0 || in.damp.y > 0.0 || in.damp.z > 0.0) {
            var srf = no_surface();
            var look = SurfaceLook(vec2<f32>(0.3, 0.12), vec3<f32>(0.84, 0.88, 0.95), SNOW);
            srf.wet = in.damp.y;
            if (exp_on(EXP_SURFACE_ONE)) {
                look = SurfaceLook(WET * SOAK_PLANT, RIME, SNOW);
            }
            let tip = 1.0 - in.uv.y;
            srf.frost = smoothstep(0.0, 1.0, in.damp.x) * mix(0.35, 0.95, tip) * mix(0.5, 1.0, max(in.grass, 0.0));
            // Snow catches on the tips first; litter lying flat is covered.
            srf.snow = in.damp.z * select(mix(0.4, 1.0, tip), 1.0, in.grass < -0.5);
            c = surface_colour(c, srf, look);
        }
    }
    return c * base * (1.0 + in.sheen * 0.28) * in.light + in.fog_add;
}

// With MSAA: alpha to coverage, alpha sharpened to about a pixel of soft edge.
@fragment
fn fs_sprite(in: SpriteOut) -> @location(0) vec4<f32> {
    let tx = textureSample(sprite_tex, sprite_samp, in.uv, i32(in.layer));
    let a = clamp((tx.a - 0.5) / max(fwidth(tx.a), 1e-4) + 0.5, 0.0, 1.0);
    if (a <= 0.0) {
        discard;
    }
    return vec4<f32>(sprite_shade(in, tx), a);
}

// Without MSAA: a plain cut-out.
@fragment
fn fs_sprite_cut(in: SpriteOut) -> @location(0) vec4<f32> {
    let tx = textureSample(sprite_tex, sprite_samp, in.uv, i32(in.layer));
    if (tx.a < 0.5) {
        discard;
    }
    return vec4<f32>(sprite_shade(in, tx), 1.0);
}

// ---- motes -----------------------------------------------------------------
// Dust and pollen drifting in a box around the camera. Each is fixed in the
// world (the box wraps, it doesn't follow), and shows only where it is in sun
// while the air a couple of metres around it is in shade: inside the shafts
// of light under a canopy, not across an open meadow.
//
// A lamp does the same job indoors. A roofed room -- a cave, or an imported arena
// sunk under the plain -- is never in sun, so the shaft test is zero
// everywhere in it and nothing would ever show; there the lamps are the only
// light there is, so they carry the motes and lend them their colour.

const MOTE_BOX: vec3<f32> = vec3<f32>(18.0, 9.0, 18.0);

struct MoteOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) @interpolate(flat) light: vec3<f32>,
};

// One tap of the shadow map, times the cloud and horizon shade: 1 in sun,
// 0 in shade.
fn shadow_tap(world: vec3<f32>) -> f32 {
    let far = far_shadow(world);
    if (g.sun_dir.w < 0.5) {
        return far;
    }
    let depth = length(world - g.cam_pos.xyz);
    var ci = 0u;
    if (depth > g.splits.x) { ci = 1u; }
    if (depth > g.splits.y) { ci = 2u; }
    // The newer map of cascades 1 and 2 is close enough for a mote.
    let cm = cascade_maps(ci);
    let mi = select(u32(cm.w) + 1u, 0u, ci == 0u);
    let sp = shadow_pos(g.shadow_mats[mi], world);
    if (!sp.inside) {
        return far;
    }
    return far * textureSampleCompareLevel(shadow_map, shadow_samp, sp.uv, i32(select(cm.y, 0.0, ci == 0u)), sp.z - 0.0009);
}

@vertex
fn vs_mote(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> MoteOut {
    let corner = quad_corner(vi);
    let h = hash3u(vec3<i32>(i32(ii), 17, 5));
    let h2 = hash3u(vec3<i32>(i32(ii), 23, 9));
    let r = vec3<f32>(f32(h & 1023u), f32((h >> 10u) & 1023u), f32((h >> 20u) & 1023u)) / 1023.0;
    let ph = f32(h2 & 1023u) / 1023.0 * 6.2831853;
    let t = g.cam_pos.w;
    // A slow drift downwind, a lazy wander, and a little rise.
    let drift = vec3<f32>(WIND.x, 0.0, WIND.y) * t * 0.08
        + vec3<f32>(sin(t * 0.31 + ph) * 0.5, sin(t * 0.23 + ph * 1.7) * 0.35 + t * 0.015, cos(t * 0.27 + ph * 0.6) * 0.5);
    let rel = r * MOTE_BOX + drift;
    let centre = g.cam_pos.xyz + vec3<f32>(0.0, 1.5, 0.0);
    let f = fract((rel - centre) / MOTE_BOX);
    let pos = centre + (f - 0.5) * MOTE_BOX;
    // Fade at the box's walls so wrapping never pops.
    let edge = max(max(abs(f.x - 0.5), abs(f.y - 0.5)), abs(f.z - 0.5));
    var vis = 1.0 - smoothstep(0.3, 0.5, edge);
    let lit = shadow_tap(pos);
    var shade = 0.0;
    shade += 1.0 - shadow_tap(pos + vec3<f32>(2.0, 0.0, 0.0));
    shade += 1.0 - shadow_tap(pos + vec3<f32>(-2.0, 0.0, 0.0));
    shade += 1.0 - shadow_tap(pos + vec3<f32>(0.0, 0.0, 2.0));
    shade += 1.0 - shadow_tap(pos + vec3<f32>(0.0, 0.0, -2.0));
    // Shade on at least three sides: inside a shaft under a canopy, not at the
    // edge of one tree's shadow out in the open.
    let shaft = lit * smoothstep(2.2, 3.6, shade);
    // Lamplight, where there is no sun on it to begin with. A mote has no
    // face, so the normal handed to the lamps points up.
    let lamp = lamp_light(pos, vec3<f32>(0.0, 1.0, 0.0));
    // Thinner than a shaft of sun: a lamp lights the whole room it is in,
    // and every mote in it at once is snow indoors.
    let glow = smoothstep(0.22, 0.9, max(lamp.r, max(lamp.g, lamp.b))) * (1.0 - lit) * 0.45;
    vis *= max(shaft, glow);
    if (g.fog.z > 0.5) {
        // Marine snow: under water every mote shows, a pale fleck drifting
        // slowly down through the light, not only the ones in a sunbeam.
        vis = (1.0 - smoothstep(0.3, 0.5, edge)) * select(0.0, 0.1, (h2 & 3u) == 0u);
    }
    // Twinkle as the mote turns.
    vis *= 0.55 + 0.45 * sin(t * (1.5 + f32((h2 >> 10u) & 255u) / 128.0) + ph);
    let to_cam = g.cam_pos.xyz - pos;
    let dist = length(to_cam);
    let size = max(0.014, dist * 0.0028);
    let fb = billboard(to_cam / max(dist, 1e-3));
    let right = fb.right;
    let up = fb.up;
    var out: MoteOut;
    if (vis < 0.01 || (g.sun_color.w < 0.05 && glow < 0.01)) {
        out.clip = vec4<f32>(0.0, 0.0, -1.0, 1.0);
        out.corner = corner;
        out.light = vec3<f32>(0.0);
        return out;
    }
    let world = pos + (right * corner.x + up * corner.y) * size;
    out.clip = g.view_proj * vec4<f32>(world, 1.0);
    out.corner = corner;
    // Lit by whichever of the two found it.
    let key = select(g.sun_color.rgb * g.sun_color.w, lamp * 2.2, glow > shaft);
    out.light = key * vis * 1.2 * (1.0 - smoothstep(6.0, 9.0, dist));
    return out;
}

@fragment
fn fs_mote(in: MoteOut) -> @location(0) vec4<f32> {
    let d = dot(in.corner, in.corner);
    let a = max(1.0 - d, 0.0);
    return vec4<f32>(in.light * a * a, 0.0);
}
