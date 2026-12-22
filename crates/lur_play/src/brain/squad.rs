//! Squads in a team deathmatch: what is my side doing together? (docs/BOTS.md,
//! "Squads".)
//!
//! One `Squad` a side, run by the rules before the bots think, as the flag's
//! `team::TeamBrain` is. It reads where its own side is and what they have
//! seen between them, plans with the same planner the animals' packs use
//! (`htn.rs`), and hands each bot an `Order`. How to fight is the bot's own.
//!
//! While anybody on the side can see an enemy there are no orders. Otherwise
//! the side moves as one, to whatever part of the arena none of them has
//! looked at for longest, and where there is a player on it half its bots go
//! with them. `tools::tdm` measures it against a side of
//! loners: it comes out level.

use super::team::Member;
use super::{Goal, Order, Role, Sighting};
use crate::htn::{Method, Runner, Step, Task};
use glam::Vec3;

/// Seconds between plans.
const PLAN_EVERY_S: f32 = 0.5;
/// How old a sighting may be and still be somebody in sight.
const FRESH_S: f32 = 1.5;
/// A goal that has moved less than this is left as it was: a changed order
/// starts a bot's errand again.
const SAME_M: f32 = 6.0;
/// A place somebody on the side has been within this of has been looked at.
const LOOKED_M: f32 = 10.0;

/// What a squad brain may read.
pub struct SquadCtx<'a> {
    pub now: f32,
    pub members: &'a [Member],
    /// The other side, and which of them are up: the kill feed is public.
    pub foes: &'a [(usize, bool)],
    /// The nav graph's nodes.
    pub nodes: &'a [Vec3],
}

#[derive(Clone)]
struct State {
    up: usize,
    /// Somebody in sight.
    target: bool,
    arrived: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Do {
    Fight,
    Sweep,
}

const fn step(act: Do, when: fn(&State) -> bool, then: fn(&mut State), done: fn(&State) -> bool) -> Task<State, Do> {
    Task::Do(Step { act, when, then, done })
}

static FIGHT: Task<State, Do> = Task::Any(&[
    Method { name: "engaged", when: |s| s.target, tasks: &[step(Do::Fight, |s| s.target, |s| s.target = false, |s| !s.target)] },
    Method { name: "sweep", when: |s| s.up >= 2, tasks: &[step(Do::Sweep, |s| s.up >= 2 && !s.target, |s| s.arrived = true, |s| s.arrived)] },
]);

/// One side's squad.
#[derive(Default)]
pub struct Squad {
    /// Off for the bench's other side, which plays every bot for itself.
    pub off: bool,
    run: Runner<State, Do>,
    next: f32,
    /// Where it is sweeping to.
    to: Option<Vec3>,
    /// When each nav node was last looked at.
    looked: Vec<f32>,
    /// Each bot's order, kept while it still says the same.
    orders: Vec<(usize, Order)>,
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    (a - b).with_y((a.y - b.y) * 2.0).length()
}

impl Squad {
    pub fn due(&mut self, dt: f32) -> bool {
        self.next -= dt;
        if self.next > 0.0 {
            return false;
        }
        self.next = PLAN_EVERY_S;
        true
    }

    /// A new match: forget the last one, and keep how it plays.
    pub fn reset(&mut self) {
        *self = Squad { off: self.off, ..Default::default() };
    }

    /// The method it is on, for the report.
    pub fn doing(&self) -> &'static str {
        self.run.names().last().copied().unwrap_or("")
    }

