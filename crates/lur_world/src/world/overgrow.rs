//! Plants taking ruins. In a wet, warm climate a ruin is held together and
//! hidden by what grows on it more than it is worn down by the weather: soil
//! and leaf litter gather on every ledge, ferns, shrubs and tree seedlings
//! root in it, vines hang down the faces, moss and bromeliads crust them, and
//! now and then a strangler fig or a kapok stands on a wide terrace with its
//! roots running down over the steps.
//!
//! How much comes from the climate where the structure stands (`overgrowth`,
//! 0 to 1), never from the structure: the same ruin in a desert stays bare.
//! The plants are the biome's own. Runs after decay and gravity and after the
//! ordinary plants and vines, on what still stands. Stairs (the top voxel is
//! `floor`) get only a thin skin and the odd herb, nothing tall near them,
//! and the ground in front of a doorway is left clear.

use crate::world::material::Mat;
use super::canopy::Blob;
use super::fields::World;
use super::flora::{aged, coat_at, grow, layer_of, Form, TRUNK_TAPER};
use super::gen::{still_standing, Tree, TreeKind, NO_PLANT, VPM};
use super::noise::{hash2, hash32, unit};
use super::shape::{unrotate, CARVE, PART_FLOOR, PART_ROOF};
use glam::{Vec2, Vec3};
use std::collections::HashMap;

/// How much plant life takes placed structure `k`, 0 to 1. Only ruins (a
/// structure that decays and has been left) take any. The amount is the
/// `ruin` climate's `overgrowth` (ruin.rs); `VG_OVERGROWTH` (0 to 1)
/// overrides it everywhere, for comparing; `VG_OVERGROWTH_LOG` prints what
/// each ruin got and why.
fn overgrowth(w: &World, k: usize) -> f32 {
    let pl = &w.placed[k];
    let def = &w.lib.structures[pl.def];
    if !def.decays || pl.age <= 0.0 || def.base == Some(crate::library::Base::Sea) {
        return 0.0;
    }
    let og = match lur_base::knob::VG_OVERGROWTH.parse::<f32>() {
        Some(v) => v.clamp(0.0, 1.0),
        None => super::ruin::placed_climate(w, pl).overgrowth,
    };
    og * by_age(pl.age)
}

/// How far plants have got on a ruin left `age` years: moss and herbs in
/// the first few years, shrubs and vines over the next decades, the full
/// amount after `FULL_AGE`. Big trees wait for `TREE_AGE` as well.
fn by_age(age: f32) -> f32 {
    (age / FULL_AGE).clamp(0.0, 1.0).sqrt()
}

/// Years for a ruin to be taken as fully as its climate allows.
const FULL_AGE: f32 = 60.0;
/// Years before a ruin carries a big tree: a fig or kapok of 13-22 m.
const TREE_AGE: f32 = 50.0;
/// The least overgrowth (after age) at which plants and vines take a ruin;
/// below it only soil and crust.
const PLANTS_FROM: f32 = 0.15;

/// Voxels of a 4-neighbour step.
const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// The top of a placed structure, column by column of its rotated
/// footprint, in structure voxels above its origin.
struct Tops<'a> {
    w: &'a World,
    k: usize,
    nx: i32,
    nz: i32,
    x0: i32,
    z0: i32,
    oy: i32,
    /// The highest standing voxel, or the terrain's top voxel where the
    /// structure has nothing standing above the ground.
    top: Vec<i32>,
    /// The structure's own top (not terrain) here.
    ours: Vec<bool>,
    /// The top voxel is a stair or floor.
    walk: Vec<bool>,
    /// The top voxel is roof still standing: moss and herbs only, never a
    /// shrub or a tree, which would sit on it like a hat.
    roof: Vec<bool>,
    /// The floor of a covered space at least 1.5 m high under the top: a
    /// room, a doorway, the passage of an arch.
    gap: Vec<Option<i32>>,
}

