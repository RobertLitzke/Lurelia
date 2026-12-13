//! The land under the creatures: one world, or the tiles of an atlas side by
//! side (notes/UBERWORLD_PLAN.md, "Creatures"). Creatures live in atlas
//! metres; each tile's fields are in its own, from its north-west corner.
//! Everything a creature reads from the fields goes through `Lands::here`,
//! which finds the tile holding the point and reads it there, so a deer on
//! Kitehold reads Kitehold's ground and rivers and biomes, not Gannet's.
//!
//! A point off every tile reads the nearest tile, as a point past a single
//! world's edge reads that edge. In a single world the one tile lies at the
//! origin and every answer is the world's own.

use crate::world::fields::Water;
use crate::library::Library;
use crate::world::fields::{Fields, World as Land};
use glam::{Vec2, Vec3};
use std::sync::Arc;

pub struct Lands {
    /// Each tile's world and its north-west corner, atlas metres.
    pub tiles: Vec<(Arc<Land>, Vec2)>,
    /// The start tile: its world is what an atlas is named and saved by, and
    /// what the zoo, the items and the eco map still read.
    pub main: usize,
}

impl Lands {
    /// A single world, at the origin.
    pub fn one(land: Arc<Land>) -> Self {
        Self { tiles: vec![(land, Vec2::ZERO)], main: 0 }
    }

    /// The tiles of an atlas, `main` the start tile.
    pub fn atlas(tiles: Vec<(Arc<Land>, Vec2)>, main: usize) -> Self {
        assert!(main < tiles.len(), "an atlas's start tile");
        Self { tiles, main }
    }

    /// The start tile's world.
    pub fn main(&self) -> &Arc<Land> {
        &self.tiles[self.main].0
    }

    /// The library every tile was built with (an atlas builds its tiles
    /// against one).
    pub fn lib(&self) -> &Library {
        &self.main().lib
    }

    pub fn is_atlas(&self) -> bool {
        self.tiles.len() > 1
    }

    /// The tile holding (x, z), or the nearest one off every tile.
    pub fn tile_at(&self, x: f32, z: f32) -> usize {
        if self.tiles.len() == 1 {
            return 0;
        }
        let mut best = (f32::MAX, 0);
        for (i, (w, at)) in self.tiles.iter().enumerate() {
            let d = rect_dist(*at, w.f.size, x, z);
            if d <= 0.0 {
                return i;
            }
            if d < best.0 {
                best = (d, i);
            }
        }
        best.1
    }

    /// The fields at (x, z): the tile holding it, read in its own metres.
    pub fn here(&self, x: f32, z: f32) -> Here<'_> {
        let (land, at) = &self.tiles[self.tile_at(x, z)];
        Here { land, at: *at }
    }

    /// Whether (x, z) is at least `margin` inside the land: every point
    /// `margin` either way lies on a tile. In a single world, `margin` from
    /// its edges.
    pub fn inside(&self, x: f32, z: f32, margin: f32) -> bool {
        let on = |x: f32, z: f32| self.tiles.iter().any(|(w, at)| rect_dist(*at, w.f.size, x, z) < 0.0);
        on(x - margin, z - margin) && on(x + margin, z - margin) && on(x - margin, z + margin) && on(x + margin, z + margin)
    }

    /// Metres from (x, z) to tile `i`'s square, 0 inside it.
    pub fn dist_to(&self, i: usize, x: f32, z: f32) -> f32 {
        let (w, at) = &self.tiles[i];
        rect_dist(*at, w.f.size, x, z).max(0.0)
    }
}

/// Metres from (x, z) to the square of side `size` at corner `at`: negative
/// inside it, by how far in from its nearest side.
fn rect_dist(at: Vec2, size: f32, x: f32, z: f32) -> f32 {
    let dx = (at.x - x).max(x - (at.x + size));
    let dz = (at.y - z).max(z - (at.y + size));
    if dx < 0.0 && dz < 0.0 {
        dx.max(dz)
    } else {
        Vec2::new(dx.max(0.0), dz.max(0.0)).length()
    }
}

