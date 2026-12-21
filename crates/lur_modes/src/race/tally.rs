//! What each kart did in a race, counted for tuning the rivals, the karts and
//! the items from headless runs (`tools/kart_brains/run.py` reads the
//! `STATS` lines `Race::stats_lines` prints with the results): what it
//! picked up and used, what its hits did, the boosts it took from the course,
//! and where it ran wide or stalled.
//!
//! Also the overrides those runs tune with, so a round needs no build:
//! `KART_RULES=file.json` is laid over the race's `ItemRules`, and its
//! `"odds"` (`{"gun": [lead, last], ...}`) over `Item::odds`.

use super::arms::Item;
use std::collections::HashMap;
use std::sync::OnceLock;

/// How far off the racing line a kart must be, metres, and for how long,
/// seconds, to be counted running wide; and how long a stall must last.
const WIDE_M: f32 = 12.0;
const WIDE_S: f32 = 2.0;
const STALL_S: f32 = 2.0;

/// One kart's counts. The arrays are by `Item::ALL`'s order.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Tally {
    /// Who drove it (drivers.rs).
    pub driver: &'static str,
    pub picked: [u32; 12],
    pub used: [u32; 12],
    /// Hits it landed with each item, and how many of those spun a kart.
    pub hits: [u32; 12],
    pub spins: [u32; 12],
    /// Damage it did with each (hull points, summed), and speed
    /// it took off karts, m/s.
    pub dmg: [f32; 12],
    pub slow: [f32; 12],
    /// What each use gained it on the karts near it (`Gain`), metres
    /// summed, and how many uses were measured.
    /// After the twelve items, the ram dash's three uses (`DASH_RAM`,
    /// `DASH_LUNGE`, `DASH_DODGE`).
    pub gain: [f32; 15],
    pub gain_n: [u32; 15],
    /// Ram dashes tried, by use as `gain`'s last three.
    pub dash_tries: [u32; 3],
    /// Hits its shield or overdrive turned.
    pub turned: u32,
    /// Hull points its ram dashes took off karts they landed on, and its
    /// mending dashes.
    pub dash_dmg: f32,
    pub mends: u32,
    /// Karts it wrecked, and times it was wrecked.
    pub wrecks: u32,
    pub wrecked: u32,
    /// Hits it took, and spins.
    pub taken: u32,
    pub spun: u32,
    /// Spins by overdrive and by a ram dash's shove landed.
    pub rams: u32,
    pub dashes: u32,
    pub pads: u32,
    /// Drift boosts fired, and their tiers added up.
    pub drifts: u32,
    pub drift_tiers: f32,
    /// Seconds in a slipstream's push, on a rail, off the road, and
    /// chasing a leader who got away (`Brain::chase`).
    pub draft_s: f32,
    pub chase_s: f32,
    pub rail_s: f32,
    pub off_s: f32,
    pub put_back: u32,
    /// Each put-back: where round the lap, and why ("lost" out of bounds,
    /// "flood", "nowhere" getting no further, "under" a loop it missed,
    /// "stuck" past backing out).
    pub backs: Vec<(f32, &'static str)>,
    /// Stretches run wide of the line (where round the lap, seconds, the
    /// most metres off) and stalls (where, seconds).
    pub wide: Vec<(f32, f32, f32)>,
    pub stalls: Vec<(f32, f32)>,
    /// For the results (board.rs): each lap's time, the top speed (m/s),
    /// the longest drift and the longest time in the air (seconds), slams
    /// it gave and took, seconds in the lead, hull it lost, and its place
    /// at the start (from 1; 0 until the start).
    pub lap_times: Vec<f32>,
    pub top_speed: f32,
    pub long_drift: f32,
    pub big_air: f32,
    pub slams_given: u32,
    pub slams_taken: u32,
    pub lead_s: f32,
    pub hull_lost: f32,
    pub grid: usize,
    /// Times a hit on the bounty kart paid it (BOUNTY ON THE LEADER).
    pub bounties: u32,
    #[serde(skip)]
    pub(super) drift_now: f32,
    #[serde(skip)]
    pub(super) air_now: f32,
    #[serde(skip)]
    pub(super) lap_from: f32,
    #[serde(skip)]
    pub(super) laps_done: u32,
    #[serde(skip)]
    pub(super) hull_was: f32,
    /// For the board: items used with a gun's burst counted once, hits
    /// landed with a burst counted once a kart it struck, and the karts the
    /// burst under way has struck (a bit each). `used` and `hits` count
    /// every round, for the tuning runs.
    #[serde(skip)]
    pub(super) presses: u32,
    #[serde(skip)]
    pub(super) landed: u32,
    #[serde(skip)]
    pub(super) burst_struck: u64,
    #[serde(skip)]
    wide_now: Option<(f32, f32, f32)>,
    #[serde(skip)]
    stall_now: Option<(f32, f32)>,
}

impl Tally {
    /// One step at `s` round the lap, `off_line` metres from where its line
    /// would have it, `slow` seconds without getting on.
    pub fn watch(&mut self, s: f32, off_line: f32, slow: f32, dt: f32) {
        if off_line > WIDE_M {
            let w = self.wide_now.get_or_insert((s, 0.0, 0.0));
            w.1 += dt;
            w.2 = w.2.max(off_line);
        } else if let Some(w) = self.wide_now.take() {
            if w.1 >= WIDE_S {
                self.wide.push(w);
            }
        }
        if slow > 0.5 {
            let st = self.stall_now.get_or_insert((s, 0.0));
            st.1 += dt;
        } else if let Some(st) = self.stall_now.take() {
            if st.1 >= STALL_S {
                self.stalls.push(st);
            }
        }
    }

