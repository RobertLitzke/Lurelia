//! The relic: a mutator (mutators.rs) that changes what wins.
//!
//! One relic lies on the map at a fixed point. Walking onto it carries it;
//! whoever carries it earns points every second, and the match is played to
//! a clock. The most points when it runs out wins, or in a team match the
//! side with the most between its fighters. Kills still count on the board
//! and decide nothing, except a tie (below).
//!
//! The relic is worth more as the match goes on: `rates` points a second,
//! one rate for each equal part of the match (1, 2, then 3 by thirds), so a
//! lead made early can be overturned late. Killing whoever holds it pays a
//! `bounty` on top. The carrier drops it where they die. A relic dropped
//! into the void, into hurt material or on burning ground goes back to its
//! point at once, and one that lies untouched for `return_s` goes back too.
//!
//! A tie on points goes to whoever holds the relic when the clock runs out
//! (in a team match, their side); with nobody holding it, to the most kills
//! (a side's kills); level on those too, a deathmatch goes to the fewest
//! deaths and a team match is a draw (round.rs).
//!
//! The point: the map's own if the mutator's file names one for it
//! (`points`, resolved by the game layer into `at`), else the damage amp's
//! pad, which every arena puts where it is fought over, else the nav node
//! nearest the middle of the spawn points that is not on top of one.

use super::flag::Body;
use super::hud::Seen;
use super::mutators::Hook;
use super::round::{self, Goal, Round};
use super::{hold, teams, Arena, BEACON_BANDS};
use crate::brain::{self, avatar, Score};
use crate::creatures::terrain::{hurt_at, voxel_ground};
use crate::juice::ArenaMoment;
use crate::models::{Instance, Model};
use crate::modes::Mark;
use crate::player::Player;
use crate::world::fields::ShooterDef;
use crate::world::store::Store;
use glam::{Quat, Vec3};
use lur_ui::hud::Hud;

pub const NAME: &str = "relic";

/// How near a body has to come to take it: a flag's reach.
const REACH: f32 = super::flag::REACH;
const REACH_UP: f32 = 2.0;
/// The relic's own colour, where no side's colour says more.
pub const GOLD: [f32; 3] = [1.0, 0.78, 0.25];
/// No closer than this to a spawn point, for a point the relic picks itself.
const CLEAR_OF_SPAWNS_M: f32 = 4.0;
/// Seconds left that are called out once.
const CLOSING_S: f32 = 30.0;
/// The relic on a holder's back: how far up from their feet, metres, and
/// its size against the one on its point.
const HELD_UP: f32 = 0.9;
const HELD_K: f32 = 0.45;

/// A holder's run: no further than this from where it is, metres, and a
/// node this clear of the others is as good as any clearer one.
const RUN_FAR_M: f32 = 28.0;
const RUN_CLEAR_M: f32 = 18.0;

/// What a relic match is played with, from the mutator's file.
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Params {
    /// How long the match lasts when the run does not say.
    pub minutes: f32,
    /// Points a second for holding it, one for each equal part of the match.
    pub rates: Vec<u32>,
    /// Seconds a dropped relic lies before it goes back.
    pub return_s: f32,
    /// Points for killing whoever holds it.
    pub bounty: u32,
    /// Where it lies on each map, by world name: `[x, z]`, or `[x, up, z]`
    /// with the floor found under `up` as a pad's is. Read by the game
    /// layer, which hands this map's to `at`.
    pub points: std::collections::BTreeMap<String, Vec<f32>>,
    /// This map's point, from `points`.
    pub at: Option<Vec<f32>>,
}

impl Default for Params {
    fn default() -> Params {
        Params {
            minutes: 5.0,
            rates: vec![1, 2, 3],
            return_s: 20.0,
            bounty: 10,
            points: Default::default(),
            at: None,
        }
    }
}

/// Where the relic is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// On its point.
    AtRest,
    /// On fighter `who`'s back.
    Held(usize),
    /// Lying where its holder fell, with seconds left before it goes back.
    Down { at: Vec3, left: f32 },
}

