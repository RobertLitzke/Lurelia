//! A top-down map of a chronicle world for authors: biomes in their map colours
//! with hill shading, rivers and old beds, streets, the roofs of buildings and
//! structures, walkways, buried items and the spawn point. `--map out.png`
//! writes it.

use crate::world::fields::Water;
use crate::world::material::Mat;
use super::fields::World;
use super::gen::VPM;
use super::{matlib, shape};
use glam::Vec2;

/// A built structure narrower than this many pixels is drawn as a dot: its
/// own shape would be a speck.
const DOT_PX: f32 = 3.0;
/// The smallest natural feature (a rock, an arch) drawn by its shape, metres.
const NATURAL_M: f32 = 12.0;

/// The map's colour for every material this world uses: its calm texture from
/// above, weighted toward the base.
fn material_colours(w: &World) -> Vec<[f32; 3]> {
    let mut own: Vec<Option<[f32; 3]>> = vec![None; crate::world::material::IDS];
    for m in w.lib.materials.iter().filter(|m| m.id != 0) {
        let r = m.top.as_ref().unwrap_or(&m.texture);
        let (base, alt) = match &r.calm {
            Some(c) => (c.base, c.alt.or(r.alt)),
            None => (r.base, r.alt),
        };
        let alt = alt.unwrap_or(base);
        own[m.id as usize] = Some([0, 1, 2].map(|k| base[k] * 0.7 + alt[k] * 0.3));
    }
    // A wood's grain copies have ids of their own; the engine's built-in
    // materials have no recipe, and are drawn a plain weathered brown.
    (0..crate::world::material::IDS).map(|m| own[m].or(own[matlib::base(m as crate::world::material::Mat) as usize]).unwrap_or([140.0, 130.0, 115.0])).collect()
}

