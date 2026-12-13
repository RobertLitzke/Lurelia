//! Who is near a walker, as everyone stood before this step: a hash of the
//! flat into square cells, built once a step (entities.rs) and asked by
//! walk.rs in place of reading down the whole list for every walker.
//!
//! A query gives the same answers a full scan would, in the same order: each
//! cell keeps its entries in the order they were listed, and what a query
//! finds is visited by place in the list. A scan that keeps the nearest, or
//! the first of two equally near, therefore picks the one it always did.

use super::carcass::Carcass;
use super::carry::Carried;
use super::runner::Runner;
use super::walk::{Critter, Mood};
use super::{Creature, Look};
use crate::physics::Body;
use crate::util::FxHashMap;
use glam::Vec3;

/// The side of a cell, metres: about the distance most walkers mind each
/// other at, so a query reads a handful of cells.
const CELL_M: f32 = 16.0;
/// A query is widened by this much, metres, so rounding in the caller's own
/// distance test can never put an entry it would accept in a cell not read.
const MARGIN_M: f32 = 0.5;
/// A query that would read more cells than this reads the whole list instead.
const MOST_CELLS: i64 = 400;

fn cell(v: f32) -> i32 {
    (v / CELL_M).floor() as i32
}

/// Points on the flat, each with what the caller keeps about it, findable
/// by place.
pub struct Grid<T> {
    items: Vec<(Vec3, T)>,
    cells: FxHashMap<(i32, i32), Vec<u32>>,
}

impl<T> Grid<T> {
    pub fn new(items: Vec<(Vec3, T)>) -> Self {
        let mut cells: FxHashMap<(i32, i32), Vec<u32>> = FxHashMap::default();
        for (k, (p, _)) in items.iter().enumerate() {
            cells.entry((cell(p.x), cell(p.z))).or_default().push(k as u32);
        }
        Grid { items, cells }
    }

    /// Every entry, in the order it was listed.
    pub fn all(&self) -> &[(Vec3, T)] {
        &self.items
    }

    /// Every entry that could be within `r` metres of `at` on the flat, and
    /// some that are not, in the order they were listed. The caller tests
    /// the distance itself, as it did over the whole list. `found` is the
    /// caller's scratch space, so a step's queries share one allocation.
    pub fn near<'a>(&'a self, at: Vec3, r: f32, found: &'a mut Vec<u32>) -> impl Iterator<Item = &'a (Vec3, T)> + 'a {
        found.clear();
        let r = r.max(0.0) + MARGIN_M;
        let (x0, x1) = (cell(at.x - r), cell(at.x + r));
        let (z0, z1) = (cell(at.z - r), cell(at.z + r));
        let span = (x1 as i64 - x0 as i64 + 1) * (z1 as i64 - z0 as i64 + 1);
        // A reach or a place that is not a number, or a reach wider than
        // the cells are any help with: the whole list, as before.
        if !(r.is_finite() && at.x.is_finite() && at.z.is_finite()) || span > MOST_CELLS {
            found.extend(0..self.items.len() as u32);
        } else {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    if let Some(c) = self.cells.get(&(x, z)) {
                        found.extend_from_slice(c);
                    }
                }
            }
            found.sort_unstable();
        }
        let found: &'a Vec<u32> = found;
        found.iter().map(move |&k| &self.items[k as usize])
    }
}

/// What the walkers ask about each other and about what lies on the ground,
/// as it all stood before anyone moved this step.
pub struct Nearby {
    /// Where everyone is and how fast, for fleeing and hunting: (species,
    /// velocity, which one). A burrower down its hole is out of reach and
    /// out of sight, so it is left out.
    pub movers: Grid<(Option<usize>, Vec3, hecs::Entity)>,
    /// Who is bolting this step: the alarm spreads from them to anything
    /// near enough to hear the crash of it (creatures/startle.rs
    /// `Threat::alarm_of`). (velocity, which one).
    pub bolting: Grid<(Vec3, hecs::Entity)>,
    /// Carcasses with meat on them, at the middle of the body: (species,
    /// which one, whether it is being carried). The ones still in a mouth
    /// are listed too, held, so the carrier knows its own kill when it puts
    /// it down.
    pub carcasses: Grid<(usize, hecs::Entity, bool)>,
}

