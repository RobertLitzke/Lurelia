//! Every game keeps what `Activity` promises (modes.rs, and the Activity
//! section of docs/API.md). `Game` holds whichever game is being played as
//! a `Box<dyn Activity>` and knows nothing else about it, so a promise one
//! game breaks is a fault in the app that no test of that game would find.
//!
//! Each check below is a sentence of the trait's doc comments and nothing
//! more: where the docs promise nothing (what `keeps_when_parked` answers,
//! what a HUD draws), nothing is asserted.

use crate::headless::{shipped, Bench};
use crate::juice::Context;
use crate::modes::{Actions, Activity, Input, ModeId};
use crate::player::MoveInput;
use crate::race::Race;
use crate::shooter::zombies::{self, Condition};
use crate::shooter::Shooter;
use crate::world::fields::ShooterDef;
use crate::world::material::{AIR, STONE};
use crate::world::store::{Store, Voxels};
use glam::Vec3;

/// A game on its bench, and what it should say it is.
struct Case {
    game: Box<dyn Activity>,
    bench: Bench,
    id: ModeId,
    context: Context,
}

/// A match under `rules` on the shooter tests' floor.
fn arena(rules: &ShooterDef, seed: u32) -> Case {
    let store = crate::shooter::tests::floor();
    let home = (Vec3::new(0.0, 2.0, 0.0), 0.0);
    let game = Shooter::repeatable(shipped(), rules, home, &store, seed);
    Case { game: Box::new(game), bench: Bench::new(store, home.0), id: ModeId::Shooter, context: Context::Arena }
}

/// A zombie round planned on the zombie tests' open land, on level stone
/// reaching 96 m round its start.
fn zombie_round() -> Case {
    let (survey, near) = zombies::tests::open_land();
    let kit = crate::weapon_kit::get("realistic").expect("a realistic kit");
    let plan = zombies::plan(&survey, near, Vec3::ZERO, 7, kit).expect("a plan");
    // The round's guns are the kit's, as `shooter::start` fills them in.
    let mut rules = plan.rules.clone();
    crate::weapon_kit::apply(&mut rules, shipped(), kit, 7);
    let start = plan.start;
    // The plan is laid at height 0, so the stone's top is there.
    let mut store = Store::default();
    let chunks = |m: f32| ((m - 96.0) / 8.0).floor() as i32..=((m + 96.0) / 8.0).floor() as i32;
    for cz in chunks(start.z) {
        for cx in chunks(start.x) {
            store.chunks.insert((cx, -1, cz), Voxels::Uniform(STONE));
            for cy in 0..4 {
                store.chunks.insert((cx, cy, cz), Voxels::Uniform(AIR));
            }
        }
    }
    let home = (start + Vec3::Y, 0.0);
    let game = Shooter::zombies(shipped(), &rules, plan, home, &store, 7, "average", true, Condition::Clear);
    Case { game: Box::new(game), bench: Bench::new(store, home.0), id: ModeId::Shooter, context: Context::Zombies }
}

/// A two-lap race against three bots on the race tests' ring.
fn race() -> Case {
    let bench = crate::race::tests::ring_bench();
    let game = crate::race::tests::start_on_ring(2, 3, &bench.saves);
    Case { game: Box::new(game), bench, id: ModeId::Race, context: Context::Race }
}

