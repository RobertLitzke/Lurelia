//! Stamping placed structures into a padded chunk.

use super::*;

/// Stamp the chronicle's structures into a padded chunk: rotated, decayed by
/// age (roofs and timber first, high before low), mossed, and buried where later
/// deposits raised the ground. `info` gives each padded column's surface height.
pub(super) fn draw_structures(w: &super::fields::World, list: &[u32], v: &mut [Mat; PAD3], o: Vec3, vsize: f32, info: &[ColInfo]) -> bool {
    use super::shape::{unrotate, CARVE, PART_STONE, PART_WALL};
    let mut any = false;
    let mossy = w.lib.engine().mossy_stone;
    // Under the water a sunk structure crusts over with reef rock and coral
    // instead of moss (docs/UNDERWATER.md): whichever of these the world has.
    let crusts: Vec<Mat> = ["reef_lime", "coral_rose", "coral_violet", "coral_gold", "coral_white"]
        .iter()
        .filter_map(|n| w.lib.material(n))
        .collect();
    let sea = w.f.sea;
    let step = (vsize * VPM).round().max(1.0) as i32;
    // Padded cells whose centres may fall in voxels lo..hi along one axis
    // (one cell of slack each way; the exact test is per cell below).
    let span = |lo: i32, hi: i32, o: f32, n: usize| {
        let a = ((lo as f32 / VPM - o) / vsize - 1.0).floor().max(0.0) as usize;
        let b = ((hi as f32 / VPM - o) / vsize + 1.0).ceil().clamp(0.0, n as f32) as usize;
        a..b.max(a)
    };
    for &k in list {
        // Not standing just now (`place` `when`).
        if w.shown.get(k as usize).is_some_and(|s| !s.load(std::sync::atomic::Ordering::Relaxed)) {
            continue;
        }
        let p = &w.placed[k as usize];
        let s = &w.shapes[p.shape];
        let def = &w.lib.structures[p.def];
        // A race track's tunnel (tag `bore`) is drawn whole under the
        // ground: its lining and road replace the rock it is bored through.
        let bore = def.tagged(crate::library::Tag::Bore);
        let (x0, z0, x1, z1) = p.footprint(&w.shapes);
        let found = def.foundation;
        let age = p.age * w.def.weathering;
        let wear = structure_wear(w, p);
        // Moss grows with the age the world's `weathering` gives, not the
        // structure's own: slow-crumbling stone still greens over. The
        // amount is world/moss.rs's for the place (the ruin climate's).
        let moss = if def.decays && age > 0.0 { 0.5 * super::ruin::placed_climate(w, p).moss * (1.0 - (-age / 70.0).exp()) } else { 0.0 };
        let aspect = super::super::moss::aspect() != 0.0;
        let mseed = p.seed ^ 0x4d0;
        let ys = span(p.origin[1] - found, p.origin[1] + s.top, o.y, PADY);
        if ys.is_empty() {
            continue;
        }
        for pz in span(z0, z1, o.z, PAD) {
            for px in span(x0, x1, o.x, PAD) {
                let wx = ((o.x + (px as f32 + 0.5) * vsize) * VPM).floor() as i32;
                let wz = ((o.z + (pz as f32 + 0.5) * vsize) * VPM).floor() as i32;
                if wx < x0 || wx >= x1 || wz < z0 || wz >= z1 {
                    continue;
                }
                let cell_x = ((o.x + px as f32 * vsize) * VPM).round() as i32;
                let cell_z = ((o.z + pz as f32 * vsize) * VPM).round() as i32;
                let (lx, lz) = unrotate(wx - x0, wz - z0, s.size, p.rot);
                let ground = info[pz * PAD + px].h;
                for py in ys.clone() {
                    let ym = o.y + (py as f32 + 0.5) * vsize;
                    let wy = (ym * VPM).floor() as i32;
                    let ly = wy - p.origin[1];
                    let cell_y = ((o.y + py as f32 * vsize) * VPM).round() as i32;
                    if ly >= s.top || ly < -found {
                        continue;
                    }
                    let i = pidx(px, py, pz);
                    if ly < 0 {
                        // Foundation under any solid footing.
                        let (m, _) = s.get(lx, 0, lz);
                        if m != AIR && m != CARVE && v[i] == AIR {
                            v[i] = m;
                            any = true;
                        }
                        continue;
                    }
                    let (mut m, mut part) = s.get(lx, ly, lz);
                    // A coarse cell (0.5 m and up) whose centre falls in air
                    // takes the commonest solid material among the 0.25 m
                    // voxels it covers, so thin shells survive at distance:
                    // a steep roof two voxels thick, sampled once a cell,
                    // came out as rows with the loft showing between them.
                    let (mut lx, mut ly, mut lz, mut wx, mut wy, mut wz) = (lx, ly, lz, wx, wy, wz);
                    if m == AIR && step > 1 {
                        if let Some(c) = coarse_fill(s, p.rot, [x0, z0, x1, z1], p.origin[1], [cell_x, cell_y, cell_z], step, |m| p.age > 0.0 || !w.doors.contains(&m)) {
                            (wx, wy, wz) = (c[0], c[1], c[2]);
                            (lx, lz) = unrotate(wx - x0, wz - z0, s.size, p.rot);
                            ly = wy - p.origin[1];
                            (m, part) = s.get(lx, ly, lz);
                        }
                    }
                    // A door on a structure that is kept up is a platform,
                    // not terrain (`platforms::doors_in`): the leaf stands
                    // in the opening and slides out of it, so the voxels
                    // must not be here as well. A ruin keeps its door,
                    // because a ruin's door does not open.
                    if p.age <= 0.0 && w.doors.contains(&m) {
                        continue;
                    }
                    if p.rot & 1 == 1 && m != CARVE {
                        // A quarter turn swaps which way logs lie.
                        m = matlib::grained(m, matlib::grain_axis(m).turned(p.rot));
                    }
                    if m == CARVE {
                        v[i] = AIR;
                        continue;
                    }
                    if m == AIR {
                        // Rubble from a fallen roof on the floor inside.
                        if wear > 0.3 && ly <= 2 && s.get(lx, 0, lz).0 != AIR && v[i] == AIR {
                            let r = s.roof[(lz * s.size[0] + lx) as usize];
                            let pile = unit(hash3(lx / 3, lz / 3, ly, p.seed ^ 0x77)) < wear * if ly == 1 { 0.45 } else { 0.15 };
                            if r != AIR && pile && !roof_kept(s, p.seed, lx, lz, wear) {
                                v[i] = r;
                                any = true;
                            }
                        }
                        continue;
                    }
                    // Buried by later deposits: leave the ground. A building's
                    // own underground part (below its anchor) is drawn anyway.
                    if ym < ground - 0.05 && v[i] != AIR && !(def.level && ly < def.anchor[1]) && !bore {
                        continue;
                    }
                    // Decayed, or fallen with what held it up (`standing_map`).
                    if wear > 0.0 && !still_standing(w, k as usize, lx, ly, lz) {
                        continue;
                    }
                    let col_top = (s.col_top[(lz * s.size[0] + lx) as usize] - if def.level { def.anchor[1] } else { 0 }).max(1) as f32;
                    // Moss in patches, heavier low down and on the shady
                    // side (world/moss.rs).
                    if let Some(mm) = mossy {
                        if moss > 0.0 && (part == PART_STONE || part == PART_WALL) {
                            let n = perlin3(wx as f32 * 0.13, wy as f32 * 0.2, wz as f32 * 0.13, mseed) * 0.5 + 0.5;
                            // The way this voxel's open sides face.
                            let mut open = glam::Vec2::ZERO;
                            if aspect {
                                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                    let (ax, az) = unrotate(wx + dx - x0, wz + dz - z0, s.size, p.rot);
                                    if s.get(ax, ly, az).0 == AIR {
                                        open += glam::Vec2::new(dx as f32, dz as f32);
                                    }
                                }
                            }
                            let spot = super::super::moss::Spot { open, under: false, low: 1.0 - ly as f32 / col_top };
                            if super::super::moss::takes(n, moss + 0.075, super::super::moss::lean(w, spot)) {
                                m = mm;
                            }
                        }
                    }
                    // Sunk: crusted in broad patches all over, wood and iron
                    // too -- reef rock, and on the thickest of it one coral
                    // colour for the whole wreck. (A colour per block of
                    // voxels read as confetti.)
                    if !crusts.is_empty() && p.age > 0.0 && ym < sea - 0.6 {
                        let n = perlin3(wx as f32 * 0.12, wy as f32 * 0.2, wz as f32 * 0.12, mseed ^ 0xc0) * 0.5 + 0.5;
                        if n > 0.55 {
                            let coral = if crusts.len() > 1 { crusts[1 + (mseed as usize) % (crusts.len() - 1)] } else { crusts[0] };
                            m = if n > 0.7 { coral } else { crusts[0] };
                        }
                    }
                    v[i] = m;
                    any = true;
                }
            }
        }
    }
    any
}