/// Paint something standing on the land over the box `lo`..`hi` (metres).
/// `top` gives its highest point over a spot and the colour there, None where
/// it isn't. Four samples a pixel soften its edges, its slopes are shaded as
/// the land's are, and its outline is darkened so it reads against the ground.
/// What lies under the sea is seen through the water.
fn roof(img: &mut [u8], px: usize, scale: f32, sea: f32, lo: Vec2, hi: Vec2, top: impl Fn(Vec2) -> Option<(f32, [f32; 3])>) {
    let span = |a: f32, b: f32| (a / scale).floor().max(0.0) as usize..((b / scale).ceil().max(0.0) as usize).min(px);
    for y in span(lo.y, hi.y) {
        for x in span(lo.x, hi.x) {
            let (mut n, mut sum) = (0.0f32, [0.0f32; 3]);
            for (dx, dz) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let p = Vec2::new((x as f32 + dx) * scale, (y as f32 + dz) * scale);
                let Some((h, c)) = top(p) else { continue };
                let (east, south) = (top(p + Vec2::new(scale, 0.0)), top(p + Vec2::new(0.0, scale)));
                let (west, north) = (top(p - Vec2::new(scale, 0.0)), top(p - Vec2::new(0.0, scale)));
                let edge = east.is_none() || south.is_none() || west.is_none() || north.is_none();
                let fall = |q: Option<(f32, [f32; 3])>| q.map_or(0.0, |(hq, _)| h - hq);
                let mut k = (1.0 + (fall(east) + fall(south)) * 0.35 / scale.max(0.5)).clamp(0.7, 1.25);
                if edge {
                    k *= 0.72;
                }
                let through = ((sea - h) / 4.0).clamp(0.0, 0.9);
                n += 1.0 - through;
                for j in 0..3 {
                    sum[j] += c[j] * k * (1.0 - through);
                }
            }
            if n > 0.0 {
                let at = (y * px + x) * 4;
                for j in 0..3 {
                    img[at + j] = (img[at + j] as f32 * (1.0 - n / 4.0) + sum[j] / 4.0).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// A straight deck `half` m either side of `a`..`b` at their heights.
fn deck(a: glam::Vec3, b: glam::Vec3, half: f32, c: [f32; 3]) -> (Vec2, Vec2, impl Fn(Vec2) -> Option<(f32, [f32; 3])>) {
    let (a2, b2) = (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z));
    let top = move |p| {
        let (d, t) = super::chronicle::geom::seg_dist(a2, b2, p);
        (d <= half).then(|| (a.y + (b.y - a.y) * t, c))
    };
    (a2.min(b2) - Vec2::splat(half), a2.max(b2) + Vec2::splat(half), top)
}

pub fn write(w: &World, path: &std::path::Path, px: usize) -> std::io::Result<()> {
    crate::util::save_png(path, px as u32, px as u32, &image(w, px))
}

/// The map as RGBA rows, `px` across and down.
pub fn image(w: &World, px: usize) -> Vec<u8> {
    let f = &w.f;
    let scale = f.size / px as f32;
    let mut img = vec![0u8; px * px * 4];
    let mats = material_colours(w);
    for y in 0..px {
        for x in 0..px {
            let (wx, wz) = ((x as f32 + 0.5) * scale, (y as f32 + 0.5) * scale);
            let i = f.idx(wx, wz);
            let h = f.h[i];
            let hx = f.height(wx + scale, wz);
            let hz = f.height(wx, wz + scale);
            let shade = (1.0 + ((h - hx) + (h - hz)) * 0.5 / scale.max(0.5)).clamp(0.55, 1.35);
            let b = &w.lib.biomes[f.biome[i] as usize];
            let mut c = b.map_color.unwrap_or([128.0, 128.0, 128.0]);
            if h < f.sea {
                let d = ((f.sea - h) / 12.0).min(1.0);
                c = [40.0 + 50.0 * (1.0 - d), 90.0 + 60.0 * (1.0 - d), 140.0 + 40.0 * (1.0 - d)];
                // A biome that colours its water (a swamp, a stained reef).
                if let Some(t) = b.water {
                    c = [0, 1, 2].map(|k| c[k] * 0.25 + (t.shallow[k] * (1.0 - d) + t.deep[k] * d) * 0.75);
                }
            }
            match f.water[i] {
                Water::Open => c = [70.0, 130.0, 190.0],
                Water::Bed => c = [170.0, 150.0, 120.0],
                _ => {}
            }
            if f.water[i] == Water::None && f.surface[i] != 0 && f.occupied[i] && h > f.sea {
                c = [200.0, 180.0, 140.0];
            }
            let street = if h > f.sea { w.city.street_at(wx, wz) } else { 0 };
            if street != 0 {
                c = mats[street as usize];
            }
            // Strangeness tints toward violet.
            // (A loaded world has let its strangeness go: `drop_build_only`.)
            let s = f.strange.get(i).copied().unwrap_or(0.0) * 0.35;
            c = [c[0] + (190.0 - c[0]) * s, c[1] + (150.0 - c[1]) * s, c[2] + (230.0 - c[2]) * s];
            let k = (y * px + x) * 4;
            for j in 0..3 {
                img[k + j] = (c[j] * if h < f.sea { 1.0 } else { shade }).clamp(0.0, 255.0) as u8;
            }
            img[k + 3] = 255;
        }
    }
    let dot = |img: &mut [u8], p: Vec2, r: i32, c: [u8; 3]| {
        let (cx, cy) = ((p.x / scale) as i32, (p.y / scale) as i32);
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (cx + dx, cy + dy);
                if x >= 0 && y >= 0 && (x as usize) < px && (y as usize) < px && dx * dx + dy * dy <= r * r {
                    let k = (y as usize * px + x as usize) * 4;
                    img[k..k + 3].copy_from_slice(&c);
                }
            }
        }
    };
    for t in w.trees.iter().step_by(3) {
        dot(&mut img, Vec2::new(t.pos.x, t.pos.z), 0, [30, 70, 35]);
    }
    // Bridges and walkways, then the roofs over them. Lines graded into the
    // land are in its surface already; a deck thinner than a pixel is drawn
    // one wide.
    for d in &w.city.decks {
        let (lo, hi, top) = deck(d.a, d.b, d.half_w.max(scale * 0.5), mats[w.city.deck_top as usize]);
        roof(&mut img, px, scale, f.sea, lo, hi, top);
    }
    for s in w.ribbons.segs.iter().filter(|s| s.decked) {
        let kit = &w.ribbons.kits[s.kit as usize];
        let (lo, hi, top) = deck(s.a, s.b, kit.half.max(scale * 0.5), mats[if kit.deck_mat != 0 { kit.deck_mat } else { kit.mat } as usize]);
        roof(&mut img, px, scale, f.sea, lo, hi, top);
    }
    // The houses of towns and imported cities, which are not in `placed`.
    for b in &w.city.buildings {
        let size = b.hi - b.lo;
        if size.max_element() < DOT_PX * scale {
            dot(&mut img, (b.lo + b.hi) * 0.5, 1, mats[b.roof_mat as usize].map(|v| v as u8));
            continue;
        }
        roof(&mut img, px, scale, f.sea, b.lo, b.hi, |p| b.top_at(p).map(|h| (h, mats[b.roof_mat as usize])));
    }
    for (k, p) in w.placed.iter().enumerate() {
        let sh = &w.shapes[p.shape];
        let (x0, z0, x1, z1) = p.footprint(&w.shapes);
        let (lo, hi) = (Vec2::new(x0 as f32, z0 as f32) / VPM, Vec2::new(x1 as f32, z1 as f32) / VPM);
        let natural = !w.lib.structures[p.def].decays;
        let size = (hi - lo).max_element();
        if size < DOT_PX * scale || (natural && size < NATURAL_M) {
            dot(&mut img, (lo + hi) * 0.5, if natural { 0 } else { 2 }, if natural { [120, 120, 120] } else { [150, 40, 30] });
            continue;
        }
        // The highest voxel still standing in each column, once per column.
        let (nx, nz) = ((x1 - x0) as usize, (z1 - z0) as usize);
        let mut cols: Vec<Option<(f32, Mat)>> = vec![None; nx * nz];
        for rz in 0..nz {
            for rx in 0..nx {
                let (lx, lz) = shape::unrotate(rx as i32, rz as i32, sh.size, p.rot);
                cols[rz * nx + rx] = (0..sh.top).rev().find_map(|y| {
                    let (m, _) = sh.get(lx, y, lz);
                    (m != 0 && m != shape::CARVE && super::gen::still_standing(w, k, lx, y, lz)).then(|| ((p.origin[1] + y + 1) as f32 / VPM, m))
                });
            }
        }
        roof(&mut img, px, scale, f.sea, lo, hi, |q| {
            let (cx, cz) = ((q.x * VPM).floor() as i32 - x0, (q.y * VPM).floor() as i32 - z0);
            if cx < 0 || cz < 0 || cx as usize >= nx || cz as usize >= nz {
                return None;
            }
            cols[cz as usize * nx + cx as usize].map(|(h, m)| (h, mats[m as usize]))
        });
    }
    // Bones in ivory, the tall ones brighter, over the roofs they arch above.
    for b in w.bones.list.iter().filter(|b| !b.carve) {
        let n = ((b.b - b.a).length() / scale).ceil().max(1.0) as usize;
        for k in 0..=n {
            let q = b.a + (b.b - b.a) * (k as f32 / n as f32);
            let tall = (q.y - f.height(q.x, q.z)).clamp(0.0, 60.0) / 60.0;
            let c = (200.0 + 55.0 * tall) as u8;
            dot(&mut img, Vec2::new(q.x, q.z), ((b.ra.max(b.rb) / scale) as i32).min(3), [c, c, (c as f32 * 0.9) as u8]);
        }
    }
    for it in &w.items {
        dot(&mut img, Vec2::new(it.pos.x, it.pos.z), 1, [120, 255, 255]);
    }
    dot(&mut img, Vec2::new(w.spawn.x, w.spawn.z), 4, [255, 255, 0]);
    img
}
