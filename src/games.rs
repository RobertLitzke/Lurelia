//! The games a world can be played as: `library/games/*.json`.
//!
//! A game is a `kind` (which code runs it: `launch::Mode`) and the rules it
//! is played by. A world lists the games it is built for by name
//! (world.json `games`), so two deathmatches with different rules can stand
//! on one map, and a map says nothing about rules it does not care about.
//!
//! Three things meet when a match starts, and each has one owner:
//!
//! - the **map** (world.json `shooter`, `race`): where things are. Spawns,
//!   the nav graph, pads, flag stands, the circuit. It also carries the
//!   rules the map was written with, which a game that says nothing keeps.
//! - the **game** (this file): how it is played. Any rule a game states
//!   replaces the map's.
//! - the **run** (`launch::Chosen`): what the player asked for this time.
//!   Bots, difficulty, target, side.
//!
//! `GameDef::shooter_rules` and `race_rules` are where the three are put
//! together, so `Game` starts an activity without knowing which game it is.
//!
//! A variant says `"like": "deathmatch"` and what it changes
//! (inherit.rs), the way a vehicle or a creature does. The keys are flat
//! for the same reason a vehicle's are: `like` replaces nested blocks whole.

use crate::launch::{Chosen, Mode};
use crate::world::fields::{RaceDef, ShooterDef};
use serde::Deserialize;
use std::path::Path;
use std::sync::OnceLock;

/// One game. Every rule is optional: left out, the map's own stands.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GameDef {
    pub name: String,
    // Read so `deny_unknown_fields` takes them; they are for people.
    #[serde(default)]
    #[allow(dead_code)]
    version: Option<u32>,
    #[serde(default)]
    #[allow(dead_code)]
    introduced_by: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    notes: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    like: Option<String>,
    /// Which code runs it: explore, deathmatch, team, ctf, race or zombies.
    pub kind: Mode,
    /// How the launch screen shows it.
    pub title: String,
    /// A sentence for under the launch screen's list.
    #[serde(default)]
    pub help: String,

    // ---- a match (deathmatch, team, ctf) ----
    /// Library weapon names: the guns in this game. A variant names a few of
    /// the map's; a gun the map has no pads for is only ever handed out.
    #[serde(default)]
    pub weapons: Option<Vec<String>>,
    /// The weapon kit this game is played with (`library/weapon_kits/`),
    /// over the map's own. The launch screen may name another.
    #[serde(default)]
    pub kit: Option<String>,
    #[serde(default)]
    pub health: Option<f32>,
    #[serde(default)]
    pub health_max: Option<f32>,
    #[serde(default)]
    pub armour: Option<f32>,
    #[serde(default)]
    pub armour_max: Option<f32>,
    #[serde(default)]
    pub respawn_s: Option<f32>,
    /// Hand out every weapon, full, at every spawn.
    #[serde(default)]
    pub give_all: Option<bool>,
    #[serde(default)]
    pub ammo_without_gun: Option<bool>,
    #[serde(default)]
    pub friendly_fire: Option<f32>,
    /// This game's changes to the guns and to how bodies move over the
    /// ground (`crate::tune`). Left out, the library's guns and one pace.
    #[serde(default)]
    pub weapon_tune: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub terrain_pace: std::collections::BTreeMap<String, f32>,
    /// `false` plays the map with nothing lying on its floor.
    #[serde(default)]
    pub pickups: Option<bool>,
    /// The target score the launch screen starts on.
    #[serde(default)]
    pub target: Option<u32>,

    // ---- capture the flag ----
    /// The captures the launch screen starts on.
    #[serde(default)]
    pub captures: Option<u32>,
    /// Seconds a dropped flag lies before it goes home on its own.
    #[serde(default)]
    pub return_s: Option<f32>,
    /// A capture needs your own flag at home.
    #[serde(default)]
    pub need_home: Option<bool>,

    // ---- a race ----
    #[serde(default)]
    pub laps: Option<u32>,
    #[serde(default)]
    pub rivals: Option<u32>,
    /// The numbers the items and weapons go by (race/arms.rs `ItemRules`).
    #[serde(default)]
    pub items: Option<crate::race::ItemRules>,
}

