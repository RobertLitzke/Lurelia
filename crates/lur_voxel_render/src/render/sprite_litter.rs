//! Drawings for litter and low ground plants (mesh/sprites.rs `LITTER`), at
//! the full texture size and in their own colours, so the same set suits
//! every world. Flat ones are seen from above and lie on the ground, turned
//! every way, so each keeps inside the card's inscribed circle; standing
//! ones grow up from the bottom edge like the herbs, drawn squeezed
//! sideways by their aspect (`LITTER_KINDS`).

use super::sprite_plants::darken_base;
use super::sprite_tex::{blade, dot, leaf, paint, Img, Rng};
use crate::mesh::sprites::layer;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) fn draw(l: u32, img: &mut Img, r: &mut Rng, s: f32) {
    match l {
        layer::LEAF_LITTER => leaf_litter(img, r, s, false),
        layer::JUNGLE_LITTER => leaf_litter(img, r, s, true),
        layer::NEEDLE_LITTER => needle_litter(img, r, s),
        layer::PEBBLES => pebbles(img, r, s),
        layer::COBBLES => cobbles(img, r, s),
        layer::TWIGS => twigs(img, r, s),
        layer::MOSS => moss(img, r, s, false),
        layer::GLOW_MOSS => moss(img, r, s, true),
        layer::LICHEN => lichen(img, r, s),
        layer::MUSHROOMS => mushrooms(img, r, s),
        layer::CLOVER => clover(img, r, s),
        layer::RUSHES => rushes(img, r, s),
        layer::STRAW => straw(img, r, s),
        layer::THISTLE => thistle(img, r, s),
        layer::SHELLS => shells(img, r, s),
        layer::WRACK => wrack(img, r, s),
        layer::SUCCULENTS => succulents(img, r, s),
        layer::HORSETAIL => horsetail(img, r, s),
        layer::GLASS_SHARDS => glass_shards(img, r, s),
        layer::BAMBOO_LITTER => bamboo_litter(img, r, s),
        _ => {}
    }
}

/// An sRGB colour as the linear colour the drawings use.
fn rgb(r: u8, g: u8, b: u8) -> [f32; 3] {
    [r, g, b].map(|v| (v as f32 / 255.0).powf(2.2))
}

fn mul(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| v * k)
}

fn pick<T: Copy>(r: &mut Rng, xs: &[T]) -> T {
    xs[((r.f() * xs.len() as f32) as usize).min(xs.len() - 1)]
}

/// A point in the disc of radius `rad` round the middle, thicker toward it.
fn in_disc(r: &mut Rng, s: f32, rad: f32) -> [f32; 2] {
    let a = r.range(0.0, TAU);
    let d = r.f().sqrt() * rad;
    [s * 0.5 + a.cos() * d, s * 0.5 + a.sin() * d]
}

/// A rounded shape about `c`, `rad` in radius, `squash` as deep across the
/// turn `ang` as along it, its edge pushed in and out by `wob` (harmonic,
/// share, phase). `shade(u, v, d)` colours it: (u, v) run -1 to 1 across it
/// and d from 0 in the middle to 1 at the edge.
fn blob(img: &mut Img, c: [f32; 2], rad: f32, squash: f32, ang: f32, wob: &[(f32, f32, f32)], shade: impl Fn(f32, f32, f32) -> [f32; 3]) {
    let (ca, sa) = (ang.cos(), ang.sin());
    let e = rad * 1.4 + 2.0;
    let px = rad * squash.min(1.0);
    paint(img, c[0] - e, c[1] - e, c[0] + e, c[1] + e, |x, y| {
        let (dx, dy) = (x - c[0], y - c[1]);
        let (u, v) = ((dx * ca + dy * sa) / rad, (-dx * sa + dy * ca) / (rad * squash));
        let th = v.atan2(u);
        let edge = 1.0 + wob.iter().map(|&(k, a, p)| a * (k * th + p).sin()).sum::<f32>();
        let d = (u * u + v * v).sqrt() / edge;
        if d > 1.0 + 2.0 / px {
            return None;
        }
        let cov = ((1.0 - d) * px + 0.5).clamp(0.0, 1.0);
        Some((cov, shade(u / edge, v / edge, d)))
    });
}

/// A wobble for `blob`: a few low harmonics of the given strength.
fn wobble(r: &mut Rng, k: &[f32], amount: f32) -> Vec<(f32, f32, f32)> {
    k.iter().map(|&k| (k, r.range(0.3, 1.0) * amount, r.range(0.0, TAU))).collect()
}

/// Fallen broad leaves seen from above: ovate, narrow and lobed ones in
/// browns, ochres and rust, the lower ones darker, each with its stalk.
///
/// `carpet` (a jungle floor): the card is drawn wider than its cell, so the
/// leaves run out to a soft edge all round, smaller and many more of them,
/// and neighbouring cards join into one layer instead of spots.
fn leaf_litter(img: &mut Img, r: &mut Rng, s: f32, carpet: bool) {
    // Dull and dark, near the ground's own brightness: a fallen leaf has
    // lost its colour, and bright ones read as confetti.
    let colours = [rgb(104, 76, 50), rgb(118, 88, 56), rgb(88, 64, 44), rgb(128, 104, 66), rgb(112, 72, 46), rgb(96, 82, 56), rgb(122, 96, 58)];
    // Two or three drifts of leaves run together, so a card has a ragged
    // outline instead of reading as a disc.
    let drifts: Vec<([f32; 2], f32)> = if carpet {
        (0..5).map(|_| (in_disc(r, s, s * 0.22), s * r.range(0.2, 0.3))).collect()
    } else {
        (0..3).map(|_| (in_disc(r, s, s * 0.2), s * r.range(0.16, 0.26))).collect()
    };
    let n = if carpet { 120 } else { 46 };
    let size = if carpet { (0.06, 0.1) } else { (0.1, 0.16) };
    for i in 0..n {
        let under = 0.68 + 0.36 * i as f32 / n as f32;
        let col = pick(r, &colours);
        let shade = under * r.range(0.88, 1.05);
        let len = r.range(size.0, size.1) * s;
        let (dc, dr) = drifts[i % drifts.len()];
        let a = r.range(0.0, TAU);
        let d = r.f().sqrt() * dr;
        let c = [dc[0] + a.cos() * d, dc[1] + a.sin() * d];
        let off = ((c[0] - s * 0.5).powi(2) + (c[1] - s * 0.5).powi(2)).sqrt();
        if off > s * 0.47 - len * 0.6 {
            continue;
        }
        let ang = r.range(0.0, TAU);
        let dir = [ang.cos(), ang.sin()];
        let base = [c[0] - dir[0] * len * 0.5, c[1] - dir[1] * len * 0.5];
        let kind = r.f();
        // The stalk, out behind the blade.
        let stalk = [base[0] - dir[0] * len * 0.18, base[1] - dir[1] * len * 0.18];
        blade(img, base, [(base[0] + stalk[0]) * 0.5, (base[1] + stalk[1]) * 0.5], stalk, 3.0, 2.2, shade * 0.6, shade * 0.6, col);
        if kind < 0.5 {
            leaf(img, base, ang, len, len * r.range(0.5, 0.62), shade, col);
        } else if kind < 0.75 {
            leaf(img, base, ang, len * 1.1, len * 0.34, shade, col);
        } else {
            // Lobed: five lobes fanned from the stalk.
            for (k, (da, f)) in [(-1.15f32, 0.55f32), (-0.55, 0.85), (0.0, 1.0), (0.55, 0.85), (1.15, 0.55)].iter().enumerate() {
                let sh = shade * if k == 2 { 1.0 } else { 0.94 };
                leaf(img, base, ang + da, len * f, len * f * 0.5, sh, col);
            }
        }
    }
    // Crumbs of broken leaf between them.
    for _ in 0..if carpet { 60 } else { 24 } {
        let c = in_disc(r, s, s * 0.44);
        let col = pick(r, &colours);
        dot(img, c, r.range(2.0, 3.6), mul(col, r.range(0.55, 0.85)));
    }
}

