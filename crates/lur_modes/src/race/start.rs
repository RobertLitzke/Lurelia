//! Starting a race: the map's race, the game's rules and what was asked for
//! this time, put together into a `Race` on its grid. The app and the tools
//! both start one here, so neither knows how a grid is filled.

use super::brain::Brain;
use super::records::Ghost;
use super::{Race, MAX_RIVALS};
use crate::cup::Cup;
use crate::vehicle::{Catalogue, Spec};
use crate::world::fields::{RaceDef, World};
use std::path::Path;

/// The karts a race offers: library name and how the launch screen shows it.
pub const KARTS: [(&str, &str); 3] = [("kart", "Kart"), ("kart_heavy", "Heavy kart"), ("kart_quick", "Quick kart")];

/// A race's difficulty levels: the rivals' brain at each is `Brain::level`
/// of its name, and a cup's trophy is kept by the one it was raced at.
pub const LEVELS: [&str; 3] = ["Easy", "Medium", "Hard"];

/// Whether a race written for the library vehicle `vehicle` is a kart race:
/// the player picks one of `KARTS` and the rivals drive all three. The
/// launch screen and the race both ask here. It goes by the name because the
/// ATV has the kart's handling and drift too, and a race in ATVs is not one.
pub fn kart_race(vehicle: &str) -> bool {
    KARTS.iter().any(|(k, _)| *k == vehicle)
}

/// What was asked for this time, and where the race is being run.
pub struct Entry<'a> {
    /// The launch screen's laps and rivals, over the game's.
    pub laps: Option<u32>,
    pub rivals: Option<u32>,
    /// The player's kart and driver (a bot build), in a kart race.
    pub kart: Option<&'a str>,
    pub driver: Option<&'a str>,
    /// How hard the rivals drive: one of `LEVELS`; anything else is Medium.
    pub difficulty: &'a str,
    /// A trial's ghost: "mine", "fastest" or "off".
    pub ghost: &'a str,
    pub cup: Option<Cup>,
    /// The world's name, which the records and ghosts are kept under.
    pub world: &'a str,
    /// How many people are playing.
    pub humans: usize,
    /// The road's grip in this weather, for every kart and the bots'
    /// judgement of it.
    pub grip: f32,
    /// Where the vehicles' models start among the game's.
    pub base: usize,
    /// The save folder the records and ghosts are in.
    pub saves: &'a Path,
    /// The race mutators on (race/mutators.rs), with their hooks' params.
    /// A time trial takes none.
    pub mutators: Vec<crate::world::fields::MutatorOn>,
}

/// The race `def` (the map's race as the game runs it) on world `w`, or why
/// there is none.
pub fn start(def: &RaceDef, w: &World, catalogue: &Catalogue, e: Entry) -> Result<Race, String> {
    let Some(circuit) = w.circuits.iter().find(|c| c.name == def.circuit) else {
        return Err(format!("NO CIRCUIT CALLED {}", def.circuit.to_uppercase()));
    };
    let mut def = def.clone();
    if let Some(l) = e.laps {
        def.laps = l;
    }
    if let Some(r) = e.rivals {
        def.rivals = r;
    }
    let kart_race = kart_race(&def.vehicle);
    // KART_SEATS=kart,kart_heavy,...: each kart's vehicle, the player's
    // first, for headless tuning runs (tools/kart_brains/), so kart types
    // can be moved round the grid.
    let seats: Vec<String> = lur_base::knob::KART_SEATS.get().map(|v| v.split(',').map(|s| s.trim().to_string()).collect()).unwrap_or_default();
    let mine = seats.first().cloned().or_else(|| e.kart.filter(|_| kart_race).map(str::to_string)).unwrap_or_else(|| def.vehicle.clone());
    let spec = catalogue.get(&mine);
    // Rivals drive all three karts in turn in a kart race, or the course's
    // vehicle otherwise.
    let rivals: Vec<Spec> = (0..MAX_RIVALS as usize)
        .map(|i| {
            let name = if let Some(n) = seats.get(i + 1) {
                n.as_str()
            } else if kart_race {
                KARTS[(i + 1) % KARTS.len()].0
            } else {
                def.vehicle.as_str()
            };
            catalogue.get(name)
        })
        .collect();
    // The rivals' brain for the difficulty chosen; a headless run's
    // "average" is Medium.
    let brain = Brain::level(e.difficulty).unwrap_or_default();
    // The player's driver, by its place among the bot builds; a race not in
    // karts has none to choose.
    let driver = e.driver.filter(|_| kart_race).and_then(|d| crate::brain::avatar::builds().iter().position(|b| *b == d));
    let mut race = Race::new(&def, circuit, spec, rivals, brain, e.grip, e.base, driver, e.humans, &w.lib);
    // A guest has no controls of their own yet: a bot drives for them.
    for h in 1..e.humans {
        race.autopilot_seat(h);
    }
    // A cup with a sky by the lap races this course under it (sky.rs).
    let plan = e.cup.as_ref().and_then(|c| super::sky::CupPlan::load(&crate::library::data_root(), &c.name)).and_then(|p| p.course(e.world).cloned());
    race.set_plan(plan);
    race.set_cup(e.cup);
    if !race.trial() {
        race.set_mutators(&e.mutators, e.world);
    }
    let class = LEVELS.iter().find(|l| l.eq_ignore_ascii_case(e.difficulty)).copied().unwrap_or("Medium");
    race.save_as(e.world, class);
    // A time trial is driven against the best lap set here in this kart.
    // Or against the fastest lap here in any kart, or nothing; the best in
    // this kart is still the one kept.
    if race.trial() {
        race.set_ghost(Ghost::load(e.saves, e.world, &mine));
        match e.ghost {
            "off" => race.set_rival(None),
            "fastest" => {
                let fastest = KARTS.iter().filter_map(|(k, _)| Ghost::load(e.saves, e.world, k).map(|g| (*k, g))).min_by(|a, b| a.1.lap.total_cmp(&b.1.lap));
                if let Some((k, g)) = fastest.filter(|(k, _)| *k != mine) {
                    race.set_rival(Some((g, catalogue.get(k))));
                }
            }
            _ => {}
        }
    }
    Ok(race)
}
