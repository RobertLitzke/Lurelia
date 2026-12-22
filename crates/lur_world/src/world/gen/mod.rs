//! Terrain generation. Pure functions of a `WorldSpec`: any column or chunk can be
//! generated on any thread in any order and comes out the same, at any level of
//! detail, because coarse voxels sample the same functions at coarser spacing.

use crate::world::material::Mat;
use super::canopy::Blob;
use super::material::*;
use super::matlib;
use super::noise::*;
use super::spec::WorldSpec;
use super::stamp::{Press, Stamp};
use crate::util::FxHashMap as HashMap;
use glam::{Vec2, Vec3};
use super::{canopy, city, drawn, falls, far, fields, flora, material, noise, rivers, route, ruin, season, shape, surf, weather};

mod atlas;
mod column;
mod decay;
mod grids;
mod layers;
mod structures;
mod studio;
mod threads;
mod trees;

pub use atlas::*;
pub use column::*;
pub(crate) use column::bank_map;
pub use decay::*;
use structures::draw_structures;
pub use studio::*;
pub use trees::*;

/// Voxels per metre.
pub const VPM: f32 = 4.0;

/// Edge of one voxel, metres.
pub const VOXEL: f32 = 0.25;

/// Chunk edge in voxels (at its own level of detail).
pub const CHUNK: i32 = 32;

/// Neighbour data around a chunk for meshing. Sloped ground averages the
/// surfaces in a 4x4 block of columns around each corner, four levels up and
/// down (mesh::REACH), so the mesher needs two columns of margin across and
/// six levels of margin above and below.
pub const M: usize = 2;

pub const MY: usize = 6;

/// Padded chunk edge across and height.
pub const PAD: usize = 32 + 2 * M;

pub const PADY: usize = 32 + 2 * MY;

pub const PAD3: usize = PAD * PAD * PADY;

pub const CHUNK3: usize = 32 * 32 * 32;

#[inline]
pub fn pidx(x: usize, y: usize, z: usize) -> usize {
    (y * PAD + z) * PAD + x
}

#[inline]
pub fn cidx(x: usize, y: usize, z: usize) -> usize {
    (y * 32 + z) * 32 + x
}

/// A vertical stack of chunks at one level of detail. Level `lod` voxels are
/// `2^lod` base voxels across, so the column covers `32 << lod` base voxels.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ColKey {
    pub lod: u8,
    pub x: i32,
    pub z: i32,
}

impl ColKey {
    pub fn size_vox(&self) -> i32 {
        CHUNK << self.lod
    }
    pub fn size_m(&self) -> f32 {
        self.size_vox() as f32 * VOXEL
    }
    /// The column's footprint in metres, as (minimum, maximum) on x and z.
    pub fn footprint_m(&self) -> (glam::Vec2, glam::Vec2) {
        let w = self.size_m();
        let lo = glam::Vec2::new(self.x as f32 * w, self.z as f32 * w);
        (lo, lo + glam::Vec2::splat(w))
    }

    pub fn parent(&self) -> ColKey {
        ColKey {
            lod: self.lod + 1,
            x: self.x.div_euclid(2),
            z: self.z.div_euclid(2),
        }
    }
    pub fn children(&self) -> [ColKey; 4] {
        let l = self.lod - 1;
        let (x, z) = (self.x * 2, self.z * 2);
        [
            ColKey { lod: l, x, z },
            ColKey { lod: l, x: x + 1, z },
            ColKey { lod: l, x, z: z + 1 },
            ColKey { lod: l, x: x + 1, z: z + 1 },
        ]
    }
    /// Horizontal distance in metres from a point to this column's footprint.
    pub fn dist_m(&self, px: f32, pz: f32) -> f32 {
        let s = self.size_m();
        let x0 = self.x as f32 * s;
        let z0 = self.z as f32 * s;
        let dx = (x0 - px).max(px - (x0 + s)).max(0.0);
        let dz = (z0 - pz).max(pz - (z0 + s)).max(0.0);
        (dx * dx + dz * dz).sqrt()
    }
}

/// Player edits, keyed by base-level chunk, then by index within the chunk.
pub type EditMap = HashMap<(i32, i32, i32), HashMap<u16, Mat>>;

