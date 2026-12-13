//! Where two worlds meet. A world names the worlds
//! beside it in `world.json`:
//!
//! ```json
//! "neighbours": {"south": {"world": "ribshore", "offset": 0}}
//! ```
//!
//! and is built to meet them. The neighbour is older and never changes; this
//! world takes a strip off the neighbour's edge (`Edge::take`) and, after its
//! own chronicle has run, blends its land into that strip (`blend`), seeds its
//! coast and river distances from the neighbour's (`fix_distances`), and
//! drops any of its own trees that would stand in the neighbour's crowns
//! (`clear_trees`). Standalone, the world then runs to its edge already
//! matching the land on the far side.
//!
//! `offset` slides the neighbour along the shared edge: metres east (for a
//! north or south neighbour) or south (for an east or west one) of this
//! world's corner that the neighbour's corner sits.

use crate::world::fields::Water;
use crate::world::material::Mat;
use super::fields::{Fields, Wet, World};
use super::gen::Tree;
use super::noise::{hash2, smoothstep, unit};
use crate::library::Library;
use glam::Vec2;
use serde::Deserialize;

/// How far into this world the land is blended toward the neighbour's, m.
pub const BAND: f32 = 160.0;
/// How far the neighbour's slope across the edge carries on, m: enough that
/// the seam has no crease, short enough that a dune face doesn't run on as a
/// ramp. The offset it adds peaks at this distance and dies away after it.
const SLOPE_RUN: f32 = 8.0;
/// How far the small shapes of the neighbour's edge row (a dune crest, a
/// bank) carry into this world before only its broad profile is left, m.
/// Without this every ripple on the edge runs on as a ridge across the band.
const DETAIL_RUN: f32 = 10.0;
/// Half the window the edge row is smoothed over for its broad profile, cells.
const BROAD: usize = 20;
/// How many of the neighbour's rows behind its edge lend their small shapes
/// to this world's side, mirrored (`Edge::detail`): enough for `DETAIL_RUN`
/// to have faded them out.
const DETAIL_ROWS: usize = 40;
/// How far into this world the neighbour's surface overrides (a path, crater
/// glass, a rock patch) hand over, m. Further, a patch on the edge row ran on
/// as a stripe square to the seam.
const SURFACE_RUN: f32 = 16.0;
/// How far from the edge a neighbour's tree is kept for `clear_trees`, m.
const TREE_MARGIN: f32 = 24.0;
/// How far the neighbour's biomes carry into this world, m: the depth
/// wanders between these along the edge (`hand_over_biomes`).
const BIOME_REACH: [f32; 2] = [20.0, 90.0];
/// How far the end of that reach frays in and out, m.
const BIOME_FRAY: f32 = 36.0;
/// Over how many metres the end of the handover thins out.
const BIOME_THIN: f32 = 24.0;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NeighbourDef {
    pub world: String,
    #[serde(default)]
    pub offset: f32,
}

/// The worlds beside this one, by the side they are on.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Neighbours {
    pub north: Option<NeighbourDef>,
    pub south: Option<NeighbourDef>,
    pub east: Option<NeighbourDef>,
    pub west: Option<NeighbourDef>,
}

impl Neighbours {
    pub fn list(&self) -> Vec<(Side, &NeighbourDef)> {
        [(Side::North, &self.north), (Side::South, &self.south), (Side::East, &self.east), (Side::West, &self.west)]
            .into_iter()
            .filter_map(|(s, d)| d.as_ref().map(|d| (s, d)))
            .collect()
    }
}

