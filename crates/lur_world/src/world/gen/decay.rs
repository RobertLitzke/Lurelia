//! Decay of placed structures: how worn one is, and which of its voxels have
//! fallen.

use super::*;

/// How far a placed structure has decayed, 0 (kept up, or natural) to 1.
/// The climate where it stands (`ruin::placed_climate`, the world's
/// `weathering` folded in) and the structure's own `weathering` slow it.
pub fn structure_wear(w: &super::fields::World, p: &super::fields::Placed) -> f32 {
    let def = &w.lib.structures[p.def];
    if !def.decays || p.age <= 0.0 {
        return 0.0;
    }
    let age = p.age * super::ruin::placed_climate(w, p).crumble * def.weathering;
    if def.decays && age > 0.0 {
        1.0 - (-age / 45.0).exp()
    } else {
        0.0
    }
}

/// Whether the roof over local column (lx, lz) of shape `s` still stands at
/// `wear`. A roof caves in from one breach (somewhere along the ridge, or at
/// one end) and the hole grows outward with a ragged edge, so what is left is
/// one piece still resting on its walls, never scattered tiles.
pub fn roof_kept(s: &super::shape::Shape, seed: u32, lx: i32, lz: i32, wear: f32) -> bool {
    use super::shape::{decay_rate, PART_ROOF};
    let loss = wear * decay_rate(PART_ROOF) * 1.35;
    if loss <= 0.0 {
        return true;
    }
    let (sx, sz) = (s.size[0] as f32, s.size[2] as f32);
    let h = hash3(17, 3, 5, seed ^ 0x9d);
    let (u, v) = (unit(h), unit(crate::world::noise::hash32(h)));
    // Along the long axis anywhere (an end 40% of the time), across it near the middle.
    let along = if u < 0.2 {
        0.0
    } else if u < 0.4 {
        1.0
    } else {
        0.15 + 0.7 * v
    };
    let across = 0.35 + 0.3 * unit(crate::world::noise::hash32(h ^ 0x51));
    let (bx, bz) = if sx >= sz { (along * sx, across * sz) } else { (across * sx, along * sz) };
    let far = [(0.0, 0.0), (sx, 0.0), (0.0, sz), (sx, sz)]
        .iter()
        .map(|&(x, z): &(f32, f32)| ((x - bx).powi(2) + (z - bz).powi(2)).sqrt())
        .fold(1.0, f32::max);
    let (px, pz) = (lx as f32 + 0.5, lz as f32 + 0.5);
    let d = ((px - bx).powi(2) + (pz - bz).powi(2)).sqrt() / far;
    let edge = perlin2(px * 0.18, pz * 0.18, seed ^ 0x3a) * 0.12;
    d * 0.9 + 0.1 + edge >= loss
}

/// Whether a structure voxel of `part` at local (lx, ly, lz), world column
/// (wx, wz), of shape `s` has gone with `wear`. Roofs cave in from one breach
/// (`roof_kept`); glass and canvas fail in whole sections; everything else
/// crumbles from the top of its column (`col_top` voxels) down, ragged but
/// continuous along a wall, so nothing is left hanging, except under roof
/// that still stands, which keeps the walls under it whole. How far down
/// goes as `weathering`: in a `ruin_climate` world the voxel's substance's
/// (world/substance.rs: timber 1, brick under half, granite an eighth), so
/// a stone dome outlasts the timber hall beside it; elsewhere 1. Shared by the drawing and by the wall vines,
/// which hang from what still stands.
#[allow(clippy::too_many_arguments)]
pub fn crumbled(s: &super::shape::Shape, seed: u32, part: u8, lx: i32, ly: i32, lz: i32, wx: i32, wz: i32, col_top: f32, wear: f32, weathering: f32) -> bool {
    use super::shape::{decay_rate, PART_CLOTH, PART_FLOOR, PART_GLASS, PART_ROOF};
    match part {
        PART_ROOF => !roof_kept(s, seed, lx, lz, wear),
        PART_CLOTH | PART_GLASS => {
            let keep = (1.0 - wear * decay_rate(part) * 1.35).max(0.0);
            unit(hash3(lx.div_euclid(6), 0, lz.div_euclid(6), seed ^ 0x9d)) >= keep
        }
        PART_FLOOR => false,
        _ => {
            let col = (lz * s.size[0] + lx) as usize;
            if s.roof.get(col).is_some_and(|&r| r != 0) && roof_kept(s, seed, lx, lz, wear) {
                return false;
            }
            let n = (perlin2(wx as f32 * 0.16, wz as f32 * 0.16, seed) * 0.5 + 0.5).clamp(0.0, 1.0);
            let loss = wear * 0.4 * col_top * (0.2 + n) * weathering;
            ly as f32 >= col_top - loss
        }
    }
}

