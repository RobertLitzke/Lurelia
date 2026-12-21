//! The juggernaut: a mutator (mutators.rs) that makes whoever is ahead
//! easier to hit. It never makes them tougher: health, armour, damage and
//! pace are left alone. What changes is size.
//!
//! A fighter's size follows their lead over the lowest score on the board,
//! one `step` bigger for each point of it, up to `cap` times their own
//! height. The score is kills; in capture the flag a capture counts as
//! `capture_points` kills; under THE RELIC it is relic points, `relic_points`
//! of them to a step. Because it follows the score it lasts through death:
//! a leader comes back from a respawn as big as they went down. In a team
//! game each fighter grows by their own score, not their side's.
//!
//! What grows (`Fighter::size`) is what can be hit and what is drawn: the
//! body's hit volume and with it the head (the top of the volume), the
//! model, the gun in its hands, a relic or a flag on its back. The body that
//! moves and collides keeps its own size, and so does the eye: a grown
//! fighter goes through every door and under every ceiling it did before,
//! and fires from where it always did.
//!
//! The juggernaut is the biggest fighter on the board, while somebody is
//! bigger than anybody else. Becoming it is a banner; growing a step is a
//! callout (`ArenaMoment::Juggernaut`); the final board marks their row.

use super::mutators::Hook;
use super::round::Goal;
use super::{teams, Arena};
use crate::brain::Score;
use crate::juice::ArenaMoment;
use crate::player::Player;
use crate::world::store::Store;

pub const NAME: &str = "juggernaut";

/// What the juggernaut is played with, from the mutator's file.
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Params {
    /// How much bigger each point of lead makes a fighter, a share of
    /// their own height.
    pub step: f32,
    /// The most a fighter grows to, times their own height.
    pub cap: f32,
    /// Relic points to one step, under THE RELIC.
    pub relic_points: f32,
    /// What a capture is worth in kills, in capture the flag.
    pub capture_points: f32,
    /// How fast a fighter grows or shrinks to the size the score says,
    /// in heights a second: a step lands over a fifth of a second rather
    /// than in one frame.
    pub grow_per_s: f32,
}

impl Default for Params {
    fn default() -> Params {
        Params {
            step: 0.08,
            cap: 1.8,
            relic_points: 25.0,
            capture_points: 3.0,
            grow_per_s: 0.4,
        }
    }
}

impl Params {
    /// The most steps there are: past this a lead grows nobody.
    pub fn most_steps(&self) -> u32 {
        if self.step <= 0.0 {
            return 0;
        }
        ((self.cap.max(1.0) - 1.0) / self.step - 1e-4).ceil().max(0.0) as u32
    }

    /// What a fighter's score counts for, in points of lead, under `goal`.
    pub fn worth(&self, goal: Goal, s: &Score) -> f32 {
        match goal {
            Goal::Relic => s.relic as f32 / self.relic_points.max(1.0),
            Goal::Captures => s.kills as f32 + s.caps as f32 * self.capture_points.max(0.0),
            Goal::Kills | Goal::TeamKills => s.kills as f32,
            Goal::Ladder => s.rung as f32,
        }
    }

    /// The steps each fighter has grown, from what each has (`worth`): the
    /// whole points of lead over the lowest, up to `most_steps`. None for a
    /// fighter out of the match, who neither grows nor counts as lowest.
    pub fn steps(&self, worth: &[Option<f32>]) -> Vec<u32> {
        let low = worth.iter().flatten().copied().fold(f32::INFINITY, f32::min);
        let most = self.most_steps();
        worth
            .iter()
            .map(|w| match w {
                Some(w) if low.is_finite() => ((w - low).max(0.0).floor() as u32).min(most),
                _ => 0,
            })
            .collect()
    }

    /// How big `steps` steps make a fighter.
    pub fn size(&self, steps: u32) -> f32 {
        (1.0 + self.step.max(0.0) * steps as f32).min(self.cap.max(1.0))
    }
}