/// Which side of this world the neighbour is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Side {
    North,
    South,
    East,
    West,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Side::North => "north",
            Side::South => "south",
            Side::East => "east",
            Side::West => "west",
        }
    }

    /// The cell `(x, z)` of a world `n` cells across, seen from this side:
    /// how far along the edge it is and how many cells in from the
    /// neighbour's edge row its centre is (1 for the row next to it).
    pub fn along_depth(self, n: usize, x: usize, z: usize) -> (usize, f32) {
        match self {
            Side::South => (x, (n - z) as f32),
            Side::North => (x, (z + 1) as f32),
            Side::East => (z, (n - x) as f32),
            Side::West => (z, (x + 1) as f32),
        }
    }

    /// The cell of this world `depth` cells in from the edge (1 the row
    /// next to it) at `along`.
    fn cell(self, n: usize, along: usize, depth: usize) -> (usize, usize) {
        match self {
            Side::South => (along, n - depth),
            Side::North => (along, depth - 1),
            Side::East => (n - depth, along),
            Side::West => (depth - 1, along),
        }
    }

    /// The neighbour's cell `row` rows back from its shared edge (0 the edge
    /// row) at `along` on its own edge, for a neighbour `nn` cells across.
    fn far_cell(self, nn: usize, along: usize, row: usize) -> (usize, usize) {
        match self {
            Side::South => (along, row),
            Side::North => (along, nn - 1 - row),
            Side::East => (row, along),
            Side::West => (nn - 1 - row, along),
        }
    }
}

/// What this world needs from the strip along a neighbour's edge, indexed by
/// this world's cell along the edge. `None` where the neighbour doesn't
/// reach (a smaller world, or one slid along).
pub struct Edge {
    pub side: Side,
    pub world: String,
    /// The neighbour's edge row and the row behind it, for the slope across.
    pub h0: Vec<Option<f32>>,
    pub h1: Vec<Option<f32>>,
    pub moist: Vec<f32>,
    pub cliff: Vec<f32>,
    pub coast: Vec<f32>,
    pub river: Vec<f32>,
    /// Surface override material and region, by name, on the edge row.
    pub surface: Vec<Option<String>>,
    pub region: Vec<Option<String>>,
    pub biome: Vec<String>,
    /// Trees near the edge, in this world's metres: trunk and crown radius.
    pub trees: Vec<(Vec2, f32)>,
    /// A river runs over the edge row here (`Fields::water` 1).
    pub river_cells: Vec<usize>,
    /// The small shapes of the neighbour's ground behind its edge: for each
    /// cell along the edge and each of `DETAIL_ROWS` rows back from it, the
    /// height less that row's broad profile. Laid into this world as a
    /// mirror image, so hummocks and dune crests carry on as hummocks and
    /// crests rather than as stripes drawn out of the edge row. 0 where the
    /// neighbour doesn't reach. Row 0 is the edge row.
    pub detail: Vec<f32>,
    /// The edge row's broad profile: a moving average of `h0` over what the
    /// neighbour covers.
    pub broad: Vec<Option<f32>>,
    /// The neighbour's open water on its edge row (a river or lake): level
    /// (moved by the difference in sea level), current and ebb.
    pub wet: Vec<Option<Wet>>,
    /// The same for each of `STITCH` rows back from the edge
    /// (`a * STITCH + row`), for `stitch` to lay in mirrored.
    pub wet_rows: Vec<Option<Wet>>,
    /// The neighbour's wetness, cliffiness and region for each cell along the
    /// edge and each of `BAND` rows back from it (`a * band + row`), laid
    /// into this world mirrored like `detail`: drawn out of the edge row
    /// alone, a field's or a lava flow's edge ran on as stripes square to
    /// the seam. Regions are indices + 1 into `region_names` (0 none).
    pub band: usize,
    pub moist_rows: Vec<f32>,
    pub cliff_rows: Vec<f32>,
    pub region_rows: Vec<u8>,
    pub region_names: Vec<String>,
    /// The neighbour's biome (an index into `biome_names`) and whether the
    /// cell is land, by the same rows, for `hand_over_biomes`.
    pub biome_rows: Vec<u8>,
    pub land_rows: Vec<bool>,
    pub biome_names: Vec<String>,
    /// The neighbour's rock, as its world.json gives it, for
    /// `World::seam_rock`.
    pub rock: Vec<(String, f32)>,
    pub strata: Vec<(String, f32)>,
    pub strata_level: Vec<String>,
    pub strata_swell: f32,
}

