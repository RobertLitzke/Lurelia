//! The movers as one table (`MOVERS`): for each, which verbs it runs, the
//! function that puts its animals down and the function that steps them.
//! `Entities::update` walks the table in place of a list of calls, and the
//! table's order is the order the movers run in; spawn.rs `place` finds a
//! species' row in place of matching on its mover.
//!
//! Every mover's `update` is handed the same `StepCtx`, borrowed once a
//! step, so a mover reads what it needs from one place and a new input is a
//! field here, not an argument added to every call.
//!
//! A new mover is a module beside walk.rs with an `update(&mut StepCtx)`,
//! a `put_` function in spawn.rs, a `Mover` variant in locomotion.rs and a
//! row here.

use super::locomotion::Mover;
use super::near::Nearby;
use super::plants::Flora;
use super::spawn::{self, Place};
use super::startle::Threat;
use super::terrain::Terrain;
use super::{Pathing, Species};
use crate::models::Model;
use crate::world::weather::Build;
use glam::Vec3;

/// One step of the creatures as the movers see it: the animals themselves,
/// what they read, and where they leave what the game picks up afterwards.
pub struct StepCtx<'a> {
    pub world: &'a mut hecs::World,
    pub species: &'a [Species],
    pub models: &'a [Model],
    /// The world's placed plants, with what is in flower (`Flora::blooming`).
    pub flora: &'a Flora,
    /// The voxels, the land and the sea level.
    pub terrain: &'a Terrain<'a>,
    /// Who is near whom, as they stood before anyone moved this step.
    pub near: &'a Nearby,
    /// What is happening on the land: noise, scent, carrion (world/live.rs),
    /// as of its last tick.
    pub live: &'a crate::world::live::Live,
    /// The player as the animals mind them: where (`Threat::pos`), how fast
    /// and how.
    pub threat: &'a Threat,
    pub sky: &'a crate::world::weather::Sky,
    /// The time of day, hours.
    pub hour: f32,
    /// Seconds the creatures have run.
    pub now: f32,
    pub dt: f32,
    /// Whether walkers stand on the drawn slopes rather than the voxel steps.
    pub slopes: bool,
    /// Counts for the headless stats.
    pub stats: &'a mut Pathing,
    /// Fish and whales, for the headless stats.
    pub swim: &'a mut super::swim::Stats,
    /// Spray thrown up this step, for the particle pool.
    pub cues: &'a mut Vec<crate::fx::Cue>,
    /// Footfalls made this step (creatures/sign.rs).
    pub steps: &'a mut Vec<super::sign::Step>,
    /// The bases of shrubs walked into this step (creatures/trample.rs).
    pub crush: &'a mut Vec<Vec3>,
}

/// One mover: the code that moves the animals of some verbs.
pub struct MoverDef {
    /// The row's name, which is its module's.
    pub name: &'static str,
    /// Whether a verb's mover (locomotion.rs) is this one.
    pub moves: fn(&Mover) -> bool,
    /// Put a group down at a spot (spawn.rs `place`). False when the spot
    /// won't do.
    pub spawn: fn(&mut Place) -> bool,
    /// Whether it can be put in a room under the land: only what keeps to
    /// the floor it was put on.
    pub indoors: bool,
    /// What broad kind of animal it moves, for what the weather and the
    /// season do to its numbers (world/weather.rs).
    pub build: Build,
    /// Step every animal this mover runs.
    pub update: fn(&mut StepCtx),
    /// Take this mover's components off an animal that has been caught, so
    /// no mover steps the body (creatures/carry.rs `take`).
    pub strip: fn(&mut hecs::World, hecs::Entity),
}

/// Take every mover's components off `e`: what is left is a body.
pub fn strip(world: &mut hecs::World, e: hecs::Entity) {
    for row in &MOVERS {
        (row.strip)(world, e);
    }
}

