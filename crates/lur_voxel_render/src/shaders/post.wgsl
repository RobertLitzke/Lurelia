// Tone mapping and grade from the resolved HDR image to the output.

@group(0) @binding(0) var hdr: texture_2d<f32>;
// s: x = 1 for the calm style, y = speed, z = camera near (m), w = time of day.
// x: x = speed streaks, y = a clock wrapped to 64 s for them, z = the level
//    of the ground under the camera (m), for the mirage.
// w: the weather (world/weather.rs): x = rain, y = snow, z = the wind's
//    multiplier, w = the camera's bearing in radians. x, y and z are 0, 0
//    and 1 on a fair day.
// v: x = how far up the camera looks, so the falling stuff sweeps past as the
//    view turns; yzw = the sky's horizon colour, which the rain is lit by.
// m: x = the camera's pitch (radians), y = tan of half the vertical field
//    of view, z = the heat mirage (0 to 1), w = 1 when reflections are on.
// c: xyz = the camera, w = sea level.
// vp, ivp: the frame's view-projection and its inverse, for the
//    reflections' march (`mirror`).
// jt, jl, jd: the juice layer's (juice/ `ScreenFx`). jt = the edges' colour
//    and its strength; jl.xy = the way on the screen it gathers, y down
//    (zero: all round), z = colour fringes at the rim. jd = colour drained from the
//    edges, the edges darkened, and the view warmed.
// o: xy = where the view's corner is in the window, in pixels: a view drawn
//    beside another (split screen) is given its part of the window as the
//    viewport, and its own targets start at its corner. z = 1 to draw the
//    view mirrored left to right, w = the view's width in pixels.
struct Post {
    s: vec4<f32>,
    x: vec4<f32>,
    w: vec4<f32>,
    v: vec4<f32>,
    m: vec4<f32>,
    c: vec4<f32>,
    vp: mat4x4<f32>,
    ivp: mat4x4<f32>,
    jt: vec4<f32>,
    jl: vec4<f32>,
    jd: vec4<f32>,
    o: vec4<f32>,
};
@group(0) @binding(1) var<uniform> post: Post;
// Sun rays: xy = the sun's position on screen (uv), z = strength (0 = none),
// w = 1 when the light is the moon.
@group(0) @binding(2) var<uniform> shafts: vec4<f32>;
// Scene depth (reversed, infinite far): DEPTH_TEXTURE is filled in at load
// time with the multisampled or the plain type.
@group(0) @binding(3) var depth_tex: DEPTH_TEXTURE;
// Sun rays at half resolution (fs_rays), and a linear sampler to upscale them.
@group(0) @binding(4) var rays_tex: texture_2d<f32>;
@group(0) @binding(5) var lin: sampler;
// The camera's lens (src/camera/lens.rs). frame: the viewfinder in uv
// (x0, y0, x1, y1). p: x = focus distance (m), y = blur at infinity, z = the
// most blur, w = blur outside the frame (0 = no viewfinder mask); y, z and w
// are in pixels at 1080 tall. All zero when the camera isn't up.
struct Lens {
    frame: vec4<f32>,
    p: vec4<f32>,
};
@group(0) @binding(6) var<uniform> lens: Lens;
// The look's gradient strips (world/grade.rs); the grade reads row 1 (the
// tint) and row 2 (the gradient map), both by luminance. Row 0 is the
// distance ramp the scene shader uses.
@group(0) @binding(7) var gradetex: texture_2d<f32>;
// The grade's knobs, in the order world::grade::Grade::uniform writes them.
struct GradeU {
    a: vec4<f32>, // ramp reach (m), ramp held to the horizon's value, haze from ramp, haze density
    b: vec4<f32>, // sky from ramp, sky reach, shade from ramp, sun-side warmth
    c: vec4<f32>, // sun glow, crown shading, exposure, tint strength
    d: vec4<f32>, // gradient map, saturation, contrast, vignette
    e: vec4<f32>, // time-of-day tint, ramp curve, distance slabs, haze height
    f: vec4<f32>, // site lushness, bloom, how far the eye may open, the adapted log brightness
};

// The eye's adaptation (render/adapt.rs): the exposure opens up by
// (ADAPT_KEY / the brightness the eye is used to) ^ ADAPT_POW, never under
// 1 and never past `gd.f.z`.
const ADAPT_KEY: f32 = 0.18;
const ADAPT_POW: f32 = 0.6;

fn eye_open() -> f32 {
    if (gd.f.z <= 1.0) {
        return 1.0;
    }
    return clamp(pow(ADAPT_KEY / exp(gd.f.w), ADAPT_POW), 1.0, gd.f.z);
}
@group(0) @binding(8) var<uniform> gd: GradeU;
// The glow of what is bright, at half size (lur_render bloom.wgsl).
@group(0) @binding(9) var bloom_tex: texture_2d<f32>;

// A hash of one cell of a precipitation layer. post.wgsl is the one module
// built without common.wgsl, so it carries its own.
fn hash_cell(cell: vec2<f32>, layer: i32) -> u32 {
    var h = u32(i32(cell.x) * 374761393 + i32(cell.y) * 668265263 + layer * 1274126177);
    h = (h ^ (h >> 13u)) * 1274126177u;
    return h ^ (h >> 16u);
}