impl Edge {
    /// The strip off `far`'s edge that faces a world `n` cells across with
    /// sea level `sea`, `far` lying on `side` of it slid `offset` metres.
    /// The neighbour's heights are moved by the difference in sea level.
    pub fn take(far: &World, side: Side, offset: f32, n: usize, sea: f32) -> Edge {
        let f = &far.f;
        let nn = f.n;
        let shift = sea - f.sea;
        let lib = &far.lib;
        let name_of = |id: Mat| lib.materials.iter().find(|m| m.id == id).map(|m| m.name.clone());
        let mut e = Edge {
            side,
            world: far.def.name.clone(),
            h0: vec![None; n],
            h1: vec![None; n],
            moist: vec![0.5; n],
            cliff: vec![0.0; n],
            coast: vec![0.0; n],
            river: vec![1e9; n],
            surface: vec![None; n],
            region: vec![None; n],
            biome: vec![String::new(); n],
            trees: Vec::new(),
            river_cells: Vec::new(),
            detail: vec![0.0; n * DETAIL_ROWS],
            broad: vec![None; n],
            wet: vec![None; n],
            wet_rows: vec![None; n * STITCH],
            band: (BAND as usize).min(nn),
            moist_rows: Vec::new(),
            cliff_rows: Vec::new(),
            region_rows: Vec::new(),
            region_names: f.regions.clone(),
            biome_rows: Vec::new(),
            land_rows: Vec::new(),
            biome_names: lib.biomes.iter().map(|b| b.name.clone()).collect(),
            rock: far.def.rock.clone(),
            strata: far.def.strata.clone(),
            strata_level: far.def.strata_level.clone(),
            strata_swell: far.def.strata_swell,
        };
        let band = e.band;
        e.moist_rows = vec![0.5; n * band];
        e.cliff_rows = vec![0.0; n * band];
        e.region_rows = vec![0; n * band];
        e.biome_rows = vec![0; n * band];
        e.land_rows = vec![false; n * band];
        let off = offset.round() as i64;
        for a in 0..n {
            let fa = a as i64 - off;
            if fa < 0 || fa >= nn as i64 {
                continue;
            }
            let fa = fa as usize;
            let at = |row: usize| {
                let (x, z) = side.far_cell(nn, fa, row);
                z * nn + x
            };
            let (k0, k1) = (at(0), at(1));
            e.h0[a] = Some(f.h[k0] + shift);
            e.h1[a] = Some(f.h[k1] + shift);
            e.moist[a] = f.moist[k0];
            e.cliff[a] = f.cliff[k0];
            e.coast[a] = f.coast_dist[k0];
            e.river[a] = f.river_dist[k0];
            if f.surface[k0] != 0 {
                e.surface[a] = name_of(f.surface[k0]);
            }
            if f.region[k0] != 0 {
                e.region[a] = f.regions.get(f.region[k0] as usize - 1).cloned();
            }
            e.biome[a] = lib.biomes.get(f.biome[k0] as usize).map(|b| b.name.clone()).unwrap_or_default();
            if f.water[k0] == Water::Open {
                e.river_cells.push(a);
            }
            e.wet[a] = f.inland.get(&(k0 as u32)).map(|w| Wet { level: w.level + shift, ..*w });
            for row in 0..STITCH.min(nn) {
                e.wet_rows[a * STITCH + row] = f.inland.get(&(at(row) as u32)).map(|w| Wet { level: w.level + shift, ..*w });
            }
            for row in 0..band {
                let k = at(row);
                e.moist_rows[a * band + row] = f.moist[k];
                e.cliff_rows[a * band + row] = f.cliff[k];
                e.region_rows[a * band + row] = f.region[k];
                e.biome_rows[a * band + row] = f.biome[k];
                e.land_rows[a * band + row] = f.h[k] >= f.sea;
            }
        }
        e.broad = (0..n)
            .map(|a| {
                e.h0[a]?;
                let (lo, hi) = (a.saturating_sub(BROAD), (a + BROAD).min(n - 1));
                let (s, c) = (lo..=hi).filter_map(|k| e.h0[k]).fold((0.0, 0), |(s, c), h| (s + h, c + 1));
                Some(s / c as f32)
            })
            .collect();
        for row in 0..DETAIL_ROWS.min(nn) {
            let h: Vec<Option<f32>> = (0..n)
                .map(|a| {
                    let fa = a as i64 - off;
                    (fa >= 0 && fa < nn as i64).then(|| {
                        let (x, z) = side.far_cell(nn, fa as usize, row);
                        f.h[z * nn + x]
                    })
                })
                .collect();
            for a in 0..n {
                let Some(ha) = h[a] else { continue };
                let (lo, hi) = (a.saturating_sub(BROAD), (a + BROAD).min(n - 1));
                let (s, c) = (lo..=hi).filter_map(|k| h[k]).fold((0.0, 0), |(s, c), h| (s + h, c + 1));
                e.detail[a * DETAIL_ROWS + row] = ha - s / c as f32;
            }
        }
        // The neighbour's trees near the edge, moved into this world's frame.
        let size = n as f32;
        let far_size = f.size;
        for t in &far.trees {
            let p = Vec2::new(t.pos.x, t.pos.z);
            let (back, mine) = match side {
                Side::South => (p.y, Vec2::new(p.x + offset, size + p.y)),
                Side::North => (far_size - p.y, Vec2::new(p.x + offset, p.y - far_size)),
                Side::East => (p.x, Vec2::new(size + p.x, p.y + offset)),
                Side::West => (far_size - p.x, Vec2::new(p.x - far_size, p.y + offset)),
            };
            if back < TREE_MARGIN + t.radius {
                e.trees.push((mine, t.radius));
            }
        }
        e
    }

