//! Missions (notes/MISSIONS.md): objectives, the summary of an event they
//! are judged on, and the open board a mission tree can be drawn onto.
//!
//! Games don't know about missions. Each fills a `Summary` of what happened
//! in an event (the kart race fills it from its tally as it goes, and again
//! at the finish), and an objective reads it. An objective is a kind from
//! the fixed list here with its params, so a library file names a kind and
//! a new kind is a function.
//!
//! The kart adventure and the kart challenges judge races with these; an
//! arena challenge is judged on its series' final table (`Objective::Place`
//! on the place it finished); the camera's photo tasks stand on a `Board`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What an event came to, in terms any game can fill. A field a game has
/// nothing for stays at its default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Summary {
    /// Place, from 1; 0 while unknown.
    pub place: usize,
    /// How many took part.
    pub field: usize,
    /// Whether the player saw the finish.
    pub finished: bool,
    /// The race time and the best lap, seconds.
    pub time: Option<f32>,
    pub best_lap: Option<f32>,
    /// Seconds ahead of the next home, for a winner (none for anyone else).
    pub margin: Option<f32>,
    /// Items picked up and used.
    pub picked: u32,
    pub used: u32,
    /// Hits landed, by item key (`gun`, `rocket`...), and in all.
    pub hits: BTreeMap<String, u32>,
    /// Spins and shoves landed with the ram dash and overdrive.
    pub rams: u32,
    /// Drift boosts fired.
    pub drifts: u32,
    /// Times the kart was wrecked.
    pub wrecked: u32,
    /// Seconds off the road.
    pub off_s: f32,
}

impl Summary {
    /// Hits landed with `item`, or with anything.
    pub fn hits_with(&self, item: Option<&str>) -> u32 {
        match item {
            Some(i) => self.hits.get(i).copied().unwrap_or(0),
            None => self.hits.values().sum(),
        }
    }
}

/// One thing to do in an event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Objective {
    /// Finish at this place or better.
    Place { at_most: usize },
    /// A lap under this many seconds.
    LapUnder { secs: f32 },
    /// Finish having used no item.
    NoItems,
    /// Land this many hits, with one item or with any.
    Hits {
        #[serde(default)]
        item: Option<String>,
        count: u32,
    },
    /// Land this many rams (the ram dash, or overdrive's shove).
    Rams { count: u32 },
    /// Fire this many drift boosts.
    Drifts { count: u32 },
    /// Pick up this many items.
    Pickups { count: u32 },
    /// Finish without being wrecked.
    NoWrecks,
    /// Win by this many seconds.
    Margin { secs: f32 },
    /// Finish with less than this many seconds off the road.
    Clean { secs: f32 },
}

/// How an objective stands: met, still open, or out of reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Met,
    Open,
    Lost,
}

impl Objective {
    /// The line the menus and the HUD show for it.
    pub fn line(&self) -> String {
        match self {
            Objective::Place { at_most: 1 } => "WIN THE RACE".to_string(),
            Objective::Place { at_most } => format!("FINISH {} OR BETTER", ordinal(*at_most)),
            Objective::LapUnder { secs } => format!("A LAP UNDER {}", clock(*secs)),
            Objective::NoItems => "USE NO ITEMS".to_string(),
            Objective::Hits { item: Some(i), count: 1 } => format!("HIT A KART WITH A {}", item_title(i)),
            Objective::Hits { item: Some(i), count } => format!("LAND {count} {} HITS", item_title(i)),
            Objective::Hits { item: None, count } => format!("LAND {count} HITS"),
            Objective::Rams { count } => format!("RAM {count} KARTS"),
            Objective::Drifts { count } => format!("FIRE {count} DRIFT BOOSTS"),
            Objective::Pickups { count } => format!("PICK UP {count} ITEMS"),
            Objective::NoWrecks => "DON'T GET WRECKED".to_string(),
            Objective::Margin { secs } => format!("WIN BY {secs:.0} SECONDS"),
            Objective::Clean { secs } => format!("UNDER {secs:.0} S OFF THE ROAD"),
        }
    }

