//! The player's best times on each course, kept in `records.json` in the
//! save folder: the best lap, and the best
//! race for each number of laps, with the kart each was set in. The race's
//! course cards show them.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// One time and the kart it was set in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Time {
    pub secs: f32,
    pub kart: String,
}

/// The bests on one course.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Best {
    pub lap: Option<Time>,
    /// By the number of laps, as text so the file reads plainly.
    pub race: BTreeMap<String, Time>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Records {
    /// By world name.
    pub courses: BTreeMap<String, Best>,
}

/// What a finished race beat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beaten {
    pub race: bool,
    pub lap: bool,
}

impl Records {
    fn path(save_dir: &Path) -> PathBuf {
        save_dir.join("records.json")
    }

    /// The records in `save_dir`; none where the file is missing or unreadable.
    pub fn load(save_dir: &Path) -> Records {
        std::fs::read_to_string(Self::path(save_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, save_dir: &Path) {
        let path = Self::path(save_dir);
        let Ok(t) = serde_json::to_string_pretty(self) else { return };
        let _ = std::fs::create_dir_all(save_dir);
        let tmp = path.with_extension("tmp");
        if let Err(e) = std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, &path)) {
            eprintln!("records: {e}");
        }
    }

    pub fn best(&self, world: &str) -> Option<&Best> {
        self.courses.get(world)
    }

    /// A race finished on `world`: `laps` laps in `race` seconds, the best of
    /// them `lap`, in `kart`. Keeps whichever it beat.
    pub fn note(&mut self, world: &str, laps: u32, race: f32, lap: Option<f32>, kart: &str) -> Beaten {
        let b = self.courses.entry(world.to_string()).or_default();
        let mut out = Beaten::default();
        let t = |secs: f32| Time { secs, kart: kart.to_string() };
        let slot = b.race.entry(laps.to_string());
        match slot {
            std::collections::btree_map::Entry::Occupied(mut o) => {
                if race < o.get().secs {
                    o.insert(t(race));
                    out.race = true;
                }
            }
            std::collections::btree_map::Entry::Vacant(v) => {
                v.insert(t(race));
                out.race = true;
            }
        }
        if let Some(l) = lap {
            if b.lap.as_ref().is_none_or(|o| l < o.secs) {
                b.lap = Some(t(l));
                out.lap = true;
            }
        }
        out
    }
}

/// Write `value` as JSON to `path`, beside it first and moved over it, so a
/// crash halfway leaves the old file.
pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T, what: &str) {
    let Ok(t) = serde_json::to_string_pretty(value) else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("tmp");
    if let Err(e) = std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, path)) {
        eprintln!("{what}: {e}");
    }
}

pub use crate::cup::{Finish, Trophies};

/// What a race's records, ghost and trophy are kept under: the course by
/// its world's name, and the class a cup is raced at.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saved {
    pub world: String,
    pub class: String,
}

impl super::Race {
    /// Keep this race's records under `world`, and a cup's trophy under
    /// `class`. A race never told goes by "", as a test's does.
    pub fn save_as(&mut self, world: &str, class: &str) {
        self.saved = Saved { world: world.to_string(), class: class.to_string() };
    }

    /// Write what this step finished to the save folder `root`: a finish
    /// goes to the records the course cards read, and a trial's new best
    /// lap is its ghost, kept by course and kart.
    pub(super) fn keep_records(&mut self, root: &Path) {
        // A race under a cup's changing sky (sky.rs) is not the course's
        // race: its times would stand against races in one weather. Its
        // finish is still taken, so it is told only once.
        // Nor is one under race mutators.
        let changing = self.sky.is_some() || self.mutated();
        if let Some((laps, race, lap, kart)) = self.result().filter(|_| !changing) {
            let mut recs = Records::load(root);
            let beaten = recs.note(&self.saved.world, laps, race, lap, &kart);
            recs.save(root);
            self.beat(beaten);
        }
        if let Some(g) = self.take_ghost() {
            g.save(root, &self.saved.world, self.kart());
        }
    }
}

/// Seconds between the samples of a ghost lap.
pub const GHOST_DT: f32 = 0.1;

/// The best time-trial lap on one course in one kart, with the kart's path
/// through it for the ghost: `saves/ghosts/<world>-<kart>.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ghost {
    pub lap: f32,
    /// Seconds into the lap at each sector line.
    pub splits: Vec<f32>,
    /// The kart every `GHOST_DT` seconds through the lap: position, then its
    /// rotation as a quaternion (x, y, z, w).
    pub path: Vec<[f32; 7]>,
    /// The best whole trial, all its laps, where one was finished.
    pub total: Option<f32>,
}

impl Ghost {
    fn path_of(save_dir: &Path, world: &str, kart: &str) -> PathBuf {
        save_dir.join("ghosts").join(format!("{world}-{kart}.json"))
    }

    pub fn load(save_dir: &Path, world: &str, kart: &str) -> Option<Ghost> {
        std::fs::read_to_string(Self::path_of(save_dir, world, kart))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .filter(|g: &Ghost| g.lap > 0.0)
    }

    pub fn save(&self, save_dir: &Path, world: &str, kart: &str) {
        write_json(&Self::path_of(save_dir, world, kart), self, "ghost");
    }

    /// Where the ghost is `t` seconds into its lap, between the two samples
    /// either side; None past its end.
    pub fn at(&self, t: f32) -> Option<(glam::Vec3, glam::Quat)> {
        if t < 0.0 || self.path.is_empty() {
            return None;
        }
        let f = t / GHOST_DT;
        let i = f.floor() as usize;
        let a = self.path.get(i)?;
        let b = self.path.get(i + 1).unwrap_or(a);
        let k = f - i as f32;
        let pos = |p: &[f32; 7]| glam::Vec3::new(p[0], p[1], p[2]);
        let rot = |p: &[f32; 7]| glam::Quat::from_xyzw(p[3], p[4], p[5], p[6]);
        Some((pos(a).lerp(pos(b), k), rot(a).slerp(rot(b), k)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ghost runs between its samples and stops at its end.
    #[test]
    fn a_ghost_is_found_between_samples() {
        let q = [0.0, 0.0, 0.0, 1.0];
        let g = Ghost {
            lap: 0.2,
            path: vec![
                [0.0, 0.0, 0.0, q[0], q[1], q[2], q[3]],
                [10.0, 0.0, 0.0, q[0], q[1], q[2], q[3]],
                [20.0, 0.0, 0.0, q[0], q[1], q[2], q[3]],
            ],
            ..Ghost::default()
        };
        let (p, _) = g.at(0.05).unwrap();
        assert!((p.x - 5.0).abs() < 1e-4);
        assert!(g.at(0.5).is_none());
    }

    /// Only a quicker time replaces one, and the file reads back as written.
    #[test]
    fn a_record_is_kept_until_beaten() {
        let mut r = Records::default();
        assert_eq!(r.note("peregrine", 3, 160.0, Some(52.0), "kart"), Beaten { race: true, lap: true });
        assert_eq!(r.note("peregrine", 3, 165.0, Some(51.0), "kart_heavy"), Beaten { race: false, lap: true });
        assert_eq!(r.note("peregrine", 1, 60.0, Some(55.0), "kart"), Beaten { race: true, lap: false });
        let b = r.best("peregrine").unwrap();
        assert_eq!(b.race["3"].secs, 160.0);
        assert_eq!(b.lap.as_ref().unwrap().kart, "kart_heavy");
        let dir = std::env::temp_dir().join(format!("lurelia_records_{}", std::process::id()));
        r.save(&dir);
        assert_eq!(Records::load(&dir), r);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