/// Conifer needles fallen in a loose mat, rust and tan and grey with age,
/// and a cone or two lying among them.
fn needle_litter(img: &mut Img, r: &mut Rng, s: f32) {
    let colours = [rgb(124, 86, 56), rgb(104, 74, 50), rgb(138, 104, 70), rgb(112, 98, 80), rgb(96, 82, 56)];
    let lobes = wobble(r, &[2.0, 3.0, 5.0], 0.12);
    for _ in 0..520 {
        let a = r.range(0.0, TAU);
        let rim = 1.0 + lobes.iter().map(|&(k, am, p)| am * (k * a + p).sin()).sum::<f32>();
        let d = r.f().sqrt() * s * 0.4 * rim;
        let len = r.range(0.05, 0.1) * s;
        let c = [s * 0.5 + a.cos() * d, s * 0.5 + a.sin() * d];
        let na = r.range(0.0, TAU);
        let (dx, dy) = (na.cos() * len * 0.5, na.sin() * len * 0.5);
        let bow = r.range(-0.12, 0.12) * len;
        let p0 = [c[0] - dx, c[1] - dy];
        let p1 = [c[0] + dx, c[1] + dy];
        let ctrl = [c[0] - dy / len * bow * 2.0, c[1] + dx / len * bow * 2.0];
        let sh = r.range(0.62, 1.05);
        blade(img, p0, ctrl, p1, 3.8, 3.0, sh * 0.9, sh, pick(r, &colours));
    }
    let cones = 1 + (r.f() < 0.5) as usize;
    for _ in 0..cones {
        let c = in_disc(r, s, s * 0.22);
        let (ang, len) = (r.range(0.0, TAU), s * r.range(0.17, 0.22));
        cone(img, r, c, ang, len);
    }
}

/// Fallen bamboo leaves seen from above: long narrow blades, pointed at both
/// ends, lying every way over each other in a ragged drift. Old ones under,
/// grey-brown; newer ones on top in straw and gold, a few still pale green.
fn bamboo_litter(img: &mut Img, r: &mut Rng, s: f32) {
    let old = [rgb(98, 84, 58), rgb(86, 74, 52), rgb(108, 94, 66)];
    let new = [rgb(150, 128, 78), rgb(168, 142, 84), rgb(136, 118, 72), rgb(158, 140, 96), rgb(124, 122, 70)];
    let lobes = wobble(r, &[2.0, 3.0, 5.0], 0.14);
    let n = 150;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let a = r.range(0.0, TAU);
        let rim = 1.0 + lobes.iter().map(|&(k, am, p)| am * (k * a + p).sin()).sum::<f32>();
        let len = r.range(0.11, 0.17) * s;
        let d = r.f().sqrt() * (s * 0.45 * rim - len * 0.5).max(0.0);
        let c = [s * 0.5 + a.cos() * d, s * 0.5 + a.sin() * d];
        let ang = r.range(0.0, TAU);
        let base = [c[0] - ang.cos() * len * 0.5, c[1] - ang.sin() * len * 0.5];
        let col = if t < 0.4 { pick(r, &old) } else { pick(r, &new) };
        let shade = (0.62 + 0.42 * t) * r.range(0.9, 1.05);
        leaf(img, base, ang + r.range(-0.05, 0.05), len, len * r.range(0.13, 0.18), shade, col);
    }
}

/// A pine cone lying on its side from above: overlapping scales in rows
/// along it, fattest a third of the way from the stalk.
fn cone(img: &mut Img, r: &mut Rng, c: [f32; 2], ang: f32, len: f32) {
    let dir = [ang.cos(), ang.sin()];
    let side = [-dir[1], dir[0]];
    let wid = len * 0.42;
    let body = rgb(92, 56, 30);
    blob(img, c, len * 0.5, 0.44, ang, &[], |_, _, d| mul(body, 0.55 + 0.2 * (1.0 - d)));
    let rows = 9;
    for k in 0..rows {
        let t = (k as f32 + 0.5) / rows as f32;
        // Wider toward the base end (t near 0.35), pointed at the tip.
        let w = wid * 0.5 * (PI * (0.15 + 0.85 * t)).sin().max(0.2);
        let along = (t - 0.5) * len * 0.92;
        let across = [-1.0f32, -0.33, 0.33, 1.0];
        for (j, f) in across.iter().enumerate() {
            let off = f * w * 0.75 + if k % 2 == 0 { w * 0.18 } else { -w * 0.18 };
            let p = [c[0] + dir[0] * along + side[0] * off, c[1] + dir[1] * along + side[1] * off];
            let rad = (w * 0.34).max(2.4);
            let sh = r.range(0.85, 1.1) * if j == 0 || j == 3 { 0.82 } else { 1.0 };
            dot(img, [p[0] - dir[0] * 1.2, p[1] - dir[1] * 1.2], rad + 1.0, rgb(60, 36, 20));
            dot(img, p, rad, mul(rgb(140, 92, 50), sh));
            dot(img, [p[0] + dir[0] * rad * 0.4, p[1] + dir[1] * rad * 0.4], rad * 0.45, mul(rgb(176, 128, 76), sh));
        }
    }
    // The stalk end.
    let b = [c[0] - dir[0] * len * 0.5, c[1] - dir[1] * len * 0.5];
    blade(img, b, b, [b[0] - dir[0] * len * 0.12, b[1] - dir[1] * len * 0.12], 4.0, 3.0, 0.7, 0.7, rgb(110, 76, 44));
}