/// Something the relic did, for the feed, the banners, the sounds and the
/// headless report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Picked up, off its point or off the floor, by `by`.
    Taken { by: usize },
    /// Dropped where `by` died.
    Dropped { by: usize, at: Vec3 },
    /// Back on its point: at once when `lost` (the void, hurt or burning
    /// ground), else after lying untouched.
    Returned { lost: bool },
    /// From now on it earns this many points a second.
    Worth(u32),
    /// `by` killed the holder `who` and was paid `points`.
    Bounty { by: usize, who: usize, points: u32 },
    /// The last seconds have begun.
    Closing,
}

pub struct Relic {
    pub p: Params,
    /// Its point, once chosen, and whether the floor under it was found.
    pub home: Option<Vec3>,
    placed: bool,
    pub state: State,
    /// Every event of the match, with when it happened.
    pub log: Vec<(f32, Event)>,
    /// Which of `rates` the match is on.
    tier: usize,
    /// Points earned and not yet whole.
    carry: f32,
    closing: bool,
    /// Each bot's last order from here, so one that has not changed is not
    /// handed over as new (a new order makes a bot think again).
    orders: Vec<Option<brain::Order>>,
    /// A holder's run: where it is going and since when.
    runs: Vec<Option<(Vec3, f32)>>,
}

fn near(a: Vec3, b: Vec3) -> bool {
    Vec3::new(a.x - b.x, 0.0, a.z - b.z).length() < REACH && (a.y - b.y).abs() < REACH_UP
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    Vec3::new(a.x - b.x, 0.0, a.z - b.z).length()
}

impl Relic {
    pub fn new(p: Params) -> Relic {
        Relic {
            p,
            home: None,
            placed: false,
            state: State::AtRest,
            log: Vec::new(),
            tier: 0,
            carry: 0.0,
            closing: false,
            orders: Vec::new(),
            runs: Vec::new(),
        }
    }

    /// Seconds a match lasts: the run's, else the file's.
    pub fn length(&self, def: &ShooterDef) -> f32 {
        if def.time_s > 0.0 {
            def.time_s
        } else {
            (self.p.minutes * 60.0).max(30.0)
        }
    }

    /// Which part of the match `played` seconds of `length` is in.
    pub fn tier_at(&self, played: f32, length: f32) -> usize {
        let n = self.p.rates.len().max(1);
        if length <= 0.0 {
            return 0;
        }
        ((played / length * n as f32).floor() as usize).min(n - 1)
    }

    /// Points a second in part `tier`.
    pub fn rate(&self, tier: usize) -> u32 {
        self.p.rates.get(tier).or(self.p.rates.last()).copied().unwrap_or(1)
    }

    /// Who holds it.
    pub fn holder(&self) -> Option<usize> {
        match self.state {
            State::Held(w) => Some(w),
            _ => None,
        }
    }

    /// Where it is now, on its holder when held. `at` gives a fighter's
    /// position.
    pub fn where_now(&self, at: impl Fn(usize) -> Vec3) -> Option<Vec3> {
        match self.state {
            State::AtRest => self.home,
            State::Down { at: p, .. } => Some(p),
            State::Held(w) => Some(at(w)),
        }
    }