/// Who the juggernaut is: the one fighter with the most steps, where one
/// has more than anybody else. On a tie for the most, `now` keeps it if it
/// is one of those tied; otherwise nobody has it.
pub fn juggernaut(steps: &[u32], now: Option<usize>) -> Option<usize> {
    let top = steps.iter().copied().max().unwrap_or(0);
    if top == 0 {
        return None;
    }
    let tied: Vec<usize> = (0..steps.len()).filter(|&i| steps[i] == top).collect();
    match tied.as_slice() {
        [one] => Some(*one),
        _ => now.filter(|n| tied.contains(n)),
    }
}

pub struct Juggernaut {
    pub p: Params,
    /// Who it is now.
    pub top: Option<usize>,
    /// The most steps each fighter has been told as having, so shrinking
    /// and growing back is not told twice.
    told: Vec<u32>,
    /// A new match: every size goes back to 1 at once, not over seconds.
    fresh: bool,
}

impl Juggernaut {
    pub fn new(p: Params) -> Juggernaut {
        Juggernaut { p, top: None, told: Vec::new(), fresh: true }
    }
}

/// A fighter's colour on the banner: their side's, or their own plates'.
fn ink(a: &Arena, who: usize) -> [f32; 3] {
    match a.team_of(who) {
        Some(t) => teams::tint(t, 0),
        None if who == 0 => [1.0, 0.55, 0.2],
        None => a.bots.get(who - 1).map_or([1.0, 0.4, 0.7], |b| b.tint),
    }
}