impl<'a> Tops<'a> {
    fn scan(w: &'a World, k: usize) -> Tops<'a> {
        let pl = &w.placed[k];
        let s = &w.shapes[pl.shape];
        let (x0, z0, x1, z1) = pl.footprint(&w.shapes);
        let (nx, nz) = (x1 - x0, z1 - z0);
        let n = (nx * nz).max(0) as usize;
        let mut t = Tops { w, k, nx, nz, x0, z0, oy: pl.origin[1], top: vec![0; n], ours: vec![false; n], walk: vec![false; n], roof: vec![false; n], gap: vec![None; n] };
        for gz in 0..nz {
            for gx in 0..nx {
                let i = (gz * nx + gx) as usize;
                let ground = t.ground(gx, gz);
                let (lx, lz) = unrotate(gx, gz, s.size, pl.rot);
                let mut ly = s.size[1].min(s.top) - 1;
                while ly > ground && !t.solid(gx, gz, ly) {
                    ly -= 1;
                }
                if ly <= ground + 1 {
                    t.top[i] = ground;
                    continue;
                }
                t.top[i] = ly;
                t.ours[i] = true;
                t.walk[i] = s.get(lx, ly, lz).1 == PART_FLOOR;
                t.roof[i] = s.get(lx, ly, lz).1 == PART_ROOF;
                // Air under the top: how tall, and what it stands on.
                let mut y = ly - 1;
                while y > ground && t.solid(gx, gz, y) {
                    y -= 1;
                }
                let roof = y;
                while y > ground && !t.solid(gx, gz, y) {
                    y -= 1;
                }
                if roof - y >= 6 {
                    t.gap[i] = Some(y);
                }
            }
        }
        t
    }

    /// The terrain's top voxel at grid column (gx, gz), which may lie
    /// outside the footprint.
    fn ground(&self, gx: i32, gz: i32) -> i32 {
        let f = &self.w.f;
        let x = (((self.x0 + gx) as f32 + 0.5) / VPM).clamp(0.0, f.size - 0.01);
        let z = (((self.z0 + gz) as f32 + 0.5) / VPM).clamp(0.0, f.size - 0.01);
        (f.height(x, z) * VPM).floor() as i32 - self.oy - 1
    }

    fn solid(&self, gx: i32, gz: i32, ly: i32) -> bool {
        let pl = &self.w.placed[self.k];
        let s = &self.w.shapes[pl.shape];
        if gx < 0 || gz < 0 || gx >= self.nx || gz >= self.nz || ly < 0 || ly >= s.size[1] {
            return false;
        }
        let (lx, lz) = unrotate(gx, gz, s.size, pl.rot);
        let (m, _) = s.get(lx, ly, lz);
        m != 0 && m != CARVE && still_standing(self.w, self.k, lx, ly, lz)
    }

    fn inside(&self, gx: i32, gz: i32) -> bool {
        gx >= 0 && gz >= 0 && gx < self.nx && gz < self.nz
    }

    fn idx(&self, gx: i32, gz: i32) -> usize {
        (gz * self.nx + gx) as usize
    }

    /// The top at (gx, gz), the terrain's outside the footprint.
    fn h(&self, gx: i32, gz: i32) -> i32 {
        if self.inside(gx, gz) {
            self.top[self.idx(gx, gz)]
        } else {
            self.ground(gx, gz)
        }
    }

    /// World point of the top face of column (gx, gz) at structure voxel `ly`.
    fn at(&self, gx: i32, gz: i32, ly: i32) -> Vec3 {
        Vec3::new((self.x0 + gx) as f32 / VPM + 0.125, (self.oy + ly + 1) as f32 / VPM, (self.z0 + gz) as f32 / VPM + 0.125)
    }

    /// Strands hanging from the lip at column (gx, gz) out along `d`, down
    /// the face to the tread below and on over the lips of the steps under
    /// it, `budget` metres in all: (top, length) each. A strand stops above
    /// an opening in the face behind it (a doorway).
    fn hang(&self, gx: i32, gz: i32, d: (i32, i32), budget: f32) -> Vec<(Vec3, f32)> {
        let mut out = Vec::new();
        let (mut cx, mut cz) = (gx, gz);
        let mut left = budget * VPM;
        for _ in 0..6 {
            let t = self.h(cx, cz);
            let (ox, oz) = (cx + d.0, cz + d.1);
            let below = self.h(ox, oz);
            if t - below < 4 || left < 2.0 {
                break;
            }
            // Down the face in front of (cx, cz) until the tread, the end of
            // the strand, or an opening behind it.
            let mut y = t;
            let end = (below + 1).max(t - left as i32);
            while y > end {
                let open = !self.solid(cx, cz, y - 1) && !self.solid(cx - d.0, cz - d.1, y - 1) && self.inside(cx, cz) && self.ours[self.idx(cx, cz)];
                if open && y < t - 1 {
                    break;
                }
                y -= 1;
            }
            let len = (t - y) as f32 / VPM;
            if len < 0.25 {
                break;
            }
            let top = self.at(ox, oz, t) + Vec3::Y * 0.1;
            out.push((top, len));
            left -= (t - y) as f32;
            if y > below + 1 {
                break;
            }
            // Across the tread to the next lip, if there is one close by.
            let (mut nx, mut nz) = (ox, oz);
            let mut found = false;
            for _ in 0..8 {
                if self.h(nx + d.0, nz + d.1) <= below - 4 {
                    found = true;
                    break;
                }
                if (self.h(nx + d.0, nz + d.1) - below).abs() > 1 {
                    break;
                }
                nx += d.0;
                nz += d.1;
            }
            if !found {
                break;
            }
            (cx, cz) = (nx, nz);
        }
        out
    }
}

/// A record of hanging strands (top, length), drawn by `stamp::vine`.
fn vine_tree(strands: Vec<(Vec3, f32)>, leaf: Mat, autumn: Mat, plant: u16, seed: u32) -> Option<Tree> {
    if strands.is_empty() {
        return None;
    }
    let n = strands.len() as f32;
    let c = strands.iter().fold(Vec3::ZERO, |a, x| a + x.0) / n;
    let lo = strands.iter().map(|x| x.0.y - x.1).fold(f32::MAX, f32::min);
    let top = strands.iter().map(|x| x.0.y).fold(f32::MIN, f32::max);
    let radius = strands.iter().map(|x| Vec2::new(x.0.x - c.x, x.0.z - c.z).length()).fold(0.0, f32::max) + 1.0;
    Some(Tree {
        pos: Vec3::new(c.x, lo, c.z),
        kind: TreeKind::Vine,
        trunk_h: 0.0,
        trunk_r: 0.0,
        blobs: strands.into_iter().map(|(c, l)| Blob::ball(c, l)).collect(),
        canopy_lo: 0.0,
        top: top - lo + 0.3,
        radius,
        leaf,
        bark: leaf,
        seed,
        squash: 1.0,
        branches: Vec::new(),
        plant,
        flare: 0.0,
        autumn,
        flower: 0,
        sticks: 0.0,
        taper: TRUNK_TAPER,
        tube_limbs: false,
        blob_ids: Vec::new(),
        tufts: Vec::new(),
    })
}

/// A record of crust patches (centre, facing, radius), drawn by
/// `stamp::crust`: a patch recolours the skin it lies on, a bracket stands
/// out of it.
fn crust_tree(pats: Vec<(Vec3, Vec3, f32)>, mat: Mat, bracket: bool, plant: u16, seed: u32) -> Option<Tree> {
    if pats.is_empty() {
        return None;
    }
    let big = pats.iter().map(|x| x.2).fold(0.0, f32::max);
    let n = pats.len() as f32;
    let c = pats.iter().fold(Vec3::ZERO, |a, x| a + x.0) / n;
    let lo = pats.iter().map(|x| x.0.y).fold(f32::MAX, f32::min) - big;
    let hi = pats.iter().map(|x| x.0.y).fold(f32::MIN, f32::max) + big;
    let radius = pats.iter().map(|x| Vec2::new(x.0.x - c.x, x.0.z - c.z).length()).fold(0.0, f32::max) + big + 0.3;
    Some(Tree {
        pos: Vec3::new(c.x, lo, c.z),
        kind: if bracket { TreeKind::Bracket } else { TreeKind::Crust },
        trunk_h: 0.0,
        trunk_r: 0.0,
        blobs: Vec::new(),
        canopy_lo: 0.0,
        top: hi - lo + 0.3,
        radius,
        leaf: mat,
        bark: mat,
        seed,
        squash: 1.0,
        branches: pats,
        plant,
        flare: 0.0,
        autumn: 0,
        flower: 0,
        sticks: 0.0,
        taper: TRUNK_TAPER,
        tube_limbs: false,
        blob_ids: Vec::new(),
        tufts: Vec::new(),
    })
}

/// Records are grouped by 8 m tile so a chunk only walks the patches near it.
fn tile(p: Vec3) -> (i32, i32) {
    ((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32)
}

/// A plant the biome offers for a ruin's ledges: its index, its use in the
/// biome, how it grows there (1 as itself, under 1 a seedling of a tree) and
/// how often it is picked.
struct Pick {
    pi: usize,
    ui: usize,
    size: f32,
    weight: f32,
}

/// Overgrow every ruin whose climate calls for it. Adds to `trees` and
/// returns a line for the build log, or None when nothing was overgrown.
pub fn overgrow(w: &World, trees: &mut Vec<Tree>) -> Option<String> {
    let mut tally = [0usize; 6];
    for k in 0..w.placed.len() {
        let og = overgrowth(w, k);
        if og <= 0.0 {
            continue;
        }
        let pl = &w.placed[k];
        let (x0, z0, x1, z1) = pl.footprint(&w.shapes);
        let (cx, cz) = ((x0 + x1) as f32 * 0.5 / VPM, (z0 + z1) as f32 * 0.5 / VPM);
        if cx < 0.0 || cz < 0.0 || cx >= w.f.size || cz >= w.f.size {
            continue;
        }
        let bi = w.f.biome[w.f.idx(cx, cz)] as usize;
        if lur_base::knob::VG_OVERGROWTH_LOG.is_set() {
            let c = super::ruin::placed_climate(w, pl);
            eprintln!(
                "overgrowth: {} at {:.0},{:.0} age {:.0} in {}: {:.2} (climate crumble {:.2} moss {:.2} overgrowth {:.2}; moist {:.2})",
                w.lib.structures[pl.def].name, cx, cz, pl.age, w.lib.biomes[bi].name, og, c.crumble, c.moss, c.overgrowth, w.f.moist[w.f.idx(cx, cz)]
            );
        }
        let n = one(w, k, bi, og, trees);
        tally[0] += 1;
        for (a, b) in tally[1..].iter_mut().zip(n) {
            *a += b;
        }
    }
    (tally[0] > 0).then(|| {
        format!(
            "overgrowth: {} ruins taken by plants: {} soil patches, {} plants, {} big trees, {} vine strands, {} crust patches",
            tally[0], tally[1], tally[2], tally[3], tally[4], tally[5]
        )
    })
}

/// Overgrow placed structure `k` in biome `bi` at `og`: (soil patches,
/// plants, big trees, vine strands, crust patches).
fn one(w: &World, k: usize, bi: usize, og: f32, trees: &mut Vec<Tree>) -> [usize; 5] {
    let mut tally = [0usize; 5];
    let t = Tops::scan(w, k);
    let (nx, nz) = (t.nx, t.nz);
    if nx <= 0 || nz <= 0 {
        return tally;
    }
    let pl = &w.placed[k];
    let biome = &w.lib.biomes[bi];
    let seed = hash32(w.def.seed ^ pl.seed ^ 0x6f76_6772);
    let cells = (nx * nz) as usize;

    // Steepness: the largest step to any of the eight neighbours, and how
    // many of them are level with it (within a voxel): a ledge has at least
    // five, a lip or the foot of a riser too, a steep rubble slope fewer.
    let mut step = vec![i32::MAX; cells];
    let mut level = vec![0u8; cells];
    // Neighbours lower than it: five or more is a ridge, a peak or the
    // crest of a gable, where a plant would sit like a hat.
    let mut lower = vec![0u8; cells];
    // Neighbours at exactly its height: a roof pitched a voxel a voxel has
    // two (along its ridge), a terrace tread or a floor five or more.
    let mut flat = vec![0u8; cells];
    for gz in 0..nz {
        for gx in 0..nx {
            let i = t.idx(gx, gz);
            if !t.ours[i] {
                continue;
            }
            let h = t.top[i];
            let mut m = 0;
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let dh = t.h(gx + dx, gz + dz) - h;
                    lower[i] += (dh < 0) as u8;
                    flat[i] += (dh == 0 && (dx, dz) != (0, 0)) as u8;
                    let d = dh.abs();
                    m = m.max(d);
                    level[i] += (d <= 1 && (dx, dz) != (0, 0)) as u8;
                }
            }
            step[i] = m;
        }
    }
    // Near a stair (1 m) or in front of a doorway (1.5 m): nothing but herbs.
    let mut near_walk = vec![false; cells];
    let mut door = vec![false; cells];
    for gz in 0..nz {
        for gx in 0..nx {
            let i = t.idx(gx, gz);
            if t.ours[i] && t.walk[i] {
                for dz in -4..=4 {
                    for dx in -4..=4 {
                        if t.inside(gx + dx, gz + dz) {
                            near_walk[t.idx(gx + dx, gz + dz)] = true;
                        }
                    }
                }
            }
            // A doorway's mouth: covered space beside open ground at about
            // its floor.
            let Some(b) = t.gap[i] else { continue };
            if !DIRS.iter().any(|&(dx, dz)| t.inside(gx + dx, gz + dz) && t.gap[t.idx(gx + dx, gz + dz)].is_none() && (t.h(gx + dx, gz + dz) - b).abs() <= 2) {
                continue;
            }
            for dz in -6..=6 {
                for dx in -6..=6 {
                    if t.inside(gx + dx, gz + dz) && (t.h(gx + dx, gz + dz) - b).abs() <= 3 {
                        door[t.idx(gx + dx, gz + dz)] = true;
                    }
                }
            }
        }
    }
    let plantable = |i: usize| t.ours[i] && !t.walk[i] && level[i] >= 5 && lower[i] < 5 && flat[i] >= 3 && !t.roof[i];

