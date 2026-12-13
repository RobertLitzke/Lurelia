//! A cup: a run of events on the worlds a `library/cups/` file lists, points
//! for each place, and the table between them. Any game can be played as
//! one. The kart race runs a cup of courses, and the arena a cup of matches
//! with the same bots in every one.
//!
//! Each event is its own world, so the cup goes from one world to the next
//! in the run's `launch::Chosen`. The game scores the event when it is over,
//! and Enter on its results hands the cup back (`Activity::take_next_cup`)
//! for main.rs to load the next world with. After the last event come the
//! final table and the trophy.
//!
//! A rotation is the same list with no points: Enter goes on to the next
//! world, and after the last one back to the first, for as long as the
//! player keeps playing.
//!
//! Entrant 0 is always the player. A race numbers the rest by kart, and
//! rival `i` is the same colour in the same kart every race (game.rs
//! `start_race`). A match knows its fighters by name, and the cup keeps the
//! names (`entrants`) so a bot is the same entrant from map to map.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The class an arena cup's trophy is kept under: its rounds set how well
/// the bots play, so there is only the one.
pub const ARENA_CLASS: &str = "Cup";

/// Points for each place, first to eighth.
const POINTS: [u32; 8] = [10, 8, 6, 5, 4, 3, 2, 1];

/// One event of a cup: where, and what is played there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stop {
    /// The world's folder name.
    pub world: String,
    /// Its name as the cup shows it.
    pub title: String,
    /// The game played there, by `library/games/` name; None takes the
    /// world's own first.
    pub game: Option<String>,
    /// How well the bots play this one, by launch difficulty name; None
    /// keeps the run's.
    pub skill: Option<String>,
    /// Kills or captures that win a match here; None takes the game's.
    pub target: Option<u32>,
    /// A match's clock in minutes; None takes the map's.
    pub minutes: Option<u32>,
    /// How many bots fight here; None keeps the run's. The same names come
    /// back each time, the first so many of the roster.
    pub bots: Option<u32>,
}