    /// One step of where it is. `land` takes the point a holder fell at to
    /// the floor under it; `lost` says whether it cannot be got back from
    /// there.
    pub fn step(&mut self, dt: f32, bodies: &[Body], land: impl Fn(Vec3) -> Vec3, lost: impl Fn(Vec3) -> bool) -> Vec<Event> {
        let mut out = Vec::new();
        let Some(home) = self.home else { return out };
        let alive = |who: usize| bodies.iter().any(|b| b.who == who && b.alive);
        if let State::Held(who) = self.state {
            if !alive(who) {
                let fell = bodies.iter().find(|b| b.who == who).map_or(home, |b| b.at);
                let at = land(fell);
                out.push(Event::Dropped { by: who, at });
                if lost(at) {
                    self.state = State::AtRest;
                    out.push(Event::Returned { lost: true });
                } else {
                    self.state = State::Down { at, left: self.p.return_s.max(1.0) };
                }
            }
        }
        if let State::Down { at, left } = self.state {
            let left = left - dt;
            self.state = if left <= 0.0 {
                out.push(Event::Returned { lost: false });
                State::AtRest
            } else {
                State::Down { at, left }
            };
        }
        // Whoever is nearest takes it, so two arriving together is not
        // decided by the order of the list.
        let lying = match self.state {
            State::AtRest if self.placed => Some(home),
            State::Down { at, .. } => Some(at),
            _ => None,
        };
        if let Some(p) = lying {
            let by = bodies.iter().filter(|b| b.alive && near(b.at, p)).min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p)));
            if let Some(b) = by {
                self.state = State::Held(b.who);
                out.push(Event::Taken { by: b.who });
            }
        }
        out
    }

    /// What holding it for `dt` seconds at `rate` points a second earns, in
    /// whole points; the rest is kept for the next step.
    pub fn earn(&mut self, dt: f32, rate: u32) -> u32 {
        self.carry += rate as f32 * dt;
        let whole = self.carry.floor();
        self.carry -= whole;
        whole as u32
    }

    /// Choose the point: see the file's head.
    fn choose(&mut self, a: &Arena, store: &Store, base: f32) {
        let stated = self.p.at.as_ref().and_then(|v| match v.as_slice() {
            [x, z] => Some((*x, *z, None)),
            [x, up, z] => Some((*x, *z, Some(*up))),
            _ => None,
        });
        let amp = a.def.pickups.iter().find(|p| p.kind == "amp").map(|p| (p.at[0], p.at[1], p.up));
        if let Some((x, z, up)) = stated.or(amp) {
            let (p, found) = a.pad_floor(store, base, x, z, up);
            self.home = Some(p);
            self.placed = found;
            return;
        }
        // The nav graph's turn, once there is one.
        if a.nav.is_empty() {
            return;
        }
        let spawns: Vec<Vec3> = a.def.spawns.iter().map(|s| Vec3::new(s.at[0], 0.0, s.at[1])).collect();
        let nodes: Vec<Vec3> = (0..a.nav.len() as u16).filter_map(|i| a.nav.at(i).map(|n| n.at)).collect();
        let middle = if spawns.is_empty() {
            nodes.iter().copied().sum::<Vec3>() / nodes.len().max(1) as f32
        } else {
            spawns.iter().copied().sum::<Vec3>() / spawns.len() as f32
        };
        let clear = |n: &Vec3| spawns.iter().all(|s| flat(*s, *n) > CLEAR_OF_SPAWNS_M);
        let by_middle = |a: &&Vec3, b: &&Vec3| flat(**a, middle).total_cmp(&flat(**b, middle));
        if let Some(n) = nodes.iter().filter(|n| clear(n)).min_by(by_middle).or_else(|| nodes.iter().min_by(by_middle)) {
            self.home = Some(*n);
            self.placed = true;
        }
    }

    /// Somewhere for holder `who` to run to: a node a short run away that
    /// is clear of everybody after it. Clear enough is enough: a holder sent
    /// to the far corner every time was never caught.
    fn run_to(&self, a: &Arena, who: usize, from: Vec3, foes: &[Vec3]) -> Option<Vec3> {
        let nodes: Vec<Vec3> = (0..a.nav.len() as u16).filter_map(|i| a.nav.at(i).map(|n| n.at)).collect();
        let worth = |n: Vec3, k: usize| {
            let clear = foes.iter().map(|f| f.distance(n)).fold(RUN_CLEAR_M, f32::min);
            // A little of the bot's own and the clock's, so two runs from
            // the same place do not go to the same node.
            let jitter = crate::world::noise::hash32((who as u32).wrapping_mul(7919) ^ k as u32 ^ (a.now as u32)) as f32 / u32::MAX as f32;
            clear + jitter * 8.0
        };
        let fair = |n: &Vec3| (8.0..RUN_FAR_M).contains(&flat(*n, from));
        let pick = |only_fair: bool| {
            nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| !only_fair || fair(n))
                .max_by(|(i, x), (j, y)| worth(**x, *i).total_cmp(&worth(**y, *j)))
                .map(|(_, n)| *n)
        };
        pick(true).or_else(|| pick(false))
    }

    /// What an event says: the feed's line, and the banner.
    fn heard(&self, a: &mut Arena, e: &Event) {
        let ink = |who: usize| match a.team_of(who) {
            Some(t) => teams::tint(t, 0),
            None => GOLD,
        };
        let (line, banner): (Option<String>, Option<ArenaMoment>) = match *e {
            Event::Taken { by } => {
                let text = if by == 0 { "YOU HAVE THE RELIC".to_string() } else { format!("{} HAS THE RELIC", a.name_of(by)) };
                (
                    Some(format!("{} TOOK THE RELIC", a.name_of(by))),
                    Some(ArenaMoment::Relic {
                        text,
                        sub: String::new(),
                        ink: ink(by),
                        worth: false,
                    }),
                )
            }
            Event::Dropped { by, .. } => (
                Some(format!("{} DROPPED THE RELIC", a.name_of(by))),
                Some(ArenaMoment::Relic {
                    text: "THE RELIC IS DOWN".into(),
                    sub: String::new(),
                    ink: GOLD,
                    worth: false,
                }),
            ),
            Event::Returned { .. } => (
                Some("THE RELIC WENT BACK".to_string()),
                Some(ArenaMoment::Relic {
                    text: "THE RELIC IS BACK".into(),
                    sub: String::new(),
                    ink: GOLD,
                    worth: false,
                }),
            ),
            Event::Worth(n) => (
                None,
                Some(ArenaMoment::Relic {
                    text: format!("THE RELIC IS WORTH {n}"),
                    sub: "POINTS A SECOND".into(),
                    ink: GOLD,
                    worth: true,
                }),
            ),
            Event::Bounty { by, points, .. } => (Some(format!("{} TOOK THE BOUNTY, {points}", a.name_of(by))), None),
            Event::Closing => (None, Some(ArenaMoment::SecondsLeft(CLOSING_S as u32))),
        };
        if let Some(l) = line {
            a.say(l);
        }
        if let Some(b) = banner {
            a.feats.tell(b);
        }
    }

    /// Where the relic is drawn this frame, and its yaw; None while the
    /// player carries it, who sees it on the HUD.
    fn draw_at(&self, a: &Arena, alpha: f32) -> Option<(Vec3, f32, f32)> {
        // High enough over its point that a power-up's mark under it shows.
        let bob = |p: Vec3| p + Vec3::Y * (1.3 + 0.12 * (a.now * 2.0).sin());
        match self.state {
            State::AtRest => self.home.map(|h| (bob(h), a.now * 0.8, 1.0)),
            State::Down { at, .. } => Some((bob(at) - Vec3::Y * 0.3, a.now * 1.6, 1.0)),
            State::Held(0) => None,
            State::Held(who) => {
                let b = a.bots.get(who - 1)?;
                let at = b.body.prev_pos.lerp(b.body.pos, alpha);
                // Between the shoulder blades, its top just over them: lower
                // and it hangs at the hips like a sack. A grown holder
                // (`Fighter::size`) carries it as much bigger and higher.
                let k = b.fighter.size;
                let back = Vec3::new(b.body.yaw.sin(), 0.0, b.body.yaw.cos());
                Some((at + (back * 0.28 + Vec3::Y * HELD_UP) * k, b.body.yaw, HELD_K * k))
            }
        }
    }
}