// A hash of one number, 0 to 1: each streak lane's phase and speed.
fn hash1(x: f32) -> f32 {
    return fract(sin(x * 127.1 + 0.7) * 43758.5453);
}

fn lum(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// A sample from gradient strip row `row` at `t` (0..1), with the half-texel
// offset that keeps the ends on the first and last samples.
fn strip(t: f32, row: f32) -> vec3<f32> {
    let n = vec2<f32>(textureDimensions(gradetex));
    let u = (clamp(t, 0.0, 1.0) * (n.x - 1.0) + 0.5) / n.x;
    return textureSampleLevel(gradetex, lin, vec2<f32>(u, (row + 0.5) / n.y), 0.0).rgb;
}

// How much of the distance softening a pixel gets: none within about 90 m,
// all of it by 380 m. The sky counts as far.
fn far_weight(p: vec2<i32>) -> f32 {
    let d = textureLoad(depth_tex, p, 0);
    if (d <= 0.0) {
        return 1.0;
    }
    return smoothstep(90.0, 380.0, post.s.z / d);
}

// A light blur of the distance (a 3x3 box, faded in with distance). Only far
// neighbours are gathered, so a near trunk never bleeds onto the hills behind
// it; the sky itself is left alone, but distant ridges soften against it.
fn soften_distance(p: vec2<i32>, c: vec3<f32>) -> vec3<f32> {
    if (!SOFTEN_ON) {
        return c;
    }
    let d = textureLoad(depth_tex, p, 0);
    if (d <= 0.0) {
        return c;
    }
    let w = smoothstep(90.0, 380.0, post.s.z / d);
    if (w < 0.01) {
        return c;
    }
    let hi = vec2<i32>(textureDimensions(hdr)) - 1;
    var acc = c;
    var sum = 1.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            if (x == 0 && y == 0) {
                continue;
            }
            let q = clamp(p + vec2<i32>(x, y), vec2<i32>(0), hi);
            let k = far_weight(q);
            acc += textureLoad(hdr, q, 0).rgb * k;
            sum += k;
        }
    }
    return mix(c, acc / sum, w * 0.75);
}

// Light streaming from the sun past whatever stands in front of it: march from
// each pixel toward the sun, gathering the brightest sky near it, which
// leaves and branches break into rays.
fn sun_rays(px: vec2<f32>) -> vec3<f32> {
    let dims = vec2<f32>(textureDimensions(hdr));
    let sun = shafts.xy * dims;
    // Fade toward the screen edges away from the sun; past the reach, no work.
    let reach = 1.0 - smoothstep(0.3, 1.0, length((px - sun) / dims.y));
    if (reach <= 0.0) {
        return vec3<f32>(0.0);
    }
    let n = 40;
    let step = (sun - px) / f32(n) * 0.85;
    var q = px;
    var w = 1.0;
    var acc = 0.0;
    for (var i = 0; i < n; i++) {
        q += step;
        let s = textureLoad(hdr, vec2<i32>(clamp(q, vec2<f32>(0.0), dims - 1.0)), 0).rgb;
        let l = dot(s, vec3<f32>(0.2126, 0.7152, 0.0722));
        acc += min(max(l - 1.05, 0.0), 2.0) * w;
        w *= 0.965;
    }
    let tint = mix(vec3<f32>(1.0, 0.84, 0.58), vec3<f32>(0.7, 0.76, 1.0), shafts.w);
    return tint * acc / f32(n) * shafts.z * reach;
}

// The rays pass: one ray per 2x2 block of pixels, written to a half-size
// target that fs_post upscales. Rays are soft, so nothing is lost, and it is a
// quarter of the 40-tap march (0.85 ms at 1440p at full size).
@fragment
fn fs_rays(@builtin(position) clip: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(sun_rays(clip.xy * 2.0), 1.0);
}

// Blur radius in pixels at 1080 tall for the depth at p: thin-lens circle
// of confusion, blur at infinity times |1 - focus / distance|.
fn coc_at(p: vec2<i32>) -> f32 {
    let d = textureLoad(depth_tex, p, 0);
    // Reversed infinite depth: distance = near / d, so 1 / distance = d / near.
    let inv = max(d, 0.0) / post.s.z;
    return min(lens.p.y * abs(1.0 - lens.p.x * inv), lens.p.z);
}

fn outside_frame(uv: vec2<f32>) -> bool {
    return uv.x < lens.frame.x || uv.y < lens.frame.y || uv.x > lens.frame.z || uv.y > lens.frame.w;
}