pub struct Generator {
    pub spec: WorldSpec,
    pub world_vox: i32,
    pub height_vox: i32,
    seeds: [u32; 16],
    /// A world built from a chronicle: when present, terrain, materials, trees
    /// and structures come from its fields instead of the noise island.
    pub world: Option<std::sync::Arc<super::fields::World>>,
    /// Plants the EDIT page is showing (src/editor), drawn on top of whatever
    /// the world has there. The generator runs on the streamer's worker
    /// threads, so the list is shared rather than owned, and a change to it is
    /// followed by `Streamer::regen_area` over the ground it covers.
    pub studio: std::sync::Arc<std::sync::RwLock<Vec<Tree>>>,
    /// The EDIT page's studio floor, if it is laid (src/editor/studio.rs).
    pub studio_floor: std::sync::Arc<std::sync::RwLock<Option<StudioFloor>>>,
    /// Which generator the per-thread column-height cache holds heights for
    /// (see `column_h`). A clone shares it, since a clone generates the same
    /// land; a new world gets a new one and the cache is dropped.
    ground_epoch: u64,
    /// Where the world is in the year (world/season.rs `Turn`), packed into
    /// one word. The generator runs on the streamer's worker threads, so the
    /// turn is shared rather than owned, and `Streamer::set_turn` is what
    /// moves it and then has the loaded columns built again.
    turn: std::sync::Arc<std::sync::atomic::AtomicU32>,
    /// An atlas's tiles (world/tiles.rs), each with a generator of its own;
    /// empty for a single world. With tiles, `world` is the start tile's and
    /// every position-taking function here passes the point to the tile that
    /// holds it, in that tile's own coordinates (`Generator::atlas`).
    pub tiles: Vec<TileGen>,
    /// In a tile of an atlas: where every tile lies (atlas metres, this one
    /// first) and the turn each shows, so lying snow can break up across a
    /// seam instead of stopping on it (`lying_snow`). Empty otherwise.
    beside: Vec<(Vec2, f32, std::sync::Arc<std::sync::atomic::AtomicU32>)>,
    /// An atlas tile's trees (world/far.rs): the far copies, which every
    /// level from `far::FAR_LOD` up draws, and the whole trees while the
    /// tile is near (`set_near_trees`). The start tile keeps its whole trees
    /// in its world, where the creatures read them, and has no near set.
    far_trees: Option<std::sync::Arc<super::far::TreeSet>>,
    near_trees: std::sync::RwLock<Option<std::sync::Arc<super::far::TreeSet>>>,
    /// The cells near river and lake water, for a world that turfs its banks
    /// (`column::bank_map`): distance to the water's edge and its level.
    banks: HashMap<u32, (f32, f32)>,
    /// How much those banks are turfed (`WorldDef::bank_turf`).
    bank_turf: f32,
    /// The stone at their foot and how much of it (`BankDress::foot`).
    bank_foot: (Mat, f32),
}

const S_COAST: usize = 0;

const S_WARP: usize = 1;

const S_HILL: usize = 2;

const S_RIDGE: usize = 3;

const S_RMASK: usize = 4;

const S_CLIFF: usize = 5;

const S_SEACLIFF: usize = 6;

const S_DETAIL: usize = 7;

const S_MOIST: usize = 8;

const S_CARVE: usize = 9;

const S_STRATA: usize = 10;

const S_TREE: usize = 11;

const S_FOREST: usize = 12;

const S_BEACH: usize = 13;

const S_LEAF: usize = 14;

/// Per-column surface data used while filling voxels.
#[derive(Clone, Copy, Default)]
struct ColInfo {
    /// Field cell index (chronicle worlds only).
    cell: u32,
    /// The cell whose biome colours the top voxel: `cell` well inside a
    /// biome, a neighbour a few metres off near an edge (`fringe_cell`).
    fringe: u32,
    h: f32,
    amp: f32,
    slope: f32,
    cliff: f32,
    beach: f32,
    strata_off: f32,
    /// A slow noise (about -1 to 1) the strata boundaries ride on when the
    /// world sets `strata_swell`; 0 otherwise.
    swell: f32,
    dirt: f32,
    /// The height above which this column is permanently snow (its snow
    /// line, give or take a little noise).
    snow: f32,
    /// Snow lying on this column because of the season rather than the
    /// height (world/season.rs): the ground takes it whatever it is made of.
    lying: bool,
    /// City street surface over this column (0 none): decided per column so
    /// kerbs are straight.
    street: Mat,
    /// The surface laid on this column (0 none): its cell's, but decided per
    /// column along a crisp border (`laid_surface`).
    laid: Mat,
    /// Under a volumetric tower: 1 if the column is within one's bounds, 2 if
    /// a tower raised it (then `under` is the ground beneath).
    tower: u8,
    under: f32,
    /// Over a tower raised column holding water (a lake on its top): the
    /// rock stops at the lake bed, the cell's height. Infinite elsewhere.
    cap: f32,
    /// How turfed this column's ground is as a river or lake bank, 0 to 1:
    /// the world's `bank_turf` on a bank (`column::bank_map`), 0 elsewhere;
    /// and that water's level.
    bank: f32,
    bank_level: f32,
    /// The loose stone at that bank's foot, and how much of it.
    bank_foot: (Mat, f32),
}

