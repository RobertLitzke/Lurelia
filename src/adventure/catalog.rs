//! What the kart adventure draws on: `library/adventure/` (parts, rivals,
//! roadside scenes) and the card pools, which are the race's items.
//!
//! A part is a slot and a `Tune` (race/run.rs): shares laid over the
//! driver's perk and the kart. A rival is a grudge race's opponent or a
//! leg's showdown: a driver, a tune, and what the race is run under. A
//! roadside scene is a few lines and two or three choices, each a list of
//! effects from the fixed list in `Effect`.

use crate::race::Tune;
use serde::Deserialize;
use std::path::Path;

pub const SLOTS: [&str; 4] = ["engine", "tyres", "chassis", "rig"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rarity {
    #[default]
    Common,
    Rare,
    /// A faulty part: a penalty, sold for nothing and hard to be rid of.
    Fault,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    pub title: String,
    pub slot: String,
    pub about: String,
    #[serde(default)]
    pub rarity: Rarity,
    #[serde(default)]
    pub price: u32,
    #[serde(default)]
    pub tune: Tune,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RivalKind {
    #[default]
    Grudge,
    Showdown,
}

/// A grudge race's rival, or a leg's showdown.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rival {
    pub name: String,
    pub kind: RivalKind,
    /// The leg a showdown closes (1 to 3).
    #[serde(default)]
    pub leg: usize,
    /// "THE WALL".
    pub title: String,
    /// What the map's card says of them.
    pub about: String,
    /// The bot build at the wheel (`bot_armour`).
    pub driver: String,
    /// Shares on the rival's kart, on top of the leg's.
    #[serde(default)]
    pub tune: Tune,
    /// Shares on every other rival, and on the player (a showdown that
    /// takes the player's pickups away sets `pickup` 0 here).
    #[serde(default)]
    pub rivals: Option<Tune>,
    #[serde(default)]
    pub player: Option<Tune>,
    /// A showdown's courses, one drawn for the map.
    #[serde(default)]
    pub courses: Vec<String>,
    #[serde(default)]
    pub rivals_count: Option<u32>,
    #[serde(default)]
    pub laps: Option<u32>,
    #[serde(default)]
    pub cut: Option<usize>,
    #[serde(default)]
    pub hour: Option<String>,
    #[serde(default)]
    pub sky: Option<String>,
}

/// What a roadside choice does.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Purse { amount: i32 },
    Chassis { amount: i32 },
    /// A card into the deck: by name, or a random one of the rarity.
    Card {
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        rare: bool,
    },
    /// A random card out of the deck (not a fault), or every fault.
    RemoveCard,
    RemoveFaults,
    /// A random card upgraded.
    Upgrade,
    /// A part into the crate: by name, or a random one ("rare" for the
    /// better pool, "fault" for a bad one).
    Part {
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        rarity: Option<Rarity>,
    },
    /// The next race pays twice the purse.
    DoublePurse,
    /// The next race at night in fog.
    NightFog,
    /// A bet on the next race: win it for `stake` more purse, or lose
    /// `chassis` chassis.
    Bet { stake: u32, chassis: i32 },
    /// Into another kart, kept with every part.
    Kart,
    /// One list of effects or the other, on a coin weighted `p`.
    Chance {
        p: f32,
        then: Vec<Effect>,
        #[serde(rename = "else", default)]
        otherwise: Vec<Effect>,
    },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub label: String,
    pub about: String,
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Purse it costs; the line is dim when the purse is short.
    #[serde(default)]
    pub cost: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub name: String,
    pub title: String,
    pub text: String,
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    pub parts: Vec<Part>,
    pub rivals: Vec<Rival>,
    pub scenes: Vec<Scene>,
    pub errors: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File<T> {
    #[serde(default, rename = "notes")]
    _notes: Option<String>,
    #[serde(default, rename = "version")]
    _version: Option<u32>,
    items: Vec<T>,
}

fn read<T: for<'de> Deserialize<'de>>(dir: &Path, name: &str, errors: &mut Vec<String>) -> Vec<T> {
    let p = dir.join(name);
    match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<File<T>>(&t).map_err(|e| e.to_string())) {
        Ok(f) => f.items,
        Err(e) => {
            errors.push(format!("{}: {e}", p.display()));
            Vec::new()
        }
    }
}

impl Catalogue {
    pub fn load(root: &Path) -> Catalogue {
        let dir = root.join("library").join("adventure");
        let mut errors = Vec::new();
        let parts: Vec<Part> = read(&dir, "parts.json", &mut errors);
        let rivals: Vec<Rival> = read(&dir, "rivals.json", &mut errors);
        let scenes: Vec<Scene> = read(&dir, "roadside.json", &mut errors);
        for p in &parts {
            if !SLOTS.contains(&p.slot.as_str()) {
                errors.push(format!("part {}: no slot called {}", p.name, p.slot));
            }
        }
        for e in &errors {
            eprintln!("adventure: {e}");
        }
        Catalogue { parts, rivals, scenes, errors }
    }