    /// The height the neighbour's land asks for `depth` cells into this
    /// world at `along`: its broad profile, its small shapes mirrored and
    /// fading (row 0's is h0 - broad, so the row beside the edge meets it), and its
    /// slope across the edge carried on a little way. None where it doesn't
    /// reach.
    fn target(&self, along: usize, depth: usize) -> Option<f32> {
        let (h0, h1, hb) = (self.h0[along]?, self.h1[along]?, self.broad[along]?);
        let g = (h0 - h1).clamp(-1.5, 1.5);
        let d = depth as f32;
        let detail = self.detail[along * DETAIL_ROWS + (depth - 1).min(DETAIL_ROWS - 1)];
        // The detail fades from the first row in, not from the edge line,
        // so the row beside the edge carries all of it: on a cliff face a
        // tenth of the edge row's relief is a metre or more.
        Some(hb + detail * (-(d - 1.0) / DETAIL_RUN).exp() + g * d * (-d / SLOPE_RUN).exp())
    }
}

/// What `blend` found before it changed anything: how far this world's own
/// land missed the neighbour's along the edge.
pub struct Mismatch {
    pub max_step: f32,
    pub mean_step: f32,
    /// Cells along the edge where one side is sea and the other land.
    pub coast_cells: usize,
    pub cells: usize,
}

