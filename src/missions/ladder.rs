//! The challenge ladders: `library/missions/kart.json` and `arena.json`.
//!
//! A challenge is one of three kinds. A `race` is one race with
//! conditions and objectives, judged by the race itself (race/run.rs) and
//! written to `missions/progress.json` in the save folder when every
//! objective is met. A `cup` is one of the kart cups at a class, met when
//! trophies.json holds a finish at the place asked or better. An `arena`
//! challenge is an arena cup written into the challenge, with mutators on
//! its first round, met the same way from trophies.json. So the cups are
//! reused as they are, and a challenge of several rounds is a cup.
//!
//! A challenge opens when every one it `needs` is met; one that needs
//! nothing is open from the start. The ladders are short lists, so they
//! are shown in order with the locked ones dim.

use crate::cup::{CupDef, Trophies};
use crate::mission::Objective;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ladder {
    Kart,
    Arena,
}

impl Ladder {
    fn file(self) -> &'static str {
        match self {
            Ladder::Kart => "kart.json",
            Ladder::Arena => "arena.json",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Task {
    Race {
        course: String,
        #[serde(default)]
        objectives: Vec<Objective>,
        #[serde(default)]
        class: Option<String>,
        #[serde(default)]
        kart: Option<String>,
        #[serde(default)]
        driver: Option<String>,
        #[serde(default)]
        rivals: Option<u32>,
        #[serde(default)]
        laps: Option<u32>,
        /// A clock preset's name (NIGHT, DUSK...).
        #[serde(default)]
        hour: Option<String>,
        #[serde(default)]
        sky: Option<String>,
        #[serde(default)]
        season: Option<String>,
        #[serde(default)]
        mirror: bool,
        /// Item boxes give only these cards, shuffled (race/run.rs).
        #[serde(default)]
        deck: Vec<String>,
    },
    Cup {
        cup: String,
        class: String,
        #[serde(default = "first")]
        place: usize,
    },
    Arena {
        cup: CupDef,
        #[serde(default)]
        mutators: Vec<String>,
        #[serde(default = "first")]
        place: usize,
    },
}

fn first() -> usize {
    1
}

/// (No `deny_unknown_fields` here: serde can't have it with `flatten`;
/// `Task` refuses what neither knows.)
#[derive(Clone, Debug, Deserialize)]
pub struct Challenge {
    pub id: String,
    pub title: String,
    pub blurb: String,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(flatten)]
    pub task: Task,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default, rename = "notes")]
    _notes: Option<String>,
    #[serde(default, rename = "version")]
    _version: Option<u32>,
    items: Vec<Challenge>,
}

pub fn load(root: &Path, ladder: Ladder) -> Result<Vec<Challenge>, String> {
    let p = root.join("library").join("missions").join(ladder.file());
    let t = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str::<File>(&t).map(|f| f.items).map_err(|e| format!("{}: {e}", p.display()))
}

/// The ladder the game reads, once; a file that won't read is reported and
/// read as empty.
pub fn get(ladder: Ladder) -> &'static [Challenge] {
    static K: std::sync::OnceLock<Vec<Challenge>> = std::sync::OnceLock::new();
    static A: std::sync::OnceLock<Vec<Challenge>> = std::sync::OnceLock::new();
    let cell = match ladder {
        Ladder::Kart => &K,
        Ladder::Arena => &A,
    };
    cell.get_or_init(|| {
        load(&crate::library::data_root(), ladder).unwrap_or_else(|e| {
            eprintln!("missions: {e}");
            Vec::new()
        })
    })
}

/// The race challenges met, by id: the time it was first met (Unix seconds).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub met: BTreeMap<String, u64>,
}

impl Progress {
    fn path(save_dir: &Path) -> PathBuf {
        save_dir.join("missions").join("progress.json")
    }