/// Stone colours that sit in most rock: greys, tans, browns, a reddish one.
fn stones() -> [[f32; 3]; 8] {
    [rgb(150, 147, 140), rgb(128, 125, 118), rgb(168, 158, 140), rgb(138, 122, 104), rgb(188, 182, 170), rgb(116, 116, 114), rgb(160, 130, 104), rgb(140, 134, 116)]
}

/// Shading for a rounded stone from above: a dome, lit from the middle,
/// darkening to a firm rim, with a grain of speckle.
fn stone_shade(col: [f32; 3], u: f32, v: f32, d: f32, grain: u32) -> [f32; 3] {
    let dome = 0.62 + 0.42 * (1.0 - d * d) - 0.08 * (u + v);
    let rim = if d > 0.86 { 0.82 } else { 1.0 };
    let h = crate::world::noise::hash32(grain ^ ((u * 37.0) as i32 as u32).wrapping_mul(0x9e37_79b9) ^ ((v * 41.0) as i32 as u32).wrapping_mul(0x85eb_ca6b));
    let speck = 0.92 + 0.16 * crate::world::noise::unit(h);
    mul(col, dome * rim * speck)
}

/// Pebbles: forty-odd small rounded stones packed loosely, none on top of
/// another, crowded toward the middle so the patch has a ragged edge.
fn pebbles(img: &mut Img, r: &mut Rng, s: f32) {
    let cols = stones();
    let mut placed: Vec<([f32; 2], f32)> = Vec::new();
    for _ in 0..900 {
        if placed.len() >= 48 {
            break;
        }
        let rad = r.range(0.018, 0.045) * s;
        let c = in_disc(r, s, s * 0.46 - rad);
        let d = ((c[0] - s * 0.5).powi(2) + (c[1] - s * 0.5).powi(2)).sqrt() / (s * 0.46);
        if r.f() < d * d * 0.7 || placed.iter().any(|(p, q)| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() < q + rad + 1.5) {
            continue;
        }
        placed.push((c, rad));
    }
    for (c, rad) in placed {
        let col = pick(r, &cols);
        let squash = r.range(0.62, 1.0);
        let ang = r.range(0.0, PI);
        let grain = (r.f() * 1e6) as u32;
        // A dark gap round it, where it sits in the ground.
        blob(img, c, rad + 1.0, squash, ang, &[], |_, _, _| mul(col, 0.6));
        blob(img, c, rad, squash, ang, &[], |u, v, d| stone_shade(col, u, v, d, grain));
    }
}

/// Cobbles: five to seven fist- to head-sized stones, each a rounded,
/// slightly lumpy outline shaded as a dome, now and then with a spot of
/// lichen on its crown.
fn cobbles(img: &mut Img, r: &mut Rng, s: f32) {
    let cols = stones();
    let mut placed: Vec<([f32; 2], f32)> = Vec::new();
    for _ in 0..400 {
        if placed.len() >= 7 {
            break;
        }
        let rad = r.range(0.08, 0.15) * s;
        let c = in_disc(r, s, s * 0.47 - rad * 1.1);
        if placed.iter().any(|(p, q)| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() < (q + rad) * 0.92) {
            continue;
        }
        placed.push((c, rad));
    }
    for (c, rad) in placed {
        let col = pick(r, &cols);
        let squash = r.range(0.65, 0.95);
        let ang = r.range(0.0, PI);
        let wob = wobble(r, &[2.0, 3.0, 5.0], 0.06);
        let grain = (r.f() * 1e6) as u32;
        blob(img, c, rad + 1.8, squash, ang, &wob, |_, _, _| mul(col, 0.5));
        blob(img, c, rad, squash, ang, &wob, |u, v, d| stone_shade(col, u, v, d, grain));
        if r.f() < 0.35 {
            let lc = rgb(168, 176, 140);
            for _ in 0..5 {
                let p = [c[0] + r.range(-0.3, 0.3) * rad, c[1] + r.range(-0.3, 0.3) * rad * squash];
                dot(img, p, r.range(2.5, 4.5), mul(lc, r.range(0.8, 1.0)));
            }
        }
    }
}

/// Fallen sticks: a few lengths of bark-grey twig, some forked, with pale
/// wood showing at the broken ends, and short bits between them.
fn twigs(img: &mut Img, r: &mut Rng, s: f32) {
    let barks = [rgb(110, 92, 72), rgb(128, 108, 84), rgb(96, 80, 62), rgb(120, 106, 92)];
    let wood = rgb(176, 146, 104);
    let stick = |img: &mut Img, r: &mut Rng, a: [f32; 2], b: [f32; 2], w: f32, forks: usize| {
        let col = pick(r, &barks);
        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let bow = r.range(-0.08, 0.08) * len;
        let ctrl = [mid[0] - dy / len * bow, mid[1] + dx / len * bow];
        blade(img, a, ctrl, b, w + 3.0, w * 0.8 + 3.0, 0.3, 0.3, col);
        blade(img, a, ctrl, b, w, w * 0.8, 0.8, 0.9, col);
        // A paler line along the top of the bark.
        blade(img, [a[0] - dy / len * w * 0.2, a[1] + dx / len * w * 0.2], ctrl, [b[0] - dy / len * w * 0.2, b[1] + dx / len * w * 0.2], w * 0.3, w * 0.25, 1.15, 1.2, col);
        dot(img, b, w * 0.42, wood);
        for _ in 0..forks {
            let t = r.range(0.3, 0.75);
            let u = 1.0 - t;
            let p = [u * u * a[0] + 2.0 * u * t * ctrl[0] + t * t * b[0], u * u * a[1] + 2.0 * u * t * ctrl[1] + t * t * b[1]];
            let ang = dy.atan2(dx) + if r.f() < 0.5 { 1.0 } else { -1.0 } * r.range(0.4, 0.8);
            let fl = len * r.range(0.18, 0.32);
            let e = [p[0] + ang.cos() * fl, p[1] + ang.sin() * fl];
            let fw = w * 0.6;
            blade(img, p, p, e, fw + 3.0, fw * 0.8 + 3.0, 0.3, 0.3, col);
            blade(img, p, p, e, fw, fw * 0.75, 0.8, 0.9, col);
            dot(img, e, fw * 0.4, wood);
        }
    };
    let n = 2 + (r.f() * 2.0) as usize;
    for i in 0..n {
        let ang = r.range(0.0, PI) + i as f32 * 1.1;
        let len = r.range(0.55, 0.85) * s;
        let c = in_disc(r, s, s * 0.08);
        let a = [c[0] - ang.cos() * len * 0.5, c[1] - ang.sin() * len * 0.5];
        let b = [c[0] + ang.cos() * len * 0.5, c[1] + ang.sin() * len * 0.5];
        let w = r.range(0.022, 0.036) * s;
        let forks = if i == 0 { 2 } else { r.range(0.0, 1.99) as usize };
        stick(img, r, a, b, w, forks);
    }
    for _ in 0..5 {
        let c = in_disc(r, s, s * 0.36);
        let ang = r.range(0.0, TAU);
        let len = r.range(0.06, 0.14) * s;
        let a = [c[0] - ang.cos() * len * 0.5, c[1] - ang.sin() * len * 0.5];
        let b = [c[0] + ang.cos() * len * 0.5, c[1] + ang.sin() * len * 0.5];
        let w = r.range(0.012, 0.018) * s;
        stick(img, r, a, b, w, 0);
    }
}