    /// An order for each bot of the side that has one.
    pub fn plan(&mut self, cx: &SquadCtx, sightings: &[Sighting]) -> Vec<(usize, Order)> {
        let up: Vec<&Member> = cx.members.iter().filter(|m| m.alive).collect();
        self.look(cx, &up);
        let s = State {
            up: up.len(),
            target: sightings.iter().any(|s| cx.now - s.when < FRESH_S && cx.foes.iter().any(|f| f.0 == s.who && f.1)),
            arrived: self.to.is_some_and(|p| up.iter().any(|m| flat(m.at, p) < LOOKED_M)),
        };
        if s.arrived {
            self.to = None;
        }
        // In a fight every bot plays by its own lights: told who to shoot,
        // to come in from the side or only to come and help, a side did no
        // better or worse (docs/BOTS.md, "Squads").
        if self.off || self.run.tick(&FIGHT, &s).is_none_or(|a| a.0 == Do::Fight) {
            self.orders.clear();
            return Vec::new();
        }
        // Somebody goes with the player; the rest, together, to where nobody
        // has been longest, of what is not too far off.
        let mut bots: Vec<&Member> = up.iter().filter(|m| m.bot).copied().collect();
        let mut out: Vec<(usize, Order)> = Vec::new();
        if let Some(lead) = up.iter().find(|m| !m.bot) {
            bots.sort_by(|a, b| flat(a.at, lead.at).total_cmp(&flat(b.at, lead.at)).then(a.who.cmp(&b.who)));
            let with = bots.len().div_ceil(2);
            out.extend(bots.drain(..with).map(|m| (m.who, Order::new(Role::Escort, Goal::Follow(lead.who), 0.4))));
        }
        if !bots.is_empty() {
            let mid = bots.iter().map(|m| m.at).sum::<Vec3>() / bots.len() as f32;
            let looked = &self.looked;
            let to = *self.to.get_or_insert_with(|| {
                let cost = |i: usize| flat(cx.nodes[i], mid) - (cx.now - looked[i]).min(90.0);
                (0..cx.nodes.len()).min_by(|&a, &b| cost(a).total_cmp(&cost(b))).map_or(mid, |i| cx.nodes[i])
            });
            out.extend(bots.iter().map(|m| (m.who, Order::new(Role::Press, Goal::Point(to), 0.4))));
        }
        for (who, o) in &mut out {
            if let Some((_, was)) = self.orders.iter().find(|w| w.0 == *who) {
                let same = |a: Goal, b: Goal| matches!((a, b), (Goal::Point(p), Goal::Point(q)) if flat(p, q) < SAME_M);
                if was.role == o.role && same(was.goal, o.goal) {
                    *o = *was;
                }
            }
        }
        self.orders = out.clone();
        out
    }

    fn look(&mut self, cx: &SquadCtx, up: &[&Member]) {
        if self.looked.len() != cx.nodes.len() {
            self.looked = vec![-1.0e3; cx.nodes.len()];
        }
        for (at, when) in cx.nodes.iter().zip(&mut self.looked) {
            if up.iter().any(|m| flat(m.at, *at) < LOOKED_M) {
                *when = cx.now;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(who: usize, x: f32, z: f32) -> Member {
        Member { who, at: Vec3::new(x, 0.0, z), alive: true, whole: 1.0, bot: true }
    }

    fn saw(who: usize, x: f32, z: f32) -> Sighting {
        Sighting { who, at: Vec3::new(x, 0.0, z), when: 10.0 }
    }

    fn grid() -> Vec<Vec3> {
        (0..121).map(|i| Vec3::new((i % 11) as f32 * 8.0 - 40.0, 0.0, (i / 11) as f32 * 8.0 - 40.0)).collect()
    }

    fn run(members: &[Member], seen: &[Sighting]) -> (Squad, Vec<(usize, Order)>) {
        let nodes = grid();
        let mut q = Squad::default();
        let out = q.plan(&SquadCtx { now: 10.2, members, foes: &[(4, true), (5, false)], nodes: &nodes }, seen);
        (q, out)
    }

    #[test]
    fn a_fight_is_left_to_the_bots_and_the_dead_are_not_a_fight() {
        let side = [member(1, 0.0, 0.0), member(2, 3.0, 0.0)];
        let (q, out) = run(&side, &[saw(4, 10.0, 0.0)]);
        assert_eq!((q.doing(), out.len()), ("engaged", 0));
        let (q, out) = run(&side, &[saw(5, 10.0, 0.0)]);
        assert_eq!((q.doing(), out.len()), ("sweep", 2));
    }

    #[test]
    fn a_side_sweeps_as_one_and_keeps_its_orders_on_the_way() {
        let nodes = grid();
        let side = [member(1, 0.0, 0.0), member(2, 3.0, 0.0), member(3, -20.0, 4.0)];
        let mut q = Squad::default();
        let cx = |now| SquadCtx { now, members: &side, foes: &[(4, true)], nodes: &nodes };
        let a = q.plan(&cx(10.2), &[]);
        assert!(a.len() == 3 && a.iter().all(|o| o.1 == a[0].1), "{a:?}");
        assert!(matches!(a[0].1.goal, Goal::Point(p) if side.iter().all(|m| flat(m.at, p) >= LOOKED_M)), "to somewhere nobody is");
        assert_eq!(a, q.plan(&cx(10.7), &[]));
    }

    #[test]
    fn half_the_bots_go_with_the_player() {
        let mut side = [member(0, 0.0, 0.0), member(1, 30.0, 0.0), member(2, 3.0, 0.0)];
        side[0].bot = false;
        let (_, out) = run(&side, &[]);
        assert_eq!(out.iter().find(|o| o.0 == 2).unwrap().1.goal, Goal::Follow(0));
        assert_eq!(out.iter().find(|o| o.0 == 1).unwrap().1.role, Role::Press);
    }
}