    /// A count toward it, where it is one: (so far, needed).
    pub fn count(&self, s: &Summary) -> Option<(u32, u32)> {
        match self {
            Objective::Hits { item, count } => Some((s.hits_with(item.as_deref()), *count)),
            Objective::Rams { count } => Some((s.rams, *count)),
            Objective::Drifts { count } => Some((s.drifts, *count)),
            Objective::Pickups { count } => Some((s.picked, *count)),
            _ => None,
        }
    }

    /// How it stands on `s`. `over` says the event is over, so whatever is
    /// still open is lost; while it runs, only what can't come back is.
    pub fn standing(&self, s: &Summary, over: bool) -> Standing {
        use Standing::*;
        let end = |ok: bool| if ok { Met } else { Lost };
        let open_or = |ok: bool| match (ok, over) {
            (true, _) => Met,
            (false, true) => Lost,
            (false, false) => Open,
        };
        match self {
            Objective::Place { at_most } => match (s.finished || over, s.place) {
                (true, p) => end(p >= 1 && p <= *at_most),
                (false, _) => Open,
            },
            Objective::LapUnder { secs } => open_or(s.best_lap.is_some_and(|l| l < *secs)),
            // These hold until they are broken, and are met at the finish.
            Objective::NoItems if s.used > 0 => Lost,
            Objective::NoWrecks if s.wrecked > 0 => Lost,
            Objective::Clean { secs } if s.off_s >= *secs => Lost,
            Objective::NoItems | Objective::NoWrecks | Objective::Clean { .. } => {
                if over || s.finished {
                    end(s.finished)
                } else {
                    Open
                }
            }
            Objective::Margin { secs } => match (s.finished || over, s.margin) {
                (true, m) => end(s.place == 1 && m.is_some_and(|m| m >= *secs)),
                (false, _) => Open,
            },
            o => {
                let (have, need) = o.count(s).unwrap_or((0, 1));
                open_or(have >= need)
            }
        }
    }

    /// Whether it was met, once the event is over.
    pub fn judge(&self, s: &Summary) -> bool {
        self.standing(s, true) == Standing::Met
    }

    /// How much harder it makes an event, for generating to a target.
    pub fn cost(&self) -> i32 {
        match self {
            Objective::Place { at_most } => (4 - *at_most as i32).max(0),
            Objective::LapUnder { .. } => 2,
            Objective::NoItems => 2,
            Objective::Hits { count, .. } => 1 + (*count as i32 - 1).min(2),
            Objective::Rams { count } => 1 + (*count as i32 - 1).min(2),
            Objective::Drifts { count } => (*count as i32 / 4).max(1),
            Objective::Pickups { count } => (*count as i32 / 5).max(1),
            Objective::NoWrecks => 1,
            Objective::Margin { secs } => 2 + (*secs / 3.0) as i32,
            Objective::Clean { .. } => 1,
        }
    }
}

/// A mission: what to do, in order or not. Where it is played (its setup)
/// is the game's to say, since only the game knows what a world or a course
/// is; the kart adventure and the challenge ladders carry their own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub blurb: String,
    pub objectives: Vec<Objective>,
    /// Each objective opens only when the one before it is met.
    #[serde(default)]
    pub ordered: bool,
}

impl Mission {
    /// The objectives met by one event, on top of `done` (those met
    /// before). An ordered mission meets at most the first open one... and
    /// the ones after it that the same event also meets, in order.
    pub fn meet(&self, done: &[bool], s: &Summary) -> Vec<bool> {
        let mut out: Vec<bool> = (0..self.objectives.len()).map(|i| done.get(i).copied().unwrap_or(false)).collect();
        for (i, o) in self.objectives.iter().enumerate() {
            if out[i] {
                continue;
            }
            let met = o.judge(s);
            if met {
                out[i] = true;
            } else if self.ordered {
                break;
            }
        }
        out
    }

