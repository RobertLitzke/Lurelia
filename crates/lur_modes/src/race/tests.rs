//! A whole race run without a window: started through `race::start`, as
//! the app and the tools start one, and stepped the way `Game::fixed_step`
//! steps it. The parts of a race have tests of their own (laps.rs, arms.rs,
//! course.rs); this is the test that they run together.
//!
//! The course is made here rather than loaded: a level ring of road on a
//! slab of stone. A shipped circuit has to be streamed in from its world
//! (`vehicle::course::open`), which takes tens of seconds, and nothing
//! asserted here is about a shipped course.

use super::*;
use crate::headless::Bench;
use crate::world::fields::World;
use crate::world::material::{AIR, STONE};
use crate::world::store::Voxels;

/// The ring's radius and the road's width, metres.
const RING_M: f32 = 50.0;
const ROAD_M: f32 = 12.0;
/// The top of the slab: one chunk of stone, 8 m.
const FLOOR_M: f32 = 8.0;

/// A slab of stone 8 m thick and 192 m square about the origin, with air
/// over it. It reaches well past the ring, because everything outside a
/// store reads as solid and a kart that ran wide would hit a wall there.
/// The air goes all the way up for the same reason: the grid is set down
/// on the first ground found looking down from the top of the world
/// (`vehicle::ground`), and under a ceiling of chunks that never loaded
/// that was 128 m up, where a kart waits for ever for its ground to load.
pub(crate) fn slab() -> Store {
    let mut s = Store::default();
    let top = s.top_vox() / 32;
    for cz in -12..12 {
        for cx in -12..12 {
            s.chunks.insert((cx, 0, cz), Voxels::Uniform(STONE));
            for cy in 1..top {
                s.chunks.insert((cx, cy, cz), Voxels::Uniform(AIR));
            }
        }
    }
    s
}

/// A circuit called `ring`: a level circle of road on `slab`, a point about
/// a metre apart.
fn ring() -> Circuit {
    let n = (std::f32::consts::TAU * RING_M).round() as usize;
    let points = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            Vec2::new(a.cos(), a.sin()) * RING_M
        })
        .collect();
    Circuit { name: "ring".into(), points, heights: vec![FLOOR_M; n], width: ROAD_M, ..Default::default() }
}

/// The fixture world (`lur_world::fixture`) with the ring among its
/// circuits and the shipped library in place of its own. `race::start`
/// takes a world for those two things and nothing else, so any world does
/// for the first: the race is run on `slab`, not on this world's land. The
/// library has to be the shipped one, because a race's weapons are made
/// from the shipped guns and `Arms` panics without them.
fn ring_world() -> World {
    let mut w = lur_world::world::chronicle::build_world(&lur_world::fixture::world_dir(), lur_world::fixture::world_library()).expect("the fixture world builds");
    w.circuits.push(ring());
    w.lib = crate::headless::shipped().clone();
    w
}

/// A race on the ring, started through `race::start` as the app starts
/// one, with a bot at seat 0's wheel as well: `laps` laps against `rivals`
/// bots in the shipped karts. Its records go to `saves`.
pub(crate) fn start_on_ring(laps: u32, rivals: u32, saves: &std::path::Path) -> Race {
    start_on_ring_with(laps, rivals, saves, Vec::new())
}

/// The same, with race mutators on.
pub(crate) fn start_on_ring_with(laps: u32, rivals: u32, saves: &std::path::Path, mutators: Vec<crate::world::fields::MutatorOn>) -> Race {
    let def: RaceDef = serde_json::from_value(serde_json::json!({"circuit": "ring", "laps": laps, "rivals": rivals, "vehicle": "kart"})).expect("a race definition");
    let w = ring_world();
    // The shipped karts, so the race is driven in what the game drives.
    let catalogue = crate::vehicle::Catalogue::load(&lur_world::library::data_root());
    assert!(catalogue.specs.contains_key("kart"), "the library has no kart");
    let entry = Entry {
        laps: None,
        rivals: None,
        kart: None,
        driver: None,
        difficulty: "Medium",
        ghost: "off",
        cup: None,
        world: "fixture",
        humans: 1,
        grip: 1.0,
        base: 0,
        saves,
        mutators,
    };
    let mut race = start(&def, &w, &catalogue, entry).unwrap_or_else(|e| panic!("the race did not start: {e}"));
    race.autopilot();
    race
}

