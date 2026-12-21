//! The race's side of the weapons (`arms.rs`): who carries what, who fires
//! it and where, and what the hits do to the karts. Karts `0..humans` are
//! the people's, kart `humans + i` is rival `i`.

use super::arms::{assist, Harm, Item, Look, Pose, Slot, BLOCK_GAP, BLOCK_ROW, BLOCK_SHARE, KART_SIZE, TURNED_SECS};
use super::{boost_kick, Bot, Race, Wheel, NAMES};
use crate::juice::{RaceMoment as Moment, Rival};
use crate::player::Player;
use crate::vehicle::{Controls, Vehicle};
use glam::{Quat, Vec2, Vec3};

/// The pickups: how big each is drawn, and how far over the road it turns.
const PICKUP_SIZE: f32 = 2.2;
/// The shield's bubble round a kart (avatar `BUBBLE_M`): the scale it is
/// drawn at, about 2.8 m across and 2.4 m high, and how far its pivot sits
/// under the kart's middle, so it is a dome over the kart and its driver.
const SHIELD_SIZE: f32 = 1.7;
const SHIELD_DROP: f32 = 0.95;
/// How far the gun reaches for a kart to bend onto (how far ahead a rival
/// fires it is its brain's), and how far along the road it takes the
/// road's rise or fall to aim along, metres.
const GUN_ASSIST: f32 = 90.0;
const GUN_AIM_AHEAD: f32 = 40.0;

/// The edge of a slipstream rail's voxels, metres (the thrown block's model
/// is half a metre).
const RAIL_VOXEL: f32 = 0.25;

/// How much a thrown block's grey model is brightened by its kart's colour.
const BLOCK_TINT: f32 = 2.0;

/// Which way an item goes: the usual way (weapons ahead, goo and blocks
/// dropped behind), behind, or (goo and blocks) thrown ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Aim {
    Usual,
    Back,
    Ahead,
}

/// How far back the gun and rocket look for a kart to fire behind at,
/// metres.
const BACK_GUN: f32 = 45.0;
const BACK_ROCKET: f32 = 50.0;
/// How far off the line a rocket is fired along a kart can be for it to
/// lock on, degrees (the player's, then a rival's), and how far off, metres.
const LOCK_CONE: f32 = 12.0;
const LOCK_CONE_RIVAL: f32 = 25.0;
const LOCK_RANGE: f32 = 90.0;
/// The climb an unlocked rocket steers at, as a slope (about 2 degrees),
/// so it clears gentle rises in the road ahead.
const UNLOCKED_LIFT: f32 = 0.035;
/// Seconds a rival holds a weapon with nobody ahead before it fires back.
const REAR_PATIENCE: f32 = 3.0;
/// A chasing kart (`Brain::chase`) drops what it carries behind only with
/// nobody this many metres behind it.
const CHASE_CLEAR: f32 = 40.0;
/// How far off a rocket locked on a kart its brain notices it, and how
/// close it lets it come before dropping a block in its way, metres.
const LOCK_SEEN: f32 = 60.0;
const DODGE_BLOCK: f32 = 30.0;
/// A gravity well lobbed ahead: m/s forward over the kart's own speed, and
/// up. At racing speed it lands 25 to 40 m ahead.
const WELL_THROW: f32 = 14.0;
/// A rival dashes out of a rocket's way when it is this close, and into a
/// kart this far across from it, metres.
const DODGE_DASH_M: f32 = 12.0;
const DASH_REACH: f32 = 3.2;
/// A rival lunges forward for speed only with no kart this near, metres.
const LUNGE_CLEAR: f32 = 25.0;
const WELL_UP: f32 = 7.0;
/// Hull points lost before a rival mends rather than ram dashes, and hull
/// left under which it counts itself battered: puts its shield up sooner
/// and drives for a wrench.
const BOT_MEND: f32 = 30.0;
pub(super) const BATTERED: f32 = 50.0;
/// Hull points a hit must take for chips of the kart to fly off it: less is
/// a round of the gun, which throws sparks only.
const CHIPS_AT: f32 = 4.0;

/// `KART_WEAR=1` to `3` draws every kart that battered whatever its hull,
/// for looking at the battered bodies.
fn wear_override() -> Option<u8> {
    lur_base::knob::KART_WEAR.parse()
}

/// How far down the field (0 leading, 1 last) the next kart to reach `s`
/// metres round a lap of `length` is, from each kart's distance round and
/// how far down the field it is.
fn next_place(field: &[(f32, f32)], s: f32, length: f32) -> f32 {
    let ahead = |at: f32| (s - at).rem_euclid(length);
    field.iter().min_by(|a, b| ahead(a.0).total_cmp(&ahead(b.0))).map_or(0.5, |f| f.1)
}

/// A kart's nose, level, and the way the player is looking (`look`), if
/// that is well away from it (the mouse in the chase camera): items go that
/// way, and looking back fires back.
fn nose_and_away(pose: &Pose, look: Option<Vec3>) -> (Vec3, Option<Vec3>) {
    let nose = Vec3::new(pose.fwd.x, 0.0, pose.fwd.z).normalize_or(pose.fwd);
    let away = look.map(|l| Vec3::new(l.x, 0.0, l.z).normalize_or(nose)).filter(|l| l.dot(nose) < 20f32.to_radians().cos());
    (nose, away)
}

/// Half the width of the brackets round a kart `d` metres off: never too
/// small to see a long way off.
fn lock_half(d: f32) -> f32 {
    1.5f32.max(d * 0.035)
}

/// The colour of the player's rocket lock: amber for one to be had, red for
/// a rocket on its way.
fn lock_ink(away: bool) -> [f32; 4] {
    if away {
        [1.0, 0.2, 0.15, 1.0]
    } else {
        [1.0, 0.75, 0.15, 0.95]
    }
}

/// Kart `k`'s car: a person's (one for each of `w`), then the rivals'.
pub(super) fn kart<'b>(bots: &'b mut [Bot], w: &'b mut [Wheel<'_>], k: usize) -> Option<&'b mut Vehicle> {
    let humans = w.len();
    match w.get_mut(k) {
        Some(wh) => wh.ride.car_mut(),
        None => bots.get_mut(k - humans).map(|b| &mut b.car),
    }
}

/// The people's names on the HUD when there is more than one of them.
const SEATS: [&str; 4] = ["P1", "P2", "P3", "P4"];