impl Stop {
    /// A stop on this world with nothing of its own: a race course.
    pub fn at(world: &str, title: &str) -> Stop {
        Stop {
            world: world.to_string(),
            title: title.to_string(),
            ..Stop::default()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cup {
    /// The cup's name in `library/cups/`, which its trophies are kept under.
    pub name: String,
    /// "CHALK CUP".
    pub title: String,
    /// The events, in the order they are played.
    pub stops: Vec<Stop>,
    /// Which of them is being played now.
    pub at: usize,
    /// Points so far, by entrant: 0 the player, then the rest.
    pub points: Vec<u32>,
    /// Each event played so far: the entrants in the order they placed.
    pub results: Vec<Vec<usize>>,
    /// The entrants' names, where the game knows them by name (the arena).
    /// Empty for a race, which numbers its karts.
    pub entrants: Vec<String>,
    /// A rotation: no points, and it goes round for ever.
    pub rotation: bool,
}

impl Cup {
    /// A cup over these stops, from the first.
    pub fn of(name: &str, title: &str, stops: Vec<Stop>) -> Cup {
        Cup {
            name: name.to_string(),
            title: title.to_string(),
            stops,
            ..Cup::default()
        }
    }

    /// The same list played round and round, with no table.
    pub fn rotation(name: &str, title: &str, stops: Vec<Stop>) -> Cup {
        Cup {
            rotation: true,
            ..Cup::of(name, title, stops)
        }
    }

    /// The event being played.
    pub fn stop(&self) -> &Stop {
        &self.stops[self.at.min(self.stops.len().saturating_sub(1))]
    }

    /// The event after this one, if there is one: in a rotation there
    /// always is.
    pub fn upcoming(&self) -> Option<&Stop> {
        if self.rotation {
            self.stops.get((self.at + 1) % self.stops.len().max(1))
        } else {
            self.stops.get(self.at + 1)
        }
    }

    /// How many events there are.
    pub fn len(&self) -> usize {
        self.stops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stops.is_empty()
    }

    /// Event `at` scored.
    pub fn scored(&self) -> bool {
        self.results.len() > self.at
    }

    /// Score the event being played, once: `order` is the entrants in the
    /// order they placed. A rotation keeps no table, but still notes that
    /// the event is over.
    pub fn score(&mut self, order: &[usize]) {
        if self.scored() {
            return;
        }
        if self.rotation {
            self.results.resize(self.at + 1, Vec::new());
            return;
        }
        let n = order.iter().max().map_or(0, |m| m + 1);
        if self.points.len() < n {
            self.points.resize(n, 0);
        }
        for (place, &k) in order.iter().enumerate() {
            self.points[k] += POINTS.get(place).copied().unwrap_or(0);
        }
        self.results.push(order.to_vec());
    }

    /// Score the event by name: `order` is the names in the order they
    /// placed, with the player as "YOU". A name the cup has not seen joins
    /// it with no points so far.
    pub fn score_names(&mut self, order: &[String]) {
        if self.entrants.is_empty() {
            self.entrants.push("YOU".to_string());
        }
        let ids: Vec<usize> = order
            .iter()
            .map(|n| match self.entrants.iter().position(|e| e == n) {
                Some(i) => i,
                None => {
                    self.entrants.push(n.clone());
                    self.entrants.len() - 1
                }
            })
            .collect();
        self.score(&ids);
    }

    /// An entrant's name, where the cup knows it.
    pub fn name_of(&self, k: usize) -> Option<&str> {
        self.entrants.get(k).map(String::as_str)
    }

    /// The last event of the cup. A rotation has none.
    pub fn last(&self) -> bool {
        !self.rotation && self.at + 1 >= self.stops.len()
    }

    /// Every event played and scored: the final table is next.
    pub fn done(&self) -> bool {
        self.last() && self.scored()
    }

    /// The cup on its next event, after a scored one that was not the last.
    /// A rotation goes back to the start after its last.
    pub fn next(&self) -> Cup {
        let n = self.stops.len().max(1);
        let at = if self.rotation { (self.at + 1) % n } else { (self.at + 1).min(n - 1) };
        let mut c = Cup { at, ..self.clone() };
        if self.rotation && at == 0 {
            c.results.clear();
        }
        c
    }

    /// The entrants by points, most first; a tie goes to the better place in
    /// the latest event.
    pub fn table(&self) -> Vec<(usize, u32)> {
        let latest = |k: usize| self.results.last().and_then(|r| r.iter().position(|&j| j == k)).unwrap_or(usize::MAX);
        let mut t: Vec<(usize, u32)> = self.points.iter().copied().enumerate().collect();
        t.sort_by(|a, b| b.1.cmp(&a.1).then(latest(a.0).cmp(&latest(b.0))));
        t
    }

    /// The player's place in the table (1 for first) and points.
    pub fn standing(&self) -> (usize, u32) {
        self.standing_of(0)
    }

    /// Entrant `who`'s place in the table and points.
    pub fn standing_of(&self, who: usize) -> (usize, u32) {
        let t = self.table();
        t.iter().position(|(k, _)| *k == who).map_or((t.len().max(1), 0), |i| (i + 1, t[i].1))
    }

    /// The entrant nearest the player in the table, above them where there
    /// is one: whoever they are chasing, or else whoever is chasing them.
    /// With the gap in points.
    pub fn rival(&self) -> Option<(usize, i64)> {
        self.rival_of(0)
    }

    /// The same for entrant `who`.
    pub fn rival_of(&self, who: usize) -> Option<(usize, i64)> {
        if self.rotation || self.results.is_empty() {
            return None;
        }
        let t = self.table();
        let me = t.iter().position(|(k, _)| *k == who)?;
        let other = if me > 0 { me - 1 } else { 1 };
        let (k, p) = *t.get(other)?;
        Some((k, p as i64 - t[me].1 as i64))
    }
}

// ---- the cups in the library ----

/// Which way of playing a cup is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Way {
    #[default]
    Race,
    Arena,
}

/// One event of an arena cup, as the file writes it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoundDef {
    pub world: String,
    #[serde(default)]
    pub game: Option<String>,
    #[serde(default)]
    pub skill: Option<String>,
    #[serde(default)]
    pub target: Option<u32>,
    #[serde(default)]
    pub minutes: Option<u32>,
    #[serde(default)]
    pub bots: Option<u32>,
}

/// A cup as `library/cups/<name>.json` writes it. A kart cup lists its
/// `courses` by world; an arena cup its `rounds`, each with the game played
/// there and how well the bots play it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CupDef {
    pub name: String,
    #[serde(default, rename = "version")]
    _version: Option<u32>,
    #[serde(default)]
    pub notes: Option<String>,
    pub title: String,
    /// Where its card stands among the cups, lowest first.
    pub order: u32,
    #[serde(default)]
    pub way: Way,
    /// World folder names, in the order they are raced. A name that is no
    /// race world yet is a course still to be built: shown, not raced.
    #[serde(default)]
    pub courses: Vec<String>,
    #[serde(default)]
    pub rounds: Vec<RoundDef>,
    /// How many bots fight every round of an arena cup: the same ones each
    /// time.
    #[serde(default)]
    pub bots: Option<u32>,
    /// Played round and round with no table.
    #[serde(default)]
    pub rotation: bool,
}