/// Moss cushions from above: a few rounded mounds of fine stipple, dark at
/// the edges and paler on the crown, with a few red-brown spore stalks.
/// `glow`: the same, darker, set with specks of blue-green light (the
/// shader lights GLOW_MOSS itself, so it shows at night).
fn moss(img: &mut Img, r: &mut Rng, s: f32, glow: bool) {
    let greens = if glow {
        [rgb(26, 44, 22), rgb(36, 58, 30), rgb(44, 66, 34), rgb(30, 52, 36)]
    } else {
        [rgb(46, 70, 24), rgb(70, 98, 32), rgb(96, 118, 38), rgb(118, 128, 44)]
    };
    let mounds = 3 + (r.f() * 3.0) as usize;
    let mut centres = Vec::new();
    for _ in 0..mounds {
        let rad = r.range(0.11, 0.2) * s;
        let c = in_disc(r, s, s * 0.46 - rad);
        centres.push((c, rad));
        // The mound's shadowed body, then stipple over it.
        let wob = wobble(r, &[3.0, 5.0, 7.0], 0.07);
        blob(img, c, rad, 1.0, 0.0, &wob, |_, _, d| mul(greens[0], 0.75 + 0.2 * (1.0 - d)));
        let dots = (rad * rad / 9.0) as usize;
        for _ in 0..dots {
            let a = r.range(0.0, TAU);
            let d = r.f().sqrt();
            let p = [c[0] + a.cos() * d * rad * 0.92, c[1] + a.sin() * d * rad * 0.92];
            let col = greens[((1.0 - d) * 3.4 + r.range(0.0, 0.8)).min(3.0) as usize];
            dot(img, p, r.range(2.2, 3.6), mul(col, r.range(0.85, 1.1)));
        }
    }
    if glow {
        let lights = [rgb(120, 255, 200), rgb(90, 230, 255), rgb(170, 255, 170)];
        for (c, rad) in &centres {
            for _ in 0..(rad * rad / 70.0) as usize + 10 {
                let a = r.range(0.0, TAU);
                let d = r.f().sqrt() * rad * 0.85;
                dot(img, [c[0] + a.cos() * d, c[1] + a.sin() * d], r.range(2.2, 3.4), pick(r, &lights));
            }
        }
    } else {
        for _ in 0..14 {
            let (c, rad) = centres[(r.f() * centres.len() as f32) as usize % centres.len()];
            let p = [c[0] + r.range(-0.6, 0.6) * rad, c[1] + r.range(-0.6, 0.6) * rad];
            dot(img, p, 2.4, rgb(130, 66, 36));
        }
    }
}

/// Lichen on rock, from above: leafy rosettes in grey-green, pale mint,
/// orange and sulphur yellow, each paler at its growing rim and darker and
/// crowded with fruiting dots toward the middle, and crust specks between.
fn lichen(img: &mut Img, r: &mut Rng, s: f32) {
    let kinds = [rgb(150, 160, 130), rgb(176, 184, 152), rgb(188, 118, 48), rgb(178, 176, 72), rgb(150, 160, 130)];
    let n = 5 + (r.f() * 4.0) as usize;
    for _ in 0..n {
        let rad = r.range(0.05, 0.13) * s;
        let c = in_disc(r, s, s * 0.46 - rad);
        let col = pick(r, &kinds);
        let wob = wobble(r, &[7.0, 11.0, 4.0], 0.09);
        blob(img, c, rad + 1.5, 1.0, 0.0, &wob, |_, _, _| mul(col, 0.45));
        blob(img, c, rad, 1.0, 0.0, &wob, |_, _, d| {
            let lobe = 0.8 + 0.25 * d.powf(1.5);
            mul(col, lobe)
        });
        // Fruiting cups in the middle.
        for _ in 0..(rad / 6.0) as usize {
            let a = r.range(0.0, TAU);
            let d = r.f() * rad * 0.45;
            dot(img, [c[0] + a.cos() * d, c[1] + a.sin() * d], r.range(2.0, 3.2), mul(col, 0.6));
        }
    }
    for _ in 0..30 {
        let c = in_disc(r, s, s * 0.45);
        dot(img, c, r.range(2.0, 3.0), mul(pick(r, &kinds), 0.85));
    }
}

/// Small brown-capped mushrooms in a cluster, side on: pale stems, domed
/// caps with a dark band of gill under the rim. Shown 1.4 as wide as tall.
fn mushrooms(img: &mut Img, r: &mut Rng, s: f32) {
    const ASPECT: f32 = 1.4;
    let to = |x: f32, y: f32| [s * 0.5 + x * s / ASPECT, s * (1.0 - y)];
    let caps = [rgb(132, 82, 42), rgb(176, 136, 88), rgb(156, 104, 56), rgb(204, 186, 150)];
    let stem = rgb(214, 202, 176);
    let n = 3 + (r.f() * 3.0) as usize;
    let mut shrooms: Vec<(f32, f32, f32, f32)> = (0..n)
        .map(|i| {
            let x = (i as f32 / (n - 1) as f32 - 0.5) * 0.7 + r.range(-0.06, 0.06);
            let h = r.range(0.35, 0.82) * (1.0 - 0.6 * x.abs());
            let cw = r.range(0.2, 0.32) * (0.6 + 0.5 * h);
            (x, h, cw, r.range(-0.1, 0.1))
        })
        .collect();
    // Tallest at the back.
    shrooms.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    for (x, h, cw, lean) in shrooms {
        let col = pick(r, &caps);
        let top = (x + lean, h);
        let sw = cw * 0.28 * s / ASPECT;
        blade(img, to(x, -0.01), to(x + lean * 0.3, h * 0.5), to(top.0, top.1), sw, sw * 0.8, 0.7, 1.0, stem);
        // The cap: a dome over the stem's top, a band of gill under its rim.
        let (cx, cy) = (to(top.0, top.1)[0], to(top.0, top.1)[1]);
        let rx = cw * 0.5 * s / ASPECT;
        let ry = cw * 0.42 * s;
        paint(img, cx - rx - 2.0, cy - ry - 2.0, cx + rx + 2.0, cy + ry * 0.25 + 2.0, |px, py| {
            let u = (px - cx) / rx;
            let v = (cy - py) / ry;
            if v >= 0.0 {
                let d = (u * u + v * v).sqrt();
                let cov = ((1.0 - d) * rx.min(ry) + 0.5).clamp(0.0, 1.0);
                let sh = 0.62 + 0.5 * v.sqrt() - 0.12 * u;
                Some((cov, mul(col, sh)))
            } else if v > -0.2 {
                let cov = ((1.0 - u.abs()) * rx + 0.5).clamp(0.0, 1.0) * ((0.2 + v) * ry + 0.5).clamp(0.0, 1.0);
                Some((cov, rgb(90, 74, 60)))
            } else {
                None
            }
        });
    }
    darken_base(img, 0.4);
}

