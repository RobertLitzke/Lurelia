//! GUN LADDER: a mutator (mutators.rs) that changes what wins.
//!
//! Everybody starts on the first rung with that rung's gun and nothing
//! else. A kill moves the killer up a rung, and their gun changes at once to
//! the next one, full. The last rung is the digger, and a kill with it
//! finishes the ladder and wins the match. Each fighter only ever holds
//! their rung's gun, so a kill is always made with it.
//!
//! - A death credited to nobody (your own blast, the void, the floor with
//!   nobody to blame) costs a rung, never below the first. A death to the
//!   environment after somebody's blow is theirs (the arena credits it), so
//!   it moves them up and costs the one who fell nothing.
//! - A teammate's kill does nothing; the ladder is for deathmatch only.
//! - No weapon or ammunition pads: the guns are the ladder's. Health,
//!   armour and power-ups stay. The rung's gun is topped up whenever it
//!   falls under `refill` of its most, so nobody is ever stuck.
//! - With a clock, the highest rung when it runs out wins, then the kills
//!   (round.rs `Goal::Ladder`).
//! - `tune` is laid over the match's weapon tuning (`crate::tune`): the
//!   digger hits harder here, or the last rung would stall.

use super::hud::Seen;
use super::mutators::{fighter_mut, Hook};
use super::round::{Goal, Round};
use super::Arena;
use crate::brain::Score;
use crate::juice::ArenaMoment;
use crate::player::Player;
use crate::world::fields::ShooterDef;
use lur_ui::hud::Hud;
use std::collections::BTreeMap;

pub const NAME: &str = "gun_ladder";

/// The ladder's own colour on the HUD.
const INK: [f32; 4] = [0.5, 1.0, 0.8, 0.95];

/// A ladder match, from the mutator's file.
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Params {
    /// The guns from the first rung to the last, by library name.
    pub rungs: Vec<String>,
    /// How long a match lasts when the run does not say, minutes.
    pub minutes: f32,
    /// The rung's gun is filled whenever it has under this share left.
    pub refill: f32,
    /// Weapon tuning for this mutator's matches, as a game's `weapon_tune`.
    pub tune: BTreeMap<String, serde_json::Value>,
}

impl Default for Params {
    fn default() -> Params {
        Params {
            rungs: ["rocket_launcher", "minigun", "scrap_gun", "arc_gun", "skipjack", "harpoon_gun", "sidearm", "digger"].map(String::from).to_vec(),
            minutes: 10.0,
            refill: 0.5,
            tune: BTreeMap::new(),
        }
    }
}

/// A step on the ladder, for the feed, the juice and the tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// `who` moved up to rung `to` (from 0).
    Up { who: usize, to: usize },
    /// `who` went down to rung `to`.
    Down { who: usize, to: usize },
    /// `who` made a kill on the last rung: the match is theirs.
    Topped { who: usize },
}

pub struct Ladder {
    pub p: Params,
    /// Each fighter's rung, from 0, by fighter (0 the player).
    pub rung: Vec<usize>,
    /// Who finished, waiting for the step's end to end the match.
    finished: Option<usize>,
    /// Every step of the match, with when.
    pub log: Vec<(f32, Step)>,
    /// The rungs' guns' names as the HUD says them.
    shown: Vec<String>,
    /// The rung each fighter was last armed for: a new one is handed over
    /// full.
    armed: Vec<Option<usize>>,
}

impl Ladder {
    pub fn new(p: Params) -> Ladder {
        Ladder { p, rung: Vec::new(), finished: None, log: Vec::new(), shown: Vec::new(), armed: Vec::new() }
    }

    fn last(&self) -> usize {
        self.p.rungs.len().saturating_sub(1)
    }

    fn rung_of(&self, who: usize) -> usize {
        self.rung.get(who).copied().unwrap_or(0)
    }

