//! World-scale fields: everything the chronicle's processes decide about a world,
//! computed once when the world loads and then read by the chunk generator from
//! any thread. Height, rock layers, biome, burn age, strangeness and what caused
//! each place live on a 1 m grid; trees, structures and buried items are lists
//! with a coarse spatial index.

use crate::world::material::Mat;
use super::gen::Tree;
use super::shape::Shape;
use crate::library::Library;
use crate::util::FxHashMap as HashMap;
use glam::{Vec2, Vec3};
use serde::Deserialize;
use super::{falls, realm_map, seam, shape, surf, tide};

mod def;
mod grid;
mod placed;
mod race;
mod shooter;
mod tower;

pub use def::*;
pub use grid::*;
pub use placed::*;
pub use race::*;
pub use shooter::*;
pub use tower::*;

/// Grid cell, metres.
pub const CELL: f32 = 1.0;

/// Spatial index cell for trees and structures, metres.
pub const BUCKET: f32 = 16.0;

/// How many threads a world build spreads its per-cell stages over.
/// VOXEL_BUILD_THREADS sets it; 1 runs them as one pass, which is how a
/// threaded stage is checked against itself.
pub fn build_threads() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        lur_base::knob::VOXEL_BUILD_THREADS
            .parse::<usize>()
            .filter(|n| *n > 0)
            .unwrap_or_else(|| std::thread::available_parallelism().map(|t| t.get()).unwrap_or(4))
            .min(32)
    })
}

/// The seed scheme a world without a `seeds` line uses.
pub const SEEDS_NOW: u32 = 2;

/// Per-biome material ids, resolved once.
#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct BiomeMats {
    pub surface: Mat,
    pub subsurface: Mat,
    pub rock: Mat,
    /// How far this biome's ground reaches across its edges, metres (0: a
    /// hard edge, and no other biome reaches into it either).
    pub fringe: f32,
    /// The biome's `far_cover`, if it has one.
    pub far: Option<FarCard>,
}

/// The card a biome's ground carries from afar in place of grass
/// (`library::FarCover`, drawn by mesh/sprites.rs).
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct FarCard {
    /// The ground it stands on, the biome's surface: not a path or a rock
    /// in it.
    pub ground: Mat,
    /// The sprite layer, or None where nothing stands.
    pub layer: Option<u8>,
    pub tint: Mat,
    /// Metres tall at full detail.
    pub height: f32,
    pub share: f32,
}

impl FarCard {
    /// `def` on ground `ground`, its tint looked up by `mat`.
    pub fn new(def: &crate::library::FarCover, ground: Mat, mat: impl Fn(&str) -> Option<Mat>) -> FarCard {
        use crate::library::FarCard as Card;
        use crate::mesh::sprites::layer;
        let (l, height, share) = match def.card {
            Card::Heath => (Some(layer::HEATH_PATCH as u8), 0.6, 0.9),
            Card::Scrub => (Some(layer::SCRUB_PATCH as u8), 1.0, 0.2),
            Card::None => (None, 0.0, 0.0),
        };
        FarCard {
            ground,
            layer: l,
            tint: def.tint.as_deref().and_then(mat).unwrap_or(ground),
            height: def.height.unwrap_or(height),
            share: def.share.unwrap_or(share),
        }
    }
}