    /// Every objective met.
    pub fn complete(&self, done: &[bool]) -> bool {
        !self.objectives.is_empty() && (0..self.objectives.len()).all(|i| done.get(i).copied().unwrap_or(false))
    }
}

/// Choose from `choices` (each with its cost) to come as near `target` as
/// possible without going over, taking each at most once, in the order
/// `roll` shuffles them into. The generators use it to pile conditions on
/// an event as a tree goes deeper.
pub fn by_cost<T: Clone>(target: i32, choices: &[(T, i32)], mut roll: impl FnMut() -> u32) -> Vec<T> {
    let mut order: Vec<usize> = (0..choices.len()).collect();
    for k in (1..order.len()).rev() {
        let j = roll() as usize % (k + 1);
        order.swap(k, j);
    }
    let mut left = target;
    let mut out = Vec::new();
    for i in order {
        let (c, cost) = &choices[i];
        if *cost <= left {
            left -= cost;
            out.push(c.clone());
        }
    }
    out
}

// ---- the open board ----

/// What a board is filled from: a generator of missions by number, from a
/// seed, so every player of a world draws the same ones.
pub trait Source {
    type M: Clone;
    fn make(&self, seed: u32, n: u32) -> Self::M;
    fn id(m: &Self::M) -> u32;
}

/// Most missions pinned at once.
pub const PINS: usize = 5;

/// An open board: a few missions on offer, of which the player pins up to
/// `PINS`. Any finished one is taken off and the board drawn up again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Board<M> {
    pub offered: Vec<M>,
    /// The ids of the pinned ones.
    pub pinned: Vec<u32>,
    /// The number of the next one to draw.
    pub next: u32,
}

impl<M> Default for Board<M> {
    fn default() -> Board<M> {
        Board { offered: Vec::new(), pinned: Vec::new(), next: 0 }
    }
}

impl<M: Clone> Board<M> {
    /// Draw until `size` are on offer, pinning new ones while there is room
    /// and nothing has been pinned by hand yet... so a fresh board works
    /// before anyone opens it.
    pub fn fill<S: Source<M = M>>(&mut self, src: &S, seed: u32, size: usize) {
        while self.offered.len() < size {
            let m = src.make(seed, self.next);
            self.next += 1;
            self.offered.push(m);
        }
        self.pinned.retain(|id| self.offered.iter().any(|m| S::id(m) == *id));
    }

    /// Pin the first offered ones when nothing is pinned (a board from an
    /// older save, or a fresh one).
    pub fn pin_some<S: Source<M = M>>(&mut self) {
        if self.pinned.is_empty() {
            self.pinned = self.offered.iter().take(PINS).map(S::id).collect();
        }
    }

    pub fn is_pinned<S: Source<M = M>>(&self, m: &M) -> bool {
        self.pinned.contains(&S::id(m))
    }

    /// Pin or unpin offered mission `i`; false if the board is full.
    pub fn toggle<S: Source<M = M>>(&mut self, i: usize) -> bool {
        let Some(id) = self.offered.get(i).map(S::id) else { return false };
        if let Some(k) = self.pinned.iter().position(|p| *p == id) {
            self.pinned.remove(k);
            true
        } else if self.pinned.len() < PINS {
            self.pinned.push(id);
            true
        } else {
            false
        }
    }

    /// Take offered mission `i` off the board (it is done).
    pub fn take<S: Source<M = M>>(&mut self, i: usize) -> Option<M> {
        if i >= self.offered.len() {
            return None;
        }
        let m = self.offered.remove(i);
        let id = S::id(&m);
        self.pinned.retain(|p| *p != id);
        Some(m)
    }
}

// ---- words ----

pub fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (1, 11) | (2, 12) | (3, 13) => "TH",
        (1, _) => "ST",
        (2, _) => "ND",
        (3, _) => "RD",
        _ => "TH",
    };
    format!("{n}{suffix}")
}

pub fn clock(secs: f32) -> String {
    let m = (secs / 60.0).floor() as u32;
    let s = secs - m as f32 * 60.0;
    if m > 0 {
        format!("{m}:{s:04.1}")
    } else {
        format!("{s:.1} S")
    }
}