/// One tile's fields, asked in atlas metres (`Lands::here`).
#[derive(Clone, Copy)]
pub struct Here<'a> {
    pub land: &'a Arc<Land>,
    /// The tile's north-west corner, atlas metres.
    pub at: Vec2,
}

impl<'a> Here<'a> {
    fn f(&self) -> &'a Fields {
        &self.land.f
    }

    /// Atlas metres to the tile's own.
    pub fn local(&self, x: f32, z: f32) -> (f32, f32) {
        (x - self.at.x, z - self.at.y)
    }

    /// The tile's sea level.
    pub fn sea(&self) -> f32 {
        self.f().sea
    }

    pub fn sea_now(&self) -> f32 {
        self.f().sea_now()
    }

    /// The cell index of (x, z) in the tile's field arrays.
    pub fn idx(&self, x: f32, z: f32) -> usize {
        let (x, z) = self.local(x, z);
        self.f().idx(x, z)
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (x, z) = self.local(x, z);
        self.f().height(x, z)
    }

    /// The biome at (x, z).
    pub fn biome(&self, x: f32, z: f32) -> &'a crate::library::BiomeDef {
        let f = self.f();
        &self.land.lib.biomes[f.biome[self.idx(x, z)] as usize]
    }

    /// River or lake water by the field (`Fields::water`).
    pub fn water(&self, x: f32, z: f32) -> bool {
        self.f().water[self.idx(x, z)] == Water::Open
    }

    pub fn river_dist(&self, x: f32, z: f32) -> f32 {
        self.f().river_dist[self.idx(x, z)]
    }

    pub fn coast_dist(&self, x: f32, z: f32) -> f32 {
        self.f().coast_dist[self.idx(x, z)]
    }

    pub fn river_depth(&self, x: f32, z: f32) -> f32 {
        let (x, z) = self.local(x, z);
        self.f().river_depth(x, z)
    }

    pub fn wet(&self, x: f32, z: f32) -> Option<crate::world::fields::Wet> {
        let (x, z) = self.local(x, z);
        self.f().wet(x, z)
    }

    pub fn wet_now(&self, x: f32, z: f32) -> Option<crate::world::fields::Wet> {
        let (x, z) = self.local(x, z);
        self.f().wet_now(x, z)
    }

    pub fn sea_at(&self, x: f32, z: f32) -> f32 {
        let (x, z) = self.local(x, z);
        self.f().sea_at(x, z)
    }

    pub fn sea_low(&self, x: f32, z: f32) -> f32 {
        let (x, z) = self.local(x, z);
        self.f().sea_low(x, z)
    }

    pub fn current(&self, x: f32, z: f32) -> Vec2 {
        let (x, z) = self.local(x, z);
        self.f().current(x, z)
    }

    /// The surf's swash at (x, z), `ahead` seconds on (world/surf.rs).
    pub fn swash_at(&self, x: f32, z: f32, ahead: f32) -> f32 {
        let (x, z) = self.local(x, z);
        self.f().shore.swash_at(x, z, self.f().size, ahead)
    }

    /// The surf's seaward grid at (x, z), empty grid aside.
    pub fn seaward_at(&self, x: f32, z: f32) -> Option<f32> {
        let f = self.f();
        if f.shore.seaward.is_empty() {
            return None;
        }
        let (x, z) = self.local(x, z);
        Some(f.shore.seaward_at(x, z, f.size))
    }

    /// Metres to the nearest river channel or shore.
    pub fn shore_dist(&self, x: f32, z: f32) -> f32 {
        let i = self.idx(x, z);
        self.f().river_dist[i].min(self.f().coast_dist[i].abs())
    }

    /// A point of the tile's own (a placed thing's, a survey's) in atlas metres.
    pub fn atlas(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x + self.at.x, p.y, p.z + self.at.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_to_a_square() {
        let at = Vec2::new(100.0, 0.0);
        assert_eq!(rect_dist(at, 50.0, 110.0, 20.0), -10.0);
        assert_eq!(rect_dist(at, 50.0, 90.0, 20.0), 10.0);
        assert_eq!(rect_dist(at, 50.0, 153.0, 54.0), 5.0);
    }
}