    pub fn load(save_dir: &Path) -> Progress {
        std::fs::read_to_string(Progress::path(save_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn note(&mut self, id: &str, save_dir: &Path) {
        if !self.met.contains_key(id) {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            self.met.insert(id.to_string(), now);
            crate::adventure::log::write_json(&Progress::path(save_dir), self);
        }
    }
}

impl Challenge {
    /// Met: from the progress file for a race, from the trophies for a cup.
    pub fn met(&self, p: &Progress, t: &Trophies) -> bool {
        match &self.task {
            Task::Race { .. } => p.met.contains_key(&self.id),
            Task::Cup { cup, class, place } => t.best(cup, class).is_some_and(|f| f.place <= *place),
            Task::Arena { cup, place, .. } => t.best(&cup.name, "Cup").is_some_and(|f| f.place <= *place),
        }
    }

    /// Open: everything it needs is met.
    pub fn open(&self, all: &[Challenge], p: &Progress, t: &Trophies) -> bool {
        self.needs.iter().all(|n| all.iter().find(|c| &c.id == n).is_some_and(|c| c.met(p, t)))
    }

    /// What it asks, a line each.
    pub fn lines(&self) -> Vec<String> {
        match &self.task {
            Task::Race { course, objectives, hour, sky, mirror, .. } => {
                let mut v: Vec<String> = Vec::new();
                let mut on = vec![crate::adventure::course_title(course)];
                on.extend(hour.iter().cloned());
                on.extend(sky.iter().map(|s| s.to_uppercase()));
                if *mirror {
                    on.push("MIRRORED".into());
                }
                v.push(on.join(", "));
                v.extend(objectives.iter().map(|o| o.line()));
                v
            }
            Task::Cup { cup, class, place } => {
                let title = crate::racemenu::cups().iter().find(|c| &c.name == cup).map_or_else(|| cup.to_uppercase(), |c| c.title.clone());
                vec![format!("{title} AT {}", class.to_uppercase()), format!("FINISH {} OR BETTER", crate::mission::ordinal(*place))]
            }
            Task::Arena { cup, mutators, place } => {
                let mut v: Vec<String> = cup.rounds.iter().map(|r| format!("{} {}", crate::menu::world_title(&r.world), r.game.as_deref().unwrap_or("").to_uppercase())).collect();
                if !mutators.is_empty() {
                    v.push(format!("MUTATORS: {}", mutators.iter().map(|m| m.replace('_', " ").to_uppercase()).collect::<Vec<_>>().join(", ")));
                }
                v.push(if *place == 1 { "WIN IT".into() } else { format!("FINISH {} OR BETTER", crate::mission::ordinal(*place)) });
                v
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ladders_read_and_name_only_what_exists() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for l in [Ladder::Kart, Ladder::Arena] {
            let all = load(root, l).unwrap();
            assert!(all.len() >= 5, "{l:?}: a short ladder");
            assert!(all.iter().any(|c| c.needs.is_empty()), "{l:?}: nothing open at the start");
            for c in &all {
                for n in &c.needs {
                    assert!(all.iter().any(|d| &d.id == n), "{}: needs {n}, which isn't in the ladder", c.id);
                }
                assert_eq!(all.iter().filter(|d| d.id == c.id).count(), 1, "{} twice", c.id);
                match &c.task {
                    Task::Race { course, deck, .. } => {
                        assert!(root.join("worlds").join(course).join("world.json").exists(), "{}: no course {course}", c.id);
                        for d in deck {
                            assert!(crate::race::Card::named(d).is_some(), "{}: no card {d}", c.id);
                        }
                    }
                    Task::Cup { cup, .. } => assert!(root.join("library/cups").join(format!("{cup}.json")).exists(), "{}: no cup {cup}", c.id),
                    Task::Arena { cup, mutators, .. } => {
                        for r in &cup.rounds {
                            assert!(root.join("worlds").join(&r.world).join("world.json").exists(), "{}: no map {}", c.id, r.world);
                        }
                        for m in mutators {
                            assert!(root.join("library/mutators").join(format!("{m}.json")).exists(), "{}: no mutator {m}", c.id);
                        }
                    }
                }
            }
        }
    }
}