/// For each voxel of shape `s` (`Shape::idx` order), how many steps through
/// solid voxels it lies from open air: 1 on the surface, more inside, capped
/// at 16. Air, carved voxels and anything outside the box count as open,
/// except under y = 0, which is ground. For a `massive` structure.
pub fn surface_depth(s: &super::shape::Shape) -> Vec<u8> {
    use super::shape::CARVE;
    let [sx, sy, sz] = s.size;
    let n = (sx * sy * sz).max(0) as usize;
    let mut d = vec![u8::MAX; n];
    let solid = |x: i32, y: i32, z: i32| -> bool {
        if y < 0 {
            return true;
        }
        s.idx(x, y, z).is_some_and(|i| s.mat[i] != 0 && s.mat[i] != CARVE)
    };
    const NB: [(i32, i32, i32); 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];
    let mut q = std::collections::VecDeque::new();
    for y in 0..sy {
        for z in 0..sz {
            for x in 0..sx {
                let i = s.idx(x, y, z).unwrap();
                if !solid(x, y, z) {
                    d[i] = 0;
                } else if NB.iter().any(|&(dx, dy, dz)| !solid(x + dx, y + dy, z + dz)) {
                    d[i] = 1;
                    q.push_back((x, y, z));
                }
            }
        }
    }
    while let Some((x, y, z)) = q.pop_front() {
        let k = d[s.idx(x, y, z).unwrap()];
        if k >= 16 {
            continue;
        }
        for (dx, dy, dz) in NB {
            if let Some(j) = s.idx(x + dx, y + dy, z + dz) {
                if d[j] == u8::MAX {
                    d[j] = k + 1;
                    q.push_back((x + dx, y + dy, z + dz));
                }
            }
        }
    }
    d
}

/// Whether a `stone` voxel of a `massive` structure has gone with `wear`.
/// Solid masonry loses its facing in patches a few metres across, deeper
/// at corners and arrises and on the upper stages, and keeps its core: a
/// voxel goes when it lies within the patch's reach of the surface
/// (`depth`, from `surface_depth`). `at` is its world voxel.
#[allow(clippy::too_many_arguments)]
pub fn massive_lost(s: &super::shape::Shape, depth: &[u8], seed: u32, lx: i32, ly: i32, lz: i32, at: [i32; 3], wear: f32) -> bool {
    use super::shape::CARVE;
    let Some(i) = s.idx(lx, ly, lz) else {
        return false;
    };
    let d = depth.get(i).copied().unwrap_or(u8::MAX) as f32;
    if d > 12.0 {
        return false;
    }
    let open = |x: i32, y: i32, z: i32| -> bool { s.idx(x, y, z).is_none_or(|j| s.mat[j] == 0 || s.mat[j] == CARVE) };
    // Faces open to the air, the underside aside: 2 on an arris, 3 at a corner.
    let faces = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, 0, 1), (0, 0, -1)]
        .iter()
        .filter(|&&(dx, dy, dz)| open(lx + dx, ly + dy, lz + dz))
        .count();
    let [wx, wy, wz] = at;
    let n = perlin3(wx as f32 * 0.07, wy as f32 * 0.07, wz as f32 * 0.07, seed ^ 0x6d5) * 0.5 + 0.5;
    let patch = ((n - 0.45) / 0.2).clamp(0.0, 1.0);
    let edge = if faces >= 2 { 2.0 } else { 0.0 } + if faces >= 3 { 1.5 } else { 0.0 };
    let high = 2.0 * ly as f32 / s.top.max(1) as f32;
    let jitter = (unit(hash3(wx, wy, wz, seed ^ 0x3b)) - 0.5) * 0.3;
    d <= wear * (7.0 * patch + edge + high) + jitter
}