/// The bench a race on the ring is run on: the slab, and seat 0 standing
/// on the road until the race puts them in a kart. Their feet are on the
/// slab, as a player's are on the ground when a race starts: the grid is
/// set down on the ground found near seat 0's height (`vehicle::ground`).
pub(crate) fn ring_bench() -> Bench {
    Bench::new(slab(), Vec3::new(RING_M, FLOOR_M, 0.0))
}

/// A race on the ring and the bench it runs on.
struct Run {
    race: Race,
    bench: Bench,
}

impl Run {
    fn start(laps: u32, rivals: u32) -> Run {
        let bench = ring_bench();
        Run { race: start_on_ring(laps, rivals, &bench.saves), bench }
    }

    /// `secs` of the race with nobody touching the controls.
    fn run(&mut self, secs: f32) {
        self.bench.run(&mut self.race, secs);
    }

    /// The lap each kart is on, seat 0's first.
    fn laps(&self) -> Vec<u32> {
        (0..self.race.karts()).map(|k| self.race.laps_of(k).lap(self.race.track.length, self.race.laps)).collect()
    }

    /// The standings are every kart once, finishers first in the order they
    /// finished and the rest by how far they have driven, and each person's
    /// position is their place in that list.
    fn check_standings(&self) {
        let s = self.race.standings();
        let mut who: Vec<usize> = s.iter().map(|x| x.0).collect();
        who.sort_unstable();
        assert_eq!(who, (0..self.race.karts()).collect::<Vec<_>>(), "the standings do not list every kart once: {s:?}");
        for pair in s.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let ordered = match (a.2, b.2) {
                (Some(x), Some(y)) => x <= y,
                (Some(_), None) => true,
                (None, Some(_)) => false,
                (None, None) => a.1 >= b.1,
            };
            assert!(ordered, "after {} steps the standings are out of order: {s:?}", self.bench.steps);
        }
        let place = s.iter().position(|x| x.0 == 0).unwrap() + 1;
        assert_eq!(self.race.position(0), place, "seat 0's position is not its place in the standings");
    }
}

/// Four karts leave the grid when the countdown ends, every one of them
/// completes a lap of the ring, and the race ends with all of them home in
/// the order of their times. The standings are in order all the way.
#[test]
fn a_race_counts_its_laps_and_orders_its_standings() {
    let mut run = Run::start(2, 3);
    let length = run.race.track.length;
    assert!((length - std::f32::consts::TAU * RING_M).abs() < 2.0, "the ring is {length} m round");
    assert_eq!(run.race.karts(), 4, "seat 0 and three rivals");

    // The first step puts everyone on the grid, behind the line.
    run.run(0.1);
    assert!(run.bench.ride.car().is_some(), "seat 0 was not put in a kart");
    assert!(run.race.status().starts_with("GRID"), "{}", run.race.status());
    assert_eq!(run.laps(), [1; 4], "everyone starts on lap 1");
    for k in 0..4 {
        assert!(run.race.laps_of(k).progress < 0.0, "kart {k} starts past the line");
    }
    run.check_standings();

    // Nobody crosses the line during the countdown, and then they are off.
    run.run(COUNTDOWN - 0.5);
    assert!(run.race.status().starts_with("GRID"), "{}", run.race.status());
    assert!((0..4).all(|k| run.race.laps_of(k).progress < 0.0), "a kart crossed the line before the start: {}", run.race.status());
    run.run(1.0);
    assert!(run.race.status().starts_with("RACING"), "{}", run.race.status());

    // Every kart completes a lap: its count goes from 1 to 2. Two minutes
    // is five times what a kart needs for 314 m of ring.
    let began = run.bench.steps;
    while run.laps().iter().any(|l| *l < 2) {
        assert!(run.bench.steps - began < 120 * 60, "two minutes in, not every kart has done a lap: {}", run.race.status());
        run.run(1.0);
        run.check_standings();
        // A lap is counted when the line is crossed and not before.
        for k in 0..4 {
            let l = run.race.laps_of(k);
            assert_eq!(l.lap(length, 2), if l.progress >= length { 2 } else { 1 }, "kart {k} at {} m", l.progress);
        }
    }
    assert!(run.race.standings().iter().all(|s| s.1 >= length), "{}", run.race.status());

    // And the race ends: every kart home with a time, in the order of
    // their times, none of them quicker than two laps can be driven.
    let began = run.bench.steps;
    while !run.race.all_home() {
        assert!(run.bench.steps - began < 180 * 60, "three minutes on, the race has not ended: {}", run.race.status());
        run.run(1.0);
        run.check_standings();
    }
    let s = run.race.standings();
    let times: Vec<f32> = s.iter().map(|x| x.2.unwrap_or_else(|| panic!("kart {} has no time: {}", x.0, run.race.status()))).collect();
    assert!(times.windows(2).all(|t| t[0] <= t[1]), "{times:?}");
    let top = run.race.rivals.iter().map(|r| r.top_speed).fold(run.race.spec.top_speed, f32::max);
    assert!(times[0] > 2.0 * length / (top * 2.0), "the winner's {} s is quicker than a kart can go", times[0]);
    assert_eq!(run.laps(), [2; 4], "the lap count stops at the race's laps");
}

