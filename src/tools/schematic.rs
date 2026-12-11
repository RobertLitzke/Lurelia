//! `--schematic`: a plan of an arena for its menu card, written to
//! `<world>/schematic.png` (worldmenu.rs shows it through thumbs.rs).
//!
//! The arena is loaded the way a headless match loads it (tourney::open),
//! then every half metre across it the lowest floor a body can stand on is
//! found: solid underfoot and 1.75 m of air over it. The plan shades the
//! floors by height, draws a line wherever two floors next to each other
//! differ by a metre or more (a wall, a ledge, a drop), tints the floor
//! where there is another level over it, and marks the spawns, the pickups
//! and the flags on top. North is up.

use crate::cli::Args;
use crate::world::store::Cell;
use std::path::PathBuf;

/// The picture's size: 16:9, twice a thumbnail cell, so it shrinks cleanly.
const W: usize = 768;
const H: usize = 432;
/// Metres between the columns looked at.
const STEP: f32 = 0.5;
/// Voxels of air over a floor for a body to stand on it.
const HEADROOM: i32 = 7;
/// Metres from the nearest nav node past which a floor is outside the play
/// area.
const REACH: f32 = 14.0;

const BACK: [f32; 3] = [26.0, 14.0, 24.0];
const LOW: [f32; 3] = [70.0, 44.0, 66.0];
const HIGH: [f32; 3] = [218.0, 172.0, 152.0];
const LINE: [f32; 3] = [255.0, 236.0, 228.0];
const UPPER: [f32; 3] = [255.0, 173.0, 116.0];
const WATER: [f32; 3] = [70.0, 120.0, 170.0];