impl Nearby {
    pub fn of(world: &hecs::World, dt: f32) -> Nearby {
        let mut movers: Vec<(Vec3, (Option<usize>, Vec3, hecs::Entity))> = world
            .query::<(hecs::Entity, &Critter, &Look, &Body, Option<&Creature>, Option<&super::walk::Burrow>)>()
            .iter()
            .filter(|(.., hole)| hole.is_none_or(|h| h.under <= 0.0))
            .map(|(e, _, l, b, c, _)| (l.pos, (c.map(|c| c.species), b.vel, e)))
            .collect();
        // Running birds are hunters too (a roadrunner after a lizard), though
        // they have no body of their own.
        movers.extend(
            world
                .query::<(hecs::Entity, &Runner, &Look, &Creature)>()
                .iter()
                .map(|(e, _, l, c)| (l.pos, (Some(c.species), (l.pos - l.prev_pos) / dt.max(1e-3), e))),
        );
        let bolting: Vec<(Vec3, (Vec3, hecs::Entity))> = world
            .query::<(hecs::Entity, &Critter, &Look, &Body, Option<&super::walk::Flusher>)>()
            .iter()
            .filter(|(_, c, _, _, f)| c.mood == Mood::Flee && !super::walk::flying(*f))
            .map(|(e, _, l, b, _)| (l.pos, (b.vel, e)))
            .collect();
        let carcasses: Vec<(Vec3, (usize, hecs::Entity, bool))> = world
            .query::<(hecs::Entity, &Creature, &Carcass, Option<&Carried>)>()
            .iter()
            .filter(|(_, _, c, _)| c.meat > 0.0 && !c.bones)
            .map(|(e, cr, c, held)| (c.at, (cr.species, e, held.is_some())))
            .collect();
        Nearby {
            movers: Grid::new(movers),
            bolting: Grid::new(bolting),
            carcasses: Grid::new(carcasses),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::noise::Rng;

    /// For points scattered over a few hundred metres and reaches from
    /// nothing to wider than the whole field, a query never misses an entry
    /// a full scan would accept, and gives what it finds in list order.
    #[test]
    fn a_query_finds_what_a_scan_finds_in_the_same_order() {
        let mut rng = Rng::new(0x9e37);
        let items: Vec<(Vec3, usize)> = (0..600).map(|k| (Vec3::new(rng.unit() * 500.0 - 250.0, rng.unit() * 30.0, rng.unit() * 500.0 - 250.0), k)).collect();
        let grid = Grid::new(items.clone());
        let mut found = Vec::new();
        for q in 0..400 {
            let at = Vec3::new(rng.unit() * 600.0 - 300.0, 0.0, rng.unit() * 600.0 - 300.0);
            let r = match q % 5 {
                0 => 0.0,
                1 => rng.unit() * 8.0,
                2 => rng.unit() * 60.0,
                3 => rng.unit() * 900.0,
                _ => f32::INFINITY,
            };
            let flat = |p: Vec3| Vec3::new(p.x - at.x, 0.0, p.z - at.z).length();
            let scan: Vec<usize> = items.iter().filter(|(p, _)| flat(*p) < r).map(|(_, k)| *k).collect();
            let got: Vec<usize> = grid.near(at, r, &mut found).map(|(_, k)| *k).collect();
            assert!(got.windows(2).all(|w| w[0] < w[1]), "out of list order");
            let hit: Vec<usize> = grid.near(at, r, &mut found).filter(|(p, _)| flat(*p) < r).map(|(_, k)| *k).collect();
            assert_eq!(scan, hit, "reach {r} at {at}");
        }
    }
}