/// A loaded, built world: its settings, the library, the fields and the lists
/// the generator stamps.
pub struct World {
    pub def: WorldDef,
    /// This world's own grading over the style's look (`look.json`), if it
    /// has one; applied in `main::show_world`.
    pub look: Option<crate::library::WorldLook>,
    #[allow(dead_code)] // where the world was loaded from, for tools
    pub dir: std::path::PathBuf,
    pub lib: Library,
    pub f: Fields,
    pub shapes: Vec<Shape>,
    pub placed: Vec<Placed>,
    /// Material ids that are a door leaf. A door on a structure being kept
    /// up is drawn as a platform rather than pressed into the terrain
    /// (`platforms::doors_in`), so the generator skips these.
    pub doors: Vec<Mat>,
    pub placed_grid: HashMap<(i32, i32), Vec<u32>>,
    pub trees: Vec<Tree>,
    pub tree_grid: HashMap<(i32, i32), Vec<u32>>,
    pub items: Vec<Item>,
    /// One per item: a key that names it whatever else changes in the
    /// chronicle (`chronicle::item_keys`), which is what the save remembers
    /// a find by.
    pub item_keys: Vec<u32>,
    pub pois: Vec<Poi>,
    /// Named stretches of ground, and the signs that say so (world/places.rs).
    pub areas: Vec<super::places::Area>,
    pub signs: Vec<super::places::Sign>,
    /// Point lights this world places (event `lamp`): the only thing that
    /// lights anything with a roof over it. See `lur_scene/src/lamps.rs`.
    pub lamps: Vec<WorldLamp>,
    /// The light its glowing things throw after dark, and its lighthouses'
    /// turning lamps (world/glow.rs). Kept apart from `lamps`, which the
    /// survey measures.
    pub glows: Vec<super::glow::Glow>,
    pub beacons: Vec<super::glow::Beacon>,
    /// The light its caves' glowing linings throw, at every hour
    /// (`glow::lining_lights`).
    pub cave_lights: Vec<super::glow::Glow>,
    /// The open ends of the cave tubes of a kind (`cave::mouths`): the only
    /// places, with their skylights, where such a cave meets the sky.
    pub cave_mouths: Vec<glam::Vec3>,
    /// Steam, smoke: what breathes particles all the time (`WorldVent`).
    pub vents: Vec<WorldVent>,
    pub biome_mats: Vec<BiomeMats>,
    /// Bedrock bands: (material, cumulative weight).
    pub rock: Vec<(Mat, f32)>,
    /// Rock formations: (material, base height), sorted by height.
    pub strata: Vec<(Mat, f32)>,
    /// Strata materials that are level lines (old water marks), not beds:
    /// neither folding nor `strata_swell` moves them.
    pub strata_level: Vec<Mat>,
    /// Each neighbour's rock, drawn a little way into this world so a cliff
    /// that crosses the seam keeps its beds (`rock_near`).
    pub seam_rock: Vec<SeamRock>,
    pub tubes: Vec<Tube>,
    /// The cave kinds its tubes name (`Tube::cave`), resolved for the
    /// generator (world/cave.rs).
    pub caves: Vec<super::cave::Cave>,
    /// Volumetric rock towers (event `tower`).
    pub towers: Vec<Tower>,
    /// Skeletons drawn as volumes (event `skeleton`).
    pub bones: super::bones::Bones,
    /// Plants the chronicle placed by hand (ledges).
    pub growths: Vec<Growth>,
    /// Placed structures that stand only some of the time (`place` `when`),
    /// by index into `placed`.
    pub when: Vec<(u32, When)>,
    /// Whether each placed structure is drawn now; the game flips these for
    /// the ones in `when` and regenerates the ground they stand on.
    pub shown: Vec<std::sync::atomic::AtomicBool>,
    /// Per placed structure, which of its voxels still stand after decay and
    /// gravity (`gen::standing_map`); None where nothing decayed.
    pub standing: Vec<Option<Vec<u64>>>,
    /// Buildings, decks and piers imported from map data (city worlds).
    pub city: super::city::City,
    /// The towns as their people know them (events `town`, `village`).
    pub towns: Vec<super::town::life::TownLife>,
    /// Routed lines and what is built along them (world/route).
    pub ribbons: super::route::ribbon::Ribbons,
    /// Racing circuits (event `circuit`): their centrelines, for a race.
    pub circuits: Vec<Circuit>,
    /// Flag lines and kites in the wind (events `flags`, `kites`; world/cloth.rs).
    pub cloth: super::cloth::Cloth,
    /// Holes that empty at dusk (event `roost`; creatures/roost.rs).
    pub roosts: Vec<crate::defs::land::RoostDef>,
    /// What the ground offers, measured once (world/survey): set when the
    /// game loads a world it can be explored in, None otherwise.
    pub survey: Option<super::survey::Survey>,
    /// What each patch of ground offers a plant (world/site.rs), measured
    /// before the plants are placed.
    pub site: Option<super::site::Site>,
    /// Realm looks (`WorldDef::realm_looks`): ground swaps as (realm, by
    /// its index in the site's realm table, material from, material to),
    /// and each realm's mist. Empty unless the world asks for them.
    pub realm_swaps: Vec<(u8, Mat, Mat)>,
    pub realm_mist: Vec<(u8, f32)>,
    pub spawn: Vec3,
    pub spawn_yaw: f32,
    /// What each event did, in order, for the gazetteer and `--validate`.
    pub log: Vec<String>,
    pub warnings: Vec<String>,
    pub build_ms: f32,
}