impl Race {
    /// Kart `k`'s name on the HUD: "YOU" for one person on their own, P1 and
    /// on for several, and a rival by its colour (`kart_colour`).
    pub(super) fn name(&self, k: usize) -> &'static str {
        if k < self.humans {
            if self.humans == 1 {
                "YOU"
            } else {
                SEATS[k % SEATS.len()]
            }
        } else {
            NAMES[(k - 1) % NAMES.len()]
        }
    }

    /// Kart `k` as the juice layer is told of it.
    pub(super) fn rival(&self, k: usize) -> Rival {
        let [r, g, b, _] = crate::vehicle::draw::kart_colour(k);
        Rival { name: self.name(k), ink: [r, g, b] }
    }

    /// Where every kart is, for the weapons.
    pub(super) fn poses(&mut self, w: &[Wheel]) {
        let mut p = Vec::with_capacity(self.karts());
        for (wh, pl) in w.iter().zip(&self.pilots) {
            p.push(wh.ride.car().map_or(Pose::default(), |c| Pose {
                pos: c.pos(),
                fwd: c.forward(),
                up: c.up(),
                on: pl.laps.ghost <= 0.0 && pl.laps.finish.is_none(),
                vel: c.b.vel,
            }));
        }
        for b in &self.bots {
            p.push(Pose {
                pos: b.car.pos(),
                fwd: b.car.forward(),
                up: b.car.up(),
                on: !b.ghost && !b.home() && b.laps.ghost <= 0.0,
                vel: b.car.b.vel,
            });
        }
        self.arms.poses = p;
        let n = self.karts();
        self.harm.resize(n, Harm::default());
        self.tally.resize(n, Default::default());
        self.last_blast.resize(n, Item::Rocket);
        self.slots.resize(n, Slot::Empty);
        self.spare.resize(n, Slot::Empty);
        self.perks.resize(n, Default::default());
        for (t, p) in self.tally.iter_mut().zip(&self.perks) {
            t.driver = p.driver.name();
        }
        self.reload.resize(n, 0.0);
        self.targets.resize(n, None);
        self.held_t.resize(n, 0.0);
        self.arms.aims.resize(n, None);
    }

    /// Kart `k`'s driver's perk (drivers.rs).
    pub(super) fn perk(&self, k: usize) -> super::drivers::Perk {
        self.perks.get(k).copied().unwrap_or_default()
    }

    /// Distance round the track from kart `a` to kart `b`, metres: positive
    /// when `b` is ahead.
    fn gap(&self, a: usize, b: usize) -> f32 {
        self.laps_of(b).progress - self.laps_of(a).progress
    }

    /// Whether kart `k` is chasing (`Brain::chase`): not leading, and the
    /// leader, still racing, more than its brain's `chase` seconds ahead at
    /// the last checkpoint both have passed.
    pub(super) fn chasing(&self, k: usize) -> bool {
        let chase = self.brains.get(k).copied().unwrap_or_default().chase;
        if chase <= 0.0 || self.laps_of(k).finish.is_some() {
            return false;
        }
        match self.standings().first() {
            Some(&(lead, _, None)) if lead != k => self.check_gap(lead, k).is_some_and(|g| g > chase),
            _ => false,
        }
    }

    /// Whether kart `k` is riding a rail now, anybody's.
    pub(super) fn on_rail(&self, k: usize) -> bool {
        let (Some(pose), Some(p)) = (self.arms.poses.get(k), self.laps_of(k).place) else { return false };
        pose.on && self.arms.rails.iter().any(|l| l.rides(&self.track, p, &self.arms.rules))
    }

    /// Distance off the centreline of kart `k`, metres.
    fn lane(&self, k: usize) -> f32 {
        self.laps_of(k).place.map_or(0.0, |p| p.off)
    }

    /// How far round the lap kart `k` is, metres.
    fn lap_s(&self, k: usize) -> f32 {
        self.laps_of(k).place.map_or(0.0, |p| p.s)
    }

    /// The boxes, everyone's use of what they carry, and the
    /// guided shells' aims, once a step while racing.
    pub(super) fn fight(&mut self, w: &mut [Wheel], dt: f32) {
        let n = self.karts();
        for k in 0..n {
            if self.chasing(k) {
                if let Some(t) = self.tally.get_mut(k) {
                    t.chase_s += dt;
                }
            }
        }
        // Uses measured long enough: what each gained on its pack.
        let clock = self.clock;
        let (done, left): (Vec<_>, Vec<_>) = std::mem::take(&mut self.gains).into_iter().partition(|g| clock - g.t0 >= super::tally::GAIN_S);
        self.gains = left;
        for g in done {
            if g.pack.is_empty() {
                continue;
            }
            let them = g.pack.iter().map(|&(j, p)| self.laps_of(j).progress - p).sum::<f32>() / g.pack.len() as f32;
            let mine = self.laps_of(g.k).progress - g.mine;
            let t = &mut self.tally[g.k];
            t.gain[g.item] += mine - them;
            t.gain_n[g.item] += 1;
        }
        // The pickups: an item into an empty slot, a wrench onto a damaged
        // kart at once. One a kart has no use for stays where it is.
        // A driver with two slots takes one into the second as well.
        // A kart a mutator bars from the boxes (the bounty) takes nothing:
        // the box stays for the next.
        let barred: Vec<bool> = (0..n).map(|k| !self.takes_items(k)).collect();
        let (slots, spare, perks, harm, all) = (&self.slots, &self.spare, &self.perks, &self.harm, self.arms.all);
        let wants = |k: usize, item: Item| !barred.get(k).copied().unwrap_or(false) && match item {
            Item::Repair => harm.get(k).is_some_and(|h| h.damage > 0.0),
            _ => !all && (slots.get(k) == Some(&Slot::Empty) || (perks.get(k).is_some_and(|p| p.slots > 1) && spare.get(k) == Some(&Slot::Empty))),
        };
        // A pickup that comes back, or that nobody can see, is filled for the
        // next kart to reach it:
        // each kart still racing, by how far round it is and how far down
        // the field.
        let field: Vec<(f32, f32)> = self
            .standings()
            .iter()
            .enumerate()
            .filter(|(_, &(k, _, fin))| fin.is_none() && !self.ghosted(k))
            .map(|(place, &(k, _, _))| (self.lap_s(k), place as f32 / (n - 1).max(1) as f32))
            .collect();
        let (box_at, length) = (&self.box_at, self.track.length);
        let next = |i: usize| next_place(&field, box_at[i].0, length);
        // A run's deck fills the boxes the player is the next kart to reach
        // (run.rs).
        if self.arms.deck.is_some() {
            let me = self.pilots[0].laps.finish.is_none().then(|| self.lap_s(0));
            self.arms.deck_next = box_at.iter().map(|b| me.is_some_and(|m| super::run::player_next(&field, m, b.0, length))).collect();
            self.arms.settle_deck(next);
        }
        self.arms.look_back = self.pilots.iter().map(|p| p.look_back).collect();
        self.arms.reach = self.perks.iter().map(|p| p.pickup).collect();
        for (k, item) in self.arms.boxes_taken(dt, wants, next) {
            // A run deck's card: a fault instead of the item.
            let card = self.arms.card_of(k);
            if self.card_fault(k, card) {
                continue;
            }
            self.tally[k].picked[super::tally::ix(item)] += 1;
            if item == Item::Repair {
                let mend = self.arms.rules.hull_repair * self.perk(k).mend;
                self.harm[k].hurt(&self.arms.rules, -mend);
                if let Some(p) = self.pilots.get_mut(k) {
                    p.moments.push(Moment::Repaired);
                }
            } else if self.slots[k] == Slot::Empty {
                self.slots[k] = Slot::Have(item, item.uses(&self.arms.rules));
                // A driver with two slots, both empty, fills both from one
                // box: the second drawn for its place in the field.
                if self.perk(k).slots > 1 && self.spare[k] == Slot::Empty {
                    let back = self.standings().iter().position(|s| s.0 == k).unwrap_or(0) as f32 / (n - 1).max(1) as f32;
                    let more = self.arms.draw_extra(back);
                    if more.row().carried {
                        self.spare[k] = Slot::Have(more, more.uses(&self.arms.rules));
                        self.tally[k].picked[super::tally::ix(more)] += 1;
                    }
                }
            } else {
                self.spare[k] = Slot::Have(item, item.uses(&self.arms.rules));
            }
            if k < self.humans {
                let pick = if item == Item::Repair { crate::noises::Pick::Health } else { crate::noises::Pick::Weapon };
                crate::noises::emit(crate::noises::Noise::ear(crate::noises::Kind::Pickup(pick), 0.6));
            }
            self.card_plus(k, item, card);
        }
        for k in 0..n {
            // The second item moves up once the first is used.
            if self.slots[k] == Slot::Empty && self.spare[k] != Slot::Empty {
                self.slots[k] = std::mem::replace(&mut self.spare[k], Slot::Empty);
                self.held_t[k] = 0.0;
            }
            // One item for everyone, handed out again 3 s after it is used.
            if let Some(item) = self.arms.only.filter(|_| self.slots[k] == Slot::Empty && self.reload[k] <= 0.0) {
                self.slots[k] = Slot::Have(item, item.uses(&self.arms.rules));
                self.reload[k] = 3.0;
            }
            if self.arms.all && !matches!(self.slots[k], Slot::Have(..)) {
                let item = match self.pilots.get(k) {
                    Some(p) => Item::WEAPONS[p.pick % Item::WEAPONS.len()],
                    None => self.arms.roll_weapon(),
                };
                self.slots[k] = Slot::Have(item, item.uses(&self.arms.rules));
            }
            self.reload[k] = (self.reload[k] - dt).max(0.0);
        }
        if self.arms.all {
            for h in 0..self.humans {
                if let Slot::Have(i, _) = self.slots[h] {
                    let want = Item::WEAPONS[self.pilots[h].pick % Item::WEAPONS.len()];
                    if i != want {
                        self.slots[h] = Slot::Have(want, want.uses(&self.arms.rules));
                    }
                }
            }
        }

        // The small boost on Shift: short and slow to come back, and only
        // with nothing carried (ride.rs `race_boost`).
        for (h, wh) in w.iter_mut().enumerate() {
            wh.ride.race_boost = Some((
                self.arms.rules.small_boost_s,
                self.arms.rules.small_boost_refill_s,
                self.slots[h] == Slot::Empty && self.pilots[h].laps.finish.is_none(),
            ));
        }

        // Each person: the left button or the right, pressed or held.
        for h in 0..self.humans {
            let p = &mut self.pilots[h];
            let (trigger, ahead, steer) = (p.trigger, p.ahead, p.steer);
            let pressed = (trigger && !p.trigger_was) || (ahead && !p.ahead_was);
            (p.trigger_was, p.ahead_was) = (trigger, ahead);
            if p.laps.finish.is_some() || self.harm[h].spin > 0.0 {
                continue;
            }
            if let Slot::Have(item, _) = self.slots[h] {
                let go = if item.held() { (trigger || ahead) && self.reload[h] <= 0.0 } else { pressed };
                if go {
                    let aim = self.my_aim(h);
                    let look = if aim == Aim::Back { -self.arms.poses[h].fwd } else { w[h].player.forward() };
                    self.use_item(h, item, Some(look), aim, w);
                }
            } else if pressed && self.harm[h].dash_cd <= 0.0 {
                // Nothing carried: the right button mends a damaged kart, and
                // otherwise either button ram dashes, the way the steering is
                // held, or straight on. A driver with no ram dash mends on
                // either.
                if (ahead || !self.perk(h).rams()) && self.harm[h].damage > 0.0 {
                    self.mend_dash(h, w);
                } else {
                    let side = if steer.abs() > 0.3 { steer.signum() } else { 0.0 };
                    self.ram_dash(h, side, w);
                }
            }
        }
        // The rivals, by what is round them, and the autopilots as rivals.
        // With KART_ARMS=all a weapon held a while unused is swapped, so
        // every weapon gets tried.
        for k in 0..n {
            if self.pilots.get(k).is_some_and(|p| p.autopilot.is_none()) {
                continue;
            }
            if self.arms.all && self.held_t[k] > 6.0 {
                let item = self.arms.roll_weapon();
                self.slots[k] = Slot::Have(item, item.uses(&self.arms.rules));
                self.held_t[k] = 0.0;
            }
            let out = self.laps_of(k).finish.is_some() || self.ghosted(k);
            if out || self.harm[k].spin > 0.0 {
                continue;
            }
            let Slot::Have(item, _) = self.slots[k] else {
                self.held_t[k] = 0.0;
                if self.bot_mends(k) {
                    self.mend_dash(k, w);
                    self.harm[k].dash_cd *= self.brains.get(k).map_or(1.0, |b| b.dash_rest);
                } else if let Some((side, kind)) = self.bot_dash(k) {
                    self.ram_dash(k, side, w);
                    self.harm[k].dash_cd *= self.brains.get(k).map_or(1.0, |b| b.dash_rest);
                    self.tally[k].dash_tries[kind] += 1;
                    self.measure(k, 12 + kind);
                }
                continue;
            };
            self.held_t[k] += dt;
            if self.reload[k] <= 0.0 {
                // Last near an elimination: spend it now, forward.
                let aim = if self.hurry(k) && !item.row().drops { Some(Aim::Usual) } else { self.bot_wants(k, item) };
                if let Some(aim) = aim {
                    self.use_item(k, item, None, aim, w);
                }
            }
        }

        // Each guided shell steers after its kart's target, or the way the
        // player looks (or the kart points) held level with a little lift:
        // the chase camera looks down at the road a few metres ahead, and a
        // rocket steered at that point goes into the road.
        let level = |d: Vec3, or: Vec3| (Vec3::new(d.x, 0.0, d.z).normalize_or(or) + Vec3::Y * UNLOCKED_LIFT).normalize();
        for k in 0..n {
            let pose = self.arms.poses[k];
            let eye = pose.pos + Vec3::Y * 0.6;
            self.arms.aims[k] = match self.targets[k] {
                // Locked: at the kart itself (a way of zero is a point to
                // steer at, combat.rs `steer_shell`).
                Some(t) if self.arms.poses.get(t).is_some_and(|p| p.on) => Some((self.arms.poses[t].pos + Vec3::Y * 0.3, Vec3::ZERO)),
                _ if k < w.len() => Some((eye, level(w[k].player.forward(), pose.fwd))),
                _ => Some((eye, level(pose.fwd, Vec3::Z))),
            };
        }
    }

    /// Whether rival `k` uses `item` now, and which way: the gun at a kart
    /// close ahead in line, a rocket or disc at a kart ahead, goo or a block
    /// for one close behind, a boost on a straight, a shield after holding
    /// it a while, overdrive at once. Its brain may also fire back at a kart
    /// close behind, throw goo or a block ahead onto a kart's line, put the
    /// shield up when a kart behind is armed, and keep overdrive for a
    /// straight. Chasing (`chasing`), it fires and throws only forward.
    fn bot_wants(&self, k: usize, item: Item) -> Option<Aim> {
        let n = self.karts();
        let me = self.arms.poses[k];
        let brain = self.brains.get(k).copied().unwrap_or_default();
        let others = || (0..n).filter(move |&j| j != k && self.arms.poses[j].on);
        let usual = |yes: bool| yes.then_some(Aim::Usual);
        // Forward fire first; back only once the item has been held a while
        // with nobody to shoot ahead, so karts in front take most of it.
        let patient = self.held_t[k] > REAR_PATIENCE;
        // Chasing a leader who got away: nothing fired back into the pack,
        // and nothing dropped on a kart close behind.
        let chasing = self.chasing(k);
        let clear_behind = || !others().any(|j| (-CHASE_CLEAR..0.0).contains(&self.gap(k, j)));
        let or_back = |ahead: bool, back: bool| {
            if ahead {
                Some(Aim::Usual)
            } else if brain.rear_fire && patient && back && !chasing {
                Some(Aim::Back)
            } else {
                None
            }
        };
        let s = self.lap_s(k);
        let straight = || (0..8).all(|i| self.track.curve_at(s + i as f32 * 6.0).abs() < 1.0 / 70.0);
        // A rocket locked on it: the shield or overdrive turns it, a block
        // dropped behind may take it.
        if brain.rocket_dodge {
            if let Some(d) = self.locked_on(k) {
                match item {
                    Item::Shield | Item::Overdrive => return Some(Aim::Usual),
                    Item::Block if d < DODGE_BLOCK => return Some(Aim::Usual),
                    _ => {}
                }
            }
        }
        // Carried long enough: used now, whoever is near.
        // Chasing, what drops behind waits until nobody is close behind.
        if brain.use_by > 0.0 && self.held_t[k] > brain.use_by {
            if !(chasing && item.row().drops) || clear_behind() {
                return Some(Aim::Usual);
            }
        }
        // A kart a mutator puts a price on (the bounty), ahead and in reach:
        // that one first.
        if let Some(t) = self.wanted().filter(|&t| t != k && self.arms.poses.get(t).is_some_and(|p| p.on)) {
            let reach = match item {
                Item::Rocket => brain.rocket_range * 1.5,
                Item::Gun => brain.gun_range,
                Item::Disc => 40.0,
                Item::Ripple => 120.0,
                _ => 0.0,
            };
            if (2.0..reach).contains(&self.gap(k, t)) {
                return Some(Aim::Usual);
            }
        }
        match item {
            Item::Gun => or_back(
                assist(&self.arms.poses, k, me.pos, me.fwd, brain.gun_cone.to_radians(), brain.gun_range).is_some_and(|(t, _)| self.gap(k, t) > 0.0),
                brain.rear_fire && assist(&self.arms.poses, k, me.pos, -me.fwd, 8f32.to_radians(), BACK_GUN).is_some(),
            ),
            Item::Rocket => or_back(
                assist(&self.arms.poses, k, me.pos, me.fwd, brain.rocket_cone.to_radians(), brain.rocket_range).is_some_and(|(t, _)| self.gap(k, t) > 0.0),
                brain.rear_fire && assist(&self.arms.poses, k, me.pos, -me.fwd, 25f32.to_radians(), BACK_ROCKET).is_some(),
            ),
            Item::Disc => or_back(others().any(|j| (5.0..40.0).contains(&self.gap(k, j))), others().any(|j| (-30.0..-5.0).contains(&self.gap(k, j)))),
            Item::Goo | Item::Block => {
                let in_line = |j: usize| (self.lane(j) - self.lane(k)).abs() < 2.5;
                if chasing {
                    // Thrown onto the line of a kart to be passed, else
                    // dropped once nobody is close behind, to free the slot.
                    return if brain.throw_ahead && others().any(|j| (8.0..30.0).contains(&self.gap(k, j)) && in_line(j)) {
                        Some(Aim::Ahead)
                    } else {
                        usual(patient && clear_behind())
                    };
                }
                if others().any(|j| (-15.0..-2.0).contains(&self.gap(k, j)) && in_line(j)) {
                    Some(Aim::Usual)
                } else if brain.throw_ahead && others().any(|j| (8.0..30.0).contains(&self.gap(k, j)) && in_line(j)) && !others().any(|j| (-25.0..0.0).contains(&self.gap(k, j))) {
                    Some(Aim::Ahead)
                } else {
                    None
                }
            }
            Item::Boost => usual(straight()),
            Item::Shield => {
                let armed = |j: usize| matches!(self.slots.get(j), Some(Slot::Have(i, _)) if i.row().fired_ahead);
                let threat = brain.shield_react && others().any(|j| (-40.0..-3.0).contains(&self.gap(k, j)) && armed(j));
                // Battered, it hides behind the shield sooner.
                let hold = if self.harm[k].hull() < BATTERED { brain.shield_hold * 0.4 } else { brain.shield_hold };
                usual(self.held_t[k] > hold || threat)
            }
            Item::Overdrive => usual(!brain.over_straight || straight()),
            Item::Repair => Some(Aim::Usual),
            // Dropped on a kart close behind, else lobbed into a pack ahead.
            Item::Well => {
                if chasing {
                    return if others().any(|j| (15.0..45.0).contains(&self.gap(k, j))) {
                        Some(Aim::Ahead)
                    } else {
                        usual(patient && clear_behind())
                    };
                }
                if others().any(|j| (-20.0..-3.0).contains(&self.gap(k, j))) {
                    Some(Aim::Usual)
                } else if others().any(|j| (15.0..45.0).contains(&self.gap(k, j))) {
                    Some(Aim::Ahead)
                } else {
                    None
                }
            }
            // Up the lane at a kart ahead in it, or back at one behind.
            Item::Ripple => {
                let in_lane = |j: usize| (self.lane(j) - self.lane(k)).abs() < 3.0;
                or_back(
                    others().any(|j| (6.0..120.0).contains(&self.gap(k, j)) && in_lane(j)),
                    others().any(|j| (-60.0..-6.0).contains(&self.gap(k, j)) && in_lane(j)),
                )
            }
            // On a straight, or at once when damaged.
            Item::Rail => usual(straight() || self.harm[k].damage > 20.0),
        }
    }

    /// Start measuring what use `ix` (`Tally::gain`'s index) gains kart `k`
    /// on the karts within `PACK_M`.
    fn measure(&mut self, k: usize, ix: usize) {
        let n = self.karts();
        let pack = (0..n).filter(|&j| j != k && self.arms.poses[j].on && self.gap(k, j).abs() < super::tally::PACK_M).map(|j| (j, self.laps_of(j).progress)).collect();
        self.gains.push(super::tally::Gain { item: ix, k, t0: self.clock, mine: self.laps_of(k).progress, pack });
    }

    /// Kart `k` kicks sideways (`side` -1 left, 1 right) or, with `side` 0,
    /// lunges forward; a kart it meets in the next `dash_s` is shoved the
    /// same way (`rammed`).
    fn ram_dash(&mut self, k: usize, side: f32, w: &mut [Wheel]) {
        let p = self.perk(k);
        if !p.rams() {
            return;
        }
        let r = &self.arms.rules;
        let (cool, kick, lunge, secs) = (r.dash_cool * p.dash_cool, r.dash_side * p.kick, r.dash_lunge * p.kick, r.dash_s);
        let Some(car) = kart(&mut self.bots, w, k) else { return };
        let fwd = car.forward();
        let nose = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::NEG_Z);
        // Right of the nose, level, in (x, z) with z south.
        let right = Vec3::new(-nose.z, 0.0, nose.x);
        let way = if side == 0.0 { nose } else { right * side };
        car.b.vel += way * if side == 0.0 { lunge } else { kick };
        let at = car.pos();
        let h = &mut self.harm[k];
        h.dash_cd = cool;
        h.dashing = secs;
        h.dash_way = way;
        crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, at, 0.5));
        if let Some(wh) = w.get_mut(k) {
            wh.ride.jolt(3.0);
        }
    }

    /// Kart `k` patches itself up instead of dashing: `ItemRules::mend` hull
    /// back, on the ram dash's cooldown.
    fn mend_dash(&mut self, k: usize, w: &mut [Wheel]) {
        let p = self.perk(k);
        let r = &self.arms.rules;
        let (mend, cool) = (r.mend * p.mend, r.dash_cool * p.dash_cool);
        self.harm[k].hurt(r, -mend);
        self.harm[k].dash_cd = cool;
        self.tally[k].mends += 1;
        let at = self.arms.poses[k].pos;
        crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Pickup(crate::noises::Pick::Health), at, 0.5));
        if let (Some(p), Some(wh)) = (self.pilots.get_mut(k), w.get_mut(k)) {
            p.moments.push(Moment::Mended);
            wh.ride.jolt(1.5);
        }
    }

    /// Whether rival `k`, carrying nothing, mends now rather than ram
    /// dashing: when it has lost a good part of its hull and no rocket is
    /// about to land on it (it would dash out of the way of that).
    fn bot_mends(&self, k: usize) -> bool {
        let h = self.harm[k];
        if h.dash_cd > 0.0 || h.damage < BOT_MEND || h.wreck > 0.0 {
            return false;
        }
        let brain = self.brains.get(k).copied().unwrap_or_default();
        !(brain.dash_dodge && self.locked_on(k).is_some_and(|d| d < DODGE_DASH_M))
    }

    /// Whether rival `k`, carrying nothing, ram dashes now, which way (-1
    /// left, 1 right, 0 forward) and for what (`tally::DASH_*`): out of the
    /// way of a rocket close on it, into a kart alongside that isn't in
    /// overdrive (that would spin the rammer), or forward for speed on a
    /// straight with nobody near. Its brain says which of these it does.
    fn bot_dash(&self, k: usize) -> Option<(f32, usize)> {
        use super::tally::{DASH_DODGE, DASH_LUNGE, DASH_RAM};
        if self.harm[k].dash_cd > 0.0 || !self.perk(k).rams() {
            return None;
        }
        let brain = self.brains.get(k).copied().unwrap_or_default();
        let me = self.arms.poses[k];
        let nose = Vec3::new(me.fwd.x, 0.0, me.fwd.z).normalize_or(Vec3::NEG_Z);
        let right = Vec3::new(-nose.z, 0.0, nose.x);
        if brain.dash_dodge && self.locked_on(k).is_some_and(|d| d < DODGE_DASH_M) {
            // Away from the road's middle, where there is room.
            return Some((if self.lane(k) > 0.0 { -1.0 } else { 1.0 }, DASH_DODGE));
        }
        let n = self.karts();
        let s = self.lap_s(k);
        let half = self.track.width_at(s) * 0.5;
        // A driver whose rams hit hard (`Perk::ram`) reaches further for
        // them, and rams even while chasing.
        let bully = self.perk(k).ram > 1.0;
        let reach = if bully { DASH_REACH * 1.4 } else { DASH_REACH };
        let near = || (0..n).filter(move |&j| j != k && self.arms.poses[j].on).map(move |j| (j, self.arms.poses[j].pos - me.pos));
        // `lane` runs the same way as `right` along the road.
        let ram = near()
            .filter(|&(j, d)| {
                let side = d.dot(right);
                d.y.abs() < 1.5
                    && d.dot(nose).abs() < 1.5
                    && (1.2..reach).contains(&side.abs())
                    && self.harm.get(j).is_none_or(|h| h.over <= 0.0)
                    && (brain.dash_edge <= 0.0 || half - self.lane(j) * side.signum() < brain.dash_edge)
            })
            .map(|(_, d)| d.dot(right).signum())
            .next();
        // Chasing, it doesn't trade rams with the karts round it.
        if let Some(side) = ram.filter(|_| bully || !self.chasing(k)) {
            return Some((side, DASH_RAM));
        }
        if !brain.dash_lunge || self.bot_of(k).is_none() || near().any(|(_, d)| d.length() < LUNGE_CLEAR) {
            return None;
        }
        let car = &self.bots.get(self.bot_of(k)?)?.car;
        let v = Vec2::new(car.b.vel.x, car.b.vel.z).length();
        let straight = (0..8).all(|i| self.track.curve_at(s + i as f32 * 6.0).abs() < 1.0 / 70.0);
        let on_road = self.lane(k).abs() < half - 1.5;
        (straight && on_road && car.grounded > 0 && car.drift.is_none() && v > car.spec.top_speed * 0.7).then_some((0.0, DASH_LUNGE))
    }

    /// Which way person `h`'s item would go now. The stick or S held back,
    /// or looking behind: behind. The stick held forward or the right
    /// button: goo or a block thrown ahead.
    fn my_aim(&self, h: usize) -> Aim {
        let p = &self.pilots[h];
        if p.stick_back || p.look_back {
            Aim::Back
        } else if p.stick_ahead || p.ahead {
            Aim::Ahead
        } else {
            Aim::Usual
        }
    }

    /// A rocket fired by kart `k` now: where from, the way it goes, and the
    /// kart it locks on, if there is one near enough that way. `look` and
    /// `aim` are `use_item`'s.
    fn rocket_shot(&self, k: usize, look: Option<Vec3>, aim: Aim) -> (Vec3, Vec3, Option<usize>) {
        let pose = self.arms.poses[k];
        let (nose, away) = nose_and_away(&pose, look);
        let way = if aim == Aim::Back { -nose } else { away.unwrap_or(nose) };
        let from = pose.pos + Vec3::Y * 0.6;
        let cone = if k < self.humans { LOCK_CONE } else { LOCK_CONE_RIVAL };
        // A rival locks on the bounty kart where it is ahead and anywhere
        // near the way it fires.
        if let Some(t) = self.wanted().filter(|&t| t != k && k >= self.humans && aim != Aim::Back) {
            if let Some(p) = self.arms.poses.get(t).filter(|p| p.on) {
                let to = p.pos - from;
                if to.length() < LOCK_RANGE && to.normalize_or_zero().dot(way) > (cone * 2.0).to_radians().cos() {
                    return (from, to.normalize_or(way), Some(t));
                }
            }
        }
        match assist(&self.arms.poses, k, from, way, cone.to_radians(), LOCK_RANGE) {
            Some((t, w)) => (from, w, Some(t)),
            None => (from, way, None),
        }
    }

    /// The kart person `h`'s rocket is after, or the one it would lock on
    /// if fired now, and whether it is on its way.
    pub(super) fn my_lock(&self, h: usize, player: &Player) -> Option<(usize, bool)> {
        if self.pilots.get(h).is_none_or(|p| p.laps.finish.is_some()) || self.arms.poses.len() <= h {
            return None;
        }
        let on = |t: &usize| self.arms.poses.get(*t).is_some_and(|p| p.on);
        if self.arms.combat.shells.iter().any(|s| s.guide > 0.0 && !s.stuck && s.by == h) {
            if let Some(t) = self.targets.get(h).copied().flatten().filter(on) {
                return Some((t, true));
            }
        }
        match self.slots.get(h) {
            Some(Slot::Have(Item::Rocket, _)) => self.rocket_shot(h, Some(player.forward()), self.my_aim(h)).2.map(|t| (t, false)),
            _ => None,
        }
    }

    /// Brackets round the kart `my_lock` names, over everything: amber for
    /// one a rocket would lock on, red once one is after it.
    pub(super) fn draw_lock(&self, h: usize, player: &Player, out: &mut lur_scene::overlay::Overlay) {
        let Some((t, away)) = self.my_lock(h, player) else { return };
        let at = self.arms.poses[t].pos + Vec3::Y * 0.4;
        let to = at - self.arms.poses[h].pos;
        let right = Vec3::new(-to.z, 0.0, to.x).normalize_or(Vec3::X);
        let d = to.length();
        let half = lock_half(d) * if away { 1.0 + 0.12 * (self.clock * 12.0).sin() } else { 1.0 };
        let (arm, width) = (half * 0.45, 0.06f32.max(d * 0.003));
        let ink = lock_ink(away);
        for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let corner = at + right * (x * half) + Vec3::Y * (y * half);
            out.line_on_top(corner, corner - right * (x * arm), width, ink);
            out.line_on_top(corner, corner - Vec3::Y * (y * arm), width, ink);
        }
    }

    /// The word under the brackets.
    pub(super) fn lock_mark(&self, h: usize, player: &Player) -> Option<crate::modes::Mark> {
        let (t, away) = self.my_lock(h, player)?;
        let label = if away { format!("LOCKED ON {}", self.name(t)) } else { "ROCKET LOCK".to_string() };
        let at = self.arms.poses[t].pos;
        let under = Vec3::Y * (lock_half(at.distance(self.arms.poses[h].pos)) * 1.3 - 0.4);
        Some(crate::modes::Mark {
            at: at - under,
            ink: lock_ink(away),
            label,
        })
    }

    /// How far off the nearest guided rocket after kart `k` is, metres, if
    /// one is within `LOCK_SEEN`.
    pub(super) fn locked_on(&self, k: usize) -> Option<f32> {
        self.incoming(k).map(|(d, _)| d)
    }

    /// That rocket's distance and where it is.
    fn incoming(&self, k: usize) -> Option<(f32, Vec3)> {
        let at = self.arms.poses.get(k)?.pos;
        self.arms
            .combat
            .shells
            .iter()
            .filter(|s| s.guide > 0.0 && !s.stuck && s.by != k && self.targets.get(s.by) == Some(&Some(k)))
            .map(|s| (s.pos.distance(at), s.pos))
            .filter(|&(d, _)| d < LOCK_SEEN)
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The rocket after person `h`: where it is and how near, 0 to 1.
    pub(super) fn threat(&self, h: usize) -> Option<(Vec3, f32)> {
        self.incoming(h).map(|(d, at)| (at, 1.0 - d / LOCK_SEEN))
    }

    /// Kart `k` uses `item`; `look` is where the player is looking (None for
    /// a rival). Weapons are aimed for a kart, not for a crosshair: along
    /// the nose or the road unless the player looks well away, and onto a
    /// kart near the line.
    fn use_item(&mut self, k: usize, item: Item, look: Option<Vec3>, aim: Aim, w: &mut [Wheel]) {
        let pose = self.arms.poses[k];
        let (nose, away) = nose_and_away(&pose, look);
        let back = aim == Aim::Back || away.is_some_and(|l| l.dot(nose) < -0.3);
        let up = Vec3::Y;
        // A gun's every round is a use; the rest once a press.
        self.tally[k].used[super::tally::ix(item)] += 1;
        if item.row().blow.is_some() {
            self.last_blast[k] = item;
        }
        // Measured once a burst for the gun: not again while one is.
        let ix = super::tally::ix(item);
        let burst = !(item.held() && self.gains.iter().any(|g| g.k == k && g.item == ix));
        self.tally[k].pressed(burst);
        if burst {
            self.measure(k, ix);
        }
        match item {
            Item::Gun => {
                // Behind: out of the back of the kart, along the road behind.
                let (way, reach) = if back { (-nose, -GUN_AIM_AHEAD) } else { (nose, GUN_AIM_AHEAD) };
                let from = pose.pos + way * 1.1 * KART_SIZE + up * 0.5;
                // Along the road's own rise and fall ahead, not the kart's
                // pitch, which on a crest or in a dip puts the rounds into
                // the road a few metres off.
                let s = self.lap_s(k);
                let along = match (self.track.height_at(s), self.track.height_at(s + reach)) {
                    (Some(a), Some(b)) => (way + Vec3::Y * ((b - a) / GUN_AIM_AHEAD)).normalize_or(way),
                    _ => way,
                };
                let dir = assist(&self.arms.poses, k, from, along, 8f32.to_radians(), GUN_ASSIST).map_or(along, |(_, w)| w);
                self.arms.shoot(k, item, from, from, dir);
                self.reload[k] = self.arms.gap(item);
            }
            Item::Rocket => {
                let (from, dir, lock) = self.rocket_shot(k, look, aim);
                self.targets[k] = lock;
                if let Some(t) = self.targets[k].filter(|&t| t < self.humans && t != k) {
                    let rival = self.rival(k);
                    self.pilots[t].moments.push(Moment::RocketLock(rival));
                }
                self.arms.shoot(k, item, from, from + dir * 1.4, dir);
            }
            Item::Disc => {
                // Straight out of the nose (or the tail), not along the
                // road: in a drift the road's way is off to one side of the
                // kart and the disc left it at that angle. The edge of the
                // track turns it up the road soon enough.
                let straight = if back { -nose } else { nose };
                let dir = away.filter(|_| !back).unwrap_or(straight);
                let from = pose.pos + up * 0.5;
                self.arms.shoot(k, item, from, from + dir * 1.5, dir);
            }
            Item::Goo | Item::Block if aim == Aim::Ahead => {
                // Lobbed high over the nose and well ahead of the kart's own
                // speed, so it lands on the road 15 to 30 m in front.
                let vel = kart(&mut self.bots, w, k).map_or(Vec3::ZERO, |c| Vec3::new(c.b.vel.x, 0.0, c.b.vel.z));
                let from = pose.pos + nose * 1.9 * KART_SIZE + up * 0.9;
                let dir = (nose * 0.6 + up * 0.8).normalize();
                for off in block_row(item, nose) {
                    self.arms.throw(k, item, from + off, from + off, dir, vel + nose * 16.0 + up * 5.0);
                }
                self.reload[k] = 0.4;
            }
            Item::Goo | Item::Block => {
                let from = pose.pos - nose * 1.7 * KART_SIZE + up * 0.6;
                let dir = (-nose * 0.6 - up * 0.4).normalize();
                for off in block_row(item, nose) {
                    self.arms.shoot(k, item, from + off, from + off, dir);
                }
                self.reload[k] = 0.4;
            }
            Item::Boost => {
                if let Some(car) = kart(&mut self.bots, w, k) {
                    boost_kick(car, self.arms.rules.boost_s);
                }
                if let Some(p) = self.pilots.get_mut(k) {
                    p.moments.push(Moment::Boost(crate::noises::Kick::Item));
                }
            }
            Item::Shield => {
                self.harm[k].shield = self.arms.rules.shield_s;
                crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Pickup(crate::noises::Pick::Armour), pose.pos, 0.8));
                if let Some(p) = self.pilots.get_mut(k) {
                    p.moments.push(Moment::ShieldUp);
                }
            }
            Item::Overdrive => self.harm[k].over = self.arms.rules.overdrive_s,
            Item::Repair => {
                let mend = self.arms.rules.hull_repair * self.perk(k).mend;
                self.harm[k].hurt(&self.arms.rules, -mend);
            }
            Item::Well => {
                // Lobbed like goo but further, 20 to 40 m up the road at
                // racing speed; else dropped just behind.
                let vel = kart(&mut self.bots, w, k).map_or(Vec3::ZERO, |c| Vec3::new(c.b.vel.x, 0.0, c.b.vel.z));
                let well = if aim == Aim::Ahead {
                    super::traps::Well::new(pose.pos + nose * 1.9 * KART_SIZE + up * 0.9, vel + nose * WELL_THROW + up * WELL_UP, k)
                } else {
                    super::traps::Well::new(pose.pos - nose * 1.7 * KART_SIZE + up * 0.6, vel * 0.2 - nose * 2.0 + up * 2.0, k)
                };
                self.arms.wells.push(well);
                self.reload[k] = 0.4;
            }
            Item::Ripple => {
                let s = self.lap_s(k);
                let dir = if back { -1.0 } else { 1.0 };
                let y = pose.pos.y - 0.4;
                self.arms.ripples.push(super::traps::Ripple::new(k, s + dir * 2.0, self.lane(k), dir, y));
                crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, pose.pos, 0.8));
            }
            Item::Rail => {
                self.arms.rails.retain(|r| r.by != k);
                let rail = super::traps::Rail::new(k, self.lap_s(k), &self.arms.rules);
                self.arms.rails.push(rail);
                crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Pickup(crate::noises::Pick::Armour), pose.pos, 0.8));
            }
        }
        if let Slot::Have(i, left) = self.slots[k] {
            self.slots[k] = if left > 1 { Slot::Have(i, left - 1) } else { Slot::Empty };
        }
        self.held_t[k] = 0.0;
    }

    /// Kart `who` has just spun out (`Harm::spin_out`), hit by kart `by`:
    /// it loses a good part of its speed (`spin_keep`) and any drift or boost, and the player
    /// hears and is told.
    fn spun(&mut self, w: &mut [Wheel], who: usize, by: usize) {
        let keep = 1.0 - (1.0 - self.arms.rules.spin_keep) * self.perk(who).knock;
        if let Some(car) = kart(&mut self.bots, w, who) {
            let v = car.b.vel;
            car.b.vel = Vec3::new(v.x * keep, v.y, v.z * keep);
            car.drift = None;
            car.boost_for(0.0);
            crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, car.pos(), 0.9));
        }
        let at = |k: usize| self.arms.poses.get(k).map_or(Vec3::ZERO, |p| p.pos);
        self.hits.push((by, who));
        if who < self.humans {
            let m = Moment::HitBy { rival: self.rival(by), at: at(by) };
            self.pilots[who].moments.push(m);
            w[who].ride.jolt(10.0);
        }
        if by < self.humans && by != who {
            let m = Moment::Hit { rival: self.rival(who), at: at(who) };
            self.pilots[by].moments.push(m);
        }
    }

    /// What a hit by kart `by` on kart `who` is worth against its usual:
    /// `hull_ahead` when `who` is further round the race, and by how much
    /// damage `who`'s driver takes (`Perk::harm`).
    fn more(&self, by: usize, who: usize) -> f32 {
        let n = self.karts();
        let ahead = if by < n && by != who && self.gap(by, who) > 0.0 { self.arms.rules.hull_ahead } else { 1.0 };
        ahead * self.perk(who).harm
    }

    /// Kart `who` has just lost hull to kart `by` (`by` may be no kart, or
    /// itself), from `was` points lost: chips and sparks fly, a wreck is
    /// played out, and the player sees what they did or what was done to
    /// them.
    fn struck(&mut self, w: &mut [Wheel], who: usize, by: usize, was: f32) {
        let h = self.harm[who];
        let points = h.damage - was;
        let wrecked = h.wreck > 0.0 && h.damage >= super::arms::HULL && was < super::arms::HULL;
        if points <= 0.0 && !wrecked {
            return;
        }
        self.hits.push((by, who));
        let at = self.arms.poses.get(who).map_or(Vec3::ZERO, |p| p.pos) + Vec3::Y * 0.5;
        let vel = kart(&mut self.bots, w, who).map_or(Vec3::ZERO, |c| c.b.vel);
        self.course.burst("impact_sparks", at, (points / 8.0).clamp(0.6, 2.5));
        if points >= CHIPS_AT {
            self.course.burst("kart_chips", at, (points / 12.0).clamp(0.6, 2.5));
        }
        let me = by < self.humans && by != who;
        if me {
            let m = Moment::Damaged { who, rival: self.rival(who), at, vel, points };
            self.pilots[by].moments.push(m);
        }
        if wrecked {
            self.wrecked(w, who, by, at);
            return;
        }
        // Into the last quarter of its hull.
        let low = super::arms::HULL * 0.75;
        if was < low && h.damage >= low {
            if me {
                let m = Moment::Crippled { rival: self.rival(who), at };
                self.pilots[by].moments.push(m);
            }
            if let Some(p) = self.pilots.get_mut(who) {
                p.moments.push(Moment::HullLow);
            }
        }
    }

    /// Kart `who`'s hull has run out (`Harm::hurt` has it spinning): it
    /// loses most of its speed, parts of it fly, and the player is told.
    fn wrecked(&mut self, w: &mut [Wheel], who: usize, by: usize, at: Vec3) {
        let n = self.karts();
        self.tally[who].wrecked += 1;
        if by < n && by != who {
            self.tally[by].wrecks += 1;
        }
        let keep = 1.0 - (1.0 - self.arms.rules.wreck_keep) * self.perk(who).knock;
        if let Some(car) = kart(&mut self.bots, w, who) {
            let v = car.b.vel;
            car.b.vel = Vec3::new(v.x * keep, v.y.max(0.0) + 3.0, v.z * keep);
            car.drift = None;
            car.boost_for(0.0);
        }
        crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Slam, at, 1.0));
        for (name, amount) in [("burst_sparks", 1.5), ("kart_chips", 3.0), ("burst_flash", 0.8)] {
            self.course.burst(name, at, amount);
        }
        if who < self.humans {
            let rival = (by < n && by != who).then(|| self.rival(by));
            self.pilots[who].moments.push(Moment::WreckedBy { rival, at });
            let ride = &mut *w[who].ride;
            ride.jolt(14.0);
            ride.rumble = ride.rumble.max(1.0);
        }
        if by < self.humans && by != who {
            let m = Moment::Wrecked { rival: self.rival(who), at };
            self.pilots[by].moments.push(m);
        }
    }

    /// Hull points a second kart `k` mends now for being behind the
    /// leader: `regen_max` at `regen_gap_s` or more behind, by time at the
    /// leader's average speed, none in the lead, none just after a hit or
    /// while wrecked, none once home.
    pub(super) fn regen(&self, k: usize) -> f32 {
        let r = &self.arms.rules;
        let h = self.harm[k];
        if h.damage <= 0.0 || h.wreck > 0.0 || h.since_hit < r.regen_wait_s || r.regen_max <= 0.0 || self.laps_of(k).finish.is_some() {
            return 0.0;
        }
        let n = self.karts();
        let lead = (0..n).filter(|&j| self.laps_of(j).finish.is_none() && !self.ghosted(j)).map(|j| self.laps_of(j).progress).fold(f32::MIN, f32::max);
        let behind = lead - self.laps_of(k).progress;
        if behind <= 0.0 || self.clock <= 1.0 {
            return 0.0;
        }
        let pace = (lead / self.clock).max(10.0);
        r.regen_max * (behind / pace / r.regen_gap_s.max(0.1)).clamp(0.0, 1.0)
    }

    /// A kart over half wrecked crackles: arcs of blue-white sparks from
    /// its body now and then, and bits dropping off it when it is nearly
    /// gone. Nothing like smoke, which is the drift's.
    fn sputter(&mut self, k: usize, dt: f32) {
        let h = &mut self.harm[k];
        let wear = h.wear();
        h.arc -= dt;
        if wear < 2 || h.arc > 0.0 || !self.arms.poses[k].on {
            return;
        }
        // Each kart on its own beat, from its number and the clock.
        let jitter = ((k as f32 * 12.9898 + self.clock * 78.233).sin() * 43758.547).fract().abs();
        h.arc = if wear >= 3 { 0.2 } else { 0.55 } * (0.6 + 0.8 * jitter);
        let at = self.arms.poses[k].pos + self.arms.poses[k].up * 0.6;
        self.course.burst("kart_arcs", at, if wear >= 3 { 1.4 } else { 0.8 });
        if wear >= 3 && jitter > 0.5 {
            self.course.burst("kart_bits", at, 1.0);
        }
    }

    /// Overdrive: a kart in it spins any kart it touches that isn't, as a
    /// heavy hit would (a shield turns it). `touched` is each pair of karts
    /// that met this step.
    pub(super) fn rammed(&mut self, w: &mut [Wheel], touched: &[(usize, usize)]) {
        // A ram dash under way slams the kart it meets the way it was going.
        for &(a, b) in touched {
            for (by, who) in [(a, b), (b, a)] {
                let Some(h) = self.harm.get(by).copied().filter(|h| h.dashing > 0.0) else { continue };
                self.harm[by].dashing = 0.0;
                self.tally[by].dashes += 1;
                let (pb, pw) = (self.perk(by), self.perk(who));
                let shove = h.dash_way * self.arms.rules.dash_shove * pb.kick * pw.knock.max(0.5);
                // It dents what it meets, unless a shield or overdrive turns it.
                let them = self.harm[who];
                if them.shield <= 0.0 && them.over <= 0.0 {
                    let more = self.more(by, who);
                    let was = them.damage;
                    let r = &self.arms.rules;
                    self.harm[who].hurt(r, r.hull_ram * pb.ram * more);
                    self.tally[by].dash_dmg += self.harm[who].damage - was;
                    self.struck(w, who, by, was);
                }
                if let Some(car) = kart(&mut self.bots, w, who) {
                    car.b.vel += shove;
                }
                if let Some(wh) = w.get_mut(who) {
                    wh.ride.jolt(6.0);
                }
            }
        }
        for &(a, b) in touched {
            let over = |k: usize| self.harm.get(k).is_some_and(|h| h.over > 0.0);
            let (by, who) = match (over(a), over(b)) {
                (true, false) => (a, b),
                (false, true) => (b, a),
                _ => continue,
            };
            let r = &self.arms.rules;
            let heavy = self.perks.get(who).is_some_and(|p| p.spin <= 0.0);
            if !heavy && self.harm.get_mut(who).is_some_and(|h| h.spin_out(r)) {
                self.tally[by].rams += 1;
                self.tally[by].spins[super::tally::ix(Item::Overdrive)] += 1;
                self.tally[who].spun += 1;
                self.spun(w, who, by);
            }
        }
    }

    /// What the hits since last step did, and what being hit, slowed or in
    /// overdrive does to each kart this step.
    pub(super) fn harmed(&mut self, w: &mut [Wheel], dt: f32) {
        let n = self.karts();
        let hits = std::mem::take(&mut self.arms.hits);
        for h in hits {
            // A kart out (ELIMINATION) does nothing more: what it had in
            // the air when it went lands on nobody.
            if h.who >= n || self.is_gone(h.by) {
                continue;
            }
            let more = self.more(h.by, h.who);
            let what = self.arms.item_of(&h, self.last_blast.get(h.by).copied().unwrap_or(Item::Rocket));
            let r = &self.arms.rules;
            let was = self.harm[h.who].damage;
            let (spun, slow, knock) = if self.arms.is_disc(&h) {
                self.harm[h.who].graze(r, more)
            } else {
                let points = self.harm[h.who].hull_of(r, &h, what) * more;
                self.harm[h.who].take(r, &h, points)
            };
            // A steady driver loses less speed to it (`Perk::knock`).
            let steady = self.perk(h.who).knock;
            let (slow, knock) = (slow * steady, knock * steady);
            let wrecked = spun && self.harm[h.who].wreck > 0.0;
            // A driver too heavy to spin (`Perk::spin` 0) staggers instead,
            // losing half what a spin would cost; a wreck still wrecks it.
            let stagger = spun && !wrecked && self.perk(h.who).spin <= 0.0;
            let spun = if stagger {
                let g = &mut self.harm[h.who];
                g.spin = 0.0;
                g.immune = self.arms.rules.spin_grace_s;
                false
            } else {
                spun
            };
            let item = (h.by < n && h.by != h.who).then_some(what);
            if let Some(item) = item {
                let i = super::tally::ix(item);
                if spun || slow > 0.0 || knock != Vec3::ZERO {
                    let by = &mut self.tally[h.by];
                    by.hits[i] += 1;
                    by.struck(h.who, item.held());
                    by.dmg[i] += self.harm[h.who].damage - was;
                    by.slow[i] += slow;
                    self.tally[h.who].taken += 1;
                } else {
                    self.tally[h.who].turned += 1;
                }
                if spun {
                    self.tally[h.by].spins[i] += 1;
                    self.tally[h.who].spun += 1;
                }
            }
            self.struck(w, h.who, h.by, was);
            if spun && !wrecked {
                self.spun(w, h.who, h.by);
            }
            let keep = 1.0 - (1.0 - self.arms.rules.spin_keep) * 0.5;
            if let Some(car) = kart(&mut self.bots, w, h.who) {
                if stagger {
                    car.b.vel.x *= keep;
                    car.b.vel.z *= keep;
                    crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, car.pos(), 0.8));
                }
                if slow > 0.0 {
                    let flat = Vec3::new(car.b.vel.x, 0.0, car.b.vel.z);
                    let v = flat.length();
                    if v > 0.1 {
                        car.b.vel -= flat / v * slow.min(v);
                    }
                }
                car.b.vel += knock;
            }
        }
        // Each rail moves with its kart.
        for i in 0..self.arms.rails.len() {
            let by = self.arms.rails[i].by;
            self.arms.rails[i].s = self.lap_s(by);
        }
        for k in 0..n {
            let pose = self.arms.poses[k];
            let place = self.laps_of(k).place;
            let r = &self.arms.rules;
            // On a slipstream rail, anybody's.
            let on_rail = pose.on && place.is_some_and(|p| self.arms.rails.iter().any(|l| l.rides(&self.track, p, r)));
            // Caught by a ripple's crest: thrown up, drift gone. A shield or
            // overdrive turns it; each ripple throws a kart once.
            let mut thrown = false;
            let mut thrower = 0;
            if let Some(p) = place.filter(|_| pose.on) {
                for rp in &mut self.arms.ripples {
                    if rp.by != k && rp.caught & (1 << k) == 0 && rp.height(r) > 0.3 && rp.catches(&self.track, p, pose.pos.y) {
                        rp.caught |= 1 << k;
                        thrown = true;
                        thrower = rp.by;
                    }
                }
            }
            let thrown = thrown && !(self.harm[k].shield > 0.0 || self.harm[k].over > 0.0) && !self.is_gone(thrower);
            if thrown && thrower < n {
                self.tally[thrower].hits[super::tally::ix(Item::Ripple)] += 1;
                self.tally[thrower].struck(k, false);
                self.tally[k].taken += 1;
            }
            if on_rail {
                self.tally[k].rail_s += dt;
            }
            // The wells' pull, all of them together, but never more than
            // one well's at its strongest; none on the kart that threw it.
            let pull: Vec3 = if pose.on { self.arms.wells.iter().filter(|w| w.pulling(r) && w.by != k).map(|w| w.pull(pose.pos, r)).sum() } else { Vec3::ZERO };
            let steady = self.perk(k).knock;
            let pull = pull.clamp_length_max(r.well_pull) * steady;
            let (rail_top, rail_push, rail_heal, lift) = (r.rail_top, r.rail_push, r.hull_rail, r.ripple_lift * steady);
            // Mending: on a rail, and slowly anywhere behind the leader.
            let heal = (if on_rail { rail_heal } else { 0.0 } + self.regen(k)) * self.perk(k).mend;
            if heal > 0.0 {
                self.harm[k].hurt(&self.arms.rules, -heal * dt);
            }
            if let Some(car) = kart(&mut self.bots, w, k) {
                // A pull turns and drags a kart but never takes it past its
                // top speed: one swung through a well's middle would come out
                // faster than it went in.
                let before = Vec3::new(car.b.vel.x, 0.0, car.b.vel.z).length();
                car.b.vel += pull * dt;
                let after = Vec3::new(car.b.vel.x, 0.0, car.b.vel.z).length();
                let most = before.max(car.spec.top_speed);
                if after > most {
                    car.b.vel.x *= most / after;
                    car.b.vel.z *= most / after;
                }
                if thrown {
                    car.b.vel.y = car.b.vel.y.max(0.0) + lift;
                    if steady >= 0.5 {
                        car.drift = None;
                    }
                    crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, pose.pos, 0.8));
                }
                let flat = Vec3::new(car.b.vel.x, 0.0, car.b.vel.z);
                if on_rail && flat.length() < car.spec.top_speed * rail_top && car.grounded > 0 {
                    let fwd = car.forward();
                    car.b.vel += Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero() * rail_push * dt;
                }
            }
            if let (true, Some(wh)) = (thrown, w.get_mut(k)) {
                wh.ride.jolt(8.0);
            }
            // Running over a block: it breaks, and the kart rattles over it,
            // damaged, slower, and held slow for a moment after. Overdrive,
            // the shield and a rail smash through it unharmed.
            // One block of a row costs `BLOCK_SHARE` of the rules' numbers;
            // a second one adds to it, up to the whole row's.
            let block_by = if pose.on { self.arms.run_into_block(k, pose.pos, pose.fwd) } else { None };
            if let Some(by) = block_by.filter(|_| self.harm[k].over <= 0.0 && self.harm[k].shield <= 0.0 && !on_rail) {
                let more = self.more(by, k);
                let was = self.harm[k].damage;
                let r = &self.arms.rules;
                let steady = self.perk(k).knock;
                let (keep, hop) = (1.0 - (1.0 - r.block_keep) * BLOCK_SHARE * steady, r.block_hop * steady);
                self.harm[k].hurt(r, r.hull_block * BLOCK_SHARE * more);
                if by < n && by != k && !self.is_gone(by) {
                    let i = super::tally::ix(Item::Block);
                    self.tally[by].hits[i] += 1;
                    self.tally[by].struck(k, false);
                    self.tally[by].dmg[i] += self.harm[k].damage - was;
                    self.tally[k].taken += 1;
                }
                let r = &self.arms.rules;
                self.harm[k].slowed = (self.harm[k].slowed + r.block_slow_s * BLOCK_SHARE * steady).min(r.block_slow_s);
                if let Some(car) = kart(&mut self.bots, w, k) {
                    let v = car.b.vel;
                    car.b.vel = Vec3::new(v.x * keep, v.y.max(0.0) + hop, v.z * keep);
                }
                self.struck(w, k, by, was);
                crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, pose.pos, 0.7));
                if let (Some(p), Some(wh)) = (self.pilots.get_mut(k), w.get_mut(k)) {
                    p.moments.push(Moment::Block);
                    wh.ride.jolt(6.0);
                    wh.ride.rumble = wh.ride.rumble.max(0.4);
                }
            }
            self.sputter(k, dt);
            // A steady driver's spins are shorter: counted down faster and
            // turned faster, so it still comes out facing ahead.
            let quick = 1.0 / self.perk(k).spin.max(0.1);
            if self.harm[k].spin > 0.0 {
                self.harm[k].spin = (self.harm[k].spin - dt * (quick - 1.0)).max(0.0);
            }
            let h = self.harm[k];
            let (spin_s, over_top, over_push, slow_top) = (self.arms.rules.spin_s / quick, self.arms.rules.overdrive_top, self.arms.rules.overdrive_push, self.arms.rules.block_slow_top);
            let Some(car) = kart(&mut self.bots, w, k) else { continue };
            car.loose = h.spin > 0.0;
            car.wear = wear_override().unwrap_or(h.wear());
            if h.spin > 0.0 {
                // A full turn over the spin, about the kart's own up.
                let turn = std::f32::consts::TAU / spin_s.max(0.1) * dt;
                car.b.rot = (Quat::from_rotation_y(turn) * car.b.rot).normalize();
            }
            let top = car.spec.top_speed;
            let flat = Vec3::new(car.b.vel.x, 0.0, car.b.vel.z);
            let v = flat.length();
            if h.over > 0.0 && v < top * over_top && car.grounded > 0 {
                let fwd = car.forward();
                car.b.vel += Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero() * over_push * dt;
            }
            // Held slow after a block: speed over the cap is braked off at
            // 25 m/s², so it drags down rather than snapping.
            let cap = top * slow_top;
            if h.slowed > 0.0 && v > cap {
                let to = (v - 25.0 * dt).max(cap);
                car.b.vel.x *= to / v;
                car.b.vel.z *= to / v;
            }
        }
        for h in &mut self.harm {
            h.cool(&self.arms.rules, dt);
        }
        for (k, wh) in w.iter_mut().enumerate() {
            let harm = self.harm.get(k);
            let ride = &mut *wh.ride;
            ride.flash = harm.is_some_and(|h| h.flashing());
            ride.chrome = harm.map_or(0.0, |h| h.chrome());
            // Each person's controls while spun; none at all once home
            // (`ride.hold`).
            let p = &self.pilots[k];
            if p.laps.finish.is_some() {
                ride.auto = None;
            } else if harm.is_some_and(|h| h.spin > 0.0) {
                ride.auto = Some(Controls::default());
            } else if p.autopilot.is_none() {
                ride.auto = None;
            }
        }
    }
}