fn item_title(key: &str) -> String {
    key.replace('_', " ").to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn race(place: usize, used: u32) -> Summary {
        Summary { place, field: 6, finished: true, used, time: Some(140.0), best_lap: Some(45.0), ..Summary::default() }
    }

    #[test]
    fn a_place_is_met_at_or_above_it() {
        let o = Objective::Place { at_most: 3 };
        assert!(o.judge(&race(3, 0)));
        assert!(!o.judge(&race(4, 0)));
        assert_eq!(o.standing(&Summary { place: 2, ..Summary::default() }, false), Standing::Open);
    }

    #[test]
    fn a_rule_to_keep_is_lost_the_moment_it_breaks() {
        let o = Objective::NoItems;
        let running = Summary { used: 1, ..Summary::default() };
        assert_eq!(o.standing(&running, false), Standing::Lost);
        assert_eq!(o.standing(&Summary::default(), false), Standing::Open);
        assert!(o.judge(&race(5, 0)));
    }

    #[test]
    fn counts_are_met_as_soon_as_they_are_reached() {
        let o = Objective::Hits { item: Some("rocket".into()), count: 2 };
        let mut s = Summary::default();
        s.hits.insert("rocket".into(), 1);
        assert_eq!(o.standing(&s, false), Standing::Open);
        s.hits.insert("rocket".into(), 2);
        assert_eq!(o.standing(&s, false), Standing::Met);
        assert_eq!(o.count(&s), Some((2, 2)));
    }

    #[test]
    fn an_ordered_mission_stops_at_its_first_open_objective() {
        let m = Mission {
            id: "t".into(),
            title: "T".into(),
            blurb: String::new(),
            objectives: vec![Objective::Place { at_most: 1 }, Objective::NoItems],
            ordered: true,
        };
        assert_eq!(m.meet(&[], &race(2, 0)), [false, false]);
        assert_eq!(m.meet(&[], &race(1, 3)), [true, false]);
        let done = m.meet(&[true, false], &race(4, 0));
        assert!(m.complete(&done));
    }

    #[test]
    fn objectives_read_from_files_by_kind() {
        let o: Vec<Objective> = serde_json::from_str(r#"[{"kind":"place","at_most":2},{"kind":"hits","item":"rocket","count":1},{"kind":"no_items"}]"#).unwrap();
        assert_eq!(o[1].line(), "HIT A KART WITH A ROCKET");
        assert!(serde_json::from_str::<Objective>(r#"{"kind":"fly"}"#).is_err());
    }

    #[test]
    fn by_cost_never_goes_over_its_target() {
        let choices = [("a", 1), ("b", 2), ("c", 3), ("d", 5)];
        let mut seed = 7u32;
        for target in 0..8 {
            let got = by_cost(target, &choices, || {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                seed >> 8
            });
            let total: i32 = got.iter().map(|g| choices.iter().find(|c| c.0 == *g).unwrap().1).sum();
            assert!(total <= target);
        }
    }

    struct Count;
    impl Source for Count {
        type M = (u32, String);
        fn make(&self, _seed: u32, n: u32) -> (u32, String) {
            (n, format!("m{n}"))
        }
        fn id(m: &(u32, String)) -> u32 {
            m.0
        }
    }

    #[test]
    fn a_board_draws_up_pins_and_takes() {
        let mut b: Board<(u32, String)> = Board::default();
        b.fill(&Count, 1, 8);
        b.pin_some::<Count>();
        assert_eq!(b.pinned, [0, 1, 2, 3, 4]);
        assert!(!b.toggle::<Count>(6), "a sixth pin is refused");
        assert!(b.toggle::<Count>(0));
        assert!(b.toggle::<Count>(6));
        b.take::<Count>(6);
        assert!(!b.pinned.contains(&6));
        b.fill(&Count, 1, 8);
        assert_eq!(b.offered.len(), 8);
        assert_eq!(b.next, 9);
    }
}
