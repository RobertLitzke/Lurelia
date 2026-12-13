//! The atlas part of the generator: its tiles, and passing a point to the tile
//! that holds it.

use super::*;

/// One tile of an atlas: its world's own generator, and where it lies.
pub struct TileGen {
    pub gen: Generator,
    /// Its north-west corner, atlas metres.
    pub at: Vec2,
    /// The same corner in voxels.
    pub vox: [i32; 2],
    /// Its side, voxels.
    pub size_vox: i32,
}

/// The turn of the year a tile shows when the atlas is at `t`: a season the
/// tile lists is shown as it is, one it lacks as the next one it lists.
/// Snow lies only in a tile showing winter whose own
/// weather can snow.
pub fn tile_turn(w: &super::fields::World, t: super::season::Turn) -> super::season::Turn {
    let snows = super::weather::Climate::from_weights(&w.def.weather).has(super::weather::Kind::Snow);
    t.shown_in(&w.def.calendar(), snows)
}

impl TileGen {
    pub(crate) fn holds_vox(&self, x: i32, z: i32) -> bool {
        x >= self.vox[0] && z >= self.vox[1] && x < self.vox[0] + self.size_vox && z < self.vox[1] + self.size_vox
    }
}

/// An atlas's tiles lie on a grid of columns at this level, 512 m, so the
/// streamer's quadtree over an atlas stops here and every column lies in
/// exactly one tile.
pub const ATLAS_LOD: u8 = 6;