/// Blend this world's land into each neighbour's over `BAND` metres: heights
/// (carrying the neighbour's slope across the edge a little way), wetness,
/// cliffiness, and a dithered handover of surface overrides and regions.
/// Runs after the chronicle and before water settles. Returns, per edge,
/// how far the land missed before anything changed.
///
/// Heights are blended for all edges at once. Where two edges meet at a
/// corner, each one's pull is a correction to this world's own height, and
/// the two are joined so each edge row lands exactly on its own neighbour
/// (a Coons-style patch): blending one edge after the other would let the
/// second drag the first edge's row off its neighbour for a band's width
/// from the corner.
pub fn blend_all(f: &mut Fields, lib: &Library, edges: &[Edge], seed: u32) -> Vec<Mismatch> {
    let n = f.n;
    let rows = (BAND as usize).min(n);
    let own = f.h.clone();
    // Per edge, per (along, depth): how much of the pull applies (1 at the
    // edge, 0 at the band's far side) and the pull itself, target - own.
    let mut pulls: Vec<Vec<(f32, f32)>> = Vec::with_capacity(edges.len());
    let mut out = Vec::with_capacity(edges.len());
    for e in edges {
        let mut m = Mismatch {
            max_step: 0.0,
            mean_step: 0.0,
            coast_cells: 0,
            cells: 0,
        };
        let mut pull = vec![(0.0f32, 0.0f32); n * rows];
        // The neighbour's region ids as this world numbers them, found the
        // first time each is handed over.
        let mut local: Vec<Option<u8>> = vec![None; e.region_names.len()];
        for a in 0..n {
            let (Some(h0), Some(h1)) = (e.h0[a], e.h1[a]) else { continue };
            let g = (h0 - h1).clamp(-1.5, 1.5);
            {
                let (x, z) = e.side.cell(n, a, 1);
                let h = own[z * n + x];
                let step = (h - (h0 + g * (-1.0 / SLOPE_RUN).exp())).abs();
                m.max_step = m.max_step.max(step);
                m.mean_step += step;
                m.cells += 1;
                if (h >= f.sea) != (h0 >= f.sea) {
                    m.coast_cells += 1;
                }
            }
            let surface = e.surface[a].as_deref().and_then(|s| lib.material(s));
            for depth in 1..=rows {
                let (x, z) = e.side.cell(n, a, depth);
                let k = z * n + x;
                let d = e.side.along_depth(n, x, z).1;
                let w = smoothstep(0.0, BAND, d);
                let target = e.target(a, depth).unwrap_or(own[k]);
                pull[a * rows + depth - 1] = (1.0 - w, target - own[k]);
                // The neighbour's row as far behind its edge as this cell is
                // in front of it.
                let mirror = a * e.band + (depth - 1).min(e.band - 1);
                let (moist, cliff) = (e.moist_rows[mirror], e.cliff_rows[mirror]);
                f.moist[k] = moist + (f.moist[k] - moist) * w;
                f.cliff[k] = cliff + (f.cliff[k] - cliff) * w;
                // Overrides hand over cell by cell rather than averaged; only
                // the near half of the band, where the neighbour still leads.
                let keep = unit(hash2(x as i32, z as i32, seed)) < w * 2.0;
                if !keep {
                    if let Some(s) = surface.filter(|_| unit(hash2(x as i32, z as i32, seed ^ 0x5f0e)) > d / SURFACE_RUN) {
                        if f.surface[k] == 0 {
                            f.surface[k] = s;
                        }
                    }
                    let r = e.region_rows[mirror];
                    if r != 0 && f.region[k] == 0 {
                        let id = match local[r as usize - 1] {
                            Some(id) => id,
                            None => {
                                let id = f.region_id(&e.region_names[r as usize - 1]);
                                local[r as usize - 1] = Some(id);
                                id
                            }
                        };
                        f.region[k] = id;
                    }
                }
            }
        }
        if m.cells > 0 {
            m.mean_step /= m.cells as f32;
        }
        pulls.push(pull);
        out.push(m);
    }
    for (i, e) in edges.iter().enumerate() {
        for a in 0..n {
            for depth in 1..=rows {
                let (x, z) = e.side.cell(n, a, depth);
                let k = z * n + x;
                let (ai, ci) = pulls[i][a * rows + depth - 1];
                // Another edge whose band this cell is also in (a corner).
                let other = edges.iter().enumerate().find_map(|(j, o)| {
                    if j == i {
                        return None;
                    }
                    let (aj, dj) = o.side.along_depth(n, x, z);
                    (dj <= rows as f32).then_some((j, aj, dj))
                });
                f.h[k] = match other {
                    None => own[k] + ai * ci,
                    // The pair is joined once, from the first edge.
                    Some((j, _, _)) if j < i => continue,
                    Some((j, along_j, dj)) => {
                        let (aj, cj) = pulls[j][along_j * rows + dj as usize - 1];
                        let di = depth as f32;
                        // 1 on edge i's row, 0 on edge j's.
                        let s = dj / (di + dj);
                        own[k] + ai * ci * (1.0 - aj * (1.0 - s)) + aj * cj * (1.0 - ai * s)
                    }
                };
            }
        }
    }
    out
}

/// How far in from the edge `stitch` lays a river crossing onto the
/// neighbour's, m.
const STITCH: usize = 24;