    /// The catalogue the game reads, once.
    pub fn get() -> &'static Catalogue {
        static C: std::sync::OnceLock<Catalogue> = std::sync::OnceLock::new();
        C.get_or_init(|| Catalogue::load(&crate::library::data_root()))
    }

    pub fn part(&self, name: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.name == name)
    }

    pub fn rival(&self, name: &str) -> Option<&Rival> {
        self.rivals.iter().find(|r| r.name == name)
    }

    pub fn scene(&self, name: &str) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.name == name)
    }

    pub fn parts_of(&self, rarity: Rarity) -> Vec<&Part> {
        self.parts.iter().filter(|p| p.rarity == rarity).collect()
    }
}

// ---- cards ----

/// The cards a reward or the dealer offers, by how rare: the plain items,
/// then the stronger items and upgraded plain ones, then the strongest
/// upgraded.
pub const COMMON: [&str; 8] = ["gun", "rocket", "goo", "block", "disc", "boost", "shield", "repair"];
pub const UNCOMMON: [&str; 8] = ["overdrive", "well", "ripple", "rail", "gun+", "rocket+", "boost+", "shield+"];
pub const RARE: [&str; 8] = ["goo+", "block+", "disc+", "repair+", "overdrive+", "well+", "ripple+", "rail+"];

/// A card's price at the dealer.
pub fn card_price(name: &str) -> u32 {
    if RARE.contains(&name) {
        95
    } else if UNCOMMON.contains(&name) {
        65
    } else {
        40
    }
}

/// Each driver's deck at the start of a run, by bot build.
pub fn starting_deck(driver: &str) -> Vec<String> {
    let cards: &[&str] = match driver {
        "bot_armour" => &["gun", "rocket", "block", "block", "goo", "shield", "repair", "repair", "boost"],
        "bot_screen" => &["gun", "gun", "rocket", "rocket", "goo", "block", "disc", "boost", "shield", "repair", "well"],
        "bot_courier" => &["gun", "rocket", "goo", "boost", "boost", "shield", "repair", "rail", "rail"],
        "bot_hardsuit" => &["gun", "rocket", "goo", "block", "boost", "shield", "repair", "repair", "ripple"],
        _ => &["gun", "gun", "rocket", "goo", "disc", "boost", "boost", "shield", "repair"],
    };
    cards.iter().map(|s| s.to_string()).collect()
}

/// Parts a driver starts with fitted.
pub fn starting_parts(driver: &str) -> Vec<String> {
    match driver {
        "bot_armour" => vec!["ram_plate".to_string()],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_reads_and_every_name_it_uses_exists() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let c = Catalogue::load(root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert!(c.parts.len() >= 12, "too few parts to offer");
        for leg in 1..=3 {
            assert!(c.rivals.iter().any(|r| r.kind == RivalKind::Showdown && r.leg == leg), "no showdown for leg {leg}");
        }
        assert!(c.rivals.iter().any(|r| r.kind == RivalKind::Grudge));
        let drivers = crate::brain::avatar::drivers();
        for r in &c.rivals {
            assert!(drivers.iter().any(|d| d.0 == r.driver), "{}: no driver {}", r.name, r.driver);
            for w in &r.courses {
                assert!(root.join("worlds").join(w).join("world.json").exists(), "{}: no course {w}", r.name);
            }
        }
        for d in crate::launch::drivers() {
            for p in starting_parts(d.0) {
                assert!(c.part(&p).is_some(), "{} starts with {p}, which isn't a part", d.0);
            }
            for n in starting_deck(d.0) {
                assert!(crate::race::Card::named(&n).is_some(), "{n} isn't a card");
            }
        }
        for n in COMMON.iter().chain(&UNCOMMON).chain(&RARE) {
            assert!(crate::race::Card::named(n).is_some(), "{n} isn't a card");
        }
        fn names(e: &[Effect], c: &Catalogue) {
            for e in e {
                match e {
                    Effect::Part { name: Some(n), .. } => assert!(c.part(n).is_some(), "no part {n}"),
                    Effect::Card { name: Some(n), .. } => assert!(crate::race::Card::named(n).is_some(), "no card {n}"),
                    Effect::Chance { then, otherwise, .. } => {
                        names(then, c);
                        names(otherwise, c);
                    }
                    _ => {}
                }
            }
        }
        for s in &c.scenes {
            assert!(!s.choices.is_empty(), "{} offers no choice", s.name);
            for ch in &s.choices {
                names(&ch.effects, &c);
            }
        }
    }
}