impl Race {
    /// What the weapons did this tick, for `Game`'s sounds and effects.
    pub fn combat_cues(&mut self) -> Vec<crate::combat::Cue> {
        self.arms.combat.take_cues()
    }

    /// The bursts lighting the road for a moment, for `Game`'s lamps.
    pub fn flashes(&self) -> Vec<(Vec3, f32, [f32; 3], f32)> {
        self.arms.combat.flashes().chain(self.gantry_glow()).collect()
    }

    /// The shells in the air, drawn as the shooter draws them, and the item
    /// boxes, turning and bobbing in a colour that cycles through the items'.
    pub(super) fn arms_instances(&self, player: &Player, alpha: f32, weapons: usize, models: &[crate::models::Model], out: &mut Vec<(usize, crate::models::Instance)>) {
        use crate::models::Instance;
        let eye = player.eye(alpha);
        for s in &self.arms.combat.shells {
            let Some(md) = models.get(weapons + s.look) else { continue };
            if (s.pos - eye).length() < 0.22 {
                continue;
            }
            // A block in the air in its kart's colour, over its grey steel.
            let tint = if s.spoil > 0.0 {
                let [r, g, b, _] = crate::vehicle::draw::kart_colour(s.by);
                [r * BLOCK_TINT, g * BLOCK_TINT, b * BLOCK_TINT]
            } else {
                [1.0; 3]
            };
            let d = s.vel.normalize_or(Vec3::NEG_Z);
            let yaw = (-d.x).atan2(-d.z);
            let rot = Quat::from_rotation_x(d.y.asin()) * Quat::from_rotation_z(s.spin);
            out.push((
                weapons + s.look,
                Instance {
                    pos_yaw: [s.pos.x, s.pos.y, s.pos.z, yaw],
                    info: [md.voxel, md.pivot.x, md.pivot.y, md.pivot.z],
                    tint: [tint[0], tint[1], tint[2], 0.0],
                    rot: [rot.x, rot.y, rot.z, rot.w],
                    shift: [0.0; 4],
                    flesh: [[0.0; 4]; 3],
                    glow: [0.0; 4],
                    fade: [0.0; 4],
                },
            ));
        }
        // The pickups: each the shooter's ammunition for its weapon, turning
        // and bobbing over the road, see-through; the shield the shooter's
        // breastplate, a wrench its health cross, a boost a lit orange
        // diamond, and overdrive three yellow ones stacked.
        use crate::combat::viewmodel::{AMMO, AMMOS, COUNT};
        use crate::shooter::hold;
        let shells = weapons + COUNT;
        let ammo = |name: &str| AMMOS.iter().position(|a| *a == name).map(|i| weapons + AMMO + i);
        let block = crate::combat::viewmodel::shell_of("block").map(|l| weapons + l);
        for (i, b) in self.arms.boxes.iter().enumerate() {
            if b.back > 0.0 {
                continue;
            }
            let t = self.clock + i as f32 * 0.37;
            let at = b.at + Vec3::Y * (t * 2.2).sin() * 0.12 - Vec3::Y * 0.4;
            let spin = t * 1.8;
            let c = b.item.colour();
            let tint = [c[0], c[1], c[2]];
            let (model, size, glow, stack): (_, _, _, &[f32]) = match b.item.row().look {
                Look::Ammo(name) => (ammo(name), PICKUP_SIZE, false, &[0.0]),
                Look::Lit(model, size, stack) => (Some(shells + model), size, true, stack),
                // A little wave or a little train, of blocks.
                Look::Blocks(pieces) => {
                    let Some(model) = block else { continue };
                    let yaw = spin;
                    let along = Vec3::new(-spin.sin(), 0.0, -spin.cos());
                    for &(a, up, k) in pieces {
                        if let Some((m, inst)) = hold::sized(model, models, at + along * a * 1.6 + Vec3::Y * (up * 1.6 - 0.2), yaw, Quat::IDENTITY, tint.map(|c| c * 1.6), k * 1.6) {
                            out.push((m, inst.glass(0.9)));
                        }
                    }
                    if let Some((m, inst)) = hold::sized(shells + crate::brain::avatar::PAD_M, models, at - Vec3::Y * 0.3, spin, Quat::IDENTITY, tint, 0.8) {
                        out.push((m, inst.glass(0.35)));
                    }
                    continue;
                }
            };
            let Some(model) = model else { continue };
            // In linear light, or the glow washes the colour out.
            let tint = if glow { tint.map(|c| c.powf(2.2)) } else { [1.0; 3] };
            for &up in stack {
                if let Some((m, inst)) = hold::sized(model, models, at + Vec3::Y * up, spin, Quat::IDENTITY, tint, size) {
                    out.push((m, inst.glass(0.9)));
                }
            }
            // A ring of the item's colour under it, so a row reads from afar.
            if !glow {
                if let Some((m, inst)) = hold::sized(shells + crate::brain::avatar::PAD_M, models, at - Vec3::Y * 0.1, spin, Quat::IDENTITY, tint, 0.8) {
                    out.push((m, inst.glass(0.35)));
                }
            }
        }
        self.trap_instances(models, shells, block, out);
        // The shield: a dome of blue light over the kart, breathing, flaring
        // when it turns a hit, and flickering as its last two seconds run
        // out.
        for (k, h) in self.harm.iter().enumerate() {
            if h.shield <= 0.0 {
                continue;
            }
            let Some(p) = self.arms.poses.get(k).filter(|p| p.on) else { continue };
            if h.shield < 2.0 && (self.clock * 10.0).fract() < 0.4 {
                continue;
            }
            let flare = (h.turned / TURNED_SECS).clamp(0.0, 1.0);
            let pulse = 1.0 + (self.clock * 5.0).sin() * 0.03 + flare * 0.08;
            let tint = [0.15 + flare * 0.6, 0.4 + flare * 0.45, 1.0];
            // Along the kart's own up and tipped to it, so it stays round the
            // kart on a banked wall or upside down in a loop. The shader
            // turns by the yaw after the rotation, so the spin goes in the
            // rotation and the yaw is left at zero.
            let up = p.up();
            let at = p.pos + up * (0.35 - SHIELD_DROP * pulse);
            let rot = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(self.clock * 0.6);
            if let Some((m, inst)) = hold::sized(shells + crate::brain::avatar::BUBBLE_M, models, at, 0.0, rot, tint, SHIELD_SIZE * pulse) {
                out.push((m, inst.glass(0.22 + flare * 0.4)));
            }
        }
    }
}