/// Rules laid over a map's: what a game states (its flat keys) and what a
/// mutator states (its `rules` block). Every key is optional; left out, what
/// was there stands.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Overlay {
    #[serde(default)]
    pub weapons: Option<Vec<String>>,
    #[serde(default)]
    pub health: Option<f32>,
    #[serde(default)]
    pub health_max: Option<f32>,
    #[serde(default)]
    pub armour: Option<f32>,
    #[serde(default)]
    pub armour_max: Option<f32>,
    #[serde(default)]
    pub respawn_s: Option<f32>,
    #[serde(default)]
    pub give_all: Option<bool>,
    #[serde(default)]
    pub ammo_without_gun: Option<bool>,
    #[serde(default)]
    pub friendly_fire: Option<f32>,
    /// Changes to the guns (`crate::tune`), merged key by key into what is
    /// there: a mutator's are laid over its game's.
    #[serde(default)]
    pub weapon_tune: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub terrain_pace: std::collections::BTreeMap<String, f32>,
    /// `false` plays the map with nothing lying on its floor.
    #[serde(default)]
    pub pickups: Option<bool>,
    /// A share of the map's own gravity (a mutator's low gravity). Several
    /// multiply.
    #[serde(default)]
    pub gravity: Option<f32>,
}

/// Lay `over` into `into`: objects key by key, anything else replaced.
fn merge(into: &mut serde_json::Value, over: &serde_json::Value) {
    match (into, over) {
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
            for (k, v) in b {
                match a.get_mut(k) {
                    Some(x) => merge(x, v),
                    None => {
                        a.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (a, b) => *a = b.clone(),
    }
}

impl Overlay {
    /// These rules over `r`. `who` names the file, for its warnings.
    pub fn apply(&self, r: &mut ShooterDef, who: &str) {
        if let Some(w) = &self.weapons {
            r.weapons = w.clone();
        }
        if let Some(v) = self.health {
            r.health = v;
        }
        if let Some(v) = self.health_max {
            r.health_max = Some(v);
        }
        if let Some(v) = self.armour {
            r.armour = v;
        }
        if let Some(v) = self.armour_max {
            r.armour_max = Some(v);
        }
        if let Some(v) = self.respawn_s {
            r.respawn_s = v;
        }
        if let Some(v) = self.give_all {
            r.give_all = v;
        }
        if let Some(v) = self.ammo_without_gun {
            r.ammo_without_gun = v;
        }
        if let Some(v) = self.friendly_fire {
            r.friendly_fire = v;
        }
        for (k, v) in &self.weapon_tune {
            match r.weapon_tune.get_mut(k) {
                Some(x) => merge(x, v),
                None => {
                    r.weapon_tune.insert(k.clone(), v.clone());
                }
            }
        }
        for (k, v) in &self.terrain_pace {
            if !crate::world::survey::terrain::Terrain::ALL.iter().any(|t| t.name() == k) {
                eprintln!("{who}: terrain_pace names no class called {k}");
            }
            r.terrain_pace.insert(k.clone(), *v);
        }
        if self.pickups == Some(false) {
            r.pickups.clear();
        }
        if let Some(g) = self.gravity {
            r.gravity = Some(r.gravity.unwrap_or(1.0) * g.max(0.05));
        }
    }
}

impl GameDef {
    /// The game a kind is played as where no file says: nothing but a name,
    /// so every rule is the map's. What stands in when `library/games/` is
    /// missing one of the five.
    fn plain(kind: Mode) -> GameDef {
        GameDef {
            name: kind.game_name().to_string(),
            version: None,
            introduced_by: None,
            notes: None,
            like: None,
            kind,
            title: kind.title().to_string(),
            help: String::new(),
            weapons: None,
            kit: None,
            health: None,
            health_max: None,
            armour: None,
            armour_max: None,
            respawn_s: None,
            give_all: None,
            ammo_without_gun: None,
            friendly_fire: None,
            weapon_tune: Default::default(),
            terrain_pace: Default::default(),
            pickups: None,
            target: None,
            captures: None,
            return_s: None,
            need_home: None,
            laps: None,
            rivals: None,
            items: None,
        }
    }

    /// The rules this game states over a map's, as a mutator would state
    /// them: one path lays both over the map (`Overlay::apply`).
    pub fn overlay(&self) -> Overlay {
        Overlay {
            weapons: self.weapons.clone(),
            health: self.health,
            health_max: self.health_max,
            armour: self.armour,
            armour_max: self.armour_max,
            respawn_s: self.respawn_s,
            give_all: self.give_all,
            ammo_without_gun: self.ammo_without_gun,
            friendly_fire: self.friendly_fire,
            weapon_tune: self.weapon_tune.clone(),
            terrain_pace: self.terrain_pace.clone(),
            pickups: self.pickups,
            gravity: None,
        }
    }

    /// The rules a match here is played by: the map's, with what this game
    /// states over them, the mutators the run has on over that, and what
    /// this run asked for over all of it.
    ///
    /// `bedrock` is the world's first rock, which a bore throws up as spoil
    /// where the map names none.
    pub fn shooter_rules(&self, map: &ShooterDef, run: &Chosen, bedrock: Option<&str>) -> ShooterDef {
        let mut r = map.clone();
        // The game over the map. Its gun changes and paces are its own, not
        // laid over anything a map might say.
        r.weapon_tune.clear();
        r.terrain_pace.clear();
        self.overlay().apply(&mut r, &format!("game {}", self.name));
        r.kit = Some(crate::weapon_kit::chosen(run.kit.as_deref(), self.kit.as_deref(), map.kit.as_deref()).to_string());
        // The mutators over the game.
        crate::mutators::apply(&mut r, &run.mutators, self.kind, &run.world);
        if crate::mutators::has_relic(&r) && run.minutes > 0 {
            r.time_s = run.minutes as f32 * 60.0;
        }
        // The run over both. The launch screen says how many bots there are
        // and how well they shoot; asked for exactly what the map's own
        // rules name, the map's own bots are played, names and characters
        // and all.
        // A cup always plays its own roster, so the same bots come back on
        // every map of it.
        if run.cup.is_some() || !run.world_roster(&r.bots) {
            r.bots = run.roster();
        }
        r.target_score = run.target;
        // The kind decides what sort of match the map is played as: a map
        // with flags still plays a deathmatch when that is the game.
        r.teams = matches!(self.kind, Mode::Team | Mode::Ctf);
        r.player_team = run.side;
        match (self.kind, r.ctf.as_mut()) {
            (Mode::Ctf, Some(c)) => {
                if let Some(v) = self.return_s {
                    c.return_s = v;
                }
                if let Some(v) = self.need_home {
                    c.need_home = v;
                }
                // What the launch screen asked for; nothing asked for (the
                // command line) keeps the map's own.
                if run.captures > 0 {
                    c.captures = run.captures;
                }
                if run.minutes > 0 {
                    c.time_s = run.minutes as f32 * 60.0;
                }
            }
            (Mode::Ctf, None) => {}
            _ => r.ctf = None,
        }
        if r.spoil.is_none() {
            r.spoil = bedrock.map(str::to_string);
        }
        r
    }

    /// The race here as this game runs it.
    pub fn race_rules(&self, map: &RaceDef) -> RaceDef {
        let mut r = map.clone();
        if let Some(v) = self.laps {
            r.laps = v;
        }
        if let Some(v) = self.rivals {
            r.rivals = v;
        }
        if let Some(v) = &self.items {
            r.items = Some(v.clone());
        }
        r
    }
}

/// Every game in the library, resolved.
pub struct Catalogue {
    pub games: Vec<GameDef>,
    pub errors: Vec<String>,
}

/// The kinds, in the order a world with no `games` list is offered them.
pub const KINDS: [Mode; 6] = [Mode::Explore, Mode::Zombies, Mode::Fps, Mode::Team, Mode::Ctf, Mode::Race];

fn read(dir: &Path) -> Catalogue {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        let mut files: Vec<std::path::PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        files.sort();
        for p in files {
            let file = p.display().to_string();
            match std::fs::read_to_string(&p)
                .map_err(|e| e.to_string())
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).map_err(|e| e.to_string()))
            {
                Ok(v) => entries.push((file, v)),
                Err(e) => errors.push(format!("{file}: {e}")),
            }
        }
    }
    let mut games: Vec<GameDef> = Vec::new();
    for (file, v) in crate::inherit::resolve(entries, &mut errors) {
        match serde_json::from_value::<GameDef>(v) {
            Ok(g) => games.push(g),
            Err(e) => errors.push(format!("{file}: {e}")),
        }
    }
    // The five every world is offered by kind are always there, so a broken
    // or missing file costs a game its rules and help, not the game.
    for kind in KINDS {
        if !games.iter().any(|g| g.name == kind.game_name()) {
            errors.push(format!("library/games: no {}.json, so it is played by the map's own rules", kind.game_name()));
            games.push(GameDef::plain(kind));
        }
    }
    Catalogue { games, errors }
}