impl Hook for Relic {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &'static str {
        NAME
    }

    /// A clock and no kill target; the board counts relic points.
    fn round(&self, def: &ShooterDef, r: &mut Round) {
        *r = Round::playing(Goal::Relic, 0, self.length(def));
    }

    fn place(&mut self, a: &Arena, store: &Store, base: f32) {
        if self.home.is_none() {
            self.choose(a, store, base);
        }
    }

    fn unplaced(&self) -> usize {
        usize::from(!self.placed)
    }

    fn settle(&mut self, a: &Arena, store: &Store, base: f32) {
        if !self.placed {
            self.home = None;
            self.choose(a, store, base);
        }
    }

    fn reset(&mut self) {
        self.state = State::AtRest;
        self.log.clear();
        self.tier = 0;
        self.carry = 0.0;
        self.closing = false;
        self.orders.clear();
        self.runs.clear();
    }

    /// The bots' jobs. A loose relic is everybody's errand. Its holder runs,
    /// to wherever is clearest of the rest, and shoots on the way rather than
    /// stopping to trade. Everybody else goes for the holder, who they all
    /// know the whereabouts of and would rather shoot than anybody; in a
    /// team match the holder's own side keeps close to them instead.
    fn plan(&mut self, a: &mut Arena, player: &Player, _dt: f32) {
        use brain::{Goal as G, Order, Role};
        a.orders.resize(a.bots.len(), None);
        self.orders.resize(a.bots.len(), None);
        self.runs.resize(a.bots.len(), None);
        if a.round.frozen() || self.home.is_none() {
            return;
        }
        let pos_of = |a: &Arena, who: usize| if who == 0 { player.pos } else { a.bots.get(who - 1).map_or(Vec3::ZERO, |b| b.pos()) };
        let alive = |a: &Arena, who: usize| if who == 0 { a.me.alive() && !a.bench } else { a.bots.get(who - 1).is_some_and(|b| b.fighter.alive()) };
        let loose = match self.state {
            State::AtRest => self.home,
            State::Down { at, .. } => Some(at),
            State::Held(_) => None,
        };
        for i in 0..a.bots.len() {
            let who = i + 1;
            if !a.bots[i].fighter.alive() {
                self.orders[i] = None;
                self.runs[i] = None;
                continue;
            }
            let me = a.bots[i].pos();
            let order = match (loose, self.state) {
                (Some(p), _) => Order::new(Role::Attack, G::Point(p), 0.9),
                (None, State::Held(h)) if h == who => {
                    let due = self.runs[i].is_none_or(|(to, since)| a.now - since > 8.0 || flat(to, me) < 5.0);
                    if due {
                        let side = a.team_of(who);
                        let foes: Vec<Vec3> = (0..=a.bots.len()).filter(|&w| w != who && alive(a, w) && (side.is_none() || a.team_of(w) != side)).map(|w| pos_of(a, w)).collect();
                        self.runs[i] = self.run_to(a, who, me, &foes).map(|to| (to, a.now));
                    }
                    match self.runs[i] {
                        Some((to, _)) => Order::new(Role::Carry, G::Point(to), 1.0),
                        None => Order::new(Role::Carry, G::Point(me), 1.0),
                    }
                }
                (None, State::Held(h)) if a.team_of(h).is_some() && a.team_of(h) == a.team_of(who) => Order::new(Role::Escort, G::Follow(h), 0.6),
                (None, State::Held(h)) => Order {
                    mark: Some(h),
                    ..Order::new(Role::Retrieve, G::Point(pos_of(a, h)), 0.8)
                },
                _ => continue,
            };
            if order.role != Role::Carry {
                self.runs[i] = None;
            }
            // The same job to a point that has hardly moved is the same
            // order: the brain is left to get on with it.
            let same = match (self.orders[i], order.goal) {
                (Some(o), G::Point(p)) => o.role == order.role && o.mark == order.mark && matches!(o.goal, G::Point(q) if q.distance(p) < 3.0),
                (Some(o), _) => o == order,
                _ => false,
            };
            if !same {
                self.orders[i] = Some(order);
            }
            a.orders[i] = self.orders[i];
        }
    }

    /// Killing the holder pays the bounty.
    fn killed(&mut self, a: &mut Arena, who: usize, by: usize, credited: bool) {
        if !credited || self.state != State::Held(who) || self.p.bounty == 0 || a.round.frozen() {
            return;
        }
        if let Some(s) = a.score_of(by) {
            s.relic += self.p.bounty;
        }
        let e = Event::Bounty { by, who, points: self.p.bounty };
        self.log.push((a.now, e));
        self.heard(a, &e);
    }

    /// The relic, once a step after the deaths: a holder killed this step
    /// drops it this step. Then the points, the step up in worth and the
    /// last seconds.
    fn after_deaths(&mut self, a: &mut Arena, store: &Store, player: &Player, dt: f32) {
        if self.home.is_none() || a.round.frozen() {
            return;
        }
        let mut bodies = Vec::with_capacity(a.bots.len() + 1);
        bodies.push(Body {
            who: 0,
            team: a.me.team,
            at: if a.me.alive() { player.pos } else { a.me.fell },
            alive: a.me.alive() && !a.bench,
        });
        for (i, b) in a.bots.iter().enumerate() {
            bodies.push(Body {
                who: i + 1,
                team: b.fighter.team,
                at: b.pos(),
                alive: b.fighter.alive(),
            });
        }
        let void = a.def.void_m.unwrap_or(f32::NEG_INFINITY);
        let land = |p: Vec3| voxel_ground(store, p.x, p.z, p.y + 1.0).map_or(p, |(y, _)| Vec3::new(p.x, y, p.z));
        let lost = |p: Vec3| p.y < void || hurt_at(store, p, 0.3) > 0.0;
        let mut news = self.step(dt, &bodies, land, lost);
        let (played, length) = a.round.clock();
        let tier = self.tier_at(played, length);
        if tier > self.tier {
            self.tier = tier;
            news.push(Event::Worth(self.rate(tier)));
        }
        if !self.closing && length > CLOSING_S * 1.5 && length - played <= CLOSING_S {
            self.closing = true;
            news.push(Event::Closing);
        }
        if let State::Held(who) = self.state {
            let got = self.earn(dt, self.rate(self.tier));
            if let Some(s) = a.score_of(who) {
                s.relic += got;
                s.relic_s += dt;
            }
        }
        a.round.holder = self.holder();
        for e in &news {
            self.log.push((a.now, *e));
            self.heard(a, e);
        }
    }

    /// A side's relic points.
    fn totals(&self, a: &Arena) -> Option<[u32; 2]> {
        let mut t = [0u32; 2];
        for (i, (_, s)) in a.scores().iter().enumerate() {
            if let Some(side) = a.team_of(i) {
                t[(side as usize).min(1)] += s.relic;
            }
        }
        Some(t)
    }

    fn points(&self, s: &Score) -> Option<u32> {
        Some(s.relic)
    }

    fn carrier(&self, who: usize) -> bool {
        self.state == State::Held(who)
    }

    /// The relic on its point with the point's ring under it, on the floor,
    /// or on its holder's back.
    fn instances(&self, a: &Arena, _player: &Player, alpha: f32, shells: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        if let Some(h) = self.home.filter(|_| self.placed) {
            out.extend(hold::placed(shells + avatar::STAND_M, models, h + Vec3::Y * 0.03, 0.0, Quat::IDENTITY, GOLD).map(|(m, i)| (m, i.glass(0.8))));
        }
        let Some((at, yaw, k)) = self.draw_at(a, alpha) else { return };
        out.extend(hold::sized(shells + avatar::RELIC_M, models, at, yaw, Quat::IDENTITY, GOLD, k));
    }

    /// A tall column over it wherever it is, so it can be found from across
    /// the map; brighter once it has left its point.
    fn overlay(&self, a: &Arena, _player: &Player, out: &mut lur_scene::overlay::Overlay) {
        let Some((at, _, _)) = self.draw_at(a, 1.0) else { return };
        let k = if self.state == State::AtRest { 0.25 } else { 0.5 };
        for i in 0..BEACON_BANDS {
            let up = |n: usize| at + Vec3::Y * (1.5 + 6.0 * n as f32 / BEACON_BANDS as f32);
            let fade = 1.0 - i as f32 / BEACON_BANDS as f32;
            out.line(up(i), up(i + 1), 0.12 * fade.max(0.3), [GOLD[0], GOLD[1], GOLD[2], k * fade]);
        }
    }

    /// Everybody knows where the relic is, held or not.
    fn marks(&self, a: &Arena, player: &Player, out: &mut Vec<Mark>) {
        if a.round.frozen() || self.home.is_none() {
            return;
        }
        let far = |p: Vec3| format!("{:.0} M", (p - player.pos).length());
        let ink = [GOLD[0], GOLD[1], GOLD[2], 0.95];
        match self.state {
            State::Held(0) => {}
            State::Held(who) => {
                if let Some(b) = a.bots.get(who - 1) {
                    let ink = match b.fighter.team {
                        Some(t) => round::TEAM_INK[(t as usize).min(1)],
                        None => ink,
                    };
                    out.push(Mark {
                        at: b.pos() + Vec3::Y * (b.height() * b.fighter.size + 0.45),
                        ink,
                        label: format!("{} HAS THE RELIC", b.name.to_uppercase()),
                    });
                }
            }
            State::AtRest => {
                if let Some(h) = self.home {
                    out.push(Mark {
                        at: h + Vec3::Y * 1.2,
                        ink,
                        label: format!("RELIC {}", far(h)),
                    });
                }
            }
            State::Down { at, .. } => out.push(Mark {
                at: at + Vec3::Y,
                ink,
                label: format!("RELIC DOWN {}", far(at)),
            }),
        }
    }

    /// A gold border while the player holds it: everybody is after you.
    fn hud_under(&self, v: &Seen, hud: &mut Hud, w: f32, h: f32, s: f32) {
        if self.state != State::Held(0) || v.seat != 0 {
            return;
        }
        let pulse = 0.35 + 0.15 * (v.sh.elapsed() * 4.0).sin();
        let c = [GOLD[0], GOLD[1], GOLD[2], pulse];
        let t = (4.0 * s).max(2.0);
        hud.rect(0.0, 0.0, w, t, c);
        hud.rect(0.0, h - t, w, t, c);
        hud.rect(0.0, 0.0, t, h, c);
        hud.rect(w - t, 0.0, t, h, c);
    }

    /// Top middle: the clock (a team match's board already has it), where
    /// the relic is and what it is worth, and in a deathmatch the player's
    /// points against the leader's.
    fn hud_standing(&self, v: &Seen, hud: &mut Hud, w: f32, _h: f32, s: f32) {
        let a = v.sh;
        let cx = (w * 0.5).floor();
        let mut y = (8.0 * s).floor();
        let teams = v.me.team.is_some();
        if teams {
            // Under the team board's numbers.
            y += 22.0 * s;
        } else {
            let left = a.round.left().unwrap_or(0.0);
            let clock = format!("{}:{:02}", (left / 60.0) as u32, (left % 60.0) as u32);
            let big = s * 1.8;
            let wc = Hud::text_width(&clock, big);
            let ink = if left <= CLOSING_S { [1.0, 0.55, 0.4, 0.95] } else { [1.0, 0.97, 0.94, 0.9] };
            hud.label(cx - wc * 0.5 + s, y + s, big, [0.0, 0.0, 0.0, 0.5], &clock);
            hud.label(cx - wc * 0.5, y, big, ink, &clock);
            y += 22.0 * s;
        }
        let rate = self.rate(self.tier);
        let state = match self.state {
            State::AtRest => "RELIC AT REST".to_string(),
            State::Held(0) => "YOU HOLD THE RELIC".to_string(),
            State::Held(who) => format!("HELD BY {}", a.name_of(who)),
            State::Down { left, .. } => format!("RELIC DOWN {:.0}", left.ceil()),
        };
        let line = format!("{state}   X{rate}");
        let ws = Hud::text_width(&line, s);
        hud.label(cx - ws * 0.5, y, s, [GOLD[0], GOLD[1], GOLD[2], 0.95], &line);
        if teams {
            return;
        }
        // The player against whoever leads the rest.
        y += 12.0 * s;
        let mine = a.me.score.relic;
        let best = a.bots.iter().enumerate().filter_map(|(i, b)| v.rules.row(a, i).map(|n| (n, b.fighter.score.relic))).max_by_key(|(_, p)| *p);
        let line = match best {
            Some((n, p)) if p >= mine => format!("YOU {mine}   {n} {p}"),
            Some((_, p)) => format!("YOU {mine}   LEAD BY {}", mine - p),
            None => format!("YOU {mine}"),
        };
        let wl = Hud::text_width(&line, s);
        hud.label(cx - wl * 0.5, y, s, [1.0, 0.96, 0.9, 0.85], &line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relic() -> Relic {
        let mut r = Relic::new(Params { return_s: 5.0, ..Params::default() });
        r.home = Some(Vec3::ZERO);
        r.placed = true;
        r
    }

    fn body(who: usize, x: f32, alive: bool) -> Body {
        Body {
            who,
            team: None,
            at: Vec3::new(x, 0.0, 0.0),
            alive,
        }
    }

    fn step(r: &mut Relic, bodies: &[Body]) -> Vec<Event> {
        r.step(0.1, bodies, |p| p, |_| false)
    }

    #[test]
    fn whoever_reaches_it_takes_it_and_drops_it_where_they_die() {
        let mut r = relic();
        assert!(step(&mut r, &[body(1, 5.0, true)]).is_empty());
        // The nearer of two takes it.
        assert_eq!(step(&mut r, &[body(1, 1.0, true), body(2, 0.5, true)]), vec![Event::Taken { by: 2 }]);
        assert_eq!(r.holder(), Some(2));
        // Nobody takes it off a living holder.
        assert!(step(&mut r, &[body(1, 0.0, true), body(2, 9.0, true)]).is_empty());
        // Down where the holder fell, and another picks it up there.
        let e = step(&mut r, &[body(1, 0.0, true), body(2, 9.0, false)]);
        assert_eq!(e[0], Event::Dropped { by: 2, at: Vec3::new(9.0, 0.0, 0.0) });
        assert!(matches!(r.state, State::Down { .. }));
        assert_eq!(step(&mut r, &[body(1, 8.5, true)]), vec![Event::Taken { by: 1 }]);
    }

    #[test]
    fn it_goes_back_when_lost_or_left_lying() {
        let mut r = relic();
        step(&mut r, &[body(1, 0.0, true)]);
        // Into the void (or the lava): back at once.
        let e = r.step(0.1, &[body(1, 3.0, false)], |p| p, |_| true);
        assert_eq!(e, vec![Event::Dropped { by: 1, at: Vec3::new(3.0, 0.0, 0.0) }, Event::Returned { lost: true }]);
        assert_eq!(r.state, State::AtRest);
        // Left lying for return_s: back on its own.
        step(&mut r, &[body(1, 0.0, true)]);
        step(&mut r, &[body(1, 20.0, false)]);
        let mut back = Vec::new();
        for _ in 0..60 {
            back.extend(step(&mut r, &[body(1, 40.0, true)]));
        }
        assert_eq!(back, vec![Event::Returned { lost: false }]);
        assert_eq!(r.state, State::AtRest);
    }

    #[test]
    fn it_is_worth_more_by_thirds_and_pays_whole_points() {
        let r = relic();
        assert_eq!([r.tier_at(0.0, 300.0), r.tier_at(99.0, 300.0), r.tier_at(100.0, 300.0), r.tier_at(299.0, 300.0), r.tier_at(400.0, 300.0)], [0, 0, 1, 2, 2]);
        assert_eq!([r.rate(0), r.rate(1), r.rate(2), r.rate(9)], [1, 2, 3, 3]);
        let mut r = relic();
        // Ten seconds at 2 a second in sixtieths: 20 points, none lost to
        // rounding.
        let got: u32 = (0..600).map(|_| r.earn(1.0 / 60.0, 2)).sum();
        assert!((19..=20).contains(&got), "{got}");
    }

    #[test]
    fn the_params_take_a_map_point_and_refuse_a_typo() {
        let p: Params = serde_json::from_value(serde_json::json!({"rates": [1, 3], "points": {"porch": [1.0, 2.0, 3.0]}})).unwrap();
        assert_eq!(p.rates, vec![1, 3]);
        assert_eq!(p.minutes, 5.0);
        assert!(serde_json::from_value::<Params>(serde_json::json!({"rate": [1]})).is_err());
    }

    /// The match: a relic round on the two-bot floor, its clock, its board
    /// sorted by relic points, and the tie that goes to the holder.
    #[test]
    fn a_relic_match_is_won_on_points_and_a_tie_by_the_holder() {
        let mut def = super::super::tests::with_bots();
        def.time_s = 90.0;
        def.mutators = vec![crate::world::fields::MutatorOn {
            name: "relic".into(),
            title: "The relic".into(),
            hooks: vec![(NAME.into(), serde_json::json!({"bounty": 4}))],
        }];
        let rules = super::super::rules::for_def(&def);
        let r = rules.round(&def);
        assert_eq!(r.left(), Some(90.0));
        assert_eq!(r.target(), None);
        assert_eq!(rules.points(&Score { relic: 7, kills: 1, ..Default::default() }), Some(7));

        let row = |relic: u32, kills: u32| Score { relic, kills, ..Default::default() };
        let names = |b: &[(String, Score)]| b.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>();
        let board = vec![("YOU".to_string(), row(10, 9)), ("RIG".to_string(), row(30, 0)), ("SLAG".to_string(), row(30, 2))];
        let end = |holder: Option<usize>| {
            let mut r = rules.round(&def);
            r.holder = holder;
            r.tick(91.0, [0, 0], &board, &[None, None, None]);
            r.order().unwrap()
        };
        // Most points first, whatever the kills.
        assert_eq!(names(&board), vec!["YOU", "RIG", "SLAG"]);
        assert_eq!(end(Some(1)), vec!["RIG", "SLAG", "YOU"], "the holder takes a tie");
        assert_eq!(end(None), vec!["SLAG", "RIG", "YOU"], "nobody holding it: the kills decide");
        // In a team match the side's total, and a level total goes to the
        // holder's side.
        let mut r = rules.round(&def);
        r.holder = Some(1);
        r.tick(91.0, [40, 40], &board, &[Some(0), Some(1), Some(0)]);
        assert_eq!(r.winning_side(), Some(1));
    }
}