/// What the trait promises of every game, checked on `case` over ten
/// seconds in which nobody touches the controls.
fn conforms(case: &mut Case) {
    let Case { game, bench, id, context } = case;
    let a: &mut (dyn Activity + 'static) = &mut **game;
    let is_race = *id == ModeId::Race;

    // "The activity as itself": `as_any` and `as_any_mut` give the game's
    // own type and no other, which is what `active.rs` hands the tools.
    assert_eq!(a.id(), *id);
    assert_eq!(a.as_any().is::<Race>(), is_race, "as_any is not the game itself");
    assert_eq!(a.as_any().is::<Shooter>(), !is_race, "as_any is not the game itself");
    assert_eq!(a.as_any_mut().is::<Race>(), is_race, "as_any_mut is not the game itself");
    assert_eq!(a.as_any_mut().is::<Shooter>(), !is_race, "as_any_mut is not the game itself");
    assert_eq!((a.race().is_some(), a.shooter().is_some()), (is_race, !is_race));
    assert_eq!((a.race_mut().is_some(), a.shooter_mut().is_some()), (is_race, !is_race));

    // "The way of playing as far as juice goes." Only screenshot mode
    // answers `None`.
    assert_eq!(a.juice_context(), Some(*context));

    // "The inputs it takes for itself and what each does: its box on the
    // help screen": a game that takes inputs gives each a line to show.
    if let Some(c) = a.controls() {
        assert!(!c.title.is_empty() && !c.rows.is_empty(), "a box with no title or no lines");
        for row in &c.rows {
            assert!(!row.does.is_empty(), "{:?} has nothing to say on the help screen", row.input);
            assert!(c.takes(row.input));
        }
    }

    // Ten seconds of frames and fixed steps with no input do not panic,
    // whatever the game is doing with them (a countdown, bots fighting).
    let (input, mut actions) = (MoveInput::default(), Actions::default());
    for step in 0..600 {
        bench.step(a, &input, &mut actions);
        // Each of these is taken, and then there is nothing left of it to
        // take a second time.
        // "What its weapons did this tick ... taken once."
        let eye = bench.player.eye(1.0);
        let mut felt = Vec::new();
        let _ = a.cues(eye, &mut felt);
        felt.clear();
        assert!(a.cues(eye, &mut felt).is_empty() && felt.is_empty(), "step {step}: cues were given twice");
        // "Taken once."
        let _ = a.wants_world_clean();
        assert!(!a.wants_world_clean(), "step {step}: the world was asked clean twice");
        // "A line for the corner of a seat's view, taken once."
        let _ = a.note(0);
        assert!(a.note(0).is_none(), "step {step}: a note was given twice");
        // "What happened to a seat since last asked."
        let _ = a.moments(0);
        assert!(a.moments(0).is_empty(), "step {step}: moments were given twice");
        // "Something the app has to act on": there is nothing for it to act
        // on before a game has ended, and this one has not: no cup is being
        // played and nobody has asked to leave.
        assert!(a.outcome().is_none(), "step {step}: an outcome before the end");
        // "The seats' rides are the activity's while it runs: it puts them
        // in its cars."
        if a.holds_rides() && !a.pauses_world() {
            assert!(bench.ride.car().is_some(), "step {step}: it holds the rides and seat 0 is in no car");
        }
        // "Each car the activity drives itself ... and its number, which
        // follows the seats'": one seat here, so the numbers start at 1 and
        // no two cars share one.
        let mut numbers = Vec::new();
        a.vehicles(&mut |n, _| numbers.push(n));
        assert!(numbers.iter().all(|n| *n >= 1), "step {step}: a rival has a seat's number: {numbers:?}");
        let cars = numbers.len();
        numbers.sort_unstable();
        numbers.dedup();
        assert_eq!(numbers.len(), cars, "step {step}: two rivals share a number");
    }

    // The hooks asked once per seat answer for seat 0 without a renderer.
    let mut overlay = lur_scene::overlay::Overlay::default();
    a.overlay(0, &bench.player, &mut overlay);
    let _ = a.marks(0, &bench.player);
    let _ = a.camera(0, &bench.player);
    let mut feel = crate::juice::Feel::default();
    a.feel(0, &mut feel);
    assert!(a.zoom(0) > 0.0, "a field of view of nothing");
    let _ = (a.flashes(), a.tide(), a.mended_note(), a.keeps_when_parked());

    // "Start over from the beginning, if it can." A game that cannot is
    // left running, and one that can goes on from its beginning: either
    // way it steps on and still has nothing for the app.
    a.restart();
    bench.run(a, 1.0);
    assert!(a.outcome().is_none(), "an outcome straight after a restart");
    // "`Input::Restart` in the list is what makes Backspace start it
    // over": a game that lists it must have a beginning to go back to,
    // which is checked for the race by name below.
    if a.controls().is_some_and(|c| c.takes(Input::Restart)) {
        assert!(is_race, "only the race's trial lists Restart");
    }

    // "Leaving: put back what it changed."
    a.exit(&mut bench.player);
}

#[test]
fn a_deathmatch_keeps_the_activity_contract() {
    conforms(&mut arena(&crate::shooter::tests::with_bots(), 5));
}

#[test]
fn a_team_match_keeps_the_activity_contract() {
    conforms(&mut arena(&crate::shooter::tests::teams_of_two(), 5));
}

#[test]
fn capture_the_flag_keeps_the_activity_contract() {
    conforms(&mut arena(&crate::shooter::tests::ctf_alone(), 4));
}

#[test]
fn a_zombie_round_keeps_the_activity_contract() {
    conforms(&mut zombie_round());
}

#[test]
fn a_race_keeps_the_activity_contract() {
    conforms(&mut race());
}

/// "Start over from the beginning, if it can: a race back on its grid."
/// A race well under way is put back behind the line with the countdown
/// to run again, and a second restart during that countdown does the same.
#[test]
fn a_restarted_race_is_back_on_its_grid() {
    let mut bench = crate::race::tests::ring_bench();
    let mut race = crate::race::tests::start_on_ring(2, 3, &bench.saves);
    // How far each kart has driven, from the lines a headless run prints:
    // "dnf 123m" for a kart that is not home.
    let driven = |race: &Race| -> Vec<f32> {
        let lines = race.result_lines();
        assert!(lines.iter().all(|l| l.contains("dnf ")), "a kart is home already: {lines:?}");
        lines.iter().map(|l| l.rsplit("dnf ").next().unwrap().trim_end_matches('m').parse().unwrap()).collect()
    };
    bench.run(&mut race, 12.0);
    assert!(race.status().starts_with("RACING"), "{}", race.status());
    assert!(driven(&race).iter().all(|m| *m > 20.0), "the karts have hardly moved: {:?}", driven(&race));
    for _ in 0..2 {
        Activity::restart(&mut race);
        bench.run(&mut race, 0.5);
        let status = race.status();
        assert!(status.starts_with("GRID"), "{status}");
        assert!(status.contains("lap 1/2"), "{status}");
        // On the grid every kart is behind the line, which prints as a
        // distance of nothing or less.
        assert!(driven(&race).iter().all(|m| *m <= 0.0), "a kart kept its distance through a restart: {:?}", driven(&race));
        assert!(Activity::outcome(&mut race).is_none());
        assert!(bench.ride.car().is_some(), "seat 0 is out of its kart after a restart");
    }
    // And it is a race again: the countdown ends and they are off.
    bench.run(&mut race, 4.0);
    assert!(race.status().starts_with("RACING"), "{}", race.status());
}