/// Clover from above: trefoil leaves, each leaflet with its pale chevron,
/// and two or three round white heads.
fn clover(img: &mut Img, r: &mut Rng, s: f32) {
    let greens = [rgb(58, 104, 34), rgb(74, 122, 44), rgb(50, 90, 30)];
    for _ in 0..34 {
        let c = in_disc(r, s, s * 0.42);
        let turn = r.range(0.0, TAU);
        let col = pick(r, &greens);
        let size = r.range(0.022, 0.03) * s;
        let sh = r.range(0.8, 1.05);
        for k in 0..3 {
            let a = turn + k as f32 * TAU / 3.0;
            let p = [c[0] + a.cos() * size * 0.95, c[1] + a.sin() * size * 0.95];
            blob(img, p, size + 1.5, 0.85, a, &[], |_, _, _| mul(col, 0.4));
            blob(img, p, size, 0.85, a, &[(2.0, 0.12, 0.0)], |u, v, _| {
                // The pale chevron across the leaflet.
                let chev = ((u + 0.15 - v.abs() * 0.9).abs() < 0.14) as u8 as f32;
                let c = mul(col, sh * (0.85 + 0.2 * (1.0 + u) * 0.5));
                [0, 1, 2].map(|i| c[i] + (0.32 - c[i]) * 0.5 * chev)
            });
        }
    }
    for _ in 0..2 + (r.f() * 2.0) as usize {
        let c = in_disc(r, s, s * 0.3);
        for _ in 0..22 {
            let a = r.range(0.0, TAU);
            let d = r.f().sqrt() * s * 0.034;
            let p = [c[0] + a.cos() * d, c[1] + a.sin() * d];
            let col = if d > s * 0.026 { rgb(214, 180, 186) } else { rgb(236, 232, 218) };
            dot(img, p, r.range(2.2, 3.0), mul(col, r.range(0.85, 1.0)));
        }
    }
}

/// A clump of rushes: many thin, stiff, round stems, nearly upright, dark
/// green, a few with a brown flower tuft sticking out near the top. Shown
/// 0.75 as wide as tall.
fn rushes(img: &mut Img, r: &mut Rng, s: f32) {
    const ASPECT: f32 = 0.75;
    let to = |x: f32, y: f32| [s * 0.5 + x * s / ASPECT, s * (1.0 - y)];
    let n = 34;
    for i in 0..n {
        let x0 = (r.f() + r.f() - 1.0) * 0.06;
        let out = x0 / 0.06;
        let h = r.range(0.55, 0.98) * (1.0 - 0.2 * out.abs());
        let tip = (x0 + out * 0.12 + r.range(-0.04, 0.04), h);
        let back = if i < n / 3 { 0.72 } else { 1.0 };
        let col = if r.f() < 0.5 { rgb(40, 74, 28) } else { rgb(66, 98, 40) };
        let sh = r.range(0.85, 1.05) * back;
        blade(img, to(x0, -0.01), to(x0 + (tip.0 - x0) * 0.3, h * 0.5), to(tip.0, tip.1), 4.2, 2.4, 0.55 * sh, sh, col);
        if r.f() < 0.25 {
            // The flower tuft, a little way down from the tip, off to one side.
            let t = r.range(0.72, 0.85);
            let p = (x0 + (tip.0 - x0) * t, h * t);
            let side = if r.f() < 0.5 { 1.0 } else { -1.0 };
            for _ in 0..5 {
                let e = (p.0 + side * r.range(0.02, 0.05), p.1 + r.range(-0.02, 0.04));
                blade(img, to(p.0, p.1), to((p.0 + e.0) * 0.5, (p.1 + e.1) * 0.5), to(e.0, e.1), 3.2, 2.2, 0.8, 1.0, rgb(116, 82, 44));
            }
        }
    }
    darken_base(img, 0.35);
}

/// A dry straw tuft: a fountain of pale, arching dead blades over a grey
/// base, with a few seed stalks above. Shown 1.3 as wide as tall.
fn straw(img: &mut Img, r: &mut Rng, s: f32) {
    const ASPECT: f32 = 1.3;
    let to = |x: f32, y: f32| [s * 0.5 + x * s / ASPECT, s * (1.0 - y)];
    let cols = [rgb(200, 176, 112), rgb(216, 196, 142), rgb(172, 142, 82), rgb(186, 170, 130)];
    let n = 52;
    for i in 0..n {
        let x0 = (r.f() + r.f() - 1.0) * 0.1;
        let out = (x0 / 0.1 + r.range(-0.5, 0.5)).clamp(-1.2, 1.2);
        let h = r.range(0.45, 0.85) * (1.0 - 0.35 * out.abs());
        let reach = out * r.range(0.25, 0.45);
        // Outer blades arch over and droop at the tip.
        let droop = out.abs() * r.range(0.1, 0.3);
        let tip = ((x0 + reach).clamp(-0.6, 0.6), (h - droop).max(0.05));
        let ctrl = (x0 + reach * 0.35, h * 0.95);
        let back = if i < n / 3 { 0.75 } else { 1.0 };
        let sh = r.range(0.82, 1.05) * back;
        blade(img, to(x0, -0.01), to(ctrl.0, ctrl.1), to(tip.0, tip.1), 4.4, 2.0, 0.5 * sh, sh, pick(r, &cols));
    }
    for _ in 0..4 {
        let x0 = r.range(-0.05, 0.05);
        let h = r.range(0.85, 0.98);
        let tip = (x0 + r.range(-0.15, 0.15), h);
        blade(img, to(x0, -0.01), to(x0, h * 0.5), to(tip.0, tip.1), 3.0, 2.2, 0.6, 1.0, rgb(196, 170, 112));
        for k in 0..5 {
            let t = 0.78 + 0.05 * k as f32;
            let p = to(x0 + (tip.0 - x0) * t, h * t);
            let side = if k % 2 == 0 { -0.5f32 } else { 0.5 };
            leaf(img, p, -FRAC_PI_2 + side, s * 0.045, 5.0, 1.0, rgb(214, 190, 128));
        }
    }
    darken_base(img, 0.3);
}

