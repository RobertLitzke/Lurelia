//! Past runs: every finished run (won, out of chassis, lost at the last
//! showdown or abandoned) written to `runs/` in the save folder, one file a
//! run, for PAST RUNS to list and redraw.

use super::map::Map;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One node the run went through.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeLog {
    pub row: usize,
    pub node: usize,
    pub kind: String,
    /// The course's world folder and its name, for a raced node.
    pub course: Option<String>,
    pub title: String,
    pub conditions: Vec<String>,
    pub place: Option<usize>,
    pub field: Option<usize>,
    pub time: Option<f32>,
    pub best_lap: Option<f32>,
    pub wrecked: u32,
    pub restarts: u32,
    /// Each objective's line and whether it was met.
    pub objectives: Vec<(String, bool)>,
    pub chassis: [i32; 2],
    pub purse: [u32; 2],
    /// What was offered after it, and what was taken.
    pub offered: Vec<String>,
    pub took: Vec<String>,
    /// A line of what happened at a stop.
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Final {
    pub kart: String,
    pub parts: Vec<String>,
    pub fitted: Vec<String>,
    pub deck: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunLog {
    pub version: u32,
    pub seed: u32,
    /// Unix seconds it began.
    pub started: u64,
    pub minutes: f32,
    pub driver: String,
    pub class: String,
    /// "won", "wrecked", "lost" or "abandoned".
    pub end: String,
    /// The last row reached (0 the first).
    pub rows: usize,
    pub chassis: i32,
    pub purse: u32,
    pub map: Map,
    pub path: Vec<NodeLog>,
    #[serde(rename = "final")]
    pub last: Final,
}

pub fn dir(save_dir: &Path) -> PathBuf {
    save_dir.join("runs")
}

impl RunLog {
    /// Write it as `runs/<started>-<seed>.json`. The name sorts by date.
    pub fn write(&self, save_dir: &Path) -> Option<PathBuf> {
        let d = dir(save_dir);
        let _ = std::fs::create_dir_all(&d);
        let p = d.join(format!("{}-{:08x}.json", self.started, self.seed));
        write_json(&p, self).then_some(p)
    }
}

/// Write `value` to `path` through a file beside it, so a crash halfway
/// leaves the old one. Whether it was written.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> bool {
    let Ok(t) = serde_json::to_string_pretty(value) else { return false };
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = path.with_extension("tmp");
    match std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, path)) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            false
        }
    }
}

/// Every past run, newest first. A file that won't read is passed over.
pub fn all(save_dir: &Path) -> Vec<RunLog> {
    let mut out: Vec<RunLog> = std::fs::read_dir(dir(save_dir))
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "json"))
                .filter_map(|p| std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<RunLog>(&t).ok()))
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| b.started.cmp(&a.started));
    out
}

/// The totals line over past runs: how many, how many won, won by each
/// driver, and the parts and cards most often in won runs' builds.
pub struct Totals {
    pub runs: usize,
    pub won: usize,
    pub by_driver: Vec<(String, usize, usize)>,
    pub top_parts: Vec<(String, usize)>,
    pub top_cards: Vec<(String, usize)>,
}

pub fn totals(logs: &[RunLog]) -> Totals {
    use std::collections::BTreeMap;
    let mut by: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut parts: BTreeMap<String, usize> = BTreeMap::new();
    let mut cards: BTreeMap<String, usize> = BTreeMap::new();
    for l in logs {
        let e = by.entry(l.driver.clone()).or_default();
        e.0 += 1;
        if l.end == "won" {
            e.1 += 1;
            for p in &l.last.fitted {
                *parts.entry(p.clone()).or_default() += 1;
            }
            let mut seen: Vec<&String> = Vec::new();
            for c in &l.last.deck {
                if !seen.contains(&c) {
                    *cards.entry(c.clone()).or_default() += 1;
                    seen.push(c);
                }
            }
        }
    }
    let top = |m: BTreeMap<String, usize>| {
        let mut v: Vec<(String, usize)> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(3);
        v
    };
    Totals {
        runs: logs.len(),
        won: logs.iter().filter(|l| l.end == "won").count(),
        by_driver: by.into_iter().map(|(d, (n, w))| (d, n, w)).collect(),
        top_parts: top(parts),
        top_cards: top(cards),
    }
}