/// Where a river crosses the edge, lay the last `STITCH` metres of this
/// world's channel onto the neighbour's: its bed and banks, and its water
/// level. Rivers are carved when the water settles, after `blend_all`, so
/// without this each side's own channel meets the other's banks in a step.
/// Where only the neighbour has water, this world gets it too where the
/// ground now lies under it; where only this world has, the water stays and
/// the ground may rise over it. Runs straight after the water settles.
/// Returns the cells changed, per edge.
pub fn stitch(f: &mut Fields, edges: &[Edge]) -> Vec<usize> {
    let n = f.n;
    let rows = STITCH.min(n);
    let mut out = Vec::with_capacity(edges.len());
    for e in edges {
        let mut changed = 0;
        // Along the edge: within reach of water on either side of it.
        let mut near = vec![false; n];
        for a in 0..n {
            let (x, z) = e.side.cell(n, a, 1);
            if e.wet[a].is_some() || f.inland.contains_key(&((z * n + x) as u32)) {
                for b in a.saturating_sub(STITCH)..(a + STITCH + 1).min(n) {
                    near[b] = true;
                }
            }
        }
        for a in (0..n).filter(|&a| near[a]) {
            for depth in 1..=rows {
                let (x, z) = e.side.cell(n, a, depth);
                // A corner: the other edge's own stitch has the cell.
                if edges.iter().any(|o| o.side != e.side && o.side.along_depth(n, x, z).1 <= rows as f32) {
                    continue;
                }
                let Some(t) = e.target(a, depth) else { continue };
                let k = z * n + x;
                let w = smoothstep(0.0, rows as f32, depth as f32);
                let h = t + (f.h[k] - t) * w;
                if (h - f.h[k]).abs() > 0.01 {
                    f.h[k] = h;
                    changed += 1;
                }
                // Their water as far behind the edge as this cell is in
                // front of it: a channel that crosses square on carries on,
                // and a marsh's pools don't run in as bars.
                let theirs = e.wet_rows[a * STITCH + depth - 1];
                match (f.inland.get_mut(&(k as u32)), theirs) {
                    (Some(mine), Some(t)) => {
                        mine.level = t.level + (mine.level - t.level) * w;
                        mine.flow = [t.flow[0] + (mine.flow[0] - t.flow[0]) * w, t.flow[1] + (mine.flow[1] - t.flow[1]) * w];
                        mine.ebb = mine.ebb.min(t.ebb);
                    }
                    (None, Some(t)) if h < t.level - 0.05 => {
                        f.inland.insert(k as u32, t);
                        f.water[k] = Water::Open;
                    }
                    _ => {}
                }
            }
        }
        out.push(changed);
    }
    out
}

/// Carry the neighbour's biomes on into this world, each cell taking the one
/// mirrored across the edge from it, to a depth that wanders along the edge,
/// frays in blobs and thins out at its end, so where a forest
/// ends at the seam on the far side it doesn't end on the seam's straight
/// line on this one: the line between the two worlds' biomes is ragged and
/// lies inside this world. Only a biome whose ground this world's materials
/// hold (a world reaches its neighbours' biomes, `worldload::reach`), and
/// only where both cells are land or both sea; pinned cells keep theirs.
/// Runs after biome classification and before plants. Returns the cells
/// changed.
pub fn hand_over_biomes(f: &mut Fields, lib: &Library, e: &Edge, seed: u32) -> usize {
    let n = f.n;
    let deepest = ((BIOME_REACH[1] + BIOME_FRAY + BIOME_THIN) as usize).min(n);
    let held = |b: usize| lib.biomes.get(b).is_some_and(|d| lib.material(&d.surface).is_some() && lib.material(&d.subsurface).is_some());
    // The neighbour's biomes as this world's library numbers them.
    let mine: Vec<Option<usize>> = e.biome_names.iter().map(|name| lib.biome(name).filter(|&b| held(b))).collect();
    let mut changed = 0;
    for a in 0..n {
        if e.h0[a].is_none() {
            continue;
        }
        // Noise sits mostly within +-0.3, so it is stretched to use the
        // whole reach; at half that it held near the middle and the end of
        // the handover ran as a line parallel to the seam.
        let wander = (super::noise::fbm2(a as f32 * 0.02, 3.7, 3, seed) * 1.6 + 0.5).clamp(0.0, 1.0);
        let reach = BIOME_REACH[0] + (BIOME_REACH[1] - BIOME_REACH[0]) * wander;
        for depth in 1..=deepest {
            let (x, z) = e.side.cell(n, a, depth);
            let k = z * n + x;
            let fray = super::noise::fbm2(x as f32 * 0.05, z as f32 * 0.05, 2, seed ^ 0x9e37) * BIOME_FRAY;
            // The last stretch thins out cell by cell rather than stopping.
            let thin = ((depth as f32 - (reach + fray)) / BIOME_THIN + 0.5).clamp(0.0, 1.0);
            let gone = thin > 0.0 && unit(hash2(x as i32, z as i32, seed ^ 0x51ab)) < thin;
            // The neighbour's cell as far behind its edge as this one is in
            // front: mirrored, so a row of fields or a marsh's channels
            // carries on as fields and channels, not as bars drawn out of
            // the edge row.
            let mirror = a * e.band + (depth - 1).min(e.band - 1);
            let Some(b) = mine.get(e.biome_rows[mirror] as usize).copied().flatten() else { continue };
            if gone || (f.h[k] >= f.sea) != e.land_rows[mirror] || f.biome_pin.contains_key(&(k as u32)) {
                continue;
            }
            if f.biome[k] != b as u8 {
                f.biome[k] = b as u8;
                changed += 1;
            }
        }
    }
    changed
}

