//! What the player is told of a fight: the moments the juice layer shows
//! (juice/), what it takes to know them (streaks, runs, who killed the
//! player last, who leads), and the pointers round the crosshair, which are
//! the HUD's own and drawn whether juice is on or off.
//!
//! The rules write here and never read it back, so nothing in it can change
//! a match.

use super::round::{team_kills, TEAM_NAMES};
use super::Shooter;
use crate::brain::Score;
use crate::juice::{ArenaMoment, FightMoment, Kill, Moment, Moments, Outcome, ZombieMoment};
use glam::Vec3;

/// The most apart two kills may be to count toward the same streak, seconds.
const STREAK_S: f32 = 3.0;
/// Seconds off the ground before a blast's kill is out of the air: longer
/// than a step down a stair.
const ALOFT_S: f32 = 0.3;
/// Kills without dying that make a run worth ending.
const RUN: u32 = 5;
/// Under this share of their health, a kill of the player's is a close call.
const CLOSE: f32 = 0.2;
/// Zombies to one step's blasts worth a word.
const AT_ONCE: u32 = 3;
/// The player off the ground this long when they kill, seconds: more than a
/// hop, about a rocket jump or a fall from a ledge.
const ME_ALOFT_S: f32 = 0.7;
/// A target under this has no match point worth calling.
const POINT_FROM: u32 = 3;
/// Seconds left when the minute is called.
const MINUTE: f32 = 60.0;
/// Pointers up at once. A new one within this many seconds of another of
/// its kind, from within this far, only freshens it.
const POINTERS: usize = 6;
const SAME_S: f32 = 0.3;
const SAME_M: f32 = 3.0;

/// What a pointer is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    Hurt,
    Horde,
    Ally,
}

impl About {
    /// How long one is up, seconds, and its colour.
    pub fn look(self) -> (f32, [f32; 3]) {
        match self {
            About::Hurt => (0.9, [1.0, 0.2, 0.15]),
            About::Horde => (4.0, [0.75, 0.95, 0.5]),
            About::Ally => (3.0, [1.0, 0.75, 0.3]),
        }
    }
}

/// Which way something is. With nowhere to point (the ground burning, the
/// player's own blast) it is drawn all round.
#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub about: About,
    pub from: Option<Vec3>,
    pub age: f32,
}

pub struct Feats {
    moments: Moments,
    pub pointers: Vec<Pointer>,
    /// Kills in the current streak and seconds since the last of them.
    streak: (u32, f32),
    /// Kills since each fighter last died, and who last killed the player.
    runs: Vec<u32>,
    nemesis: Option<usize>,
    /// Seconds each bot has been off the ground.
    aloft: Vec<f32>,
    /// The hit being settled was to the head.
    pub head: bool,
    /// How many are in the party, in the zombie round. Kept here because the
    /// round itself is out of `Shooter::zed` while its blows land.
    party: Option<usize>,
    /// Zombies down to the player's blasts this step.
    blasted: u32,
    /// Who led last: the player's side (true) or another.
    lead: Option<bool>,
    /// Match point called, for the player's side and for another; and the
    /// last minute, None until the clock has been seen.
    points: [bool; 2],
    minute: Option<bool>,
    /// The match is over, and nothing more is told of it.
    over: bool,
    /// Somebody has killed somebody this match.
    blooded: bool,
    /// Seconds the player has been off the ground.
    pub me_aloft: f32,
    /// The death being settled was the floor's doing, after a blow.
    pub by_ground: bool,
}

impl Feats {
    pub fn fresh() -> Feats {
        Feats {
            moments: Moments::fresh(),
            pointers: Vec::new(),
            streak: (0, 0.0),
            runs: Vec::new(),
            nemesis: None,
            aloft: Vec::new(),
            head: false,
            party: None,
            blasted: 0,
            lead: None,
            points: [false; 2],
            minute: None,
            over: false,
            blooded: false,
            me_aloft: 0.0,
            by_ground: false,
        }
    }

    pub fn take(&mut self) -> Vec<Moment> {
        self.moments.take()
    }

    pub fn tell(&mut self, m: impl Into<Moment>) {
        if !self.over {
            self.moments.push(m);
        }
    }

    pub fn point(&mut self, about: About, from: Option<Vec3>) {
        let same = |p: &&mut Pointer| {
            p.about == about
                && p.age < SAME_S
                && match (p.from, from) {
                    (Some(a), Some(b)) => a.distance(b) < SAME_M,
                    (a, b) => a.is_none() && b.is_none(),
                }
        };
        if let Some(p) = self.pointers.iter_mut().find(same) {
            *p = Pointer { about, from, age: 0.0 };
            return;
        }
        if self.pointers.len() >= POINTERS {
            self.pointers.remove(0);
        }
        self.pointers.push(Pointer { about, from, age: 0.0 });
    }

