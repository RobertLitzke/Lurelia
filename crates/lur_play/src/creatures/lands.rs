//! The land under the creatures: one world, or the tiles of an atlas side by
//! side. Creatures live in atlas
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
    /// Each tile's river surface as the renderer draws it (`RiverTops`).
    pub rivers: Vec<RiverTops>,
}

/// A tile's river surface as drawn (world/rivers.rs): per drawn cell, the
/// heights of its four corners at high water (x, z), (x+1, z), (x+1, z+1),
/// (x, z+1). The fields say where water stands; the renderer leaves some of
/// it out (a margin over ground that falls away, the water past a lip) and
/// levels each corner to its neighbours' mean, so a fish held under the
/// fields' level could ride half out of the drawn water or hang in the air.
#[derive(Default)]
pub struct RiverTops {
    cells: crate::util::FxHashMap<u32, [f32; 4]>,
    n: i32,
}

impl RiverTops {
    pub fn of(f: &Fields) -> Self {
        let (quads, _, _) = crate::world::rivers::buffers(f);
        let cell = crate::world::fields::CELL;
        let n = f.n as i32;
        let cells = quads.iter().filter(|q| q.at[2] == 0.0).map(|q| (((q.at[1] / cell).round() as i32 * n + (q.at[0] / cell).round() as i32) as u32, q.level)).collect();
        Self { cells, n }
    }

    /// The drawn surface at high water over tile metres (x, z); None where no
    /// river water is drawn.
    pub fn at(&self, x: f32, z: f32) -> Option<f32> {
        let cell = crate::world::fields::CELL;
        let (gx, gz) = (x / cell, z / cell);
        let (cx, cz) = (gx.floor() as i32, gz.floor() as i32);
        if cx < 0 || cz < 0 || cx >= self.n || cz >= self.n {
            return None;
        }
        let c = self.cells.get(&((cz * self.n + cx) as u32))?;
        let (u, v) = (gx - cx as f32, gz - cz as f32);
        Some((c[0] * (1.0 - u) + c[1] * u) * (1.0 - v) + (c[3] * (1.0 - u) + c[2] * u) * v)
    }
}

impl Lands {
    /// A single world, at the origin.
    pub fn one(land: Arc<Land>) -> Self {
        let rivers = vec![RiverTops::of(&land.f)];
        Self { tiles: vec![(land, Vec2::ZERO)], main: 0, rivers }
    }

    /// The tiles of an atlas, `main` the start tile.
    pub fn atlas(tiles: Vec<(Arc<Land>, Vec2)>, main: usize) -> Self {
        assert!(main < tiles.len(), "an atlas's start tile");
        let rivers = tiles.iter().map(|(w, _)| RiverTops::of(&w.f)).collect();
        Self { tiles, main, rivers }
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
        Here { land, at: *at, rivers: &self.rivers[self.tile_at(x, z)] }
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
    pub rivers: &'a RiverTops,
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
    /// The kind of cave at `p` (atlas metres), if it is in one: what lives
    /// there in place of the biome overhead (library/caves/).
    pub fn cave(&self, p: Vec3) -> Option<&'a crate::library::CaveDef> {
        let (x, z) = self.local(p.x, p.z);
        crate::world::cave::def_at(self.land, Vec3::new(x, p.y, z))
    }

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

    /// The river's surface as drawn now at (x, z): the drawn high-water
    /// surface less what the tide has drawn this water down. None where no
    /// river water is drawn, wet as the fields may say it is.
    pub fn river_top(&self, x: f32, z: f32) -> Option<f32> {
        let (lx, lz) = self.local(x, z);
        let top = self.rivers.at(lx, lz)?;
        let fall = match (self.f().wet(lx, lz), self.f().wet_now(lx, lz)) {
            (Some(h), Some(n)) => h.level - n.level,
            _ => 0.0,
        };
        Some(top - fall)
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

#[cfg(test)]
mod river_check {
    /// How the fields' river water compares with the surface the renderer
    /// draws: `WORLD=redrock cargo test --release -p lur_play river_tops -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn river_tops() {
        let name = lur_base::knob::WORLD.get().unwrap_or("bonebight").to_string();
        let l = crate::worldmodels::load(&name, false).expect("world");
        let f = &l.world.f;
        let tops = super::RiverTops::of(f);
        let cell = crate::world::fields::CELL;
        let n = f.n as i32;
        let (mut wet, mut drawn, mut over) = (0, 0, Vec::new());
        let mut lips = Vec::new();
        for (&i, w) in &f.inland {
            if w.level <= f.sea + 0.02 {
                continue;
            }
            let (x, z) = ((i as i32 % n) as f32 * cell + 0.5, (i as i32 / n) as f32 * cell + 0.5);
            let deep = w.level - f.h[i as usize] > 0.05;
            if !deep {
                continue;
            }
            wet += 1;
            match tops.at(x, z) {
                Some(t) => {
                    drawn += 1;
                    over.push(w.level - t);
                    // ground just past the water's edge, against the water
                    for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        let (cx, cz) = ((i as i32 % n) + dx, (i as i32 / n) + dz);
                        if cx < 0 || cz < 0 || cx >= n || cz >= n {
                            continue;
                        }
                        let j = (cz * n + cx) as usize;
                        if tops.at(cx as f32 + 0.5, cz as f32 + 0.5).is_none() && f.h[j] > t {
                            lips.push(f.h[j] - t);
                        }
                    }
                }
                None => {}
            }
        }
        over.sort_by(|a, b| a.total_cmp(b));
        lips.sort_by(|a, b| a.total_cmp(b));
        let q = |v: &Vec<f32>, p: f32| v.get(((v.len() as f32 - 1.0) * p) as usize).copied().unwrap_or(0.0);
        eprintln!("{name}: {wet} cells with water over the ground, {drawn} drawn ({} not)", wet - drawn);
        eprintln!("field level above drawn surface: median {:.3}, 90% {:.3}, max {:.3}", q(&over, 0.5), q(&over, 0.9), q(&over, 1.0));
        eprintln!("bank ground above the drawn surface at the edge: median {:.3}, 90% {:.3}", q(&lips, 0.5), q(&lips, 0.9));
    }
}