impl Generator {
    pub fn new(spec: WorldSpec) -> Self {
        let mut seeds = [0u32; 16];
        for (i, s) in seeds.iter_mut().enumerate() {
            *s = hash32(spec.seed.wrapping_mul(0x9e37_79b9).wrapping_add((i as u32).wrapping_mul(0x85eb_ca6b)));
        }
        Self {
            world_vox: (spec.size_m * VPM) as i32,
            height_vox: (spec.height_m * VPM) as i32,
            spec,
            seeds,
            world: None,
            studio: Default::default(),
            studio_floor: Default::default(),
            ground_epoch: next_ground_epoch(),
            turn: std::sync::Arc::new(std::sync::atomic::AtomicU32::new(super::season::Turn::default().pack())),
            tiles: Vec::new(),
            beside: Vec::new(),
            far_trees: None,
            near_trees: std::sync::RwLock::new(None),
            banks: HashMap::default(),
            bank_turf: 0.0,
            bank_foot: (0, 0.0),
        }
    }

    /// How lush the plants are at (x, z) (world/site.rs), 0.5 where nothing
    /// says.
    pub fn lush(&self, x: f32, z: f32) -> f32 {
        if !crate::world::site::lush_on() {
            return 0.5;
        }
        self.world_at(x, z).and_then(|(w, at)| w.site.as_ref().map(|s| s.lush_scaled(x - at.x, z - at.y))).unwrap_or(0.5)
    }

    /// The far cover the biome at (x, z) names in place of grass, if any.
    pub fn far_card(&self, x: f32, z: f32) -> Option<crate::world::fields::FarCard> {
        self.world_at(x, z).and_then(|(w, at)| w.biome_mats.get(w.f.biome[w.f.idx(x - at.x, z - at.y)] as usize)?.far)
    }

    /// The biome index at (x, z), from the tile that holds it.
    fn biome_at(&self, x: f32, z: f32) -> u8 {
        self.world_at(x, z).map_or(0, |(w, at)| w.f.biome[w.f.idx(x - at.x, z - at.y)])
    }