/// A thistle: a rosette of spiny grey-green leaves, a stem with a few
/// spiny leaves up it, and two or three heads, purple brushes on scaly
/// bulbs, one gone over to white down. Shown 0.7 as wide as tall.
fn thistle(img: &mut Img, r: &mut Rng, s: f32) {
    const ASPECT: f32 = 0.7;
    let to = |x: f32, y: f32| [s * 0.5 + x * s / ASPECT, s * (1.0 - y)];
    let green = rgb(92, 112, 72);
    let spiny = |img: &mut Img, r: &mut Rng, p: [f32; 2], ang: f32, len: f32, sh: f32| {
        leaf(img, p, ang, len, len * 0.42, sh, green);
        let (dx, dy) = (ang.cos(), ang.sin());
        for k in 1..6 {
            let t = k as f32 / 6.0;
            let q = [p[0] + dx * len * t, p[1] + dy * len * t];
            let half = len * 0.15 * (PI * t).sin();
            for side in [-1.0f32, 1.0] {
                let a = ang + side * r.range(0.9, 1.3);
                let e = [q[0] + a.cos() * (half + 6.0), q[1] + a.sin() * (half + 6.0)];
                blade(img, q, q, e, 3.0, 2.2, sh * 0.9, sh, rgb(118, 136, 92));
            }
        }
    };
    // The rosette.
    for k in 0..7 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let a = -FRAC_PI_2 + side * r.range(0.9, 1.4);
        let (p, len, sh) = (to(r.range(-0.03, 0.03), 0.02), s * r.range(0.2, 0.3), r.range(0.65, 0.85));
        spiny(img, r, p, a, len, sh);
    }
    let top = (r.range(-0.04, 0.04), r.range(0.7, 0.78));
    blade(img, to(0.0, 0.0), to(0.0, top.1 * 0.5), to(top.0, top.1), 6.0, 4.0, 0.6, 0.9, green);
    for k in 0..3 {
        let t = 0.3 + 0.18 * k as f32;
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let p = to(top.0 * t, top.1 * t);
        let a = -FRAC_PI_2 + side * r.range(0.7, 1.0);
        spiny(img, r, p, a, s * 0.13, 0.85);
    }
    let heads = 2 + (r.f() < 0.5) as usize;
    for k in 0..heads {
        let hx = if k == 0 { top.0 } else { top.0 + if k == 1 { -0.12 } else { 0.12 } };
        let hy = if k == 0 { top.1 } else { top.1 - r.range(0.06, 0.14) };
        if k > 0 {
            blade(img, to(top.0 * 0.85, top.1 * 0.82), to(hx * 0.6, hy - 0.02), to(hx, hy), 3.4, 3.0, 0.7, 0.9, green);
        }
        let c = to(hx, hy + 0.04);
        let rad = s * 0.055;
        // The scaly bulb.
        blob(img, c, rad + 1.5, 1.1, 0.0, &[], |_, _, _| mul(green, 0.45));
        blob(img, c, rad, 1.1, 0.0, &[], |u, v, _| {
            let scale = (((u * 3.0).round() - u * 3.0).abs() + ((v * 3.0).round() - v * 3.0).abs() < 0.35) as u8 as f32;
            mul(rgb(120, 130, 90), 0.85 + 0.2 * scale - 0.15 * v)
        });
        let gone = k == heads - 1 && heads == 3;
        let brush = if gone { rgb(232, 228, 216) } else { rgb(184, 64, 146) };
        for j in 0..14 {
            let a = -FRAC_PI_2 + (j as f32 / 13.0 - 0.5) * 1.6;
            let p = [c[0], c[1] - rad * 0.7];
            let e = [p[0] + a.cos() * rad * 1.2, p[1] + a.sin() * rad * 1.3];
            blade(img, p, p, e, 3.4, 2.6, 0.85, 1.05, brush);
        }
    }
    darken_base(img, 0.3);
}

/// Shells on a beach, from above: cockles with ribs fanning from the
/// hinge, a dark mussel, a little spiralled whelk, and broken bits.
fn shells(img: &mut Img, r: &mut Rng, s: f32) {
    let pale = [rgb(228, 218, 198), rgb(222, 194, 178), rgb(204, 174, 134), rgb(236, 230, 218)];
    let mut spots: Vec<([f32; 2], f32)> = Vec::new();
    for _ in 0..300 {
        if spots.len() >= 8 {
            break;
        }
        let rad = r.range(0.05, 0.085) * s;
        let c = in_disc(r, s, s * 0.46 - rad);
        if spots.iter().any(|(p, q)| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() < (q + rad) * 0.9) {
            continue;
        }
        spots.push((c, rad));
    }
    for (i, (c, rad)) in spots.into_iter().enumerate() {
        let ang = r.range(0.0, TAU);
        match i % 4 {
            0 | 2 => {
                // A cockle: a rounded fan, ribbed, banded, the hinge darker.
                let col = pick(r, &pale);
                let ribs = r.range(14.0, 20.0);
                blob(img, c, rad + 1.8, 0.9, ang, &[], |_, _, _| mul(col, 0.4));
                blob(img, c, rad, 0.9, ang, &[(1.0, 0.08, 0.0)], |u, v, d| {
                    let th = v.atan2(u + 1.1);
                    let rib = 0.88 + 0.12 * (th * ribs).sin().abs();
                    let band = 0.94 + 0.06 * (d * 9.0).sin();
                    let hinge = 1.0 - 0.3 * (1.0 - ((u + 1.0) * 1.5).min(1.0));
                    mul(col, rib * band * hinge)
                });
            }
            1 => {
                // A mussel: a dark blue-black teardrop with a sheen.
                blob(img, c, rad * 1.1 + 1.5, 0.48, ang, &[(1.0, 0.15, 0.0)], |_, _, _| rgb(20, 22, 28));
                blob(img, c, rad * 1.1, 0.48, ang, &[(1.0, 0.15, 0.0)], |u, v, _| {
                    let sheen = (1.0 - (v + 0.25).abs() * 3.0).clamp(0.0, 1.0);
                    let base = rgb(40, 44, 60);
                    let hi = rgb(110, 118, 140);
                    let k = sheen * 0.6 * (1.0 - u.abs());
                    [0, 1, 2].map(|i| base[i] + (hi[i] - base[i]) * k)
                });
            }
            _ => {
                // A small whelk: a cone of whorls, pale at the mouth.
                let col = rgb(158, 128, 96);
                let dir = [ang.cos(), ang.sin()];
                for k in 0..4 {
                    let t = k as f32 / 4.0;
                    let p = [c[0] + dir[0] * rad * (t - 0.4) * 1.3, c[1] + dir[1] * rad * (t - 0.4) * 1.3];
                    let rr = rad * (0.55 - 0.11 * k as f32);
                    dot(img, p, rr + 1.5, mul(col, 0.4));
                    dot(img, p, rr, mul(col, 0.85 + 0.08 * k as f32));
                }
                dot(img, [c[0] - dir[0] * rad * 0.55, c[1] - dir[1] * rad * 0.55], rad * 0.25, rgb(232, 212, 190));
            }
        }
    }
    for _ in 0..12 {
        let c = in_disc(r, s, s * 0.44);
        let col = pick(r, &pale);
        let rad = r.range(2.5, 5.0);
        let ang = r.range(0.0, PI);
        blob(img, c, rad, 0.6, ang, &[], |_, _, _| mul(col, r_shade(c)));
    }
}