/// Distances that cross the edge: a cell near it may be nearer the
/// neighbour's coast or river than any of its own. And near the edge the
/// coast distance leans toward the neighbour's own number, which knows
/// nothing of this world's coast: the biomes read it, and the two sides
/// must agree where they meet. Runs after `Fields::derive`.
pub fn fix_distances(f: &mut Fields, e: &Edge) {
    let n = f.n;
    let reach = 600usize.min(n);
    for a in 0..n {
        if e.h0[a].is_none() {
            continue;
        }
        let (c0, r0) = (e.coast[a], e.river[a]);
        for depth in 1..=reach {
            let (x, z) = e.side.cell(n, a, depth);
            let k = z * n + x;
            let d = depth as f32;
            if f.h[k] >= f.sea {
                let via = if c0 > 0.0 { c0 + d } else { d };
                f.coast_dist[k] = f.coast_dist[k].min(via);
            } else {
                let via = if c0 < 0.0 { -c0 + d } else { d };
                f.coast_dist[k] = -(-f.coast_dist[k]).min(via);
            }
            f.river_dist[k] = f.river_dist[k].min(r0 + d);
            // Lean toward the neighbour's number across the band, where
            // both sides agree on land or sea.
            let own = f.coast_dist[k];
            if (own > 0.0) == (c0 > 0.0) && d < BAND {
                let w = smoothstep(0.0, BAND, d);
                f.coast_dist[k] = c0 + (own - c0) * w;
            }
        }
    }
}

/// Drop this world's trees that would stand in a neighbour's crown, so the
/// two never grow through each other when they are drawn side by side.
/// Returns how many went.
pub fn clear_trees(trees: &mut Vec<Tree>, e: &Edge) -> usize {
    if e.trees.is_empty() {
        return 0;
    }
    // A grid over the neighbour's trees, cells as wide as the furthest two
    // crowns can reach, so each of this world's trees (hundreds of
    // thousands on a shrubby world) looks only at the few near it.
    let reach = (e.trees.iter().map(|t| t.1).fold(0.0, f32::max) + trees.iter().map(|t| t.radius).fold(0.0, f32::max)) * 0.6;
    let cell = reach.max(1.0);
    let key = |p: Vec2| ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32);
    let mut grid: std::collections::HashMap<(i32, i32), Vec<(Vec2, f32)>> = std::collections::HashMap::new();
    for &t in &e.trees {
        grid.entry(key(t.0)).or_default().push(t);
    }
    let before = trees.len();
    trees.retain(|t| {
        let p = Vec2::new(t.pos.x, t.pos.z);
        let (cx, cz) = key(p);
        !(cx - 1..=cx + 1).any(|x| (cz - 1..=cz + 1).any(|z| grid.get(&(x, z)).is_some_and(|near| near.iter().any(|&(q, r)| p.distance(q) < (r + t.radius) * 0.6))))
    });
    before - trees.len()
}