    /// The match's rule for a death: `who` died to `by`, `credited` if it
    /// counts as `by`'s kill.
    pub fn death(&mut self, who: usize, by: usize, credited: bool) -> Option<Step> {
        let n = who.max(by) + 1;
        if self.rung.len() < n {
            self.rung.resize(n, 0);
        }
        if self.finished.is_some() {
            return None;
        }
        if credited {
            if self.rung[by] >= self.last() {
                self.finished = Some(by);
                return Some(Step::Topped { who: by });
            }
            self.rung[by] += 1;
            return Some(Step::Up { who: by, to: self.rung[by] });
        }
        if who == by && self.rung[who] > 0 {
            self.rung[who] -= 1;
            return Some(Step::Down { who, to: self.rung[who] });
        }
        None
    }

    /// The gun's name on the HUD for rung `r`.
    fn shown(&self, r: usize) -> String {
        self.shown.get(r).cloned().unwrap_or_else(|| self.p.rungs.get(r).map_or(String::new(), |n| n.replace('_', " ").to_uppercase()))
    }

    /// Hand fighter `who` their rung's gun and nothing else, full when it
    /// is new to them (`fresh`), and kept full enough to fight with.
    fn arm(&self, a: &mut Arena, who: usize, fresh: bool) {
        let r = self.rung_of(who);
        let Some(gun) = self.p.rungs.get(r).cloned() else { return };
        let refill = self.p.refill.clamp(0.0, 1.0);
        let Some(f) = fighter_mut(a, who) else { return };
        if !f.alive() {
            return;
        }
        let mut held = None;
        for (i, g) in f.arsenal.guns.iter_mut().enumerate() {
            g.have = g.def.name == gun;
            if !g.have {
                continue;
            }
            held = Some(i);
            if !g.unlimited() && (fresh || (g.ammo as f32) < g.def.ammo_max as f32 * refill) {
                g.ammo = g.def.ammo_max;
                if g.def.mag > 0 && (fresh || g.loaded == 0) {
                    g.loaded = g.def.mag.min(g.ammo);
                    g.reload = 0.0;
                }
            }
        }
        if let Some(i) = held {
            f.arsenal.held = i;
        }
    }

    /// What a step says: the feed's line, and the juice.
    fn heard(&self, a: &mut Arena, s: Step) {
        let of = self.p.rungs.len() as u32;
        let ink = |a: &Arena, who: usize| if who == 0 { [0.5, 1.0, 0.8] } else { a.bots.get(who - 1).map_or([1.0; 3], |b| b.tint) };
        match s {
            Step::Up { who, to } => {
                let gun = self.shown(to);
                a.say(format!("{} UP TO {}", a.name_of(who), gun));
                let last = to >= self.last();
                if who == 0 || last {
                    let name = a.name_of(who);
                    let ink = ink(a, who);
                    a.feats.tell(ArenaMoment::Ladder { name, gun, rung: to as u32 + 1, of, mine: who == 0, down: false, ink });
                }
            }
            Step::Down { who, to } => {
                let gun = self.shown(to);
                a.say(format!("{} DOWN TO {}", a.name_of(who), gun));
                if who == 0 {
                    let name = a.name_of(who);
                    a.feats.tell(ArenaMoment::Ladder { name, gun, rung: to as u32 + 1, of, mine: true, down: true, ink: ink(a, 0) });
                }
            }
            Step::Topped { who } => a.say(format!("{} FINISHED THE LADDER", a.name_of(who))),
        }
    }

    /// The board's rungs, from 1.
    fn post(&self, a: &mut Arena) {
        for who in 0..=a.bots.len() {
            let r = self.rung_of(who) as u32 + 1;
            let topped = self.finished == Some(who);
            if let Some(s) = a.score_of(who) {
                s.rung = r;
                s.topped = topped;
            }
        }
    }
}