    /// The player was hurt by `share` of their health.
    pub fn hurt(&mut self, share: f32, from: Option<Vec3>) {
        if share > 0.0 {
            self.point(About::Hurt, from);
            self.tell(FightMoment::Hurt { share, from });
        }
    }

    pub fn horde(&mut self, from: Vec3, heard: bool) {
        self.point(About::Horde, Some(from));
        self.tell(ZombieMoment::Horde { from, heard });
    }

    /// Seconds pass; `party` is the zombie round's, and `grounded` says which
    /// bots have their feet on something.
    pub fn step(&mut self, dt: f32, party: Option<usize>, grounded: impl Iterator<Item = bool>) {
        self.party = party;
        self.streak.1 += dt;
        self.blasted = 0;
        for (i, g) in grounded.enumerate() {
            if self.aloft.len() <= i {
                self.aloft.push(0.0);
            }
            self.aloft[i] = if g { 0.0 } else { self.aloft[i] + dt };
        }
        self.pointers.retain_mut(|p| {
            p.age += dt;
            p.age < p.about.look().0
        });
    }

    /// Kills since fighter `who` last died.
    pub fn run_of(&self, who: usize) -> u32 {
        self.runs.get(who).copied().unwrap_or(0)
    }

    /// Fighter `who` went down; `to` killed them, if anybody is credited.
    /// Returns how long a run they had going.
    fn fell(&mut self, who: usize, to: Option<usize>) -> u32 {
        let most = who.max(to.unwrap_or(0));
        if self.runs.len() <= most {
            self.runs.resize(most + 1, 0);
        }
        let had = std::mem::take(&mut self.runs[who]);
        if let Some(by) = to {
            self.runs[by] += 1;
        }
        if who == 0 {
            self.streak = (0, 0.0);
        }
        had
    }
}

impl Shooter {
    /// Tell of fighter `who` going down at `at`, killed by `by`. `credited`
    /// says it is `by`'s kill: not their own death, nor a teammate's.
    pub(super) fn tell_down(&mut self, who: usize, by: usize, at: Vec3, credited: bool, blast: bool) {
        let had = self.feats.fell(who, credited.then_some(by));
        let first_blood = credited && !self.feats.blooded;
        self.feats.blooded |= credited;
        let party = self.feats.party;
        // A bot on a run is news to everyone, every five.
        if credited && by > 0 && self.zed.is_none() && !self.bench {
            let run = self.feats.run_of(by);
            if run >= RUN && run.is_multiple_of(RUN) {
                let name = self.name_of(by);
                self.feats.tell(ArenaMoment::Run { name, run });
            }
        }
        if who == 0 {
            self.feats.nemesis = credited.then_some(by);
            self.feats.tell(FightMoment::Died);
        } else if party.is_some_and(|n| who <= n) {
            let name = self.name_of(who);
            self.feats.point(About::Ally, Some(at));
            self.feats.tell(ZombieMoment::PartyDown { name, at });
        }
        if !(credited && by == 0) {
            return;
        }
        let name = self.name_of(who);
        let close_call = self.me.alive() && self.me.health < CLOSE * self.me.full_health;
        let rival = self.rivals(who);
        let range = self.me_at.0.distance(at);
        let carrier = self.flags.carried_by(who).is_some();
        let f = &mut self.feats;
        f.streak = if f.streak.0 > 0 && f.streak.1 < STREAK_S { (f.streak.0 + 1, 0.0) } else { (1, 0.0) };
        let revenge = f.nemesis == Some(who);
        if revenge {
            f.nemesis = None;
        }
        let kill = Kill {
            name,
            head: f.head,
            streak: f.streak.0,
            run: f.runs.first().copied().unwrap_or(0),
            midair: blast && f.aloft.get(who - 1).is_some_and(|&t| t > ALOFT_S),
            revenge,
            rival,
            ended_run: had >= RUN,
            close_call,
            first_blood,
            at_once: if blast { f.blasted + 1 } else { 0 },
            pushed: f.by_ground,
            range,
            aloft: f.me_aloft > ME_ALOFT_S,
            carrier,
        };
        f.blasted += u32::from(blast);
        f.tell(FightMoment::Kill(kill));
    }

    /// The player and fighter `who` are first and second on a free-for-all
    /// board, as it stood before this kill: both have kills and nobody else
    /// has as many as the lower of the two.
    fn rivals(&self, who: usize) -> bool {
        if self.me.team.is_some() || self.zed.is_some() {
            return false;
        }
        let kills: Vec<u32> = std::iter::once(self.me.score.kills).chain(self.bots.iter().map(|b| b.fighter.score.kills)).collect();
        top_two(&kills, who)
    }

    /// In the zombie round, a word for a blast that took down several.
    pub(super) fn tell_blasts(&mut self) {
        if self.zed.is_some() && self.feats.blasted >= AT_ONCE {
            let n = self.feats.blasted;
            self.feats.tell(ZombieMoment::AtOnce(n));
        }
    }

