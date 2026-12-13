//! Mutators: `library/mutators/*.json`, small changes a match can be played
//! with, any number at once.
//!
//! A mutator has a title, a line of help, and any of:
//!
//! - `rules`: keys laid over the map's and the game's, the same keys a game
//!   file sets (`games::Overlay`), plus `gravity`, a share of the map's own.
//!   A mutator that only needs these needs no Rust.
//! - `hooks`: behaviour a key cannot say, by name with its params, which the
//!   shooter builds (lur_modes shooter/mutators.rs `build`).
//! - `excludes`: mutators it cannot be played with. Either side naming the
//!   other is enough.
//! - `games`: the kinds it can be played in (deathmatch, team, ctf); left
//!   out, all three. A mutator for races names "race" and nothing else: its
//!   hooks are the race's (lur_modes race/mutators.rs `build`), and it is
//!   offered on a single race and a cup, never in a time trial.
//!
//! A build from before race mutators reads "race" as a kind it knows, so a
//! race mutator never fits any of its matches and is not listed there; the
//! hook names it does not know are said once on stderr and change nothing.
//!
//! The launch screen keeps the ones ticked for each world and game
//! (`Launch::mutators`), and `GameDef::shooter_rules` lays them over the
//! match through `apply`.

use crate::games::Overlay;
use crate::launch::Mode;
use crate::world::fields::{MutatorOn, ShooterDef};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MutatorDef {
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
    /// How the checklist, the banner and the board name it.
    pub title: String,
    /// One line for under the checklist.
    #[serde(default)]
    pub help: String,
    #[serde(default)]
    pub rules: Overlay,
    #[serde(default)]
    pub hooks: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub excludes: Vec<String>,
    #[serde(default)]
    pub games: Vec<Mode>,
}

impl MutatorDef {
    /// Whether it can be played in a game of this kind.
    pub fn fits(&self, kind: Mode) -> bool {
        if kind == Mode::Race {
            return self.for_race();
        }
        kind.is_match() && (self.games.is_empty() || self.games.contains(&kind))
    }

    /// Whether it is a race mutator: its `games` name the race.
    pub fn for_race(&self) -> bool {
        self.games.contains(&Mode::Race)
    }

    /// Why it cannot be raced on course `world`, if it cannot: a hook's own
    /// list of courses leaves it out (LOW GRAVITY), or it needs a cup and
    /// this is a single race (REVERSE GRID).
    pub fn barred(&self, world: &str, cup: bool) -> Option<&'static str> {
        for (h, p) in &self.hooks {
            if let Some(list) = p.get("courses").and_then(|c| c.as_array()).filter(|l| !l.is_empty()) {
                if !list.iter().any(|c| c.as_str() == Some(world)) {
                    return Some("not checked safe on this course");
                }
            }
            if h == crate::race::mutators::ReverseGrid::NAME && !cup {
                return Some("needs a cup's table: a single race already starts you at the back");
            }
        }
        None
    }

    /// Whether it and `other` cannot both be on.
    pub fn clashes(&self, other: &MutatorDef) -> bool {
        self.name != other.name && (self.excludes.contains(&other.name) || other.excludes.contains(&self.name))
    }

    /// The help line, as the checklist leaves it in a `&'static str`.
    pub fn help(&self) -> &str {
        &self.help
    }
}

pub struct Catalogue {
    pub mutators: Vec<MutatorDef>,
    pub errors: Vec<String>,
}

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
    let mut mutators: Vec<MutatorDef> = Vec::new();
    for (file, v) in crate::inherit::resolve(entries, &mut errors) {
        match serde_json::from_value::<MutatorDef>(v) {
            Ok(m) => {
                // A hook the shooter has no Rust for, or params it cannot
                // read, is the file's mistake: said here, not at the match.
                for (h, p) in &m.hooks {
                    let built = if m.for_race() { crate::race::mutators::build(h, p, "").map(|_| ()) } else { crate::shooter::mutators::build(h, p).map(|_| ()) };
                    if let Err(e) = built {
                        errors.push(format!("{file}: {e}"));
                    }
                }
                mutators.push(m);
            }
            Err(e) => errors.push(format!("{file}: {e}")),
        }
    }
    mutators.sort_by(|a, b| a.title.cmp(&b.title));
    Catalogue { mutators, errors }
}

/// The library's mutators, read once.
pub fn catalogue() -> &'static Catalogue {
    static C: OnceLock<Catalogue> = OnceLock::new();
    C.get_or_init(|| {
        let c = read(&crate::library::data_root().join("library").join("mutators"));
        for e in &c.errors {
            eprintln!("mutators: {e}");
        }
        c
    })
}

pub fn get(name: &str) -> Option<&'static MutatorDef> {
    catalogue().mutators.iter().find(|m| m.name == name)
}

/// The mutators that can be played in a game of this kind, in the
/// checklist's order.
pub fn offered(kind: Mode) -> Vec<&'static MutatorDef> {
    catalogue().mutators.iter().filter(|m| m.fits(kind)).collect()
}