/// For a coarse cell of `step` 0.25 m voxels a side whose lowest corner is
/// world voxel `cell`: a voxel of the structure's commonest solid material
/// in it (`keep` says which materials count), or None when it is all air.
/// Looks at up to four voxels along each axis.
fn coarse_fill(s: &super::shape::Shape, rot: u8, foot: [i32; 4], oy: i32, cell: [i32; 3], step: i32, keep: impl Fn(Mat) -> bool) -> Option<[i32; 3]> {
    use super::shape::{unrotate, CARVE};
    let stride = (step / 4).max(1);
    let first = stride / 2;
    // (material, count, a voxel of it); a cell rarely holds more than three.
    let mut seen: [(Mat, u32, [i32; 3]); 6] = [(AIR, 0, [0; 3]); 6];
    for dy in (first..step).step_by(stride as usize) {
        let wy = cell[1] + dy;
        let ly = wy - oy;
        if ly < 0 || ly >= s.size[1] {
            continue;
        }
        for dz in (first..step).step_by(stride as usize) {
            let wz = cell[2] + dz;
            for dx in (first..step).step_by(stride as usize) {
                let wx = cell[0] + dx;
                if wx < foot[0] || wx >= foot[2] || wz < foot[1] || wz >= foot[3] {
                    continue;
                }
                let (lx, lz) = unrotate(wx - foot[0], wz - foot[1], s.size, rot);
                let m = s.get(lx, ly, lz).0;
                if m == AIR || m == CARVE || !keep(m) {
                    continue;
                }
                if let Some(e) = seen.iter_mut().find(|e| e.1 > 0 && e.0 == m) {
                    e.1 += 1;
                } else if let Some(e) = seen.iter_mut().find(|e| e.1 == 0) {
                    *e = (m, 1, [wx, wy, wz]);
                }
            }
        }
    }
    seen.iter().filter(|e| e.1 > 0).max_by_key(|e| e.1).map(|e| e.2)
}