fn r_shade(c: [f32; 2]) -> f32 {
    0.75 + 0.2 * ((c[0] * 0.37 + c[1] * 0.71).sin() * 0.5 + 0.5)
}

/// Wrack at the strand line: branching bladderwrack with its paired
/// floats, a kelp strap, dark threads of eelgrass and bleached bits, lying
/// in a band across the card.
fn wrack(img: &mut Img, r: &mut Rng, s: f32) {
    let browns = [rgb(70, 60, 26), rgb(92, 78, 34), rgb(58, 48, 22)];
    // Eelgrass threads first, under the rest.
    for _ in 0..10 {
        let y = s * 0.5 + r.range(-0.16, 0.16) * s;
        let x0 = s * r.range(0.08, 0.35);
        let x1 = s * r.range(0.6, 0.92);
        let a = [x0, y + r.range(-0.05, 0.05) * s];
        let b = [x1, y + r.range(-0.05, 0.05) * s];
        let ctrl = [(x0 + x1) * 0.5, y + r.range(-0.08, 0.08) * s];
        blade(img, a, ctrl, b, 3.6, 3.0, 0.8, 1.0, if r.f() < 0.7 { rgb(32, 38, 22) } else { rgb(150, 132, 96) });
    }
    // A kelp strap, wavy and wide.
    {
        let y = s * 0.5 + r.range(-0.08, 0.08) * s;
        let a = [s * 0.12, y + r.range(-0.06, 0.06) * s];
        let b = [s * 0.86, y + r.range(-0.06, 0.06) * s];
        let ctrl = [s * 0.5, y + r.range(-0.12, 0.12) * s];
        blade(img, a, ctrl, b, s * 0.05 + 3.0, s * 0.035 + 3.0, 0.4, 0.4, rgb(46, 38, 18));
        blade(img, a, ctrl, b, s * 0.05, s * 0.035, 0.85, 1.0, rgb(78, 62, 26));
    }
    // Bladderwrack fronds, forking twice, floats in pairs below each fork.
    let fronds = 3 + (r.f() * 2.0) as usize;
    for _ in 0..fronds {
        let col = pick(r, &browns);
        let start = [s * r.range(0.2, 0.8), s * 0.5 + r.range(-0.15, 0.15) * s];
        let mut tips = vec![(start, r.range(0.0, TAU), s * 0.16)];
        for _gen in 0..3 {
            let mut next = Vec::new();
            for (p, ang, len) in tips {
                let e = [p[0] + ang.cos() * len, p[1] + ang.sin() * len];
                blade(img, p, [(p[0] + e[0]) * 0.5, (p[1] + e[1]) * 0.5], e, 7.0, 6.0, 0.85, 1.0, col);
                // A pair of floats just short of the fork.
                let f = [p[0] + ang.cos() * len * 0.75, p[1] + ang.sin() * len * 0.75];
                for side in [-1.0f32, 1.0] {
                    let q = [f[0] - ang.sin() * side * 4.5, f[1] + ang.cos() * side * 4.5];
                    dot(img, q, 4.2, mul(rgb(116, 100, 44), r.range(0.85, 1.05)));
                }
                for side in [-1.0f32, 1.0] {
                    next.push((e, ang + side * r.range(0.3, 0.6), len * 0.72));
                }
            }
            tips = next;
        }
    }
    // Bleached scraps.
    for _ in 0..8 {
        let c = [s * r.range(0.15, 0.85), s * 0.5 + r.range(-0.2, 0.2) * s];
        dot(img, c, r.range(2.4, 4.0), mul(rgb(190, 176, 140), r.range(0.8, 1.0)));
    }
    // Nothing past the inscribed circle: a strand line seen turned every way.
    let n = (img.len() as f32).sqrt() as usize;
    for y in 0..n {
        for x in 0..n {
            let d = ((x as f32 + 0.5 - s * 0.5).powi(2) + (y as f32 + 0.5 - s * 0.5).powi(2)).sqrt();
            if d > s * 0.49 {
                img[y * n + x][3] = 0.0;
            }
        }
    }
}

/// Small succulent rosettes from the side: fat pointed leaves fanned up
/// and out, blue-green with red tips, two or three rosettes of different
/// sizes. Shown 1.6 as wide as tall.
fn succulents(img: &mut Img, r: &mut Rng, s: f32) {
    const ASPECT: f32 = 1.6;
    let to = |x: f32, y: f32| [s * 0.5 + x * s / ASPECT, s * (1.0 - y)];
    let n = 2 + (r.f() < 0.5) as usize;
    for k in 0..n {
        let x0 = (if n == 2 { [-0.2, 0.22][k] } else { [-0.42, 0.0, 0.4][k] }) + r.range(-0.05, 0.05);
        let size = if k == 1 || (n == 2 && k == 0) { r.range(0.75, 0.95) } else { r.range(0.45, 0.65) };
        let leaves = 11;
        let col = if r.f() < 0.6 { rgb(104, 140, 112) } else { rgb(126, 150, 98) };
        // Outer leaves first (lowest, spread widest), the heart last.
        for j in 0..leaves {
            let t = j as f32 / (leaves - 1) as f32;
            let spread = (1.0 - t) * 1.35 + 0.08;
            let side = if j % 2 == 0 { -1.0 } else { 1.0 };
            let a = -FRAC_PI_2 + side * spread * r.range(0.85, 1.0);
            let len = s * size * (0.34 + 0.22 * t) / ASPECT.sqrt();
            let p = to(x0, 0.03);
            // Stretch the leaf back into the card's squeezed frame.
            let dir = [a.cos() / ASPECT, a.sin()];
            let dl = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
            let a2 = dir[1].atan2(dir[0]);
            let l2 = len * dl;
            let sh = 0.7 + 0.35 * t;
            leaf(img, p, a2, l2, (len * 0.42 / ASPECT).max(8.0), sh, col);
            let tip = [p[0] + a2.cos() * l2 * 0.8, p[1] + a2.sin() * l2 * 0.8];
            leaf(img, tip, a2, l2 * 0.2, (len * 0.16 / ASPECT).max(4.0), sh, rgb(158, 70, 60));
        }
    }
    darken_base(img, 0.35);
}