/// Of `names`, the ones that are on for a game of this kind: known, fitting,
/// and not clashing with one before them in the list.
pub fn chosen(names: &[String], kind: Mode) -> Vec<&'static MutatorDef> {
    let mut out: Vec<&'static MutatorDef> = Vec::new();
    for n in names {
        let Some(m) = get(n).filter(|m| m.fits(kind)) else { continue };
        if !out.iter().any(|o| o.name == m.name || o.clashes(m)) {
            out.push(m);
        }
    }
    out
}

/// Lay the mutators `names` over a match's rules on world `world`: their
/// keys, and their hooks for the shooter to build.
pub fn apply(r: &mut ShooterDef, names: &[String], kind: Mode, world: &str) {
    for m in chosen(names, kind) {
        m.rules.apply(r, &format!("mutator {}", m.name));
        let hooks = m.hooks.iter().map(|(h, p)| (h.clone(), for_world(p, world))).collect();
        r.mutators.push(MutatorOn {
            name: m.name.clone(),
            title: m.title.clone(),
            hooks,
        });
    }
}

/// A hook's params on one map: a `points` table by world name hands that
/// world's point on as `at`.
fn for_world(p: &serde_json::Value, world: &str) -> serde_json::Value {
    let mut p = p.clone();
    let here = p.get("points").and_then(|t| t.get(world)).cloned();
    if let (Some(at), Some(o)) = (here, p.as_object_mut()) {
        o.insert("at".into(), at);
    }
    p
}

/// The race mutators of `names` that are on for a race (`cup` when it is
/// one of a cup's), with their hooks for the race to build. One barred on
/// this course is still named, so the card can say so, unless it needs a
/// cup (it would say nothing true).
pub fn for_race(names: &[String], cup: bool) -> Vec<MutatorOn> {
    chosen(names, Mode::Race)
        .into_iter()
        // Needing a cup, it has nothing to say in a single race.
        .filter(|m| cup || !m.hooks.iter().any(|(h, _)| h == crate::race::mutators::ReverseGrid::NAME))
        .map(|m| MutatorOn {
            name: m.name.clone(),
            title: m.title.clone(),
            hooks: m.hooks.iter().map(|(h, p)| (h.clone(), p.clone())).collect(),
        })
        .collect()
}

/// Whether the match is played under the relic, which sets its own clock.
pub fn has_relic(r: &ShooterDef) -> bool {
    r.mutators.iter().any(|m| m.hooks.iter().any(|(h, _)| h == crate::shooter::relic::NAME))
}