    // The soil: patches of the biome's own ground and the soil under it on
    // every ledge, thin on the stairs. Laid first, so it recolours only
    // stone. Taken from the biome, not named here, so no world pays an id
    // for a litter it never draws.
    let litter = w.lib.material(&biome.subsurface);
    let ground = w.lib.material(&biome.surface);
    let soils: Vec<Mat> = [litter, ground].into_iter().flatten().collect();
    let mut soil: HashMap<(i32, i32, Mat), Vec<(Vec3, Vec3, f32)>> = HashMap::new();
    if !soils.is_empty() {
        for bz in 0..(nz + 3) / 4 {
            for bx in 0..(nx + 3) / 4 {
                let h = hash2(bx, bz, seed ^ 0x736f_696c);
                let (gx, gz) = (bx * 4 + (unit(h) * 4.0) as i32, bz * 4 + (unit(hash32(h)) * 4.0) as i32);
                if !t.inside(gx, gz) {
                    continue;
                }
                let i = t.idx(gx, gz);
                if !t.ours[i] || (!t.walk[i] && level[i] < 5) {
                    continue;
                }
                let chance = if t.walk[i] { 0.3 * og } else { (1.1 * og).min(0.95) };
                let r = unit(hash32(h ^ 0x51));
                if r >= chance {
                    continue;
                }
                let radius = if t.walk[i] { 0.35 + 0.25 * r } else { 0.6 + 0.4 * unit(hash32(h ^ 0x52)) };
                let mat = soils[(unit(hash32(h ^ 0x53)) * soils.len() as f32) as usize % soils.len()];
                let c = t.at(gx, gz, t.top[i]);
                soil.entry((tile(c).0, tile(c).1, mat)).or_default().push((c, Vec3::Y, radius));
            }
        }
    }
    let mut soil: Vec<_> = soil.into_iter().collect();
    soil.sort_by_key(|e| e.0);
    for ((_, _, mat), pats) in soil {
        tally[0] += pats.len();
        let s = hash32(seed ^ pats.len() as u32 ^ (mat as u32) << 8);
        trees.extend(crust_tree(pats, mat, false, NO_PLANT, s));
    }