impl World {
    /// Gather the realm looks this world draws (`WorldDef::realm_looks`),
    /// once the site fields and their realm map are built.
    pub fn realm_looks(&mut self) {
        if !self.def.realm_looks {
            return;
        }
        let Some(site) = self.site.as_ref() else { return };
        let mut names: Vec<(Mat, String)> = Vec::new();
        for (k, name) in site.realms.names.iter().enumerate().skip(1) {
            let Some(r) = self.lib.realms.iter().find(|r| &r.name == name) else { continue };
            for (a, b) in &r.ground {
                if let (Some(am), Some(bm)) = (self.lib.material(a), self.lib.material(b)) {
                    self.realm_swaps.push((k as u8, am, bm));
                    names.push((bm, b.clone()));
                }
            }
            if r.mist > 0.0 {
                self.realm_mist.push((k as u8, r.mist));
            }
        }
        // How much ground each realm turns, for the gazetteer: biome
        // surfaces only, before streets, slopes and snow.
        if self.realm_swaps.is_empty() || self.biome_mats.is_empty() {
            return;
        }
        let mut turned = std::collections::BTreeMap::<String, usize>::new();
        let cell = self.f.size / self.f.n as f32;
        for i in 0..self.f.biome.len() {
            let Some(bm) = self.biome_mats.get(self.f.biome[i] as usize) else { continue };
            let to = self.realm_ground(i, bm.surface);
            if to != bm.surface {
                let name = names.iter().find(|n| n.0 == to).map_or("?", |n| n.1.as_str());
                *turned.entry(name.to_string()).or_default() += 1;
            }
        }
        let area = |n: usize| n as f32 * cell * cell;
        let list: Vec<String> = turned.iter().map(|(m, &n)| format!("{m} {:.0} m2", area(n))).collect();
        self.log.push(format!("realm looks: ground turned to {}", if list.is_empty() { "nothing".to_string() } else { list.join(", ") }));
    }