impl CupDef {
    /// The cup to play: an arena cup's rounds as stops, each with the cup's
    /// bots where the round does not say. A kart cup's stops are made from
    /// its built courses by the kart menu, which knows them.
    pub fn arena_cup(&self, title_of: impl Fn(&str) -> String) -> Cup {
        let stops = self
            .rounds
            .iter()
            .map(|r| Stop {
                world: r.world.clone(),
                title: title_of(&r.world),
                game: r.game.clone(),
                skill: r.skill.clone(),
                target: r.target,
                minutes: r.minutes,
                bots: r.bots.or(self.bots),
            })
            .collect();
        if self.rotation {
            Cup::rotation(&self.name, &self.title, stops)
        } else {
            Cup::of(&self.name, &self.title, stops)
        }
    }
}

/// Every cup in `library/cups/` under `root`, in order. A file that does not
/// read is reported and left out.
pub fn load_all(root: &Path) -> Vec<CupDef> {
    let dir = root.join("library").join("cups");
    let mut files: Vec<CupDef> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for p in rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")) {
            match std::fs::read_to_string(&p)
                .map_err(|e| e.to_string())
                .and_then(|t| serde_json::from_str::<CupDef>(&t).map_err(|e| e.to_string()))
            {
                Ok(f) => files.push(f),
                Err(e) => eprintln!("{}: {e}", p.display()),
            }
        }
    }
    files.sort_by(|a, b| a.order.cmp(&b.order).then(a.name.cmp(&b.name)));
    files
}

// ---- trophies ----

/// How a cup was finished: the player's place in the final table and
/// points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Finish {
    pub place: usize,
    pub points: u32,
}

/// The cups won, in `trophies.json` in the save folder: the best finish in
/// each cup at each class. A file of its own, so an older build saving the
/// records can't drop them. Kart and arena cups share it, by cup name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trophies {
    /// By cup name, then by class ("Easy", "Medium", "Hard"; an arena cup's
    /// is "Cup", since its rounds set their own).
    pub cups: BTreeMap<String, BTreeMap<String, Finish>>,
}

impl Trophies {
    fn path(save_dir: &Path) -> PathBuf {
        save_dir.join("trophies.json")
    }