impl Hook for Ladder {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &'static str {
        NAME
    }

    /// The ladder's guns and no pads that hand guns out.
    fn shape(&self, def: &mut ShooterDef) {
        def.weapons = self.p.rungs.clone();
        def.give_all = false;
        def.pickups.retain(|p| !matches!(p.kind.as_str(), "weapon" | "ammo"));
        for (k, v) in &self.p.tune {
            def.weapon_tune.insert(k.clone(), v.clone());
        }
    }

    /// No kill target; a clock if there is one.
    fn round(&self, def: &ShooterDef, r: &mut Round) {
        let secs = if def.time_s > 0.0 { def.time_s } else { (self.p.minutes * 60.0).max(0.0) };
        *r = Round::playing(Goal::Ladder, 0, secs);
    }

    fn reset(&mut self) {
        self.rung.clear();
        self.finished = None;
        self.log.clear();
        self.armed.clear();
    }

    /// Before anybody fires: everybody holds their rung's gun, full.
    fn plan(&mut self, a: &mut Arena, _player: &Player, _dt: f32) {
        self.rung.resize(a.bots.len() + 1, 0);
        self.armed.resize(a.bots.len() + 1, None);
        if self.shown.is_empty() {
            self.shown = self.p.rungs.iter().map(|n| a.me.arsenal.guns.iter().find(|g| &g.def.name == n).map_or_else(|| n.replace('_', " ").to_uppercase(), |g| g.def.display.clone())).collect();
        }
        for who in 0..=a.bots.len() {
            let alive = fighter_mut(a, who).is_some_and(|f| f.alive());
            let fresh = alive && self.armed[who] != Some(self.rung_of(who));
            self.arm(a, who, fresh);
            if alive {
                self.armed[who] = Some(self.rung_of(who));
            } else {
                // Back from the dead, the gun is handed over again.
                self.armed[who] = None;
            }
        }
    }

    fn killed(&mut self, a: &mut Arena, who: usize, by: usize, credited: bool) {
        if a.round.frozen() {
            return;
        }
        if let Some(s) = self.death(who, by, credited) {
            self.log.push((a.now, s));
            self.heard(a, s);
        }
        self.post(a);
    }

    /// A kill on the last rung ends the match once the step's deaths are in.
    fn after_deaths(&mut self, a: &mut Arena, _store: &crate::world::store::Store, _player: &Player, _dt: f32) {
        self.post(a);
        if self.finished.is_some() && !a.round.frozen() {
            let (scores, sides) = (a.scores(), a.sides());
            a.round.end_now([0, 0], &scores, &sides);
        }
    }

    fn points(&self, s: &Score) -> Option<u32> {
        Some(s.rung)
    }

    /// Top middle: the clock, the player's rung and gun with the next, and
    /// who leads the ladder.
    fn hud_standing(&self, v: &Seen, hud: &mut Hud, w: f32, _h: f32, s: f32) {
        let a = v.sh;
        let cx = (w * 0.5).floor();
        let mut y = (8.0 * s).floor();
        if let Some(left) = a.round.left() {
            let clock = format!("{}:{:02}", (left / 60.0) as u32, (left % 60.0) as u32);
            let big = s * 1.8;
            let wc = Hud::text_width(&clock, big);
            hud.label(cx - wc * 0.5 + s, y + s, big, [0.0, 0.0, 0.0, 0.5], &clock);
            hud.label(cx - wc * 0.5, y, big, [1.0, 0.97, 0.94, 0.9], &clock);
            // Closer than the relic's lines sit: two rows have to end above
            // the banner lane, which the digger warning uses.
            y += 17.0 * s;
        }
        let of = self.p.rungs.len();
        let me = 0;
        let mine = self.rung_of(me);
        let line = format!("RUNG {} OF {}   {}", mine + 1, of, self.shown(mine));
        let size = s * 1.3;
        let wl = Hud::text_width(&line, size);
        hud.label(cx - wl * 0.5 + s, y + s, size, [0.0, 0.0, 0.0, 0.5], &line);
        hud.label(cx - wl * 0.5, y, size, INK, &line);
        y += 13.0 * s;
        // The next gun and the leader share one row, side by side.
        let next = if mine >= self.last() { "A KILL WINS IT".to_string() } else { format!("NEXT  {}", self.shown(mine + 1)) };
        let wn = Hud::text_width(&next, s);
        let lead = (0..=a.bots.len()).max_by_key(|&w| (self.rung_of(w), std::cmp::Reverse(w)));
        let lead = lead.map(|l| {
            let text = if l == me { format!("YOU LEAD   RUNG {}", self.rung_of(l) + 1) } else { format!("LEADER {}   RUNG {}", a.name_of(l), self.rung_of(l) + 1) };
            let ink = if self.rung_of(l) >= self.last() { [1.0, 0.45, 0.35, 0.95] } else { [1.0, 0.86, 0.6, 0.9] };
            (text, ink)
        });
        let gap = 16.0 * s;
        let wt = lead.as_ref().map_or(0.0, |(t, _)| Hud::text_width(t, s) + gap);
        let x = cx - (wn + wt) * 0.5;
        hud.label(x, y, s, [1.0, 0.96, 0.9, 0.85], &next);
        if let Some((text, ink)) = lead {
            hud.label(x + wn + gap, y, s, ink, &text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ladder(n: usize) -> Ladder {
        let mut l = Ladder::new(Params { rungs: (0..n).map(|i| format!("gun{i}")).collect(), ..Params::default() });
        l.rung = vec![0; 4];
        l
    }

    #[test]
    fn a_kill_climbs_a_rung_and_one_on_the_last_wins() {
        let mut l = ladder(3);
        assert_eq!(l.death(2, 1, true), Some(Step::Up { who: 1, to: 1 }));
        assert_eq!(l.death(2, 1, true), Some(Step::Up { who: 1, to: 2 }));
        // The victim lost nothing to being killed.
        assert_eq!(l.rung[2], 0);
        assert_eq!(l.death(3, 1, true), Some(Step::Topped { who: 1 }));
        // Nothing moves once it is won.
        assert_eq!(l.death(1, 2, true), None);
        assert_eq!(l.rung, vec![0, 2, 0, 0]);
    }

    #[test]
    fn your_own_death_costs_a_rung_but_never_below_the_first() {
        let mut l = ladder(5);
        l.death(2, 1, true);
        l.death(2, 1, true);
        assert_eq!(l.death(1, 1, false), Some(Step::Down { who: 1, to: 1 }));
        assert_eq!(l.death(1, 1, false), Some(Step::Down { who: 1, to: 0 }));
        assert_eq!(l.death(1, 1, false), None);
        // A teammate's kill does nothing either way.
        l.death(3, 2, true);
        assert_eq!(l.death(3, 2, false), None);
        assert_eq!(l.rung, vec![0, 0, 1, 0]);
    }

    #[test]
    fn the_params_name_the_rungs_end_on_the_digger_and_refuse_a_typo() {
        let p = Params::default();
        assert_eq!(p.rungs.last().map(String::as_str), Some("digger"));
        assert!(serde_json::from_value::<Params>(serde_json::json!({"rung": []})).is_err());
        let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../library/mutators/gun_ladder.json")).unwrap()).unwrap();
        let p: Params = serde_json::from_value(file["hooks"][NAME].clone()).unwrap();
        assert_eq!(p.rungs.last().map(String::as_str), Some("digger"));
    }

    /// The match: the board puts whoever finished first, then the rungs.
    #[test]
    fn a_ladder_match_is_won_by_the_top_and_then_the_rungs() {
        let mut def = super::super::tests::with_bots();
        def.time_s = 60.0;
        def.mutators = vec![crate::world::fields::MutatorOn { name: NAME.into(), title: "Gun ladder".into(), hooks: vec![(NAME.into(), serde_json::json!({}))] }];
        let rules = super::super::rules::for_def(&def);
        let r = rules.round(&def);
        assert_eq!(r.goal(), Goal::Ladder);
        assert_eq!(r.target(), None);
        let row = |rung: u32, kills: u32, topped: bool| Score { rung, kills, topped, ..Default::default() };
        let names = |o: Vec<String>| o;
        let board = vec![("YOU".to_string(), row(4, 9, false)), ("RIG".to_string(), row(11, 3, true)), ("SLAG".to_string(), row(11, 12, false))];
        let mut r = rules.round(&def);
        r.end_now([0, 0], &board, &[None, None, None]);
        assert_eq!(names(r.order().unwrap()), vec!["RIG", "SLAG", "YOU"]);
        // On the clock: the highest rung, then the kills.
        let board = vec![("YOU".to_string(), row(6, 9, false)), ("RIG".to_string(), row(6, 3, false)), ("SLAG".to_string(), row(5, 12, false))];
        let mut r = rules.round(&def);
        r.tick(61.0, [0, 0], &board, &[None, None, None]);
        assert_eq!(names(r.order().unwrap()), vec!["YOU", "RIG", "SLAG"]);
    }
}