    /// How the match stands, once a step: the lead, match point, the last
    /// minute and the end.
    pub(super) fn watch_match(&mut self, board: &[(String, Score)]) {
        if self.zed.is_some() || self.bench || self.feats.over {
            return;
        }
        let left = self.round.left();
        // The player's count and the best of the rest, by name.
        let (mine, theirs, rival, ours) = match self.me.team {
            Some(t) => {
                let t = (t as usize).min(1);
                let totals = if self.flags.is_empty() { team_kills(board, &self.sides()) } else { self.flags.caps };
                (totals[t], totals[1 - t], TEAM_NAMES[1 - t].to_string(), TEAM_NAMES[t].to_string())
            }
            None => {
                let best = board.iter().skip(1).max_by_key(|(_, s)| s.kills);
                (self.me.score.kills, best.map_or(0, |b| b.1.kills), best.map_or(String::new(), |b| b.0.clone()), "YOU".to_string())
            }
        };
        if !self.round.frozen() {
            if mine != theirs {
                let now = mine > theirs;
                // The first to lead is news only when it is the player.
                if self.feats.lead.is_some_and(|was| was != now) || (self.feats.lead.is_none() && now) {
                    self.feats.tell(ArenaMoment::Lead(now));
                }
                self.feats.lead = Some(now);
            }
            if let Some(target) = self.round.target().filter(|&t| t >= POINT_FROM) {
                for (k, (n, who)) in [(mine, ours), (theirs, rival)].into_iter().enumerate() {
                    if n + 1 == target && !self.feats.points[k] {
                        self.feats.points[k] = true;
                        self.feats.tell(ArenaMoment::MatchPoint(who));
                    }
                }
            }
            if let Some(left) = left {
                // A match that starts with less than a minute has no last one.
                let called = *self.feats.minute.get_or_insert(left <= MINUTE);
                if !called && left <= MINUTE {
                    self.feats.minute = Some(true);
                    self.feats.tell(ArenaMoment::MinuteLeft);
                }
            }
            return;
        }
        let how = match self.me.team {
            Some(t) => match self.round.winning_side() {
                Some(w) if w == t => Outcome::Won,
                Some(_) => Outcome::Lost,
                None => Outcome::Draw,
            },
            None if self.round.winner() == Some("YOU") => Outcome::Won,
            None => Outcome::Lost,
        };
        self.feats.tell(ArenaMoment::Over {
            how,
            struck: left.is_none_or(|l| l > 0.0),
        });
        self.feats.over = true;
    }

    /// The zombie round is over: told once, and then no more is.
    pub(super) fn tell_over(&mut self, made: bool) {
        self.feats.tell(ZombieMoment::Over(made));
        self.feats.over = true;
    }
}

/// Fighter 0 (the player) and `who` hold the top two places in `kills`
/// outright: both above zero, nobody else level with the lower.
fn top_two(kills: &[u32], who: usize) -> bool {
    let (Some(&mine), Some(&theirs)) = (kills.first(), kills.get(who)) else { return false };
    let low = mine.min(theirs);
    low > 0 && kills.iter().enumerate().all(|(i, &k)| i == 0 || i == who || k < low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rivals_are_first_and_second_outright() {
        assert!(top_two(&[5, 3, 7, 1], 2));
        assert!(top_two(&[7, 3, 5, 1], 2));
        assert!(!top_two(&[5, 3, 7, 1], 1));
        // A third level with second is not a clear rival.
        assert!(!top_two(&[5, 3, 3], 1));
        // Nobody has scored yet.
        assert!(!top_two(&[0, 0, 0], 1));
        assert!(!top_two(&[2, 0], 1));
    }

    #[test]
    fn a_run_is_counted_until_its_owner_falls() {
        let mut f = Feats::fresh();
        for _ in 0..6 {
            assert_eq!(f.fell(2, Some(1)), 0);
        }
        assert_eq!(f.fell(1, Some(0)), 6);
        assert_eq!(f.fell(1, None), 0);
        assert_eq!(f.runs, [1, 0, 0]);
    }

    /// A beam's hurts, sixty a second, are one pointer; one from elsewhere
    /// is another, and they go out on their own.
    #[test]
    fn hurts_from_one_place_are_one_pointer() {
        let mut f = Feats::fresh();
        for _ in 0..30 {
            f.hurt(0.01, Some(Vec3::X * 10.0));
            f.step(1.0 / 60.0, None, std::iter::empty());
        }
        assert_eq!(f.pointers.len(), 1);
        f.hurt(0.1, Some(Vec3::Z * 10.0));
        f.hurt(0.1, None);
        assert_eq!(f.pointers.len(), 3);
        for _ in 0..60 {
            f.step(1.0 / 60.0, None, std::iter::empty());
        }
        assert!(f.pointers.is_empty());
    }
}