/// `--seam`: how the built world meets each neighbour, a line or two each.
pub fn report(w: &World, e: &Edge) -> String {
    let f = &w.f;
    let n = f.n;
    let (mut worst, mut sum, mut cells, mut coast, mut biome) = (0f32, 0f32, 0usize, 0usize, 0usize);
    let mut runs: Vec<(usize, usize, String, String)> = Vec::new();
    // Runs of cells along the edge where the step is over a metre: first,
    // last, worst.
    let mut steps: Vec<(usize, usize, f32)> = Vec::new();
    for a in 0..n {
        let (Some(h0), Some(h1)) = (e.h0[a], e.h1[a]) else { continue };
        let (x, z) = e.side.cell(n, a, 1);
        let k = z * n + x;
        let step = (f.h[k] - (h0 + (h0 - h1).clamp(-1.5, 1.5) * (-1.0 / SLOPE_RUN).exp())).abs();
        worst = worst.max(step);
        if step > 1.0 {
            match steps.last_mut() {
                Some(r) if r.1 + 1 == a => {
                    r.1 = a;
                    r.2 = r.2.max(step);
                }
                _ => steps.push((a, a, step)),
            }
        }
        sum += step;
        cells += 1;
        if (f.h[k] >= f.sea) != (h0 >= f.sea) {
            coast += 1;
        }
        let mine = w.lib.biomes.get(f.biome[k] as usize).map(|b| b.name.as_str()).unwrap_or("");
        if mine != e.biome[a] {
            biome += 1;
            match runs.last_mut() {
                Some(r) if r.1 + 1 == a && r.2 == mine && r.3 == e.biome[a] => r.1 = a,
                _ => runs.push((a, a, mine.to_string(), e.biome[a].clone())),
            }
        }
    }
    let mut s = format!(
        "{} edge, against {}: {} cells; height step worst {:.2} m, mean {:.3} m; coast disagrees on {} cells; biome differs on {} cells",
        e.side.name(),
        e.world,
        cells,
        worst,
        sum / cells.max(1) as f32,
        coast,
        biome
    );
    // What the band has to climb: the neighbour's edge row against this
    // world's own land past the band, every 128 m along.
    let past = (BAND as usize + 1).min(n);
    let mut climb = String::new();
    for a in (0..n).step_by(128) {
        let Some(h0) = e.h0[a] else { continue };
        let (x, z) = e.side.cell(n, a, past);
        climb.push_str(&format!(" {a}: {:.0}/{:.0}", h0 - f.sea, f.h[z * n + x] - f.sea));
    }
    s.push_str(&format!("\n  over the sea, the neighbour's edge / this world {past} m in, along the edge:{climb}"));
    for r in &steps {
        s.push_str(&format!("\n  {}..{}: steps up to {:.2} m", r.0, r.1, r.2));
    }
    for r in runs.iter().filter(|r| r.1 - r.0 >= 4) {
        s.push_str(&format!("\n  {}..{}: {} here, {} there", r.0, r.1, r.2, r.3));
    }
    // River water on the neighbour's edge, in runs; a run is met when this
    // world has open water or sea within a few cells of it on its own edge.
    let wet = |a: usize| {
        (1..=3).any(|d| {
            let (x, z) = e.side.cell(n, a, d);
            let k = z * n + x;
            f.water[k] == Water::Open || f.h[k] < f.sea
        })
    };
    let mut rivers: Vec<(usize, usize)> = Vec::new();
    for &a in &e.river_cells {
        match rivers.last_mut() {
            Some(r) if a <= r.1 + 2 => r.1 = a,
            _ => rivers.push((a, a)),
        }
    }
    // This world's own river water on its edge row, in runs, to line up
    // against the neighbour's.
    let mut own: Vec<(usize, usize)> = Vec::new();
    for a in 0..n {
        let (x, z) = e.side.cell(n, a, 1);
        if f.water[z * n + x] != Water::Open {
            continue;
        }
        match own.last_mut() {
            Some(r) if a <= r.1 + 2 => r.1 = a,
            _ => own.push((a, a)),
        }
    }
    for &(a0, a1) in &rivers {
        let met = (a0.saturating_sub(8)..(a1 + 9).min(n)).any(wet);
        let here: Vec<String> = own.iter().filter(|r| r.1 + 12 >= a0 && r.0 <= a1 + 12).map(|r| format!("{}..{}", r.0, r.1)).collect();
        if met {
            let here = if here.is_empty() { "the sea".to_string() } else { here.join(", ") };
            s.push_str(&format!("\n  river on the neighbour's edge at {a0}..{a1}: met by {here}"));
        } else {
            s.push_str(&format!("\n  river on the neighbour's edge at {a0}..{a1}: nothing meets it yet"));
        }
    }
    for r in own.iter().filter(|r| !rivers.iter().any(|q| q.1 + 12 >= r.0 && q.0 <= r.1 + 12)) {
        s.push_str(&format!("\n  river on this edge at {}..{} runs into the neighbour's dry land", r.0, r.1));
    }
    s
}