    /// Items used, all kinds together, and hits landed, as the board shows
    /// them: a gun's burst is one use, and one hit on each kart it struck.
    /// A gun fires 45 rounds a burst, so counting rounds gave one gun
    /// pickup 45 uses and 20-odd hits.
    pub fn items_used(&self) -> u32 {
        self.presses
    }

    pub fn hits_landed(&self) -> u32 {
        self.landed
    }

    /// A use of an item: `burst` when it starts a new burst of a held item
    /// or is any other item's press.
    pub(super) fn pressed(&mut self, burst: bool) {
        if burst {
            self.presses += 1;
            self.burst_struck = 0;
        }
    }

    /// A hit on kart `who` landed with an item, `held` if a held item's
    /// round: a burst counts once a kart.
    pub(super) fn struck(&mut self, who: usize, held: bool) {
        let bit = 1u64 << (who % 64);
        if !held || self.burst_struck & bit == 0 {
            self.landed += 1;
        }
        if held {
            self.burst_struck |= bit;
        }
    }

    /// The best lap, and which (from 1).
    pub fn best_lap(&self) -> Option<(f32, usize)> {
        self.lap_times.iter().enumerate().map(|(i, t)| (*t, i + 1)).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The stretches still open at the end, closed.
    pub fn close(&mut self) {
        self.watch(0.0, 0.0, 0.0, 0.0);
    }
}

/// Seconds after a use that what it gained is measured, and how near a
/// kart must be then, metres, to count in the pack it is measured against.
pub const GAIN_S: f32 = 8.0;
pub const PACK_M: f32 = 60.0;

/// A use being measured: how far kart `k` had come, and the karts near it,
/// when it used `item`. Its gain is how much further it went than they did
/// on average in the next `GAIN_S`: an attack shows as their loss, a boost
/// as its own gain, a shield as the loss it didn't take. Every item is
/// measured the same way, so their numbers compare.
pub struct Gain {
    pub item: usize,
    pub k: usize,
    pub t0: f32,
    pub mine: f32,
    pub pack: Vec<(usize, f32)>,
}

/// The ram dash's uses, as indexes into `Tally::dash_tries`: into a kart
/// alongside, forward for speed, out of a rocket's way.
pub const DASH_RAM: usize = 0;
pub const DASH_LUNGE: usize = 1;
pub const DASH_DODGE: usize = 2;

pub fn ix(item: Item) -> usize {
    Item::ALL.iter().position(|&i| i == item).unwrap_or(0)
}

/// The tuning file `KART_RULES` names, read once.
fn tuning() -> &'static Option<serde_json::Value> {
    static T: OnceLock<Option<serde_json::Value>> = OnceLock::new();
    T.get_or_init(|| {
        let path = lur_base::knob::KART_RULES.get()?;
        let text = std::fs::read_to_string(&path).map_err(|e| eprintln!("KART_RULES {path}: {e}")).ok()?;
        serde_json::from_str(&text).map_err(|e| eprintln!("KART_RULES {path}: {e}")).ok()
    })
}

/// `rules` with `KART_RULES`' numbers laid over them.
pub fn rules(rules: super::ItemRules) -> super::ItemRules {
    let Some(serde_json::Value::Object(over)) = tuning() else { return rules };
    let Ok(serde_json::Value::Object(mut base)) = serde_json::to_value(&rules) else { return rules };
    for (k, v) in over {
        if k != "odds" {
            base.insert(k.clone(), v.clone());
        }
    }
    serde_json::from_value(serde_json::Value::Object(base)).unwrap_or_else(|e| {
        eprintln!("KART_RULES: {e}");
        rules
    })
}

/// `KART_RULES`' odds for an item, by its lower-case name, if it gives them.
pub fn odds(item: Item) -> Option<(f32, f32)> {
    static O: OnceLock<HashMap<String, (f32, f32)>> = OnceLock::new();
    let o = O.get_or_init(|| {
        let Some(serde_json::Value::Object(t)) = tuning() else { return HashMap::new() };
        t.get("odds").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default()
    });
    o.get(item.key()).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gun's burst of rounds is one use on the board, and one hit on each
    /// kart it struck; a rocket is one of each a time.
    #[test]
    fn a_burst_counts_once_on_the_board() {
        let mut t = Tally::default();
        t.pressed(true);
        for _ in 0..44 {
            t.pressed(false);
        }
        for who in [3, 3, 3, 5, 3, 5] {
            t.struck(who, true);
        }
        assert_eq!((t.items_used(), t.hits_landed()), (1, 2));
        // The next burst counts its karts afresh.
        t.pressed(true);
        t.struck(3, true);
        assert_eq!((t.items_used(), t.hits_landed()), (2, 3));
        // Rockets, each its own.
        t.pressed(true);
        t.struck(3, false);
        t.pressed(true);
        t.struck(3, false);
        assert_eq!((t.items_used(), t.hits_landed()), (4, 5));
    }
}