// Depth of field by gathering: a golden-angle disc of taps, each kept only
// where its own blur reaches this pixel, so a sharp subject doesn't smear onto
// the soft background behind it. Outside the viewfinder every tap counts.
fn defocus(px: vec2<f32>, uv: vec2<f32>) -> vec3<f32> {
    let dims = vec2<f32>(textureDimensions(hdr));
    let k = dims.y / 1080.0;
    let p = vec2<i32>(px);
    let out = lens.p.w > 0.0 && outside_frame(uv);
    var r = coc_at(p);
    if (out) {
        r = max(r, lens.p.w);
    }
    r *= k;
    let c0 = textureLoad(hdr, p, 0).rgb;
    if (r < 0.75) {
        return c0;
    }
    let n = 24;
    var acc = c0;
    var sum = 1.0;
    for (var i = 0; i < n; i++) {
        let f = (f32(i) + 0.5) / f32(n);
        let rad = r * sqrt(f);
        let a = f32(i) * 2.39996;
        let q = vec2<i32>(clamp(px + vec2<f32>(cos(a), sin(a)) * rad, vec2<f32>(0.0), dims - 1.0));
        var w = 1.0;
        if (!out) {
            w = smoothstep(rad - 1.0, rad + 1.0, coc_at(q) * k);
        }
        acc += textureLoad(hdr, q, 0).rgb * w;
        sum += w;
    }
    return acc / sum;
}

struct FsTri {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_post(@builtin(vertex_index) vi: u32) -> FsTri {
    let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vi & 2u) * 2.0 - 1.0;
    var out: FsTri;
    out.clip = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>(x * 0.5 + 0.5, 0.5 - y * 0.5);
    return out;
}

fn aces(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

// Outside the viewfinder: greyed and darkened (the blur is in defocus).
// Rain and snow, in front of everything: a few layers of falling marks over
// the finished frame, each layer standing for a slab of air at its own
// distance, so the near ones are long, fast and sparse and the far ones a
// fine drift. Nothing about it is in the world -- it is weather you look
// through, not geometry -- so it costs one pass over the pixels and reaches
// as far as the view does.
//
// Two things keep it from reading as a sheet of dirt on the screen. The field
// is offset by where the camera is looking, so turning sweeps the fall past
// rather than carrying it along with you. And it is held off whatever is
// close: at arm's length there is nothing between you and it to rain on, and
// streaks over your own hands give the whole thing away.
fn precipitation(uv: vec2<f32>, clip: vec2<f32>, aspect: f32) -> vec3<f32> {
    let rain = post.w.x;
    let snow = post.w.y;
    if (rain + snow < 0.004) {
        return vec3<f32>(0.0);
    }
    let t = g_time();
    // How far off the nearest thing in this direction is: no fall over
    // anything within a couple of metres.
    let d = textureLoad(depth_tex, vec2<i32>(clip), 0);
    let near = select(smoothstep(0.6, 3.0, post.s.z / d), 1.0, d <= 0.0);
    if (near < 0.01) {
        return vec3<f32>(0.0);
    }
    // The view's own sweep. A bearing in radians over a 1-radian-ish field of
    // view is about one screen width, so the two scale together well enough
    // for parallax; the layers each take their own share of it.
    let sweep = vec2<f32>(post.w.w * 0.55, -post.v.x * 0.5);
    let wind = post.w.z;
    var acc = 0.0;
    for (var i = 0; i < 4; i++) {
        // Near snow is real flakes in the world round the camera (game.rs,
        // fx `snowflake`), which move past as you do; a screen layer that
        // close reads as flakes stuck to the glass. Only the far drift is
        // drawn here.
        if (snow > rain && i < 2) {
            continue;
        }
        let fi = f32(i);
        // Each layer is further off: smaller marks, more of them, slower.
        let depth = 1.0 + fi * 1.35;
        // The grid is far finer than the fall is dense, which is the whole
        // trick: at one mark per cell and half the cells firing, a jitter
        // inside the cell still leaves the grid legible and the rain reads as
        // ruled lines on the glass. A fifteenth of a fine grid does not.
        let cells = vec2<f32>(60.0, 25.0) * depth;
        // Rain leans downwind and falls fast; snow drifts and wanders.
        let lean = select(0.26 * wind, 0.30 * wind, rain > snow);
        let fall = select(0.11, 1.5, rain > snow) / depth;
        // Each layer is shifted off the others, so four grids of the same
        // shape never line up into one.
        var q = vec2<f32>(uv.x * aspect, uv.y) + sweep / depth + vec2<f32>(fi * 0.37, fi * 0.21);
        q.x = q.x - lean * (q.y + t * fall * 0.5);
        if (snow > rain) {
            // Snow is not blown along a line: it wanders as it comes down.
            q.x = q.x + sin(t * 0.5 + fi * 2.1 + q.y * 7.0) * 0.045 / depth;
        }
        var p = q * cells;
        // Screen y runs down, so the pattern is read further up as time
        // goes on and the marks come down. (It was added, and everything
        // rose: snow, slow enough to see it, went up the screen.)
        p.y = p.y - t * fall * cells.y * 0.55;
        let cell = floor(p);
        let f = p - cell;
        let h = hash_cell(cell, i);
        // Only a few cells in each layer carry a drop, so it never tiles.
        let lit = f32(h & 255u) / 255.0;
        let thick = max(rain, snow);
        if (lit > 0.02 + 0.08 * thick) {
            continue;
        }
        let off = vec2<f32>(f32((h >> 8u) & 255u), f32((h >> 16u) & 255u)) / 255.0;
        // No two drops the same: a drop is anywhere from a quarter to full
        // strength, which is most of what keeps a field of them from reading
        // as ruled lines on the glass.
        let weight = 0.25 + 0.75 * f32((h >> 24u) & 15u) / 15.0;
        // Where this pixel sits from the mark, in screen units rather than
        // cell units: a cell is wider than it is tall, so measuring in cells
        // squashes a drop into a lozenge and a flake into a streak.
        let d = (f - vec2<f32>(off.x, 0.5)) / cells;
        var m = 0.0;
        if (rain > snow) {
            // A streak: a hair-thin line, soft at both ends, its length its
            // own, falling from somewhere of its own in the cell.
            let len = (0.25 + 0.55 * f32((h >> 28u) & 7u) / 7.0) / cells.y;
            let dy = abs(d.y + (off.y - 0.5) * 0.4 / cells.y) / len;
            m = (1.0 - smoothstep(0.0, 0.0012, abs(d.x))) * (1.0 - smoothstep(0.3, 1.0, dy)) * weight;
        } else {
            // A flake: a soft round dot, a few pixels across near to and a
            // speck away off.
            let r = length(vec2<f32>(d.x, d.y + (off.y - 0.5) / cells.y));
            m = (1.0 - smoothstep(0.0, 0.0055 / depth, r)) * weight;
        }
        // The far layers are fainter as well as finer: a curtain of rain
        // reads as depth only if the back of it is paler than the front.
        acc = acc + m * (0.9 / (depth * depth));
    }
    acc = acc * near * max(rain, snow);
    // Rain is a pale glass line that takes its colour from the sky it is
    // falling through; snow is brighter and plainly white.
    let tint = mix(post.v.yzw * 1.5 + vec3<f32>(0.1), vec3<f32>(1.0, 1.0, 1.02), snow);
    let gain = mix(0.45, 0.8, snow);
    return tint * acc * gain;
}

// The seconds clock the falling stuff runs on: the streaks' 64-second wrap,
// which is long enough that no fall repeats visibly and short enough that
// the float stays exact.
fn g_time() -> f32 {
    return post.x.y;
}

@fragment
fn fs_post(at: FsTri) -> @location(0) vec4<f32> {
    // The pixel in the view's own targets, wherever the view is.
    var in = at;
    in.clip = vec4<f32>(at.clip.xy - post.o.xy, at.clip.zw);
    // Mirrored: every pixel reads the one across the view from it, so the
    // whole 3D image, and every effect worked out from it, turns over.
    if (post.o.z > 0.5) {
        in.clip.x = post.o.w - in.clip.x;
        in.uv.x = 1.0 - in.uv.x;
    }
    var c = graded(in);
    let dims = vec2<f32>(textureDimensions(hdr));
    c = c + precipitation(in.uv, in.clip.xy, dims.x / max(dims.y, 1.0));
    if (lens.p.w > 0.0 && outside_frame(in.uv)) {
        let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
        c = mix(c, vec3<f32>(l), 0.75) * 0.5;
    }
    return vec4<f32>(c, 1.0);
}

// Where a world point falls on screen: uv, and its view depth (metres in
// front of the camera; 0 or less behind it).
fn to_screen(q: vec3<f32>) -> vec3<f32> {
    let clip = post.vp * vec4<f32>(q, 1.0);
    if (clip.w <= 0.05) {
        return vec3<f32>(-1.0, -1.0, 0.0);
    }
    let ndc = clip.xy / clip.w;
    return vec3<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5, clip.w);
}