/// Every mover, in the order they are stepped. What is not a mover and
/// runs between two of them is called by name in `Entities::update`, which
/// steps the rows up to the one before it (`step_through`).
pub static MOVERS: [MoverDef; 13] = [
    MoverDef {
        name: "walk",
        moves: |m| matches!(m, Mover::Walk { .. }),
        spawn: spawn::put_walk,
        indoors: true,
        build: Build::Ground,
        update: super::walk::update,
        strip: |w, e| {
            let _ = w.remove_one::<super::walk::Critter>(e);
            let _ = w.remove_one::<crate::physics::Body>(e);
            let _ = w.remove_one::<super::herd::Kin>(e);
        },
    },
    MoverDef {
        name: "flock",
        moves: |m| matches!(m, Mover::Flock { .. }),
        spawn: spawn::put_flock,
        indoors: false,
        build: Build::Flier,
        update: super::flock::update,
        strip: |w, e| drop(w.remove_one::<super::flock::Flyer>(e)),
    },
    MoverDef {
        name: "flit",
        moves: |m| matches!(m, Mover::Flit),
        spawn: spawn::put_flit,
        indoors: true,
        build: Build::Flier,
        update: super::flit::update,
        strip: |w, e| drop(w.remove_one::<super::flit::Flit>(e)),
    },
    MoverDef {
        name: "fowl",
        moves: |m| matches!(m, Mover::Paddle),
        spawn: spawn::put_fowl,
        indoors: false,
        build: Build::Flier,
        update: super::fowl::update,
        strip: |w, e| drop(w.remove_one::<super::fowl::Paddler>(e)),
    },
    MoverDef {
        name: "woodpecker",
        moves: |m| matches!(m, Mover::Cling),
        spawn: spawn::put_woodpecker,
        indoors: false,
        build: Build::Flier,
        update: super::woodpecker::update,
        strip: |w, e| drop(w.remove_one::<super::woodpecker::Clinger>(e)),
    },
    MoverDef {
        name: "snake",
        moves: |m| matches!(m, Mover::Slither { .. }),
        spawn: spawn::put_snake,
        indoors: false,
        build: Build::Ground,
        update: super::snake::update,
        strip: |w, e| drop(w.remove_one::<super::snake::Serpent>(e)),
    },
    MoverDef {
        name: "octopus",
        moves: |m| matches!(m, Mover::Creep),
        spawn: spawn::put_octopus,
        indoors: false,
        build: Build::Swimmer,
        update: super::octopus::update,
        strip: |w, e| drop(w.remove_one::<super::octopus::Octopus>(e)),
    },
    MoverDef {
        name: "insects",
        moves: |m| matches!(m, Mover::Buzz { .. }),
        spawn: spawn::put_insects,
        indoors: false,
        build: Build::Insect,
        update: super::insects::update,
        strip: |_, _| {},
    },
    // A shorebird or a roadrunner makes its living on its feet.
    MoverDef {
        name: "runner",
        moves: |m| matches!(m, Mover::Run { .. }),
        spawn: spawn::put_runner,
        indoors: false,
        build: Build::Ground,
        update: super::runner::update,
        strip: |w, e| drop(w.remove_one::<super::runner::Runner>(e)),
    },
    MoverDef {
        name: "hummer",
        moves: |m| matches!(m, Mover::Hum),
        spawn: spawn::put_hummer,
        indoors: false,
        build: Build::Flier,
        update: super::hummer::update,
        strip: |w, e| drop(w.remove_one::<super::hummer::Hummer>(e)),
    },
    MoverDef {
        name: "canopy",
        moves: |m| matches!(m, Mover::Canopy { .. }),
        spawn: spawn::put_canopy,
        indoors: false,
        build: Build::Ground,
        update: super::canopy::update,
        strip: |w, e| drop(w.remove_one::<super::canopy::Canopy>(e)),
    },
    // Fish and whales are two verbs' movers stepped by one function, so
    // they share a row.
    MoverDef {
        name: "swim",
        moves: |m| matches!(m, Mover::School | Mover::Breach),
        spawn: spawn::put_swim,
        indoors: true,
        build: Build::Swimmer,
        update: super::swim::update,
        strip: |w, e| {
            let _ = w.remove_one::<super::swim::Fish>(e);
            let _ = w.remove_one::<super::swim::Whale>(e);
        },
    },
    MoverDef {
        name: "circle",
        moves: |m| matches!(m, Mover::Circle { .. }),
        spawn: spawn::put_circle,
        // In a cave it goes round a circle fitted to the hollow
        // (spawn.rs `cave_circle`).
        indoors: true,
        build: Build::Flier,
        update: super::circle::update,
        strip: |w, e| drop(w.remove_one::<super::circle::Gull>(e)),
    },
];

/// The row that runs a verb's mover.
pub fn of(m: &Mover) -> &'static MoverDef {
    MOVERS.iter().find(|d| (d.moves)(m)).expect("every Mover has a row in MOVERS")
}

/// Step the rows `rows` has not yet come to, up to and including the one
/// named `last`. The name is checked every step, so a row renamed or moved
/// past its caller stops the game at once instead of changing the order.
pub fn step_through(rows: &mut std::slice::Iter<'static, MoverDef>, last: &str, cx: &mut StepCtx) {
    loop {
        let row = rows.next().unwrap_or_else(|| panic!("no mover named {last} is left to step"));
        (row.update)(cx);
        if row.name == last {
            return;
        }
    }
}

/// What a `StepCtx` borrows that a test has no use for, so a test of one
/// mover names only the animals, the ground and the threat.
#[cfg(test)]
#[derive(Default)]
pub struct Bench {
    pub flora: Flora,
    pub sky: crate::world::weather::Sky,
    pub hour: f32,
    pub stats: Pathing,
    pub swim: super::swim::Stats,
    pub cues: Vec<crate::fx::Cue>,
    pub steps: Vec<super::sign::Step>,
    pub crush: Vec<Vec3>,
    pub live: crate::world::live::Live,
    near: Option<Nearby>,
}

#[cfg(test)]
impl Bench {
    /// A bench at midday, which is when the tests have always run.
    pub fn new() -> Bench {
        Bench { hour: 12.0, ..Default::default() }
    }

    /// The context for one step of `world`, with the grid built from where
    /// everyone stands now, as `Entities::update` builds it.
    pub fn cx<'a>(&'a mut self, world: &'a mut hecs::World, species: &'a [Species], models: &'a [Model], terrain: &'a Terrain<'a>, threat: &'a Threat, dt: f32, now: f32) -> StepCtx<'a> {
        let near = self.near.insert(Nearby::of(world, dt));
        StepCtx {
            world,
            species,
            models,
            flora: &self.flora,
            terrain,
            near,
            live: &self.live,
            threat,
            sky: &self.sky,
            hour: self.hour,
            now,
            dt,
            slopes: false,
            stats: &mut self.stats,
            swim: &mut self.swim,
            cues: &mut self.cues,
            steps: &mut self.steps,
            crush: &mut self.crush,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verb_has_one_mover_and_every_mover_a_verb() {
        for v in &super::super::locomotion::VERBS {
            let rows: Vec<&str> = MOVERS.iter().filter(|d| (d.moves)(&v.mover)).map(|d| d.name).collect();
            assert_eq!(rows.len(), 1, "{} is moved by {rows:?}", v.name);
        }
        for d in &MOVERS {
            assert!(super::super::locomotion::VERBS.iter().any(|v| (d.moves)(&v.mover)), "no verb uses {}", d.name);
            assert_eq!(MOVERS.iter().filter(|o| o.name == d.name).count(), 1, "{} twice", d.name);
        }
    }
}