/// The titles of the mutators on, for a line of words: "Relic, Low gravity".
pub fn titles(names: &[String], kind: Mode) -> String {
    chosen(names, kind).iter().map(|m| m.title.as_str()).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::Chosen;

    /// Every file parses, every hook it names builds, and no two share a
    /// title. No name is also a world, a material or a biome (a name that
    /// collides pulls library entries into the wrong place).
    #[test]
    fn the_library_mutators_parse() {
        let c = catalogue();
        assert_eq!(c.errors, Vec::<String>::new());
        for want in ["low_gravity", "vampire", "headshots_only", "no_pickups", "one_gun", "fragile_walls", "relic", "juggernaut", "elimination", "bounty", "reverse_grid", "kart_low_gravity"] {
            assert!(get(want).is_some(), "no mutator called {want}");
        }
        let root = crate::library::data_root();
        for m in &c.mutators {
            assert!(!m.title.is_empty() && !m.help.is_empty(), "{} has no title or help", m.name);
            assert!(!root.join("worlds").join(&m.name).exists(), "{} is also a world", m.name);
            for kind in ["materials", "biomes", "structures", "creatures", "plants"] {
                assert!(!root.join("library").join(kind).join(format!("{}.json", m.name)).exists(), "{} is also one of the {kind}", m.name);
            }
            for x in &m.excludes {
                assert!(get(x).is_some(), "{} excludes {x}, which is no mutator", m.name);
            }
        }
    }

    fn map() -> ShooterDef {
        serde_json::from_value(serde_json::json!({
            "weapons": ["sidearm", "rocket_launcher"],
            "health": 100,
            "pickups": [{"kind": "health", "at": [1.0, 1.0]}, {"kind": "weapon", "weapon": "rocket_launcher", "at": [3.0, 1.0]}],
        }))
        .unwrap()
    }

    /// A mutator's keys go over the game's: what the game left alone is the
    /// map's, gun changes merge, gravity multiplies, and the hooks are handed
    /// on with this map's point.
    #[test]
    fn the_overlay_goes_over_the_game() {
        let mut run = Chosen::for_world("porch");
        run.mutators = vec!["no_pickups".into(), "low_gravity".into(), "fragile_walls".into(), "relic".into()];
        let game = crate::games::base(Mode::Fps);
        let r = game.shooter_rules(&map(), &run, None);
        assert!(r.pickups.is_empty(), "no pickups left pads");
        assert_eq!(r.health, 100.0);
        assert!(r.gravity.is_some_and(|g| g > 0.0 && g < 1.0));
        assert!(r.weapon_tune.contains_key("*"));
        let names: Vec<&str> = r.mutators.iter().map(|m| m.name.as_str()).collect();
        assert!(names.contains(&"relic") && names.contains(&"low_gravity"));
        // The relic's per-map point, for this map only.
        let mut p = serde_json::json!({"points": {"porch": [1.0, 2.0, 3.0], "slagdeck": [4.0, 5.0]}});
        p = for_world(&p, "porch");
        assert_eq!(p["at"], serde_json::json!([1.0, 2.0, 3.0]));
        assert!(for_world(&serde_json::json!({}), "porch").get("at").is_none());
        // The run's minutes are the relic's clock.
        run.minutes = 3;
        assert_eq!(game.shooter_rules(&map(), &run, None).time_s, 180.0);
        // A game's own gun changes and a mutator's merge.
        let mut r = map();
        let g: Overlay = serde_json::from_value(serde_json::json!({"weapon_tune": {"*": {"fire": {"damage": {"times": 2}}}}})).unwrap();
        let m: Overlay = serde_json::from_value(serde_json::json!({"weapon_tune": {"*": {"fire": {"splash": {"crater": {"times": 4}}}}}, "gravity": 0.5})).unwrap();
        g.apply(&mut r, "g");
        m.apply(&mut r, "m");
        m.apply(&mut r, "m");
        assert_eq!(r.weapon_tune["*"]["fire"]["damage"]["times"], 2);
        assert_eq!(r.weapon_tune["*"]["fire"]["splash"]["crater"]["times"], 4);
        assert_eq!(r.gravity, Some(0.25));
        // An unknown key in a mutator's rules is refused.
        assert!(serde_json::from_value::<Overlay>(serde_json::json!({"gravvity": 0.5})).is_err());
    }

    /// Clashing mutators are not both on, and one that does not fit the
    /// game is dropped.
    #[test]
    fn clashes_and_games_decide_what_is_on() {
        let one = |n: &[&str], k| chosen(&n.iter().map(|s| s.to_string()).collect::<Vec<_>>(), k).iter().map(|m| m.name.clone()).collect::<Vec<_>>();
        // The relic is no capture the flag.
        assert_eq!(one(&["relic", "vampire"], Mode::Ctf), vec!["vampire"]);
        assert_eq!(one(&["relic", "vampire"], Mode::Fps), vec!["relic", "vampire"]);
        // No pickups and one gun clash: the first ticked stays.
        assert_eq!(one(&["one_gun", "no_pickups"], Mode::Fps), vec!["one_gun"]);
        assert!(one(&["vampire"], Mode::Zombies).is_empty());
        assert!(one(&["not_a_mutator"], Mode::Fps).is_empty());
        // Race mutators are the race's alone, and the arena's never a race's.
        assert_eq!(one(&["elimination", "vampire", "bounty"], Mode::Race), vec!["elimination", "bounty"]);
        assert!(one(&["elimination"], Mode::Fps).is_empty());
        assert!(offered(Mode::Fps).iter().all(|m| !m.for_race()));
        assert!(offered(Mode::Race).iter().all(|m| m.for_race()));
        // REVERSE GRID needs a cup; LOW GRAVITY only where its list allows.
        let rg = get("reverse_grid").unwrap();
        assert!(rg.barred("peregrine", false).is_some() && rg.barred("peregrine", true).is_none());
        let names = vec!["reverse_grid".to_string(), "elimination".to_string()];
        assert_eq!(for_race(&names, false).len(), 1);
        assert_eq!(for_race(&names, true).len(), 2);
    }

    /// A file a build does not understand is harmless: one whose `games`
    /// name a kind this build has never heard of is refused alone, and one
    /// whose hook is unknown is said as an error but leaves every other
    /// mutator listed. (An older build reads the race mutators that way.)
    #[test]
    fn an_unknown_game_or_hook_is_harmless() {
        let dir = std::env::temp_dir().join(format!("lur_mutators_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let put = |name: &str, v: serde_json::Value| std::fs::write(dir.join(format!("{name}.json")), v.to_string()).unwrap();
        put("vampire", serde_json::json!({"name": "vampire", "title": "VAMPIRE", "help": "h", "hooks": {"vampire": {"share": 0.3}}}));
        put("hover", serde_json::json!({"name": "hover", "title": "HOVER", "help": "h", "games": ["hovercraft"]}));
        put("moon", serde_json::json!({"name": "moon", "title": "MOON", "help": "h", "hooks": {"moon_boots": {}}, "games": ["race"]}));
        let c = read(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        let names: Vec<&str> = c.mutators.iter().map(|m| m.name.as_str()).collect();
        assert!(names.contains(&"vampire"), "{names:?}");
        assert!(!names.contains(&"hover"));
        assert_eq!(c.errors.len(), 2, "{:?}", c.errors);
        // The race's mutator with an unknown hook fits no match.
        let moon = c.mutators.iter().find(|m| m.name == "moon").unwrap();
        assert!(!moon.fits(Mode::Fps) && !moon.fits(Mode::Team) && !moon.fits(Mode::Ctf));
    }
}