    pub fn load(save_dir: &Path) -> Trophies {
        std::fs::read_to_string(Self::path(save_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, save_dir: &Path) {
        crate::race::records::write_json(&Self::path(save_dir), self, "trophies");
    }

    pub fn best(&self, cup: &str, class: &str) -> Option<Finish> {
        self.cups.get(cup).and_then(|c| c.get(class)).copied()
    }

    /// A cup finished: kept where it is a better place, or the same place on
    /// more points. Whether it was.
    pub fn note(&mut self, cup: &str, class: &str, f: Finish) -> bool {
        let slot = self
            .cups
            .entry(cup.to_string())
            .or_default()
            .entry(class.to_string())
            .or_insert(Finish { place: usize::MAX, points: 0 });
        let better = f.place < slot.place || (f.place == slot.place && f.points > slot.points);
        if better {
            *slot = f;
        }
        better
    }
}

/// What an activity asks the app to do about the series it is an event of
/// (`Activity::outcome`).
#[derive(Clone, Debug)]
pub enum Outcome {
    /// The series' last event is scored: its name and where the player
    /// finished, for the trophies.
    Trophy { cup: String, class: String, finish: Finish },
    /// The player asked for the next event on the results: the app loads
    /// that world with the cup as it now stands.
    Next(Cup),
    /// Enter on the final table: back to where the series was chosen.
    Leave,
    /// Enter on the results of a race run as a mission's event (race/run.rs):
    /// how it went, for the app to judge.
    Run(Box<crate::race::RunReport>),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cup() -> Cup {
        let stops = ["ribstrand", "vermilion", "peregrine"].map(|w| Stop::at(w, w)).to_vec();
        Cup::of("test", "TEST CUP", stops)
    }

    /// Points add up and are scored once an event; the cup is done once the
    /// last event is scored, and goes no further.
    #[test]
    fn a_cup_runs_its_events_and_scores_each_once() {
        let mut c = cup();
        c.score(&[2, 0, 1]);
        c.score(&[0, 1, 2]);
        assert_eq!(c.points, [8, 6, 10]);
        let mut c = c.next();
        assert_eq!((c.at, c.scored()), (1, false));
        c.score(&[0, 1, 2]);
        assert_eq!(c.table()[0], (0, 18));
        let mut c = c.next();
        assert!(c.last() && !c.done());
        c.score(&[1, 0, 2]);
        assert!(c.done());
        assert_eq!(c.standing(), (1, 26));
        assert_eq!(c.next().at, 2, "a finished cup stays on its last event");
    }

    /// Level on points, the better place in the latest event is ahead.
    #[test]
    fn a_tie_goes_to_the_latest_event() {
        let mut c = cup();
        c.score(&[0, 1]);
        let mut c = c.next();
        c.score(&[1, 0]);
        assert_eq!(c.points, [18, 18]);
        assert_eq!(c.table()[0].0, 1);
        assert_eq!(c.standing(), (2, 18));
    }

    /// A match scores by name: the same bot is the same entrant on every
    /// map, whatever order the fighters were dealt in.
    #[test]
    fn names_keep_their_entrant_from_map_to_map() {
        let mut c = cup();
        c.score_names(&["KILN".into(), "YOU".into(), "FLUX".into()]);
        let mut c = c.next();
        c.score_names(&["FLUX".into(), "KILN".into(), "YOU".into()]);
        assert_eq!(c.entrants, ["YOU", "KILN", "FLUX"]);
        assert_eq!(c.points, [8 + 6, 10 + 8, 6 + 10]);
        assert_eq!(c.name_of(c.table()[0].0), Some("KILN"));
        // Third on 14, chasing FLUX on 16.
        assert_eq!(c.rival(), Some((2, 2)));
    }

    /// A rotation goes round for ever and never ends in a table.
    #[test]
    fn a_rotation_goes_round() {
        let mut c = Cup::rotation("r", "R", cup().stops);
        for want in [1, 2, 0, 1] {
            c.score(&[0, 1]);
            assert!(!c.done() && c.points.is_empty());
            c = c.next();
            assert_eq!(c.at, want);
            assert!(!c.scored());
        }
        assert_eq!(c.upcoming().map(|s| s.world.as_str()), Some("peregrine"));
    }

    /// A better place, or more points at the same place, replaces a finish.
    #[test]
    fn a_trophy_is_kept_until_bettered() {
        let mut t = Trophies::default();
        assert!(t.note("chalk", "Easy", Finish { place: 2, points: 30 }));
        assert!(!t.note("chalk", "Easy", Finish { place: 3, points: 34 }));
        assert!(t.note("chalk", "Easy", Finish { place: 2, points: 31 }));
        assert!(t.note("chalk", "Easy", Finish { place: 1, points: 20 }));
        assert_eq!(t.best("chalk", "Easy"), Some(Finish { place: 1, points: 20 }));
        assert_eq!(t.best("chalk", "Hard"), None);
    }

    /// Every cup in the library reads, and an arena cup's rounds name
    /// worlds and games that exist.
    #[test]
    fn the_library_cups_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let cups = load_all(&root);
        assert!(cups.iter().any(|c| c.way == Way::Race), "no kart cups read");
        for c in cups.iter().filter(|c| c.way == Way::Arena) {
            assert!(!c.rounds.is_empty() && c.courses.is_empty(), "{}: an arena cup lists rounds, not courses", c.name);
            for r in &c.rounds {
                assert!(root.join("worlds").join(&r.world).join("world.json").exists(), "{}: no world {}", c.name, r.world);
                if let Some(g) = &r.game {
                    assert!(root.join("library").join("games").join(format!("{g}.json")).exists(), "{}: no game {g}", c.name);
                }
            }
        }
    }
}