/// One column of the plan.
#[derive(Clone, Copy, Default)]
struct Spot {
    /// The lowest floor's height in voxels, if there is one.
    floor: Option<i32>,
    /// Another floor over it.
    upper: bool,
    /// Far from anywhere the bots walk: the shell round the map, faded.
    outside: bool,
    water: bool,
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub fn run(args: &Args) -> i32 {
    let field = match crate::tools::tourney::open(args) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("schematic: {e}");
            return 1;
        }
    };
    let store = &field.store;
    let rules = &field.rules;
    let vox = crate::world::gen::VOXEL;
    let size = field.land.def.size_m;
    let [x0, z0, x1, z1] = crate::stream::arena_box(&rules.nav).unwrap_or([0.0, 0.0, size, size]);
    let (nx, nz) = (((x1 - x0) / STEP).ceil() as usize, ((z1 - z0) / STEP).ceil() as usize);
    let top = store.height_vox;
    // Each column, from the top down: a run of HEADROOM open voxels ending
    // on a solid one is a floor; the last found is the lowest.
    let mut spots = vec![Spot::default(); nx * nz];
    for j in 0..nz {
        for i in 0..nx {
            let (vx, vz) = (((x0 + i as f32 * STEP) / vox).floor() as i32, ((z0 + j as f32 * STEP) / vox).floor() as i32);
            let mut open = HEADROOM;
            let mut floors = 0;
            let mut s = Spot::default();
            for y in (0..top).rev() {
                match store.cell(vx, y, vz) {
                    Cell::Open | Cell::Passable => open += 1,
                    Cell::Water => {
                        if open >= HEADROOM && s.floor.is_none() {
                            s.water = true;
                        }
                        open = 0;
                    }
                    _ => {
                        if open >= HEADROOM {
                            floors += 1;
                            s.floor = Some(y + 1);
                        }
                        open = 0;
                    }
                }
            }
            s.upper = floors > 1;
            let (mx, mz) = (x0 + i as f32 * STEP, z0 + j as f32 * STEP);
            s.outside = !rules.nav.nodes.is_empty() && rules.nav.nodes.iter().all(|n| (n.at[0] - mx).powi(2) + (n.at[1] - mz).powi(2) > REACH * REACH);
            spots[j * nx + i] = s;
        }
    }
    // The floors' bounds and heights, for the fit and the shading.
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    let (mut bi0, mut bj0, mut bi1, mut bj1) = (usize::MAX, usize::MAX, 0, 0);
    for j in 0..nz {
        for i in 0..nx {
            if let Some(f) = spots[j * nx + i].floor {
                lo = lo.min(f);
                hi = hi.max(f);
                (bi0, bj0, bi1, bj1) = (bi0.min(i), bj0.min(j), bi1.max(i), bj1.max(j));
            }
        }
    }
    if lo > hi {
        eprintln!("schematic: no floor found in the arena");
        return 1;
    }
    // Fit the floors into the picture with a margin, north up.
    let margin = 26.0;
    let (cw, ch) = ((bi1 - bi0 + 1) as f32, (bj1 - bj0 + 1) as f32);
    let k = ((W as f32 - 2.0 * margin) / cw).min((H as f32 - 2.0 * margin) / ch);
    let ox = (W as f32 - cw * k) * 0.5 - bi0 as f32 * k;
    let oz = (H as f32 - ch * k) * 0.5 - bj0 as f32 * k;
    let at = |px: usize, py: usize| -> Option<Spot> {
        let i = ((px as f32 + 0.5 - ox) / k).floor();
        let j = ((py as f32 + 0.5 - oz) / k).floor();
        (i >= 0.0 && j >= 0.0 && (i as usize) < nx && (j as usize) < nz).then(|| spots[j as usize * nx + i as usize])
    };
    let span = (hi - lo).max(1) as f32;
    let mut img = vec![0u8; W * H * 4];
    let mut put = |px: usize, py: usize, c: [f32; 3]| {
        let o = (py * W + px) * 4;
        img[o] = c[0].clamp(0.0, 255.0) as u8;
        img[o + 1] = c[1].clamp(0.0, 255.0) as u8;
        img[o + 2] = c[2].clamp(0.0, 255.0) as u8;
        img[o + 3] = 255;
    };
    let wall = 4; // voxels: a metre
    for py in 0..H {
        for px in 0..W {
            let s = at(px, py).unwrap_or_default();
            let mut c = match (s.floor, s.water) {
                (Some(f), _) => mix(LOW, HIGH, (f - lo) as f32 / span),
                (None, true) => WATER,
                _ => BACK,
            };
            if s.upper {
                c = mix(c, UPPER, 0.3);
            }
            // A line where this floor and the one right or below differ.
            let edge = [(px + 1, py), (px, py + 1)].iter().any(|&(qx, qy)| {
                if qx >= W || qy >= H {
                    return false;
                }
                let t = at(qx, qy).unwrap_or_default();
                match (s.floor, t.floor) {
                    (Some(a), Some(b)) => (a - b).abs() >= wall,
                    (Some(_), None) | (None, Some(_)) => true,
                    _ => false,
                }
            });
            if edge {
                c = LINE;
            }
            if s.outside {
                c = mix(c, BACK, 0.75);
            }
            put(px, py, c);
        }
    }
    // What stands on the floors: a mark in metres (x, z).
    let to_px = |p: [f32; 2]| (ox + (p[0] - x0) / STEP * k, oz + (p[1] - z0) / STEP * k);
    let mut mark = |p: [f32; 2], r: f32, c: [f32; 3], diamond: bool| {
        let (cx, cy) = to_px(p);
        let rr = r.ceil() as i32 + 2;
        for dy in -rr..=rr {
            for dx in -rr..=rr {
                let (x, y) = (cx as i32 + dx, cy as i32 + dy);
                if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                    continue;
                }
                let d = if diamond { (dx.abs() + dy.abs()) as f32 } else { ((dx * dx + dy * dy) as f32).sqrt() };
                let colour = if d <= r - 1.5 {
                    c
                } else if d <= r {
                    BACK
                } else {
                    continue;
                };
                put(x as usize, y as usize, colour);
            }
        }
    };
    let team = |t: Option<u8>| match t {
        Some(0) => [255.0, 107.0, 74.0],
        Some(_) => [110.0, 170.0, 255.0],
        None => [255.0, 236.0, 228.0],
    };
    for p in &rules.pickups {
        let c = match p.kind.as_str() {
            "health" => [120.0, 220.0, 130.0],
            "armour" => [150.0, 200.0, 255.0],
            "weapon" => UPPER,
            _ => [200.0, 190.0, 185.0],
        };
        mark(p.at, 3.5, c, false);
    }
    for s in &rules.spawns {
        mark(s.at, 4.5, team(s.team), false);
    }
    if let Some(ctf) = &rules.ctf {
        for f in &ctf.flags {
            mark(f.at, 10.0, team(Some(f.team)), true);
        }
    }
    let path: PathBuf = crate::worldload::world_dir(&crate::worldload::selected()).join("schematic.png");
    match crate::util::save_png(&path, W as u32, H as u32, &img) {
        Ok(()) => {
            println!(
                "schematic: {} ({:.0} x {:.0} m, floors {:.1} to {:.1} m)",
                path.display(),
                x1 - x0,
                z1 - z0,
                lo as f32 * vox,
                hi as f32 * vox
            );
            0
        }
        Err(e) => {
            eprintln!("schematic: {}: {e}", path.display());
            1
        }
    }
}