    // What grows: the biome's land plants. Herbs and shrubs as they are,
    // small trees as they are if short, every tall tree as a seedling.
    let mut picks: Vec<Pick> = Vec::new();
    let mut big: Vec<(usize, usize, f32)> = Vec::new();
    for (ui, u) in biome.plants.iter().enumerate() {
        let Some(pi) = w.lib.plant(&u.plant) else { continue };
        let p = &w.lib.plants[pi];
        // A plant listed twice (placed two ways) counts once.
        if picks.iter().any(|q| q.pi == pi) || big.iter().any(|q| q.0 == pi) {
            continue;
        }
        if u.density <= 0.0 || matches!(p.form, Form::Vine | Form::Crust | Form::Kelp) || p.form.is_coral() {
            continue;
        }
        if p.water_depth.is_some() || p.standing_water.is_some() || p.skeleton.is_some() {
            continue;
        }
        let mean = (p.height[0] + p.height[1]) * 0.5;
        match layer_of(p) {
            3 => picks.push(Pick { pi, ui, size: 1.0, weight: 3.0 }),
            2 => picks.push(Pick { pi, ui, size: 1.0, weight: 2.0 }),
            _ if p.height[1] <= 7.0 => picks.push(Pick { pi, ui, size: 1.0, weight: 0.5 }),
            _ => {
                picks.push(Pick { pi, ui, size: (2.5 / mean).min(1.0), weight: 0.6 });
                // A big tree for a wide terrace: a strangler fig or a kapok
                // before anything else.
                let rank = if p.ruin_giant.unwrap_or_else(|| super::named::ruin_giant(&u.plant)) {
                    2.0
                } else if matches!(p.form, Form::Branching | Form::Broad) {
                    1.0
                } else {
                    0.0
                };
                if mean >= 8.0 {
                    big.push((pi, ui, rank));
                }
            }
        }
    }
    let best = big.iter().map(|b| b.2).fold(f32::MIN, f32::max);
    big.retain(|b| b.2 >= best);