impl Hook for Juggernaut {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &'static str {
        NAME
    }

    fn reset(&mut self) {
        self.top = None;
        self.told.clear();
        self.fresh = true;
    }

    /// Every step: what the board says each fighter should be, and each
    /// fighter eased toward it. Then who the juggernaut is, and the news.
    fn after_deaths(&mut self, a: &mut Arena, _store: &Store, _player: &Player, dt: f32) {
        if a.round.frozen() {
            return;
        }
        let goal = a.round.goal();
        let n = a.bots.len() + 1;
        let worth: Vec<Option<f32>> = a.scores().iter().enumerate().map(|(i, (_, s))| (i > 0 || !a.bench).then(|| self.p.worth(goal, s))).collect();
        let steps = self.p.steps(&worth);
        let ease = (self.p.grow_per_s.max(0.01) * dt).max(0.0);
        let fresh = std::mem::take(&mut self.fresh);
        for (who, &k) in steps.iter().enumerate().take(n) {
            let want = self.p.size(k);
            let Some(f) = super::mutators::fighter_mut(a, who) else { continue };
            f.size = if fresh { want } else { f.size + (want - f.size).clamp(-ease, ease) };
        }
        self.told.resize(n, 0);
        let top = juggernaut(&steps, self.top);
        let mut news = None;
        if let Some(j) = top {
            let k = steps[j];
            if top != self.top {
                news = Some(false);
            } else if k > self.told[j] {
                news = Some(true);
            }
            self.told[j] = self.told[j].max(k);
            if let Some(grew) = news {
                let name = a.name_of(j);
                if !grew {
                    a.say(format!("{name} IS THE JUGGERNAUT"));
                }
                let m = ArenaMoment::Juggernaut {
                    name,
                    size: self.p.size(k),
                    grew,
                    mine: j == 0 && !a.bench,
                    ink: ink(a, j),
                };
                a.feats.tell(m);
            }
        }
        self.top = top;
        a.round.juggernaut = top;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{shot, Hitbox};
    use crate::world::fields::ShooterDef;
    use glam::Vec3;

    fn kills(k: &[u32]) -> Vec<Option<f32>> {
        let p = Params::default();
        k.iter().map(|&k| Some(p.worth(Goal::Kills, &Score { kills: k, ..Default::default() }))).collect()
    }

    #[test]
    fn size_follows_the_lead_over_the_lowest_up_to_the_cap() {
        let p = Params::default();
        // Level: nobody grows, and nobody is the juggernaut.
        let s = p.steps(&kills(&[4, 4, 4]));
        assert_eq!(s, vec![0, 0, 0]);
        assert_eq!(juggernaut(&s, None), None);
        // A point of lead per step, over the lowest on the board.
        let s = p.steps(&kills(&[7, 3, 2]));
        assert_eq!(s, vec![5, 1, 0]);
        assert!((p.size(5) - 1.4).abs() < 1e-5);
        assert_eq!(juggernaut(&s, None), Some(0));
        // The cap: ten steps reach 1.8, and a lead of thirty is no bigger.
        assert_eq!(p.most_steps(), 10);
        let s = p.steps(&kills(&[30, 0]));
        assert_eq!(s, vec![10, 0]);
        assert!((p.size(s[0]) - 1.8).abs() < 1e-5);
        assert!((p.size(99) - 1.8).abs() < 1e-5);
        // A fighter out of the match (the benched player) is not the lowest.
        let s = p.steps(&[None, Some(6.0), Some(2.0)]);
        assert_eq!(s, vec![0, 4, 0]);
    }

    #[test]
    fn a_tie_for_the_top_keeps_the_juggernaut_it_has_or_makes_none() {
        let p = Params::default();
        let s = p.steps(&kills(&[5, 5, 1]));
        assert_eq!(s, vec![4, 4, 0]);
        // Both are as big as each other; the one who got there first keeps
        // the name, and with nobody holding it nobody takes it.
        assert_eq!(juggernaut(&s, Some(1)), Some(1));
        assert_eq!(juggernaut(&s, Some(2)), None);
        assert_eq!(juggernaut(&s, None), None);
    }

    #[test]
    fn under_the_relic_size_comes_from_relic_points() {
        let p = Params::default();
        let relic = |r: u32, k: u32| Some(p.worth(Goal::Relic, &Score { relic: r, kills: k, ..Default::default() }));
        // Kills count for nothing under the relic; 25 relic points a step.
        let s = p.steps(&[relic(120, 0), relic(20, 9), relic(0, 2)]);
        assert_eq!(s, vec![4, 0, 0]);
        // In capture the flag a capture is three kills.
        let ctf = |k: u32, c: u32| Some(p.worth(Goal::Captures, &Score { kills: k, caps: c, ..Default::default() }));
        assert_eq!(p.steps(&[ctf(1, 2), ctf(2, 0)]), vec![5, 0]);
    }

    /// A match under the juggernaut on the two-bot floor, with bot 1 nine
    /// kills up, stepped `steps` times through the hook.
    fn grown(steps: usize) -> (super::super::Shooter, Player, ShooterDef) {
        let (lib, _) = crate::library::Library::load(&lur_world::library::data_root());
        let store = super::super::tests::floor();
        let mut def = super::super::tests::with_bots();
        def.target_score = 0;
        def.mutators = vec![crate::world::fields::MutatorOn {
            name: NAME.into(),
            title: "Juggernaut".into(),
            hooks: vec![(NAME.into(), serde_json::json!({}))],
        }];
        let mut sh = super::super::Shooter::repeatable(&lib, &def, (Vec3::new(0.0, 2.0, 0.0), 0.0), &store, 5);
        let player = Player::new(Vec3::new(0.0, 2.0, 0.0), 0.0);
        sh.bots[0].fighter.score.kills = 9;
        for _ in 0..steps {
            sh.rules.after_deaths(&mut sh.arena, &store, &player, 1.0 / 60.0);
        }
        (sh, player, def)
    }

    /// The leader grows over a few seconds to the size the board says, and
    /// is shot where a normal body would be missed: beside the shoulder, and
    /// over the head, which on the grown body is the head.
    #[test]
    fn a_grown_body_is_hit_where_a_normal_one_is_missed() {
        let (sh, player, _) = grown(300);
        let k = Params::default().size(9);
        assert!((sh.bots[0].fighter.size - k).abs() < 1e-4, "{}", sh.bots[0].fighter.size);
        assert_eq!(sh.bots[1].fighter.size, 1.0);
        assert_eq!(sh.me.size, 1.0);
        assert_eq!(sh.round.juggernaut, Some(1));
        let boxes = sh.arena.hitboxes(&player);
        let (big, small) = (boxes[1], boxes[2]);
        assert!((big.height - sh.bots[0].height() * k).abs() < 1e-4);
        // The same shot past each of them: beside the shoulder by the
        // normal half-width and a little more, at chest height.
        let past = |b: Hitbox| {
            let from = b.foot + Vec3::new(b.half_w.min(small.half_w) * 1.4 + 0.02, 1.0, 10.0);
            let one = [Hitbox { alive: false, ..b }, b];
            shot::where_fighter(&one, from, Vec3::NEG_Z, 50.0, 0)
        };
        assert!(past(small).is_none(), "the normal body was hit beside the shoulder");
        assert!(past(big).is_some_and(|(_, i, head)| i == 1 && !head), "the grown body was missed beside the shoulder");
        // Over a normal head: a miss on the normal body, and on the grown
        // one a hit; higher still, its head, which grew with it.
        let over = |b: Hitbox, up: f32| {
            let from = b.foot + Vec3::new(0.0, up, 10.0);
            shot::where_fighter(&[Hitbox { alive: false, ..b }, b], from, Vec3::NEG_Z, 50.0, 0)
        };
        assert!(over(small, small.height + 0.3).is_none());
        assert!(over(big, small.height + 0.3).is_some_and(|(_, i, _)| i == 1));
        assert!(over(small, big.height * 0.9).is_none());
        assert!(over(big, big.height * 0.9).is_some_and(|(_, i, head)| i == 1 && head));
        // The bots see it at its grown height, so they aim at its middle.
        let seen = sh.arena.foes(&player);
        assert!((seen[1].chest().y - (big.foot.y + big.height * 0.55)).abs() < 1e-4);
        // The body that moves keeps its own size.
        assert!((sh.bots[0].height() - sh.bots[1].height()).abs() < 1e-6);
    }

    /// Growing changes nothing a fighter can take or deal: health, armour,
    /// the most health, the damage a blow does and the pace are as they
    /// were, and a blow on the juggernaut lands at the damage it was fired
    /// with.
    #[test]
    fn a_juggernaut_is_no_tougher_and_hits_no_harder() {
        let (fresh, _, _) = grown(0);
        let (sh, _, def) = grown(300);
        let of = |f: &crate::brain::Fighter| (f.health, f.armour, f.max_health, f.full_health, f.damage_mult(), f.pace_mult(), f.fire_mult());
        for i in 0..sh.bots.len() {
            assert_eq!(of(&fresh.bots[i].fighter), of(&sh.bots[i].fighter), "bot {i}");
        }
        assert!(sh.bots[0].fighter.size > 1.7);
        assert_eq!(sh.rules.pace(&def, 1), 1.0);
        let mut h = crate::combat::Hit { who: 1, by: 2, damage: 40.0, push: Vec3::ZERO, fling: Vec3::ZERO, head: false, blast: false, risky: false, look: None };
        sh.rules.judge(&sh.arena, &mut h, false);
        assert_eq!(h.damage, 40.0);
    }

    /// Becoming the juggernaut and growing are told once each, and a new
    /// match puts everybody back to their own size at once.
    #[test]
    fn the_juggernaut_is_told_and_a_new_match_shrinks_everybody() {
        let (mut sh, player, _) = grown(300);
        let store = super::super::tests::floor();
        let told = |sh: &mut super::super::Shooter| {
            sh.feats
                .take()
                .into_iter()
                .filter_map(|m| match m {
                    crate::juice::Moment::Arena(ArenaMoment::Juggernaut { name, grew, .. }) => Some((name, grew)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let news = told(&mut sh);
        assert_eq!(news.first(), Some(&(sh.arena.name_of(1), false)), "{news:?}");
        assert_eq!(news.len(), 1, "a juggernaut who stayed nine up was told more than once: {news:?}");
        sh.bots[0].fighter.score.kills = 10;
        sh.rules.after_deaths(&mut sh.arena, &store, &player, 1.0 / 60.0);
        assert_eq!(told(&mut sh), vec![(sh.arena.name_of(1), true)]);
        // The rematch: scores back to nothing and sizes with them.
        sh.rules.reset();
        sh.bots[0].fighter.score.kills = 0;
        sh.rules.after_deaths(&mut sh.arena, &store, &player, 1.0 / 60.0);
        assert_eq!(sh.bots[0].fighter.size, 1.0);
        assert_eq!(sh.round.juggernaut, None);
    }
}