// How far off the scene is at uv, metres of view depth; very far for sky.
fn scene_depth(uv: vec2<f32>, dims: vec2<f32>) -> f32 {
    let d = textureLoad(depth_tex, vec2<i32>(clamp(uv * dims, vec2<f32>(0.0), dims - 1.0)), 0);
    return select(post.s.z / max(d, 1e-9), 1e9, d <= 0.0);
}

// How far apart on the screen two looks at the scene along a reflected ray
// are, as a share of its height (18 pixels at 1440).
const MIRROR_STEP: f32 = 0.0125;
// How far a reflected ray is followed, in metres.
const MIRROR_FAR: f32 = 4000.0;

// Fades a reflection out where what it shows nears the edge of the screen.
fn screen_edge(uv: vec2<f32>) -> f32 {
    return smoothstep(0.0, 0.06, min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y)));
}

// How far behind the scene at depth `sh` a ray `hit` metres along may be and
// still be taken to have met it.
fn mirror_reach(sh: f32, hit: f32) -> f32 {
    return max(2.0, sh * 0.06) + hit * 0.08;
}

// What a reflected ray shows where it goes behind the scene at `at`, `hit`
// metres from the water: its colour times how much it counts, and that.
//
// The scene a little way behind the ray is what it met. Further behind, the
// ray has passed in back of an edge, and what it would meet there is not on
// the screen; the count fades over that depth rather than stopping at it, or
// whole bands flicked between the edge's colour and the bare sky.
//
// The colour is a slight blur, longer up and down than across, as ripples
// smear a reflection, and growing a little with how far off the thing stands.
// Only what stands about where the ray met something is gathered. The sky past
// an edge is brighter than its own reflection in the water, and blurred in it
// drew a white line round every tree. How much of the blur is not sky is how
// much the thing counts, which softens its edge instead.
fn mirrored(at: vec3<f32>, hit: f32, dims: vec2<f32>) -> vec4<f32> {
    let q = to_screen(at);
    let sh = scene_depth(q.xy, dims);
    let reach = mirror_reach(sh, hit);
    let sure = 1.0 - smoothstep(reach * 0.35, reach, q.z - sh);
    if (sure <= 0.0) {
        return vec4<f32>(0.0);
    }
    let edge = screen_edge(q.xy);
    let ry = clamp(1.5 + hit * 0.04, 1.5, 4.0) * dims.y / 1080.0;
    let rx = ry * 0.5;
    // x and y in pixels, and the sample's share.
    var taps = array<vec3<f32>, 7>(
        vec3<f32>(0.0, 0.0, 2.0),
        vec3<f32>(0.0, ry, 1.0),
        vec3<f32>(0.0, -ry, 1.0),
        vec3<f32>(rx, ry * 2.0, 0.5),
        vec3<f32>(-rx, -ry * 2.0, 0.5),
        vec3<f32>(rx, 0.0, 1.0),
        vec3<f32>(-rx, 0.0, 1.0),
    );
    var sum = vec3<f32>(0.0);
    var n = 0.0;
    var sky = 0.0;
    for (var i = 0; i < 7; i++) {
        let px = clamp(q.xy * dims + taps[i].xy, vec2<f32>(0.0), dims - 1.0);
        let d = textureLoad(depth_tex, vec2<i32>(px), 0);
        let far = select(post.s.z / max(d, 1e-9), 1e9, d <= 0.0);
        if (abs(far - sh) <= reach) {
            sum += textureLoad(hdr, vec2<i32>(px), 0).rgb * taps[i].z;
            n += taps[i].z;
        } else if (d <= 0.0) {
            sky += taps[i].z;
        }
    }
    let k = (1.0 - sky / 7.0) * sure * edge;
    return vec4<f32>(sum / max(n, 1.0) * k, k);
}

