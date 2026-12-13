//! Starting a match or a zombie round: the map, the game's rules and what
//! was asked for this time, put together into a `Shooter`. The app and the
//! tools both start one here.

use super::{spawn_seed, zombies, Shooter};
use crate::cup::Cup;
use crate::world::fields::{ShooterDef, World};
use crate::world::store::Store;
use glam::Vec3;

/// What was asked for this time.
pub struct Entry<'a> {
    /// A zombie round from where the player stands, on a world with no
    /// shooter block of its own, rather than the map's match.
    pub zombies: Option<Vec3>,
    /// The weapon kit the launch screen named, and the game's own.
    pub kit: Option<&'a str>,
    pub game_kit: Option<&'a str>,
    /// The zombie round's condition as the launch screen names it.
    pub condition: Option<&'a str>,
    pub difficulty: &'a str,
    pub cup: Option<Cup>,
    /// The world's spawn point and the yaw it faces.
    pub home: (Vec3, f32),
    /// The match has to come out the same every time (a headless run).
    pub repeat: bool,
    /// Hold the fighters where they stand (a headless picture).
    pub pinned: bool,
}

/// Why nothing started.
pub struct NoStart {
    /// A line for the player, if there is anything to tell them.
    pub say: Option<String>,
    /// Worth trying again from somewhere else: a zombie round that found
    /// no route from here may find one from over the hill.
    pub elsewhere: bool,
}

impl NoStart {
    fn quiet() -> NoStart {
        NoStart { say: None, elsewhere: false }
    }
}

/// The match or round on world `w`. `rules` puts the map, the game and the
/// run together (the app's `games.rs`), and `intro` gives the title and the
/// words over a match's opening shot.
pub fn start(
    w: &World,
    store: &Store,
    e: Entry,
    rules: &dyn Fn(&ShooterDef) -> ShooterDef,
    intro: &dyn Fn(&ShooterDef) -> (String, String),
) -> Result<Shooter, NoStart> {
    let seed = w.def.seed;
    // A draw made once for the match, from the clock unless it has to repeat.
    let draw = if e.repeat { seed } else { spawn_seed(seed) };
    // The zombie round is played on an explore world, which has no shooter
    // block: its map is planned from the world's survey, from wherever the
    // player is standing (zombies.rs).
    let mut plan = None;
    if let Some(from) = e.zombies {
        let Some(survey) = w.survey.as_ref() else {
            eprintln!("zombies: this world has no survey (only explore worlds carry one)");
            return Err(NoStart { say: Some("NO ZOMBIE ROUND HERE: THIS WORLD HAS NO SURVEY".into()), elsewhere: false });
        };
        // The kit the round is played with, as `rules` will choose it
        // below: the plan's caches hold its guns by role.
        let kit_name = crate::weapon_kit::chosen(e.kit, e.game_kit, None);
        let Some(kit) = crate::weapon_kit::get(kit_name).or_else(|| crate::weapon_kit::get(crate::weapon_kit::DEFAULT)) else {
            eprintln!("zombies: no weapon kit called {kit_name}");
            return Err(NoStart::quiet());
        };
        match zombies::plan(survey, from, e.home.0, seed ^ if e.repeat { 0 } else { spawn_seed(seed) }, kit) {
            Ok(p) => {
                for (i, l) in p.legs.iter().enumerate() {
                    println!("zombies: leg {} of {}: {:.0} m to {:.0},{:.0} ({})", i + 1, p.legs.len(), l.route_m, l.goal.x, l.goal.z, l.name);
                }
                println!("zombies: {} pads", p.rules.pickups.len());
                plan = Some(p);
            }
            Err(why) => {
                eprintln!("zombies: {why}");
                return Err(NoStart { say: Some(format!("NO ZOMBIE ROUND HERE: {why}")), elsewhere: true });
            }
        }
    }
    let Some(map) = plan.as_ref().map(|p| &p.rules).or(w.def.shooter.as_ref()) else { return Err(NoStart::quiet()) };
    let mut rules = rules(map);
    // The kit fills the map's weapon spots by role. A role with a choice of
    // guns draws once for the match.
    let kit_name = rules.kit.clone().unwrap_or_else(|| crate::weapon_kit::DEFAULT.to_string());
    match crate::weapon_kit::get(&kit_name) {
        Some(kit) => {
            let a = crate::weapon_kit::apply(&mut rules, &w.lib, kit, draw);
            for (from, to) in &a.swapped {
                println!("kit {kit_name}: {from} -> {to}");
            }
            for gone in &a.dropped {
                println!("kit {kit_name}: no {gone} (its role is not in the kit)");
            }
        }
        None => eprintln!("no weapon kit called {kit_name}; the map's own guns"),
    }
    let round = plan.is_some();
    let mut sh = match (plan, e.repeat) {
        (Some(p), repeat) => {
            // The launch screen's condition, else (from the command line)
            // `VG_ZOMBIE_CONDITION`, else a clear day.
            let cond = e
                .condition
                .or_else(|| lur_base::knob::VG_ZOMBIE_CONDITION.get())
                .and_then(zombies::Condition::parse)
                .unwrap_or(zombies::Condition::Clear);
            Shooter::zombies(&w.lib, &rules, p, e.home, store, seed, e.difficulty, repeat, cond)
        }
        (None, true) => Shooter::repeatable(&w.lib, &rules, e.home, store, seed),
        (None, false) => Shooter::new(&w.lib, &rules, e.home, store, seed),
    };
    if e.pinned {
        sh.pin();
    }
    if !round {
        sh.set_cup(e.cup);
        // The opening shot. A headless match goes without it unless
        // `VG_INTRO` asks, so its frames line up with older builds'.
        let wanted = !e.repeat || lur_base::knob::VG_INTRO.is_set();
        if wanted && !lur_base::knob::VG_NO_INTRO.is_set() {
            let (title, words) = intro(&rules);
            sh.set_intro(title, words);
        }
    }
    Ok(sh)
}