/// Which voxels of placed structure `p` still stand after decay, one bit per
/// shape voxel (`Shape::idx` order), or None when nothing has decayed, then
/// how many voxels fell and how many were put back to hold others up.
/// Decay alone (`crumbled`) is decided voxel by voxel and can leave pieces
/// with nothing under them: a lintel over a doorway whose jambs went, an
/// upper storey over walls that crumbled, a gable end past a caved-in roof.
/// This is the gravity pass: whatever is not joined, face or edge, through
/// standing voxels to the ground falls and is gone. The ground is the
/// structure's own base row (it stands on its foundation) and any voxel the
/// terrain touches from below or beside.
pub fn standing_map(w: &super::fields::World, p: &super::fields::Placed) -> (Option<Vec<u64>>, usize, usize) {
    use super::shape::{rotate, CARVE};
    let wear = structure_wear(w, p);
    if wear <= 0.0 {
        return (None, 0, 0);
    }
    let s = &w.shapes[p.shape];
    let def = &w.lib.structures[p.def];
    let [sx, sy, sz] = s.size;
    let n = (sx * sy * sz).max(0) as usize;
    let base = if def.level { def.anchor[1] } else { 0 };
    let (x0, _, z0) = (p.origin[0], p.origin[1], p.origin[2]);
    // A massive structure's stone wears by depth from its surface.
    let depth = if def.massive { surface_depth(s) } else { Vec::new() };
    // Decay alone: solid and not crumbled.
    let mut solid = vec![false; n];
    for ly in 0..sy.min(s.top) {
        for lz in 0..sz {
            for lx in 0..sx {
                let i = s.idx(lx, ly, lz).unwrap();
                let (m, part) = (s.mat[i], s.part[i]);
                if m == 0 || m == CARVE {
                    continue;
                }
                let (rx, rz) = rotate(lx, lz, s.size, p.rot);
                if def.massive && part == super::shape::PART_STONE {
                    solid[i] = !massive_lost(s, &depth, p.seed, lx, ly, lz, [x0 + rx, p.origin[1] + ly, z0 + rz], wear);
                    continue;
                }
                let col_top = (s.col_top[(lz * sx + lx) as usize] - base).max(1) as f32;
                // A material's own rate only where the world opts into ruin
                // climates; elsewhere everything crumbles as timber, as before.
                let weathering = if w.def.ruin_climate { super::matlib::weathering(m) } else { 1.0 };
                solid[i] = !crumbled(s, p.seed, part, lx, ly - base, lz, x0 + rx, z0 + rz, col_top, wear, weathering);
            }
        }
    }
    // Terrain under each column of the footprint, in structure voxels above
    // the origin, as the highest of the column and its four neighbours, so a
    // wall dug into a slope rests on the slope beside it.
    let ground_at = |lx: i32, lz: i32| -> i32 {
        let (rx, rz) = rotate(lx, lz, s.size, p.rot);
        let h = |dx: i32, dz: i32| w.f.height((x0 + rx + dx) as f32 / VPM + 0.125, (z0 + rz + dz) as f32 / VPM + 0.125);
        let top = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|&(dx, dz)| h(dx, dz)).fold(f32::MIN, f32::max);
        (top * VPM).floor() as i32 - p.origin[1]
    };
    let ground: Vec<i32> = (0..sz).flat_map(|lz| (0..sx).map(move |lx| (lx, lz))).map(|(lx, lz)| ground_at(lx, lz)).collect();
    // `VOXEL_GRAVITY=0` keeps decay alone, for comparing.
    if lur_base::knob::VOXEL_GRAVITY.off() {
        let mut bits = vec![0u64; n.div_ceil(64)];
        for (i, _) in solid.iter().enumerate().filter(|(_, &k)| k) {
            bits[i / 64] |= 1 << (i % 64);
        }
        return (Some(bits), 0, 0);
    }
    // It rests on its lowest row (a hull afloat starts above 0), or on the
    // row its anchor sits at for a building dug in.
    let low = (0..sy)
        .find(|&y| (0..sx * sz).any(|c| s.mat[(y * sx * sz + c) as usize] != 0 && s.mat[(y * sx * sz + c) as usize] != CARVE))
        .unwrap_or(0);
    let rest = base.max(low);
    // Flood from the supported voxels through face and edge neighbours.
    let flood = |solid: &[bool], anchored: &dyn Fn(usize) -> bool| -> Vec<bool> {
        let mut kept = vec![false; n];
        let mut stack = Vec::new();
        for ly in 0..sy {
            for lz in 0..sz {
                for lx in 0..sx {
                    let i = s.idx(lx, ly, lz).unwrap();
                    if solid[i] && (ly <= rest || ly <= ground[(lz * sx + lx) as usize] || anchored(i)) {
                        kept[i] = true;
                        stack.push((lx, ly, lz));
                    }
                }
            }
        }
        while let Some((x, y, z)) = stack.pop() {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        // Faces and edges (18 neighbours): a stepped gable is
                        // joined only along edges.
                        let k = (dx as i32).abs() + (dy as i32).abs() + (dz as i32).abs();
                        if k == 0 || k == 3 {
                            continue;
                        }
                        let Some(j) = s.idx(x + dx, y + dy, z + dz) else {
                            continue;
                        };
                        if solid[j] && !kept[j] {
                            kept[j] = true;
                            stack.push((x + dx, y + dy, z + dz));
                        }
                    }
                }
            }
        }
        kept
    };
    // Some shapes are drawn with parts that touch nothing (a gable roof a
    // voxel or more above the beam it sits on, a hanging lantern): those
    // were meant to stand, so only what decay cut loose falls.
    let whole: Vec<bool> = s.mat.iter().map(|&m| m != 0 && m != CARVE).collect();
    let intact = flood(&whole, &|_| false);
    let mut solid = solid;
    let mut first = flood(&solid, &|i| !intact[i]);
    // Rebuild what holds up the loose pieces, so a ruin keeps the height it
    // had. First straight down: under each loose voxel, the decayed voxels
    // of the intact shape below it come back (the roof ring an upper storey
    // stands on, the wall under a gable end), down to something solid.
    let mut rebuilt = 0;
    for i in 0..n {
        if !solid[i] || first[i] {
            continue;
        }
        let mut j = i;
        while j >= (sx * sz) as usize {
            j -= (sx * sz) as usize;
            if !whole[j] || solid[j] {
                break;
            }
            solid[j] = true;
            rebuilt += 1;
        }
    }
    if rebuilt > 0 {
        first = flood(&solid, &|i| !intact[i]);
    }
    // Then what still hangs: the fewest voxels of the intact shape that join
    // it to what stands (a strip of roof, a jamb). A 0-1 search from
    // everything standing, through the intact shape: standing or loose
    // voxels cost nothing to cross, decayed ones 1.
    let mut dist = vec![u32::MAX; n];
    let mut from = vec![u32::MAX; n];
    let mut dq = std::collections::VecDeque::new();
    for i in 0..n {
        if first[i] {
            dist[i] = 0;
            dq.push_back(i);
        }
    }
    let at = |i: usize| -> (i32, i32, i32) {
        let i = i as i32;
        (i % sx, i / (sx * sz), (i / sx) % sz)
    };
    while let Some(i) = dq.pop_front() {
        let (x, y, z) = at(i);
        for dy in -1..=1 {
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let k = (dx as i32).abs() + (dy as i32).abs() + (dz as i32).abs();
                    if k == 0 || k == 3 {
                        continue;
                    }
                    let Some(j) = s.idx(x + dx, y + dy, z + dz) else {
                        continue;
                    };
                    if !whole[j] {
                        continue;
                    }
                    let c = if solid[j] { 0 } else { 1 };
                    if dist[i] + c < dist[j] {
                        dist[j] = dist[i] + c;
                        from[j] = i as u32;
                        if c == 0 {
                            dq.push_front(j)
                        } else {
                            dq.push_back(j)
                        }
                    }
                }
            }
        }
    }
    // Each loose piece: put back its cheapest path if that costs no more
    // than the piece is big (a storey is rebuilt, a lintel falls).
    let mut seen = vec![false; n];
    for i0 in 0..n {
        if !solid[i0] || first[i0] || seen[i0] {
            continue;
        }
        let mut piece = vec![i0];
        seen[i0] = true;
        let mut k = 0;
        while k < piece.len() {
            let (x, y, z) = at(piece[k]);
            k += 1;
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        let m = (dx as i32).abs() + (dy as i32).abs() + (dz as i32).abs();
                        if m == 0 || m == 3 {
                            continue;
                        }
                        let Some(j) = s.idx(x + dx, y + dy, z + dz) else {
                            continue;
                        };
                        if solid[j] && !first[j] && !seen[j] {
                            seen[j] = true;
                            piece.push(j);
                        }
                    }
                }
            }
        }
        let Some(&best) = piece.iter().min_by_key(|&&j| dist[j]) else {
            continue;
        };
        if dist[best] == u32::MAX || dist[best] as usize > piece.len() / 2 {
            continue;
        }
        let mut j = best;
        while from[j] != u32::MAX {
            if !solid[j] {
                solid[j] = true;
                rebuilt += 1;
            }
            j = from[j] as usize;
        }
    }
    let kept = flood(&solid, &|i| !intact[i]);
    let mut bits = vec![0u64; n.div_ceil(64)];
    for (i, _) in kept.iter().enumerate().filter(|(_, &k)| k) {
        bits[i / 64] |= 1 << (i % 64);
    }
    let fell = solid.iter().zip(&kept).filter(|(&a, &b)| a && !b).count();
    (Some(bits), fell, rebuilt)
}

/// Whether the voxel at local (lx, ly, lz) of placed structure `k` stands
/// after decay and gravity (`standing_map`). Air and carved voxels too say
/// true: only the drawing decides what they do.
pub fn still_standing(w: &super::fields::World, k: usize, lx: i32, ly: i32, lz: i32) -> bool {
    let Some(Some(bits)) = w.standing.get(k) else {
        return true;
    };
    let Some(i) = w.shapes[w.placed[k].shape].idx(lx, ly, lz) else {
        return true;
    };
    let (m, _) = w.shapes[w.placed[k].shape].get(lx, ly, lz);
    m == 0 || m == super::shape::CARVE || bits[i / 64] >> (i % 64) & 1 == 1
}