// Reflections in standing water. The terrain writes alpha over 1 where it
// holds a pool or a flooded pan, and the water pass adds its own coverage on
// top of the bed (render/mod.rs), so alpha - 1 is how much of a mirror a
// pixel is; nothing else ever writes more than 1. From the water's surface
// (the sea's level for open water, whose own depth is not in the buffer; a
// river or lake writes its own, and a pool is the ground itself) the view is reflected about straight up and
// marched out across the depth buffer; the first thing it passes behind,
// within a thickness that grows with distance, is what the water shows, over
// the sky the scene shader already put there. Off the screen or into the sky
// it finds nothing and the sky stays.
fn mirror(px: vec2<f32>, uv: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let dims = vec2<f32>(textureDimensions(hdr));
    let a = textureLoad(hdr, vec2<i32>(px), 0).a;
    let m = clamp(a - 1.0, 0.0, 1.0);
    if (m < 0.02 || post.m.w < 0.5) {
        return c;
    }
    let d = textureLoad(depth_tex, vec2<i32>(px), 0);
    if (d <= 0.0) {
        return c;
    }
    let ndc = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
    let h = post.ivp * ndc;
    var p = h.xyz / h.w;
    let cam = post.c.xyz;
    let v = normalize(p - cam);
    if (v.y > -0.002) {
        return c;
    }
    // Open water: the bed is what the buffer holds; the mirror is the surface.
    // A camera low on the water (a boat in a trough of the swell) can sit
    // under the sea's mean level, with no point on its view at that level:
    // lift the bed straight up instead, or the reflection is cast from the
    // bed and comes and goes as the boat rides up and down.
    if (p.y < post.c.w - 0.02) {
        if (cam.y > post.c.w + 0.05) {
            p = cam + v * ((post.c.w - cam.y) / v.y);
        } else {
            p.y = post.c.w;
        }
    }
    // A slow ripple, so the image shivers rather than standing like glass.
    let t = post.x.y;
    let rip = vec2<f32>(sin(p.x * 0.9 + t * 1.7) + sin(p.z * 1.3 - t * 1.1), sin(p.z * 0.8 + t * 1.3) + sin(p.x * 1.1 + t * 0.9)) * 0.0035;
    let r = normalize(vec3<f32>(v.x + rip.x, -v.y, v.z + rip.y));
    // March so that every step covers about the same stretch of the screen.
    // From water a distance D off, the ray's height on screen goes with
    // (tt - D) / (tt + D), which tt = D s / (1 - s) makes even in s. Steps
    // that only grew with distance were 25 pixels apart in the middle of the
    // way, and a deck, a mast or a rib thinner than that was mirrored or
    // stepped over by where the steps happened to fall, so its reflection
    // came and went as the camera moved.
    let dist = length(p - cam);
    let span = 2.0 * asin(clamp(-v.y, 0.0, 1.0)) * dims.y * 0.5 / max(post.m.y, 1e-3);
    let steps = clamp(ceil(span / (dims.y * MIRROR_STEP)), 10.0, 44.0);
    // Each time the ray goes from in front of the scene to behind it, close
    // in on the crossing before judging it (`mirrored`). What it finds is
    // laid over what lies further along, nearest first: a crossing where the
    // ray only just slips behind an edge counts in part, and it marches on to
    // whatever stands beyond.
    // The last of the even steps can end a hundred metres off, with all that
    // is far away left in the few pixels beyond it, so the ray then goes on
    // in doublings.
    var prev = 0.0;
    var behind = false;
    var past = false;
    var last = vec3<f32>(0.0);
    var seen = vec3<f32>(0.0);
    var left = 1.0;
    var tt = 0.0;
    for (var i = 1.0; tt < MIRROR_FAR; i += 1.0) {
        tt = select(tt * 2.0, max(dist * i / (steps - i), 0.05), i < steps);
        let q = to_screen(p + r * tt);
        if (q.z <= 0.0 || q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0) {
            break;
        }
        let sh = scene_depth(q.xy, dims);
        if (q.z <= sh + 0.05) {
            behind = false;
            past = false;
            prev = tt;
            continue;
        }
        // In back of an edge already, and now up against what stands beyond
        // it: that is met here, with no crossing to close in on.
        let deep = q.z - sh > mirror_reach(sh, tt);
        if (!behind || (past && !deep)) {
            var hi = tt;
            if (!behind) {
                var lo = prev;
                for (var j = 0; j < 6; j++) {
                    let mid = (lo + hi) * 0.5;
                    let qm = to_screen(p + r * mid);
                    if (qm.z > scene_depth(qm.xy, dims)) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
            }
            let hit = mirrored(p + r * hi, hi, dims);
            seen += hit.rgb * left;
            left *= 1.0 - hit.a;
            if (left < 0.03) {
                break;
            }
        }
        behind = true;
        past = deep;
        last = vec3<f32>(q.xy, sh);
    }
    // A ray that never came out from behind the last thing it went in back of
    // did not reach the sky either, and the sky was left as bright specks
    // down the sides of piles and masts. It takes the colour of what hides it,
    // so long as that stands beyond the water (not a boat's bow or a hand).
    if (behind && left > 0.03 && last.z > to_screen(p).z) {
        let k = left * screen_edge(last.xy);
        seen += textureLoad(hdr, vec2<i32>(clamp(last.xy * dims, vec2<f32>(0.0), dims - 1.0)), 0).rgb * k;
        left -= k;
    }
    if (left > 0.995) {
        return c;
    }
    let img = seen / (1.0 - left);
    let cosv = -v.y;
    let fres = 0.02 + 0.98 * pow(1.0 - cosv, 5.0);
    return mix(c, img * 0.92, m * mix(fres, 1.0, 0.15) * (1.0 - left));
}

// The heat mirage over a flat (world.json `mirage`). A ray that runs into the
// hot air lying on the ground at a grazing angle is bent back up, so far flat
// ground shows what is just above the horizon, upside down and squeezed:
// sky-coloured water from a hundred and fifty metres out, and anything
// standing out there floating over its own reflection with its foot lost in
// it. The air over the flat shimmers.
//
// It is all worked out from the pixel's own ray in the world, so it lies
// along the true horizon however the camera is rolled. A pixel takes part
// only where its ray actually reaches the hot layer, the bottom couple of
// metres of air over the ground (post.x.z is the ground's level), far enough
// out and at a shallow enough angle: anything standing nearer, or taller than
// the layer, hides the mirage behind it, and from high up the grazing angle
// is only met past the edge of the world, so the band thins away as you rise.
fn mirage(uv: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
    let k = post.m.z;
    if (k < 0.01) {
        return c;
    }
    let dims = vec2<f32>(textureDimensions(hdr));
    let cam = post.c.xyz;
    // This pixel's ray, from a point on the near plane (reversed depth: 1).
    let hn = post.ivp * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 1.0, 1.0);
    let dir = normalize(hn.xyz / hn.w - cam);
    // How steeply it runs down (radians, near enough); negative going up.
    let g = -dir.y;
    if (g > 0.03 || g < -0.03) {
        return c;
    }
    let lift = max(cam.y - post.x.z, 0.0);
    // How far along the ray the scene is: the sky counts as the world's edge.
    let d = textureLoad(depth_tex, vec2<i32>(clamp(uv * dims, vec2<f32>(0.0), dims - 1.0)), 0);
    var reach = 3000.0;
    if (d > 0.0) {
        let hp = post.ivp * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
        reach = length(hp.xyz / hp.w - cam);
    }
    let far = smoothstep(60.0, 140.0, reach);
    if (far <= 0.0) {
        return c;
    }
    // The lowest the ray gets over the ground in its far stretch (it is
    // straight, so the lowest is at one end): inside the hot layer or not.
    let s0 = min(100.0, reach);
    let low = min(lift - g * s0, lift - g * reach);
    let hot = 1.0 - smoothstep(0.8, 2.5, low);
    // A mirage needs a grazing ray; much steeper and it goes into the ground.
    let graze = 1.0 - smoothstep(0.012, 0.03, g);
    let w = far * hot * graze;
    if (w <= 0.001) {
        return c;
    }
    // Which way the horizon runs on screen, and which way is up off it.
    let right = normalize(cross(dir, vec3<f32>(0.0, 1.0, 0.0)));
    let o = to_screen(cam + dir * 100.0).xy;
    // In pixels, one pixel long: along the horizon, and up off it.
    var along = (to_screen(cam + (dir + right * 0.01) * 100.0).xy - o) * dims;
    along = along / max(length(along), 1e-6);
    let upward = vec2<f32>(along.y, -along.x);
    let t = post.x.y;
    // The shimmer: a fine waver in rows that follow the horizon, strongest
    // right at it. Its phase runs with the ray's angle, not the screen row,
    // so the rows roll with the view.
    let th = post.m.y;
    let rows = g * dims.y / (2.0 * th);
    let at_line = 1.0 - smoothstep(0.0, 0.03, abs(g));
    let wav = sin(rows * 0.7 + t * 9.0) * 0.6 + sin(dot(uv * dims, along) * 0.04 - t * 5.3) * 0.4;
    let src = uv + (along * 1.2 + upward * 0.6) * wav * k * at_line / dims;
    var out = textureLoad(hdr, vec2<i32>(clamp(src * dims, vec2<f32>(0.0), dims - 1.0)), 0).rgb;
    if (g > 0.0) {
        // Under the line: what stands four times the angle above it, so the
        // reflection comes out squeezed, the way a mirage's does.
        let e2 = g * 4.0 + wav * 0.0008;
        let hz = normalize(vec2<f32>(dir.x, dir.z));
        let dir2 = vec3<f32>(hz.x * cos(e2), sin(e2), hz.y * cos(e2));
        let q = to_screen(cam + dir2 * 1000.0);
        if (q.z > 0.0) {
            let sp = q.xy + (src - uv);
            // Only what stands beyond the hot stretch is mirrored: a mast
            // fifty metres off is not in the far air's reflection.
            let sd = scene_depth(sp, dims);
            let beyond = smoothstep(60.0, 140.0, sd);
            let up = textureLoad(hdr, vec2<i32>(clamp(sp * dims, vec2<f32>(0.0), dims - 1.0)), 0).rgb;
            out = mix(out, up * vec3<f32>(0.96, 0.98, 1.0), k * beyond * smoothstep(0.0, 0.002, g));
        }
    }
    return mix(c, out, w);
}