    // Big trees: on the widest flats clear of the stairs and doorways.
    let mut trunks: Vec<Vec2> = Vec::new();
    if !big.is_empty() && og >= 0.4 && w.placed[k].age >= TREE_AGE {
        // Chessboard distance from the edge of the flat ground, voxels.
        let flat = |i: usize| plantable(i) && step[i] <= 1 && !near_walk[i] && !door[i];
        let mut dist = vec![0i32; cells];
        for gz in 0..nz {
            for gx in 0..nx {
                let i = t.idx(gx, gz);
                if !flat(i) {
                    continue;
                }
                let mut d = i32::MAX;
                for (dx, dz) in [(-1, 0), (0, -1), (-1, -1), (1, -1)] {
                    d = d.min(if t.inside(gx + dx, gz + dz) && (t.top[t.idx(gx + dx, gz + dz)] - t.top[i]).abs() <= 1 { dist[t.idx(gx + dx, gz + dz)] } else { 0 });
                }
                dist[i] = d + 1;
            }
        }
        for gz in (0..nz).rev() {
            for gx in (0..nx).rev() {
                let i = t.idx(gx, gz);
                if dist[i] == 0 {
                    continue;
                }
                for (dx, dz) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                    let o = if t.inside(gx + dx, gz + dz) && (t.top[t.idx(gx + dx, gz + dz)] - t.top[i]).abs() <= 1 { dist[t.idx(gx + dx, gz + dz)] } else { 0 };
                    dist[i] = dist[i].min(o + 1);
                }
            }
        }
        let want: u32 = if unit(hash32(seed ^ 0xb16)) < og * 1.1 { 1 } else { 0 } + if unit(hash32(seed ^ 0xb17)) < (og - 0.6) * 2.0 { 1 } else { 0 };
        for j in 0..want {
            let mut spot: Option<(f32, i32, i32)> = None;
            for gz in 0..nz {
                for gx in 0..nx {
                    let i = t.idx(gx, gz);
                    if dist[i] < 4 {
                        continue;
                    }
                    let here = Vec2::new(t.at(gx, gz, 0).x, t.at(gx, gz, 0).z);
                    if trunks.iter().any(|q| q.distance(here) < 8.0) {
                        continue;
                    }
                    let score = dist[i] as f32 + 3.0 * unit(hash2(gx, gz, seed ^ 0xb18 ^ j));
                    if spot.map_or(true, |s| score > s.0) {
                        spot = Some((score, gx, gz));
                    }
                }
            }
            let Some((_, gx, gz)) = spot else { break };
            let hj = hash32(seed ^ 0xb19 ^ j.wrapping_mul(0x9e37_79b9));
            let (pi, ui, _) = big[(unit(hj) * big.len() as f32) as usize % big.len()];
            let p = &w.lib.plants[pi];
            let base = t.at(gx, gz, t.top[t.idx(gx, gz)]);
            // Grown well short of its forest height: it has had centuries on
            // a few metres of soil over stone, and the world has a ceiling.
            let mean = (p.height[0] + p.height[1]) * 0.5;
            let room = w.def.height_m - base.y - 6.0;
            let target = (13.0 + 9.0 * unit(hash32(hj ^ 1))).min(room);
            if target < 6.0 {
                continue;
            }
            let size = (target / mean).clamp(0.12, 1.0);
            let worn = coat_at(&w.lib, pi, biome.plants[ui].morph.as_ref(), base.x, base.z, seed);
            let tree = grow(&w.lib, &aged(p, size, None), base - Vec3::Y * 0.1, hash32(hj ^ 2), worn);
            let bark = tree.bark;
            trees.push(tree);
            trunks.push(Vec2::new(base.x, base.z));
            tally[2] += 1;
            // Roots down over the lips near it, to the steps below.
            let mut roots = Vec::new();
            for dz in -14..=14 {
                for dx in -14..=14 {
                    let (rx, rz) = (gx + dx, gz + dz);
                    if !t.inside(rx, rz) || !t.ours[t.idx(rx, rz)] || dx * dx + dz * dz > 14 * 14 || (rx + rz) % 2 != 0 {
                        continue;
                    }
                    for &d in &DIRS {
                        let out = t.h(rx, rz) - t.h(rx + d.0, rz + d.1) >= 4;
                        let away = dx * d.0 + dz * d.1 > 0;
                        let ok = !(t.inside(rx + d.0, rz + d.1) && t.walk[t.idx(rx + d.0, rz + d.1)]);
                        if out && away && ok && unit(hash2(rx * 4 + d.0, rz * 4 + d.1, hj ^ 0x7277)) < 0.35 {
                            roots.extend(t.hang(rx, rz, d, 3.0 + 4.0 * unit(hash2(rx, rz, hj))));
                        }
                    }
                }
            }
            tally[3] += roots.len();
            trees.extend(vine_tree(roots, bark, 0, NO_PLANT, hash32(hj ^ 3)));
        }
    }

    // Small plants: one chance in each square metre of plantable ground.
    // Under `PLANTS_FROM` a ruin gets soil and crust only: a trace of
    // overgrowth (a desert town by its creek) should not put a shrub on a
    // wall top.
    if !picks.is_empty() && og >= PLANTS_FROM {
        let total: f32 = picks.iter().map(|p| p.weight).sum();
        let herbs: Vec<&Pick> = picks.iter().filter(|p| layer_of(&w.lib.plants[p.pi]) == 3).collect();
        for bz in 0..(nz + 3) / 4 {
            for bx in 0..(nx + 3) / 4 {
                let h = hash2(bx, bz, seed ^ 0x706c_6e74);
                // The first of three spots in the square that will take a plant.
                let Some((gx, gz)) = (0..3u32)
                    .map(|j| hash32(h ^ j.wrapping_mul(0x9e37_79b9)))
                    .map(|q| (bx * 4 + (unit(q) * 4.0) as i32, bz * 4 + (unit(hash32(q)) * 4.0) as i32))
                    .find(|&(gx, gz)| t.inside(gx, gz) && plantable(t.idx(gx, gz)))
                else {
                    continue;
                };
                let i = t.idx(gx, gz);
                let only_herbs = near_walk[i] || door[i];
                let chance = if only_herbs { 0.12 * og } else { (0.8 * og).min(0.75) };
                if unit(hash32(h ^ 0x61)) >= chance {
                    continue;
                }
                let base = t.at(gx, gz, t.top[i]);
                if trunks.iter().any(|q| q.distance(Vec2::new(base.x, base.z)) < 2.0) {
                    continue;
                }
                let r = unit(hash32(h ^ 0x62));
                let pick = if only_herbs {
                    if herbs.is_empty() {
                        continue;
                    }
                    herbs[(r * herbs.len() as f32) as usize % herbs.len()]
                } else {
                    let mut x = r * total;
                    picks.iter().find(|p| {
                        x -= p.weight;
                        x < 0.0
                    }).unwrap_or(&picks[picks.len() - 1])
                };
                let p = &w.lib.plants[pick.pi];
                let worn = coat_at(&w.lib, pick.pi, biome.plants[pick.ui].morph.as_ref(), base.x, base.z, seed);
                let size = if pick.size < 1.0 { pick.size * (0.6 + 0.8 * unit(hash32(h ^ 0x63))) } else { 1.0 };
                // A seedling has years to go before it flowers.
                let def = if size < 1.0 {
                    let mut g = aged(p, size, None);
                    g.flower = None;
                    g.stalk = None;
                    g
                } else {
                    p.clone()
                };
                trees.push(grow(&w.lib, &def, base - Vec3::Y * 0.1, hash32(h ^ 0x64), worn));
                tally[1] += 1;
            }
        }
    }

    // The faces: vine curtains down them and crusts on them, from the
    // biome's own vines and crusts, more of both the more overgrown.
    let lips: Vec<(i32, i32, (i32, i32))> = (0..nz)
        .flat_map(|gz| (0..nx).map(move |gx| (gx, gz)))
        .flat_map(|(gx, gz)| DIRS.iter().map(move |&d| (gx, gz, d)))
        .filter(|&(gx, gz, d)| {
            let i = t.idx(gx, gz);
            let o = (gx + d.0, gz + d.1);
            t.ours[i] && !t.walk[i] && t.h(gx, gz) - t.h(o.0, o.1) >= 4 && !(t.inside(o.0, o.1) && t.walk[t.idx(o.0, o.1)])
        })
        .collect();
    for (ui, u) in biome.plants.iter().enumerate() {
        let Some(pi) = w.lib.plant(&u.plant) else { continue };
        let p = &w.lib.plants[pi];
        if u.density <= 0.0 || !matches!(p.form, Form::Vine | Form::Crust) {
            continue;
        }
        let ps = hash32(seed ^ (ui as u32 + 1).wrapping_mul(0x85eb_ca6b));
        if p.form == Form::Vine {
            if og < PLANTS_FROM {
                continue;
            }
            let Some(plain) = p.leaf.as_ref().and_then(|l| w.lib.material(l)) else { continue };
            let autumn = p.autumn.as_ref().and_then(|a| w.lib.material(a)).unwrap_or(0);
            let mut by: HashMap<(i32, i32), Vec<(Vec3, f32)>> = HashMap::new();
            for &(gx, gz, d) in &lips {
                // Curtains a metre or two wide: a patch of lip is hung with
                // chance by overgrowth, then most of its half-metres carry a
                // strand.
                let patch = hash2((gx / 6) * 4 + d.0 + 1, (gz / 6) * 4 + d.1 + 1, ps);
                if unit(patch) >= 0.55 * og || (gx + gz) % 2 != 0 || unit(hash2(gx, gz, ps ^ 0x3)) > 0.8 {
                    continue;
                }
                let len = (p.height[0] + (p.height[1] - p.height[0]) * unit(hash2(gx, gz, ps ^ 0x4))) * (0.6 + 0.7 * unit(hash2(gz, gx, ps ^ 0x5)));
                for s in t.hang(gx, gz, d, len) {
                    by.entry(tile(s.0)).or_default().push(s);
                }
            }
            let mut by: Vec<_> = by.into_iter().collect();
            by.sort_by_key(|e| e.0);
            for (key, strands) in by {
                tally[3] += strands.len();
                let c = strands[0].0;
                let leaf = coat_at(&w.lib, pi, u.morph.as_ref(), c.x, c.z, ps).get("leaf").unwrap_or(plain);
                trees.extend(vine_tree(strands, leaf, autumn, pi as u16, hash2(key.0, key.1, ps)));
            }
        } else {
            let name = p.leaf.as_ref().unwrap_or(&p.bark);
            let Some(mat) = w.lib.material(name) else { continue };
            let bracket = p.crust.as_deref() == Some("bracket");
            let mut by: HashMap<(i32, i32), Vec<(Vec3, Vec3, f32)>> = HashMap::new();
            for &(gx, gz, d) in &lips {
                let hl = hash2(gx * 4 + d.0, gz * 4 + d.1, ps);
                // Moss nearly all over a face at full overgrowth; a
                // bromeliad or a shelf now and then.
                // Moss keeps to the faces the sun reaches least
                // (world/moss.rs), as much more there as less on the sunny side.
                let shade = 1.0 + 2.0 * super::moss::facing(w, Vec2::new(d.0 as f32, d.1 as f32));
                if unit(hl) >= if bracket { 0.06 * og } else { ((1.1 * og).min(0.9) * shade).min(0.97) } {
                    continue;
                }
                let top = t.h(gx, gz);
                let below = t.h(gx + d.0, gz + d.1);
                let y = below + 1 + (unit(hash32(hl)) * (top - below) as f32) as i32;
                let mut c = t.at(gx, gz, y) - Vec3::Y * 0.125;
                c += Vec3::new(d.0 as f32, 0.0, d.1 as f32) * 0.125;
                let grown = if bracket { 1.0 } else { 1.0 + 0.6 * og };
                let r = (p.crown_radius[0] + (p.crown_radius[1] - p.crown_radius[0]) * unit(hash32(hl ^ 7))) * grown;
                by.entry(tile(c)).or_default().push((c, Vec3::new(d.0 as f32, 0.0, d.1 as f32), r));
            }
            let mut by: Vec<_> = by.into_iter().collect();
            by.sort_by_key(|e| e.0);
            for (key, pats) in by {
                tally[4] += pats.len();
                trees.extend(crust_tree(pats, mat, bracket, pi as u16, hash2(key.0, key.1, ps)));
            }
        }
    }
    tally
}