    /// The ground material at 1 m cell `i`, after any realm look: a realm
    /// that turns `mat` into another does so where its painted share
    /// (`RealmMap::painted`, not the world mix), read a few metres off,
    /// passes a threshold that wanders with a slow noise, so the changed
    /// ground comes in blobs with ragged edges rather than along cell lines.
    pub fn realm_ground(&self, i: usize, mat: Mat) -> Mat {
        if self.realm_swaps.is_empty() {
            return mat;
        }
        if !self.realm_swaps.iter().any(|s| s.1 == mat) {
            return mat;
        }
        let Some(site) = self.site.as_ref() else { return mat };
        let cell = self.f.size / self.f.n as f32;
        let (x, z) = ((i % self.f.n) as f32 * cell, (i / self.f.n) as f32 * cell);
        // Read the realm map up to 10 m off, by a slow noise: a biome's
        // overlay is full strength to its last 4 m cell, and read in place
        // its edge would follow those cells in steps.
        let seed = self.def.seed ^ 0x7761_7270;
        let warp = |u: f32, v: f32| super::noise::fbm2(u / 9.0, v / 9.0, 2, seed);
        let top = self.f.size - 0.01;
        let (wx, wz) = ((x + 10.0 * warp(x, z)).clamp(0.0, top), (z + 10.0 * warp(x + 517.0, z - 291.0)).clamp(0.0, top));
        let shares = site.realms.painted(site.realms.idx(wx, wz));
        let bar = 0.3 + 0.4 * (super::noise::fbm2(x / 14.0, z / 14.0, 2, self.def.seed ^ 0x7265_616c) * 0.5 + 0.5);
        for &(r, from, to) in &self.realm_swaps {
            if from == mat && shares.iter().any(|s| s.0 == r && s.1 > bar) {
                return to;
            }
        }
        mat
    }

    /// Mist from realm looks at world point (x, z), 0 to 1, from the realms
    /// painted there (not the world mix).
    pub fn realm_mist_at(&self, x: f32, z: f32) -> f32 {
        let Some(site) = self.site.as_ref().filter(|_| !self.realm_mist.is_empty()) else { return 0.0 };
        let shares = site.realms.painted(site.realms.idx(x, z));
        self.realm_mist.iter().map(|&(r, m)| m * shares.iter().filter(|s| s.0 == r).map(|s| s.1).sum::<f32>()).fold(0.0, f32::max)
    }

    pub fn index(&mut self) {
        self.city.index();
        self.placed_grid.clear();
        for (k, p) in self.placed.iter().enumerate() {
            let (x0, z0, x1, z1) = p.footprint(&self.shapes);
            let to_b = |v: i32| (v as f32 * 0.25 / BUCKET).floor() as i32;
            for bz in to_b(z0)..=to_b(z1) {
                for bx in to_b(x0)..=to_b(x1) {
                    self.placed_grid.entry((bx, bz)).or_default().push(k as u32);
                }
            }
        }
        self.tree_grid.clear();
        for (k, t) in self.trees.iter().enumerate() {
            let b = |v: f32| (v / BUCKET).floor() as i32;
            for bz in b(t.pos.z - t.radius)..=b(t.pos.z + t.radius) {
                for bx in b(t.pos.x - t.radius)..=b(t.pos.x + t.radius) {
                    self.tree_grid.entry((bx, bz)).or_default().push(k as u32);
                }
            }
        }
    }

    /// Memory held by the grown plants (`trees`), their blobs and limbs, bytes.
    pub fn tree_bytes(&self) -> usize {
        let blob = std::mem::size_of::<super::canopy::Blob>();
        let limb = std::mem::size_of::<(Vec3, Vec3, f32)>();
        self.trees.capacity() * std::mem::size_of::<Tree>() + self.trees.iter().map(|t| t.blobs.capacity() * blob + t.branches.capacity() * limb).sum::<usize>()
    }