fn graded(in: FsTri) -> vec3<f32> {
    let p = vec2<i32>(in.clip.xy);
    var c: vec3<f32>;
    if (lens.p.y > 0.0 || lens.p.w > 0.0) {
        c = defocus(in.clip.xy, in.uv);
    } else {
        c = soften_distance(p, textureLoad(hdr, p, 0).rgb);
    }
    c = mirror(in.clip.xy, in.uv, c);
    c = mirage(in.uv, c);
    // Speed: a radial blur that leaves the middle sharp and streaks the edges,
    // and a darker rim, both growing with post.s.y.
    let fx = post.s.y;
    if (fx > 0.001) {
        let dims = vec2<f32>(textureDimensions(hdr));
        let centre = dims * 0.5;
        let d = in.clip.xy - centre;
        let r = length(d) / length(centre);
        let k = fx * 0.07 * smoothstep(0.2, 0.9, r);
        var acc = c;
        for (var i = 1; i <= 8; i++) {
            let q = in.clip.xy - d * k * f32(i) / 8.0;
            acc += textureLoad(hdr, vec2<i32>(clamp(q, vec2<f32>(0.0), dims - 1.0)), 0).rgb;
        }
        c = acc / 9.0;
        c *= 1.0 - fx * 0.1 * smoothstep(0.6, 1.1, r);
    }
    // Colour fringes: red pulled out and blue pulled in, more toward the
    // rim. Added as differences, so what is already in c stays.
    let fringe = post.jl.z;
    if (fringe > 0.001) {
        let dims = vec2<f32>(textureDimensions(hdr));
        let d = in.clip.xy - dims * 0.5;
        let k = d * fringe * 0.005 * smoothstep(0.25, 1.0, length(d) / length(dims * 0.5));
        let here = textureLoad(hdr, p, 0).rgb;
        let red = textureLoad(hdr, vec2<i32>(clamp(in.clip.xy - k, vec2<f32>(0.0), dims - 1.0)), 0).r;
        let blue = textureLoad(hdr, vec2<i32>(clamp(in.clip.xy + k, vec2<f32>(0.0), dims - 1.0)), 0).b;
        c = max(c + vec3<f32>(red - here.r, 0.0, blue - here.b), vec3<f32>(0.0));
    }
    if (shafts.z > 0.001) {
        c += textureSampleLevel(rays_tex, lin, in.uv, 0.0).rgb;
    }
    if (gd.f.y > 0.0) {
        c += textureSampleLevel(bloom_tex, lin, in.uv, 0.0).rgb * gd.f.y;
    }
    // The grade. Every amount comes from the look's knobs (world/grade.rs),
    // so the LOOK page changes it while the game runs; both styles take the
    // same path and differ only in their numbers.
    c = aces(c * max(gd.c.z, 0.0) * eye_open());
    // Time of day (post.s.w): warmer through golden hour, cooler and a little
    // bluer by moonlight.
    if (gd.e.x > 0.0) {
        let warm = max(post.s.w, 0.0) * gd.e.x;
        let cool = max(-post.s.w, 0.0) * gd.e.x;
        c = c * mix(vec3<f32>(1.0), vec3<f32>(1.06, 0.99, 0.84), min(warm, 1.0));
        // Moonlight: colour drains toward a blue-violet grey, as eyes see at
        // night, so the gold grass reads silver rather than yellow. In the
        // night proper (post.s.w below -1) the grey turns a paler blue.
        let lm = lum(c);
        let tint = mix(vec3<f32>(0.86, 0.9, 1.18), vec3<f32>(0.84, 0.97, 1.12), clamp((cool - 1.0) * 2.0, 0.0, 1.0));
        c = mix(c, lm * tint, min(cool, 1.0) * 0.55);
    }
    // The luminance strip, twice over. As a tint it multiplies, so each pixel
    // keeps its own hue (this is the old split tone: teal shadows, gold
    // highlights). As a gradient map it replaces the hue with the strip's at
    // the pixel's own brightness, which is the flat colour of the calm look.
    let l = lum(c);
    if (gd.c.w > 0.0) {
        c = mix(c, c * strip(l, 1.0), gd.c.w);
    }
    if (gd.d.x > 0.0) {
        let m = strip(l, 2.0);
        c = mix(c, l * (m / max(lum(m), 0.001)), min(gd.d.x, 1.0));
    }
    let l2 = lum(c);
    c = mix(vec3<f32>(l2), c, gd.d.y);
    if (gd.d.z > 0.0) {
        c = mix(c, c * c * (3.0 - 2.0 * c), min(gd.d.z, 1.0));
    }
    // Speed streaks: thin dashes running outward along rays at the rim, a
    // few lanes of the circle at a time, each with its own speed and phase.
    // They go light on a dark view and dark on a bright one, so they show
    // against sky as well as ground. After the grade, where the numbers are
    // the ones the screen gets.
    let st = post.x.x;
    if (st > 0.001) {
        let dims = vec2<f32>(textureDimensions(hdr));
        let centre = dims * 0.5;
        let d = in.clip.xy - centre;
        let r = length(d) / length(centre);
        let rim = smoothstep(0.38, 0.95, r);
        if (rim > 0.001) {
            let lanes = 44.0;
            let a = (atan2(d.y, d.x) * 0.159155 + 0.5) * lanes;
            let lane = floor(a);
            // Thin across its lane, and only some lanes carry a streak.
            let across = abs(fract(a) - 0.5) * 2.0;
            let line = 1.0 - smoothstep(0.1, 0.7, across);
            let on = step(0.45, hash1(lane));
            let sp = 1.1 + 1.3 * hash1(lane + 31.0);
            let u = fract(hash1(lane + 7.0) + post.x.y * sp);
            // Squared by hand: pow() of a negative base is not defined.
            let g = (r - mix(0.35, 1.15, u)) * 4.2;
            let dash = exp(-g * g);
            let s = st * rim * line * on * dash;
            // Relative to the pixel, and blended rather than switched: a fixed
            // navy over bright sunset cloud read as a dark smudge at the rim,
            // and the hard switch flickered along every cloud edge.
            let lc = lum(c);
            let lift = c + (vec3<f32>(1.0) - c) * 0.6;
            let sink = c * 0.8;
            let to = mix(lift, sink, smoothstep(0.5, 0.75, lc));
            c = mix(c, to, s * 0.5);
        }
    }
    let v = in.uv - 0.5;
    c *= 1.0 - dot(v, v) * gd.d.w;
    if (post.jd.x + post.jd.y + post.jd.z > 0.001) {
        let rim = smoothstep(0.25, 0.72, length(v));
        c = mix(c, vec3<f32>(lum(c)), post.jd.x * (0.25 + 0.75 * rim));
        c *= 1.0 - post.jd.y * rim;
        c *= mix(vec3<f32>(1.0), vec3<f32>(1.05, 1.0, 0.9), post.jd.z);
    }
    // The edges' colour. With a direction it keeps to that side, and the
    // middle of the screen is always left clear.
    if (post.jt.w > 0.001) {
        let e = abs(v) * 2.0;
        var k = smoothstep(0.72, 1.0, max(e.x, e.y));
        let way = length(post.jl.xy);
        if (way > 0.01) {
            k *= smoothstep(0.1, 0.9, dot(v / max(length(v), 1e-4), post.jl.xy / way));
        }
        c = mix(c, post.jt.rgb, k * post.jt.w);
    }
    return clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
}