impl Generator {
    /// A generator over an atlas: `tiles` are the built tiles with their
    /// north-west corners in atlas metres, `main` the start tile, whose world
    /// becomes `world`, and `extent` the atlas rectangle. Every corner and side
    /// must lie on the 512 m grid (`ATLAS_LOD`).
    /// `trees` are the whole trees of each tile but the start tile, taken
    /// out of their worlds (the start tile's entry is empty and its trees
    /// stay in its world), and `far` each tile's far copies of its trees
    /// (world/far.rs). A tile given its whole trees starts near, holding
    /// them; one given none starts far, on its far copies.
    pub fn atlas(tiles: Vec<(std::sync::Arc<super::fields::World>, Vec2)>, main: usize, extent: Vec2, mut trees: Vec<Vec<Tree>>, mut far: Vec<Vec<Tree>>) -> Result<Self, String> {
        let grid = (CHUNK << ATLAS_LOD) as f32 * VOXEL;
        for (w, at) in &tiles {
            if (at.x / grid).fract() != 0.0 || (at.y / grid).fract() != 0.0 || (w.def.size_m / grid).fract() != 0.0 {
                return Err(format!("tile {} at ({}, {}), {} m: an atlas's tiles lie on a {grid} m grid", w.def.name, at.x, at.y, w.def.size_m));
            }
        }
        let mut g = Self::with_world(tiles.get(main).ok_or("no start tile")?.0.clone());
        let side = extent.x.max(extent.y);
        g.spec.size_m = side;
        g.world_vox = (side * VPM) as i32;
        g.height_vox = tiles.iter().map(|(w, _)| (w.def.height_m * VPM) as i32).max().unwrap_or(g.height_vox);
        trees.resize_with(tiles.len(), Vec::new);
        far.resize_with(tiles.len(), Vec::new);
        for (i, (((w, at), whole), far)) in tiles.into_iter().zip(trees).zip(far).enumerate() {
            let mut t = Self::with_world(w);
            let near = (i != main && !whole.is_empty()).then(|| super::far::TreeSet::new(whole));
            t.far_trees = Some(std::sync::Arc::new(super::far::TreeSet::new(far)));
            t.near_trees = std::sync::RwLock::new(near.map(std::sync::Arc::new));
            // Each tile has its own place in the year, which `set_turn` works
            // out from the atlas's (`tile_turn`).
            t.height_vox = g.height_vox;
            g.tiles.push(TileGen { size_vox: t.world_vox, gen: t, at, vox: [(at.x * VPM).round() as i32, (at.y * VPM).round() as i32] });
        }
        let all: Vec<_> = g.tiles.iter().map(|t| (t.at, t.size_vox as f32 * VOXEL, t.gen.turn.clone())).collect();
        for (i, t) in g.tiles.iter_mut().enumerate() {
            t.gen.beside = std::iter::once(all[i].clone()).chain(all.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, b)| b.clone())).collect();
        }
        Ok(g)
    }

    /// The far copies of this tile's trees (world/far.rs), in the tile's own
    /// metres; empty outside an atlas.
    pub fn far_tree_list(&self) -> &[Tree] {
        self.far_trees.as_ref().map_or(&[], |s| &s.trees[..])
    }

    /// The atlas's start tile: the one whose world is `world`.
    pub fn start_tile(&self) -> Option<&TileGen> {
        let w = self.world.as_ref()?;
        self.tiles.iter().find(|t| t.gen.world.as_ref().is_some_and(|tw| std::sync::Arc::ptr_eq(tw, w)))
    }

    /// The tile built from world `name`.
    pub fn tile_named(&self, name: &str) -> Option<&TileGen> {
        self.tiles.iter().find(|t| t.gen.world.as_ref().is_some_and(|w| w.def.name == name))
    }

    /// The tile holding atlas voxel column (x, z), or off every tile the
    /// nearest one.
    pub fn tile_nearest_vox(&self, x: i32, z: i32) -> Option<&TileGen> {
        self.tile_vox(x, z).or_else(|| {
            self.tiles.iter().min_by_key(|t| {
                let dx = (t.vox[0] - x).max(x - (t.vox[0] + t.size_vox - 1)).max(0) as i64;
                let dz = (t.vox[1] - z).max(z - (t.vox[1] + t.size_vox - 1)).max(0) as i64;
                dx * dx + dz * dz
            })
        })
    }

    /// The tile holding atlas point (x, z) metres.
    pub fn tile_m(&self, x: f32, z: f32) -> Option<&TileGen> {
        self.tile_vox((x * VPM).floor() as i32, (z * VPM).floor() as i32)
    }

    /// The tile holding atlas voxel column (x, z).
    pub fn tile_vox(&self, x: i32, z: i32) -> Option<&TileGen> {
        self.tiles.iter().find(|t| t.holds_vox(x, z))
    }

    /// The tile holding column `key`, and the key in that tile's own columns.
    pub fn tile_key(&self, key: ColKey) -> Option<(&TileGen, ColKey)> {
        let size = CHUNK << key.lod;
        let t = self.tile_vox(key.x * size, key.z * size)?;
        Some((t, ColKey { lod: key.lod, x: key.x - t.vox[0] / size, z: key.z - t.vox[1] / size }))
    }

    /// The world at atlas point (x, z) and the corner it lies from: the
    /// tile's for an atlas, this world's (at the origin) otherwise. None off
    /// every tile, or on the noise island.
    pub fn world_at(&self, x: f32, z: f32) -> Option<(&std::sync::Arc<super::fields::World>, Vec2)> {
        if self.tiles.is_empty() {
            return self.world.as_ref().map(|w| (w, Vec2::ZERO));
        }
        let t = self.tile_m(x, z)?;
        t.gen.world.as_ref().map(|w| (w, t.at))
    }

    /// Every world with the corner it lies from: the tiles of an atlas, or
    /// this world at the origin. For what is looked up by distance rather
    /// than by the column under a point (signs, flags, `when` structures).
    pub fn worlds(&self) -> Vec<(&std::sync::Arc<super::fields::World>, Vec2)> {
        if self.tiles.is_empty() {
            return self.world.iter().map(|w| (w, Vec2::ZERO)).collect();
        }
        self.tiles.iter().filter_map(|t| t.gen.world.as_ref().map(|w| (w, t.at))).collect()
    }

    /// Each tile's share at (x, z) of what blends across seams
    /// (`drawn::seam_shares`), in `worlds()` order; one share of 1 in a
    /// single world.
    pub fn seam_shares(&self, x: f32, z: f32) -> Vec<f32> {
        let rects: Vec<(Vec2, f32)> = self.worlds().iter().map(|(w, at)| (*at, w.f.size)).collect();
        super::drawn::seam_shares(&rects, Vec2::new(x, z))
    }

    /// The turn of the year each tile shows, in `worlds()` order (the one
    /// turn for a single world).
    pub fn tile_turns(&self) -> Vec<super::season::Turn> {
        if self.tiles.is_empty() {
            return vec![self.turn()];
        }
        self.tiles.iter().map(|t| t.gen.turn()).collect()
    }

    /// How far (x, z) is from the nearest edge between two atlas tiles, in
    /// metres; infinite in a single world, or where no tile meets this one.
    pub fn seam_dist(&self, x: f32, z: f32) -> f32 {
        let Some(t) = self.tiles.iter().find(|t| t.holds_vox((x / VOXEL).floor() as i32, (z / VOXEL).floor() as i32)) else {
            return f32::INFINITY;
        };
        let size = t.size_vox as f32 * VOXEL;
        let (x0, z0, x1, z1) = (t.at.x, t.at.y, t.at.x + size, t.at.y + size);
        let other = |px: f32, pz: f32| self.tiles.iter().any(|o| !std::ptr::eq(o, t) && o.holds_vox((px / VOXEL).floor() as i32, (pz / VOXEL).floor() as i32));
        let mut d = f32::INFINITY;
        if other(x0 - 1.0, z) {
            d = d.min(x - x0);
        }
        if other(x1 + 1.0, z) {
            d = d.min(x1 - x);
        }
        if other(x, z0 - 1.0) {
            d = d.min(z - z0);
        }
        if other(x, z1 + 1.0) {
            d = d.min(z1 - z);
        }
        d
    }
}