    /// Trees whose bounds may touch the box, metres, in a fixed order. Trees
    /// are drawn only into air, so where two overlap the first one wins; the
    /// order must not depend on which chunk asks, or the shared margin of two
    /// neighbouring chunks disagrees.
    pub fn trees_near(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<Tree> {
        let mut ks = Vec::new();
        let b = |v: f32| (v / BUCKET).floor() as i32;
        for bz in b(z0)..=b(z1) {
            for bx in b(x0)..=b(x1) {
                if let Some(list) = self.tree_grid.get(&(bx, bz)) {
                    ks.extend_from_slice(list);
                }
            }
        }
        ks.sort_unstable();
        ks.dedup();
        ks.into_iter()
            .map(|k| &self.trees[k as usize])
            .filter(|t| t.pos.x + t.radius >= x0 && t.pos.x - t.radius <= x1 && t.pos.z + t.radius >= z0 && t.pos.z - t.radius <= z1)
            .cloned()
            .collect()
    }

    /// Structures whose footprint may touch the box, metres.
    pub fn placed_near(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        let b = |v: f32| (v / BUCKET).floor() as i32;
        for bz in b(z0)..=b(z1) {
            for bx in b(x0)..=b(x1) {
                if let Some(list) = self.placed_grid.get(&(bx, bz)) {
                    out.extend(list);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Bedrock material at a height, banded. `lift` is how far folding raised
    /// the beds here (`Fields::lift_at`); `swell` the slow noise the band
    /// boundaries ride when the world sets `strata_swell`.
    pub fn rock_at(&self, y: f32, lift: f32, off: f32, swell: f32, seed: u32) -> Mat {
        rock_from(&self.rock, &self.strata, &self.strata_level, self.def.strata_swell, y, lift, off, swell, seed)
    }

    /// `rock_at` for cell `(x, z)`: within reach of a neighbour's edge, in
    /// patches whose boundary wanders 20 to 60 m in, the neighbour's rock, so
    /// a cliff that crosses the seam doesn't change its beds on the line.
    pub fn rock_near(&self, x: usize, z: usize, y: f32, lift: f32, off: f32, swell: f32, seed: u32) -> Mat {
        const REACH: f32 = 80.0;
        for s in &self.seam_rock {
            let d = s.side.along_depth(self.f.n, x, z).1;
            if d >= REACH {
                continue;
            }
            let wander = super::noise::fbm2(x as f32 * 0.03, z as f32 * 0.03, 2, seed ^ 0x2c6b) * 0.8;
            let jitter = (super::noise::unit(super::noise::hash2(x as i32, z as i32, seed ^ 0x07f1)) - 0.5) * 0.15;
            if d / REACH + wander + jitter < 0.5 {
                return rock_from(&s.rock, &s.strata, &s.strata_level, s.strata_swell, y, lift, off, swell, seed);
            }
        }
        self.rock_at(y, lift, off, swell, seed)
    }
}

/// A neighbouring world's rock, in this world's materials (`World::seam_rock`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SeamRock {
    pub side: super::seam::Side,
    pub rock: Vec<(Mat, f32)>,
    pub strata: Vec<(Mat, f32)>,
    pub strata_level: Vec<Mat>,
    pub strata_swell: f32,
}

/// Bedrock material at a height from a world's rock bands or strata
/// (`World::rock_at`).
#[allow(clippy::too_many_arguments)]
fn rock_from(rock: &[(Mat, f32)], strata: &[(Mat, f32)], strata_level: &[Mat], sw: f32, y: f32, lift: f32, off: f32, swell: f32, seed: u32) -> Mat {
    if !strata.is_empty() {
        let y_level = y;
        let y = y - lift + off * 0.6;
        let mut m = strata[0].0;
        for (k, &(mat, base)) in strata.iter().enumerate() {
            if strata_level.contains(&mat) {
                // A water line: level wherever it is, whatever the beds do.
                let top = strata.get(k + 1).map_or(f32::MAX, |s| s.1);
                if y_level >= base && y_level < top {
                    return mat;
                }
                continue;
            }
            // Each boundary rides one slow noise (`swell`) by its own amount
            // (-1 to 1 of `strata_swell`), so neighbouring bands thicken
            // and thin against each other.
            let base = if sw > 0.0 {
                base - swell * sw * (super::noise::unit(super::noise::hash2(k as i32, 71, seed)) * 2.0 - 1.0)
            } else {
                base
            };
            if y >= base {
                m = mat;
            }
        }
        return m;
    }
    if rock.is_empty() {
        return super::material::STONE;
    }
    let band = ((y + off) / 1.3).floor() as i32;
    let r = super::noise::unit(super::noise::hash2(band, 23, seed));
    for &(m, w) in rock {
        if r <= w {
            return m;
        }
    }
    rock.last().unwrap().0
}