/// The library's games, read once: the launch screen asks every frame, and
/// nothing here changes while the game runs.
pub fn catalogue() -> &'static Catalogue {
    static C: OnceLock<Catalogue> = OnceLock::new();
    C.get_or_init(|| {
        let c = read(&crate::library::data_root().join("library").join("games"));
        for e in &c.errors {
            eprintln!("games: {e}");
        }
        c
    })
}

/// A game by name. `fps` and `tdm` are the names older settings and the
/// command line used.
pub fn get(name: &str) -> Option<&'static GameDef> {
    let name = match name {
        "fps" => "deathmatch",
        "tdm" => "team",
        n => n,
    };
    catalogue().games.iter().find(|g| g.name == name)
}

/// The plain game of a kind: `deathmatch` for `Mode::Fps`.
pub fn base(kind: Mode) -> &'static GameDef {
    get(kind.game_name()).expect("read() adds the five plain games")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The library's files parse, the five plain games are files, and every
    /// gun a game names is in the library.
    #[test]
    fn the_library_games_parse() {
        let c = catalogue();
        assert_eq!(c.errors, Vec::<String>::new());
        let weapons = crate::library::data_root().join("library").join("weapons");
        for g in &c.games {
            assert!(!g.title.is_empty(), "{} has no title", g.name);
            for w in g.weapons.iter().flatten() {
                assert!(weapons.join(format!("{w}.json")).exists(), "{}: no weapon called {w}", g.name);
            }
        }
        for kind in KINDS {
            assert_eq!(base(kind).kind, kind);
        }
        assert_eq!(get("fps").map(|g| g.name.as_str()), Some("deathmatch"));
    }

    fn map() -> ShooterDef {
        serde_json::from_value(serde_json::json!({
            "weapons": ["sidearm", "rocket_launcher"],
            "health": 100,
            "pickups": [{"kind": "health", "at": [1.0, 1.0]}],
            "ctf": {"flags": [{"team": 0, "at": [0.0, 0.0]}, {"team": 1, "at": [9.0, 9.0]}], "captures": 5}
        }))
        .unwrap()
    }

    fn game(v: serde_json::Value) -> GameDef {
        serde_json::from_value(v).unwrap()
    }

    /// A rule the game states replaces the map's, and one it leaves out is
    /// the map's still.
    #[test]
    fn a_game_states_rules_over_the_maps() {
        let run = Chosen::for_world("slagdeck");
        let plain = game(serde_json::json!({"name": "d", "kind": "deathmatch", "title": "D"}));
        let r = plain.shooter_rules(&map(), &run, Some("basalt"));
        assert_eq!(r.weapons, ["sidearm", "rocket_launcher"]);
        assert_eq!((r.health, r.pickups.len()), (100.0, 1));
        assert!(r.ctf.is_none() && !r.teams, "a deathmatch on a flag map kept its flags");
        assert_eq!(r.spoil.as_deref(), Some("basalt"));
        let one = game(serde_json::json!({"name": "i", "kind": "deathmatch", "title": "I", "weapons": ["sidearm"], "health": 40, "pickups": false}));
        let r = one.shooter_rules(&map(), &run, None);
        assert_eq!(r.weapons, ["sidearm"]);
        assert_eq!((r.health, r.pickups.len()), (40.0, 0));
    }

    /// Capture the flag keeps the map's flags and count unless the run asks
    /// for another, and the kind is what makes it two sides.
    #[test]
    fn the_kind_decides_the_match() {
        let mut run = Chosen::for_world("slagdeck");
        let ctf = game(serde_json::json!({"name": "c", "kind": "ctf", "title": "C", "return_s": 10}));
        let r = ctf.shooter_rules(&map(), &run, None);
        let c = r.ctf.as_ref().expect("flags");
        assert!(r.teams);
        assert_eq!((c.captures, c.return_s), (5, 10.0));
        run.captures = 7;
        assert_eq!(ctf.shooter_rules(&map(), &run, None).ctf.unwrap().captures, 7);
        let team = game(serde_json::json!({"name": "t", "kind": "team", "title": "T"}));
        let r = team.shooter_rules(&map(), &run, None);
        assert!(r.teams && r.ctf.is_none());
    }

    /// The race game's file has an items block, and it loads.
    #[test]
    fn the_race_file_has_its_items() {
        assert!(get("race").is_some_and(|g| g.items.is_some()));
    }
}