/// Horsetail: jointed upright green stems with a dark band at each node
/// and a whorl of thin branches there, longest low down, so each stem is a
/// narrow bottle-brush. Shown 0.6 as wide as tall.
fn horsetail(img: &mut Img, r: &mut Rng, s: f32) {
    const ASPECT: f32 = 0.6;
    let to = |x: f32, y: f32| [s * 0.5 + x * s / ASPECT, s * (1.0 - y)];
    let stems = 7;
    for i in 0..stems {
        let x0 = (i as f32 / (stems - 1) as f32 - 0.5) * 0.3 + r.range(-0.03, 0.03);
        let h = r.range(0.6, 0.98);
        let lean = x0 * 0.25 + r.range(-0.03, 0.03);
        let back = if i % 2 == 0 { 0.8 } else { 1.0 };
        let col = mul(rgb(74, 112, 42), back * r.range(0.9, 1.05));
        let at = |t: f32| (x0 + lean * t * t, h * t);
        let nodes = 10;
        for k in 1..nodes {
            let t = k as f32 / nodes as f32;
            let p = at(t);
            let bl = 0.13 * (1.0 - t).powf(0.8);
            for side in [-1.0f32, 1.0] {
                for j in 0..2 {
                    let rise = 0.1 + 0.08 * j as f32;
                    let e = (p.0 + side * bl * (0.8 + 0.3 * j as f32), p.1 + bl * rise * 3.0);
                    blade(img, to(p.0, p.1), to((p.0 + e.0) * 0.5, p.1 + bl * rise), to(e.0, e.1), 2.6, 2.0, 0.85, 1.0, mul(col, 1.1));
                }
            }
        }
        let (a, m, b) = (at(0.0), at(0.5), at(1.0));
        blade(img, to(a.0, -0.01), to(m.0, m.1), to(b.0, b.1), 5.0, 2.6, 0.6, 1.0, col);
        for k in 1..nodes {
            let p = at(k as f32 / nodes as f32);
            let q = to(p.0, p.1);
            blade(img, [q[0] - 3.0, q[1]], [q[0], q[1]], [q[0] + 3.0, q[1]], 2.4, 2.4, 1.0, 1.0, rgb(40, 44, 24));
        }
    }
    darken_base(img, 0.3);
}

/// Broken sky-glass from above: a dozen-odd angular shards, dark smoky
/// violet with pale lilac and teal glints, each a sharp three- to five-sided
/// splinter lit brighter along the facet that faces the sky, a white glint
/// on one edge, and a scatter of grit-sized chips between them.
fn glass_shards(img: &mut Img, r: &mut Rng, s: f32) {
    let bodies = [rgb(52, 44, 78), rgb(70, 58, 104), rgb(40, 50, 70), rgb(88, 74, 128), rgb(46, 80, 92)];
    let glints = [rgb(206, 190, 246), rgb(170, 232, 236), rgb(232, 224, 250)];
    let mut placed: Vec<([f32; 2], f32)> = Vec::new();
    for _ in 0..400 {
        if placed.len() >= 14 {
            break;
        }
        let rad = r.range(0.04, 0.1) * s;
        let c = in_disc(r, s, s * 0.46 - rad);
        if placed.iter().any(|(p, q)| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() < (q + rad) * 0.75) {
            continue;
        }
        placed.push((c, rad));
    }
    for (c, rad) in placed {
        // A splinter: corners at uneven turns round the middle, one of them
        // drawn out into a point.
        let sides = 3 + (r.f() * 3.0) as usize;
        let ang = r.range(0.0, TAU);
        let point = (r.f() * sides as f32) as usize % sides;
        let mut pts: Vec<[f32; 2]> = (0..sides)
            .map(|k| {
                let a = ang + TAU * (k as f32 + r.range(-0.25, 0.25)) / sides as f32;
                let d = rad * if k == point { r.range(1.3, 1.8) } else { r.range(0.45, 0.85) };
                [c[0] + a.cos() * d, c[1] + a.sin() * d * r.range(0.6, 1.0)]
            })
            .collect();
        // Counter-clockwise, so every edge's inside is on its left.
        let area: f32 = (0..sides).map(|k| {
            let (a, b) = (pts[k], pts[(k + 1) % sides]);
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        if area < 0.0 {
            pts.reverse();
        }
        let body = pick(r, &bodies);
        let glint = pick(r, &glints);
        let lit = r.range(0.0, TAU);
        let (lx, ly) = (lit.cos(), lit.sin());
        let edge = (r.f() * sides as f32) as usize % sides;
        // Signed distance inside the polygon (positive inside), and the
        // distance to the glinting edge.
        let inside = |x: f32, y: f32, grow: f32| -> (f32, f32) {
            let mut m = f32::MAX;
            let mut g = f32::MAX;
            for k in 0..pts.len() {
                let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
                let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
                let len = (ex * ex + ey * ey).sqrt().max(1e-3);
                let d = (ex * (y - a[1]) - ey * (x - a[0])) / len + grow;
                m = m.min(d);
                if k == edge {
                    g = d;
                }
            }
            (m, g)
        };
        let e = rad * 1.9 + 3.0;
        // A dark rim where it sits in the ground, then the glass.
        paint(img, c[0] - e, c[1] - e, c[0] + e, c[1] + e, |x, y| {
            let (d, _) = inside(x, y, 1.4);
            (d > -0.5).then(|| ((d + 0.5).min(1.0), mul(body, 0.35)))
        });
        paint(img, c[0] - e, c[1] - e, c[0] + e, c[1] + e, |x, y| {
            let (d, g) = inside(x, y, 0.0);
            if d <= -0.5 {
                return None;
            }
            // The facet tilts toward `lit`: brighter on that side.
            let t = (((x - c[0]) * lx + (y - c[1]) * ly) / rad).clamp(-1.0, 1.0);
            let mut col = mul(body, 0.8 + 0.55 * t);
            // Glass shows the sky through it near its thin edges.
            let thin = (1.0 - d / (rad * 0.35)).clamp(0.0, 1.0) * 0.35;
            col = [0, 1, 2].map(|i| col[i] + (glint[i] - col[i]) * thin);
            if g < 2.2 {
                let k = 1.0 - g / 2.2;
                col = [0, 1, 2].map(|i| col[i] + (1.0 - col[i]) * k * 0.85);
            }
            Some(((d + 0.5).min(1.0), col))
        });
    }
    // Chips between the shards.
    for _ in 0..30 {
        let c = in_disc(r, s, s * 0.45);
        let col = if r.f() < 0.4 { pick(r, &glints) } else { mul(pick(r, &bodies), 1.2) };
        let ang = r.range(0.0, PI);
        blob(img, c, r.range(1.6, 3.2), 0.55, ang, &[], |_, _, _| col);
    }
}