impl Race {
    /// The wells, ripples and rails out on the course. `shells` is where the
    /// shared shapes start among the models, `block` the thrown block's model.
    fn trap_instances(&self, models: &[crate::models::Model], shells: usize, block: Option<usize>, out: &mut Vec<(usize, crate::models::Instance)>) {
        use crate::brain::avatar::PAD_M;
        use crate::shooter::hold;
        let r = &self.arms.rules;
        let t = self.clock;
        // A well: a purple blob in the air; landed, a spinning core, and
        // domes the size of its reach shrinking in on it while it pulls.
        let violet = [0.7f32, 0.4, 1.0].map(|c| c.powf(2.2));
        for w in &self.arms.wells {
            let core = if w.t.is_some() { 1.0 } else { 0.6 };
            if let Some((m, inst)) = hold::sized(shells + PAD_M, models, w.at + Vec3::Y * 0.5, t * 6.0, Quat::IDENTITY, violet, core) {
                out.push((m, inst.glass(0.9)));
            }
            let Some(age) = w.t else { continue };
            // Grows out to its reach while it arms; then rings of motes
            // turn on the ground, drawn in toward the middle while it pulls.
            let reach = r.well_radius * (age / r.well_arm_s.max(0.01)).min(1.0);
            let end = r.well_arm_s + r.well_s;
            let fade = ((end - age) / 0.4).clamp(0.0, 1.0);
            let pulling = w.pulling(r);
            let rings: &[f32] = if pulling { &[0.0, 0.33, 0.66] } else { &[0.0] };
            for &off in rings {
                let k = if pulling { 1.0 - (t * 0.8 + off).fract() } else { 1.0 };
                let rad = reach * k;
                if rad < 0.6 {
                    continue;
                }
                let n = ((rad * 2.2) as usize).clamp(6, 28);
                for i in 0..n {
                    let a = i as f32 / n as f32 * std::f32::consts::TAU + t * (1.0 + 2.0 * (1.0 - k)) + off * 2.0;
                    let p = w.at + Vec3::new(a.cos() * rad, 0.35, a.sin() * rad);
                    if let Some((m, inst)) = hold::sized(shells + PAD_M, models, p, a, Quat::IDENTITY, violet, 0.45) {
                        out.push((m, inst.glass((0.35 + 0.5 * (1.0 - k)) * fade)));
                    }
                }
            }
        }
        // A ripple: the ground's own top heaving up across its lane, a crest
        // of blocks in the colour of whatever it is running over, standing
        // up at the front and falling away behind, shaking as it runs. The
        // block's faces are steel (viewmodel `STEEL`), so the tint is the
        // ground's colour over steel's.
        if let Some(block) = block {
            const STEEL: [f32; 3] = [0.184, 0.195, 0.205];
            for rp in &self.arms.ripples {
                let tall = rp.height(r);
                if tall <= 0.0 {
                    continue;
                }
                let (c, way, right) = rp.frame(&self.track);
                let (way, right) = (Vec3::new(way.x, 0.0, way.y), Vec3::new(right.x, 0.0, right.y));
                let yaw = (-way.x).atan2(-way.z);
                let half = super::traps::RIPPLE_HALF;
                // Rows from the front back, and how many blocks high each is.
                const ROWS: [f32; 6] = [2.0, 3.0, 2.5, 1.5, 1.0, 0.5];
                for (col, &(top, colour)) in rp.cols.iter().enumerate() {
                    let x = -half + super::traps::RIPPLE_COL * (col as f32 + 0.5);
                    let shake = (t * 23.0 + col as f32 * 1.7).sin() * 0.12;
                    for (j, &h) in ROWS.iter().enumerate() {
                        let n = ((h + shake) * tall).round() as i32;
                        for lvl in 0..n {
                            let at = Vec3::new(c.x, top, c.y) + right * x - way * (j as f32 * 0.5) + Vec3::Y * (lvl as f32 * 0.5 - 0.15);
                            // The top block a little lighter, catching the light.
                            let lift = if lvl + 1 == n { 1.25 } else { 1.0 };
                            let tint = [0, 1, 2].map(|i| colour[i] / STEEL[i] * lift);
                            if let Some((m, inst)) = hold::sized(block, models, at, yaw, Quat::IDENTITY, tint, 1.0) {
                                out.push((m, inst));
                            }
                        }
                    }
                }
            }
        }
        // A rail: single voxels in its kart's colour standing on a corner
        // along the racing line, turning, with a shimmer running along
        // them, fading at its ends and in its last second.
        let Some(block) = block else { return };
        // A cube turned 45 degrees about one axis and 35.3 about the next
        // stands on a corner.
        let corner = Quat::from_rotation_z(0.6155) * Quat::from_rotation_x(std::f32::consts::FRAC_PI_4);
        for rail in &self.arms.rails {
            let [cr, cg, cb, _] = crate::vehicle::draw::kart_colour(rail.by);
            let span = r.rail_ahead + r.rail_behind;
            let last = rail.left.clamp(0.0, 1.0);
            for &(p, d, up) in &rail.points {
                let ends = (d / 8.0).min((span - d) / 8.0).clamp(0.0, 1.0);
                let shimmer = (t * 9.0 - d * 0.5).sin();
                // Bright over the block's grey steel, so the colour carries.
                let tint = [cr, cg, cb].map(|c| c * (2.8 + 0.8 * shimmer) + 0.25);
                let at = p + up * (RAIL_VOXEL * 0.87 + 0.05 + 0.04 * shimmer);
                if let Some((m, inst)) = hold::sized(block, models, at, t * 2.0 + d * 0.4, corner, tint, RAIL_VOXEL * 2.0) {
                    let fade = ends * last;
                    out.push((m, if fade < 1.0 { inst.glass(fade) } else { inst }));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::next_place;

    /// The next kart is the nearest one short of the pickup, round the line
    /// if need be, and never one just past it.
    #[test]
    fn the_next_kart_is_the_one_coming_up() {
        // The leader just past 100 m, second place at 60, last at 950.
        let field = [(102.0, 0.0), (60.0, 0.5), (950.0, 1.0)];
        assert_eq!(next_place(&field, 100.0, 1000.0), 0.5);
        assert_eq!(next_place(&field, 20.0, 1000.0), 1.0);
        assert_eq!(next_place(&field, 500.0, 1000.0), 0.0);
        assert_eq!(next_place(&[], 500.0, 1000.0), 0.5);
    }
}

/// Where each shell of `item` leaves from, beside the kart's own spot: a
/// block is a row of `BLOCK_ROW` across the kart (`nose` level), `BLOCK_GAP`
/// apart; anything else one shell from the spot itself.
fn block_row(item: Item, nose: Vec3) -> Vec<Vec3> {
    if item != Item::Block {
        return vec![Vec3::ZERO];
    }
    let right = Vec3::new(-nose.z, 0.0, nose.x);
    let mid = (BLOCK_ROW as f32 - 1.0) * 0.5;
    (0..BLOCK_ROW).map(|i| right * (i as f32 - mid) * BLOCK_GAP).collect()
}