/// ELIMINATION on the ring: five karts over three laps, so three go before
/// the final lap, one at a time, each taking the last place still open,
/// and two race home. The standings stay whole all the way, and the
/// records are left alone.
#[test]
fn an_elimination_race_leaves_two_to_finish() {
    let bench = ring_bench();
    let on = vec![
        crate::world::fields::MutatorOn { name: "elimination".into(), title: "Elimination".into(), hooks: vec![("elimination".into(), serde_json::Value::Null)] },
        crate::world::fields::MutatorOn { name: "bounty".into(), title: "Bounty".into(), hooks: vec![("bounty".into(), serde_json::Value::Null)] },
    ];
    let mut run = Run { race: start_on_ring_with(3, 4, &bench.saves, on), bench };
    assert!(run.race.mutated());
    // Every kart with something to fire, so the karts that go out have
    // items in hand and in the air when they do.
    run.race.arms.only = Some(Item::Gun);
    let began = run.bench.steps;
    let mut gone = 0;
    // Each kart out's counts as it went: nothing it does after counts.
    let mut at_out: Vec<(usize, u32, u32, u32)> = Vec::new();
    while !run.race.all_home() {
        assert!(run.bench.steps - began < 300 * 60, "five minutes on, the race has not ended: {}", run.race.status());
        run.run(1.0);
        let counts = |t: &tally::Tally| (t.used.iter().sum::<u32>(), t.hits.iter().sum::<u32>(), t.bounties);
        for g in &run.race.gone {
            if !at_out.iter().any(|a| a.0 == g.k) {
                let (u, h, b) = counts(&run.race.tally[g.k]);
                at_out.push((g.k, u, h, b));
            }
        }
        for &(k, used, hits, bounties) in &at_out {
            assert_eq!(counts(&run.race.tally[k]), (used, hits, bounties), "kart {k} is out and still scoring");
        }
        let s = run.race.standings();
        let mut who: Vec<usize> = s.iter().map(|x| x.0).collect();
        who.sort_unstable();
        assert_eq!(who, (0..5).collect::<Vec<_>>());
        assert!(run.race.gone.len() >= gone, "a kart came back");
        gone = run.race.gone.len();
        // Never one out once the final lap is under way by everyone left.
        let mut ks: Vec<usize> = run.race.gone.iter().map(|g| g.k).collect();
        ks.dedup();
        assert_eq!(ks.len(), run.race.gone.len(), "a kart went out twice");
    }
    assert!(at_out.iter().any(|a| a.1 > 0), "no kart out had fired anything, so the test showed nothing: {at_out:?}");
    assert_eq!(run.race.gone.len(), 3, "{}", run.race.status());
    assert!(run.race.gone.iter().all(|g| g.lap < 3), "one went out on the final lap: {:?}", run.race.gone);
    let s = run.race.standings();
    // The two finishers first, then the karts out, the last out highest.
    let order: Vec<usize> = s.iter().map(|x| x.0).collect();
    let out: Vec<usize> = run.race.gone.iter().rev().map(|g| g.k).collect();
    assert_eq!(&order[2..], &out[..]);
    assert!(!run.race.result_lines().is_empty());
}