    /// Where the world is in the year, as the column being built sees it.
    pub fn turn(&self) -> super::season::Turn {
        super::season::Turn::unpack(self.turn.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Put the world in another part of the year. Columns already built keep
    /// the season they were built in until they are built again, which is
    /// what `Streamer::set_turn` sees to.
    pub fn set_turn(&self, t: super::season::Turn) {
        self.turn.store(t.pack(), std::sync::atomic::Ordering::Relaxed);
        for tile in &self.tiles {
            if let Some(w) = &tile.gen.world {
                tile.gen.set_turn(tile_turn(w, t));
            }
        }
    }

    /// How deep the season's snow lies on this world's column at (x, z)
    /// metres: the turn's own, except in an atlas tile within `SEAM_BAND` of
    /// a seam, where each tile's snow takes its share of the ground
    /// (`drawn::seam_shares`) in ragged patches, so a winter tile's snow
    /// thins out into a snowless neighbour rather than ending on the edge.
    fn lying_snow(&self, own: u32, x: f32, z: f32) -> u32 {
        let Some((at, size, _)) = self.beside.first() else { return own };
        let p = *at + Vec2::new(x, z);
        let inside = Vec2::new(x, z).min(Vec2::splat(*size) - Vec2::new(x, z)).min_element();
        if inside > super::drawn::SEAM_BAND {
            return own;
        }
        let rects: Vec<(Vec2, f32)> = self.beside.iter().map(|b| (b.0, b.1)).collect();
        let shares = super::drawn::seam_shares(&rects, p);
        // Patches tens of metres across with ragged edges, the same noise on
        // both sides of the seam (atlas coordinates, fixed seed).
        let n = fbm2(p.x * 0.025, p.y * 0.025, 3, 0x5a0e_d6e5) + 0.25 * perlin2(p.x * 0.11, p.y * 0.11, 0x5a0e_d6e6);
        let u = (0.5 + 1.5 * n).clamp(0.0, 0.9999);
        let mut acc = 0.0;
        for (i, s) in shares.iter().enumerate() {
            acc += s;
            if u < acc {
                return if i == 0 { own } else { super::season::Turn::unpack(self.beside[i].2.load(std::sync::atomic::Ordering::Relaxed)).snow };
            }
        }
        own
    }

    /// A generator for a chronicle-built world.
    pub fn with_world(world: std::sync::Arc<super::fields::World>) -> Self {
        let d = &world.def;
        let spec = WorldSpec {
            seed: d.seed,
            size_m: d.size_m,
            height_m: d.height_m,
            sea_level_m: d.sea_level_m,
            snow_line_m: d.snow_line_m.unwrap_or(72.0),
            ..WorldSpec::default()
        };
        let mut g = Self::new(spec);
        (g.bank_turf, g.banks) = column::bank_map(&world);
        if let Some((name, d)) = world.def.bank_dress.as_ref().and_then(|d| d.foot.as_ref().map(|n| (n, d))) {
            g.bank_foot = (world.lib.material(name).unwrap_or(0), d.foot_share.unwrap_or(0.4).clamp(0.0, 1.0));
        }
        g.world = Some(world);
        g.ground_epoch = next_ground_epoch();
        g
    }

    /// A flat grassy spot near the east coast, looking out to sea.
    pub fn spawn_point(&self) -> (Vec3, f32) {
        if let Some(w) = &self.world {
            // An atlas starts at its start tile's spawn, wherever that tile lies.
            let at = self.tiles.iter().find(|t| t.gen.world.as_ref().is_some_and(|tw| std::sync::Arc::ptr_eq(tw, w))).map_or(Vec2::ZERO, |t| t.at);
            return (w.spawn + Vec3::new(at.x, 0.0, at.y), w.spawn_yaw);
        }
        let s = &self.spec;
        let w = s.size_m;
        let cz = s.island_centre[1] * w;
        let sea = s.sea_level_m;
        let mut best = (Vec3::new(w * 0.5, sea + 10.0, w * 0.5), f32::MAX);
        let mut x = s.island_centre[0] * w;
        // Walk east until the ground reaches the sea, remembering the last good spot.
        let mut last_land = x;
        while x < w {
            let h = self.height(x, cz);
            if h < sea + 1.0 {
                break;
            }
            last_land = x;
            x += 2.0;
        }
        for dz in (-60i32..=60).step_by(4) {
            for back in (20..=70).step_by(5) {
                let px = last_land - back as f32;
                let pz = cz + dz as f32;
                let h = self.height(px, pz);
                if h < sea + 3.0 {
                    continue;
                }
                let hx = self.height(px + 1.0, pz);
                let hz = self.height(px, pz + 1.0);
                let slope = ((hx - h).powi(2) + (hz - h).powi(2)).sqrt();
                if slope > 0.35 {
                    continue;
                }
                // No trees in the way, and the ground falls away toward the sea.
                let clear = self
                    .trees_near(px - 6.0, pz - 6.0, px + 14.0, pz + 6.0)
                    .iter()
                    .all(|t| ((t.pos.x - px).powi(2) + (t.pos.z - pz).powi(2)).sqrt() > t.radius + 2.5);
                if !clear {
                    continue;
                }
                let mut blocked = false;
                let mut x = px + 4.0;
                while x < last_land + 10.0 {
                    if self.height(x, pz) > h + 1.0 {
                        blocked = true;
                        break;
                    }
                    x += 3.0;
                }
                if blocked {
                    continue;
                }
                // Prefer flat ground with a little height and few trees in the view.
                let in_view = self
                    .trees_near(px + 4.0, pz - 12.0, px + 40.0, pz + 12.0)
                    .iter()
                    .filter(|t| t.pos.x > px + 2.0 && (t.pos.z - pz).abs() < (t.pos.x - px) * 0.6 + 2.0)
                    .count();
                let score = slope * 20.0 + (h - (sea + 9.0)).abs() * 0.4 + dz.abs() as f32 * 0.05 + in_view as f32 * 1.5;
                if score < best.1 {
                    best = (Vec3::new(px, h, pz), score);
                }
            }
        }
        // Yaw 0 looks along -Z in our camera; the sea is +X, so turn right.
        (best.0, -std::f32::consts::FRAC_PI_2)
    }
}

/// The largest axis distance (L-infinity) from `p` to the nearest point of
/// segment a-b: under half a voxel means the segment passes through p's voxel.
pub(crate) fn seg_box_dist(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
    (p - (a + ab * t)).abs().max_element()
}

pub(crate) fn seg_dist2(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    (a + ab * t - p).length_squared()
}
