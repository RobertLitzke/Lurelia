//! A spawn seen coming: a ring on the floor where a fighter is about to
//! come back, closing in and brightening over the last part of the wait,
//! with a rising hum from the spot that resolves as the fighter appears.
//!
//! The respawn wait is not lengthened. In its last `RING_S` (or a share of
//! a short wait, `RING_SHARE`) the spawn point is chosen, as it would have
//! been at the respawn, and held for the fighter (`Arena::reserved`); the
//! respawn then uses it. Choosing it that much earlier is the only change
//! to the match, the same for everybody. Bots neither see nor hear the
//! ring: it is drawn and sounded, never handed to a brain.
//!
//! Every fighter's ring is shown but the player's own (they are watching
//! their death). Zombies have none: a horde coming back would cover the
//! floor in them. The first spawns of a match have no wait to hang one on,
//! so they only flash as the fighter appears, once the opening shot is
//! over (rings age only while the match runs).

use super::Arena;
use crate::noises::{emit, Kind, Noise};
use glam::Vec3;
use lur_scene::overlay::Overlay;

/// How long before a respawn its ring comes up, seconds, and the most of a
/// short wait it may take.
pub const RING_S: f32 = 0.8;
pub const RING_SHARE: f32 = 0.6;
/// The ring's radius as it comes up and as the fighter arrives, metres,
/// and how long the arrival's flash lasts.
const WIDE_M: f32 = 1.5;
const NARROW_M: f32 = 0.45;
const FLASH_S: f32 = 0.45;
/// Segments round the ring, and how far over the floor it is drawn.
const SEGMENTS: usize = 28;
const LIFT_M: f32 = 0.06;

/// A ring on the floor at a spawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub who: usize,
    /// Its middle, on the floor.
    pub at: Vec3,
    pub ink: [f32; 3],
    /// Seconds since it came up, and how long from then until the fighter
    /// arrives; and when they did arrive, by `age`.
    pub age: f32,
    pub lead: f32,
    pub arrived: Option<f32>,
}

impl Ring {
    /// How far through the wait it is, 0 to 1, and after arrival how far
    /// through the flash.
    fn coming(&self) -> f32 {
        (self.age / self.lead.max(1e-3)).clamp(0.0, 1.0)
    }

    /// Its radius and brightness now: closing in and brightening before
    /// the fighter comes, then a quick bright ring thrown outward that
    /// fades.
    pub fn look(&self) -> (f32, f32) {
        match self.arrived {
            None => {
                let k = self.coming();
                let ease = k * k * (3.0 - 2.0 * k);
                (WIDE_M + (NARROW_M - WIDE_M) * ease, 0.25 + 0.65 * k)
            }
            Some(at) => {
                let u = ((self.age - at) / FLASH_S).clamp(0.0, 1.0);
                (NARROW_M + (WIDE_M * 1.2 - NARROW_M) * (1.0 - (1.0 - u) * (1.0 - u)), 1.0 - u)
            }
        }
    }

    pub fn done(&self) -> bool {
        self.arrived.is_some_and(|at| self.age - at >= FLASH_S)
    }
}

/// How long before a respawn of `wait` seconds its ring comes up.
pub fn lead_for(wait: f32) -> f32 {
    RING_S.min(wait * RING_SHARE).max(0.0)
}

impl Arena {
    /// Fighter `who`'s colour on the floor: their side's, else their own.
    fn ring_ink(&self, who: usize) -> [f32; 3] {
        match self.team_of(who) {
            Some(t) => super::teams::tint(t, 0),
            None if who == 0 => [1.0, 0.86, 0.6],
            None => self.bots.get(who - 1).map_or([1.0; 3], |b| b.tint),
        }
    }

    /// Each fighter about to come back, once in the last of their wait:
    /// their spawn chosen now and held, and its ring and hum begun. `skip`
    /// says who has none (zombies). Before `come_back`, each step.
    pub(super) fn ring_spawns(&mut self, player: &crate::player::Player, store: &crate::world::store::Store, skip: impl Fn(usize) -> bool) {
        let lead = lead_for(self.def.respawn_s);
        self.reserved.resize(self.bots.len() + 1, None);
        if lead <= 0.0 {
            return;
        }
        for who in 1..=self.bots.len() {
            let f = &self.bots[who - 1].fighter;
            let wait = f.respawn;
            if f.alive() || wait > lead || wait <= 0.0 || self.reserved[who].is_some() || skip(who) {
                continue;
            }
            let s = self.spawn_for(who, player);
            let at = self.floor_at(store, s.at[0], s.at[1], s.ceiling, self.home.0.y).0;
            self.reserved[who] = Some(s);
            let ink = self.ring_ink(who);
            self.rings.retain(|r| r.who != who);
            self.rings.push(Ring { who, at, ink, age: 0.0, lead: wait, arrived: None });
            emit(Noise::at(Kind::SpawnRise, at + Vec3::Y * 0.4, 0.7));
        }
    }

    /// Fighter `who` has just appeared at `at`: their ring flashes and the
    /// hum resolves. One with no ring (the first spawns of a match) gets the
    /// flash alone, and the player's own arrival keeps its own sound.
    pub(super) fn arrived(&mut self, who: usize, at: Vec3) {
        if who == 0 {
            return;
        }
        let ink = self.ring_ink(who);
        match self.rings.iter_mut().find(|r| r.who == who && r.arrived.is_none()) {
            Some(r) => {
                r.at = at;
                r.arrived = Some(r.age);
            }
            None => self.rings.push(Ring { who, at, ink, age: 0.0, lead: 0.0, arrived: Some(0.0) }),
        }
        emit(Noise::at(Kind::SpawnArrive, at + Vec3::Y, 0.9));
    }

    /// The rings age while the match runs.
    pub(super) fn step_rings(&mut self, dt: f32) {
        for r in &mut self.rings {
            r.age += dt;
        }
        self.rings.retain(|r| !r.done());
    }

    /// Every ring, as overlay lines on the floor: a dashed circle in the
    /// fighter's colour, with a fainter one inside it.
    pub(super) fn draw_rings(&self, out: &mut Overlay) {
        for r in &self.rings {
            let (radius, a) = r.look();
            if a <= 0.01 {
                continue;
            }
            let ink = [r.ink[0], r.ink[1], r.ink[2], a];
            let inner = [r.ink[0], r.ink[1], r.ink[2], a * 0.35];
            let point = |k: usize, rr: f32| {
                let t = k as f32 / SEGMENTS as f32 * std::f32::consts::TAU + r.age * 1.5;
                r.at + Vec3::new(t.cos() * rr, LIFT_M, t.sin() * rr)
            };
            for k in 0..SEGMENTS {
                // Every other segment: a dashed ring that turns.
                if k % 2 == 0 {
                    out.line(point(k, radius), point(k + 1, radius), 0.07, ink);
                }
                out.line(point(k, radius * 0.6), point(k + 1, radius * 0.6), 0.035, inner);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_closes_in_brightening_then_flashes_out_and_goes() {
        let mut r = Ring { who: 1, at: Vec3::ZERO, ink: [1.0; 3], age: 0.0, lead: 0.8, arrived: None };
        let (r0, a0) = r.look();
        r.age = 0.7;
        let (r1, a1) = r.look();
        assert!(r1 < r0 && a1 > a0, "{r0} {a0} -> {r1} {a1}");
        r.arrived = Some(0.8);
        r.age = 0.85;
        let (r2, a2) = r.look();
        assert!(r2 > NARROW_M && a2 > 0.8);
        assert!(!r.done());
        r.age = 0.8 + FLASH_S;
        assert!(r.done());
        // The ring comes up in the last 0.8 s, or the last 60% of a short
        // wait, and never lengthens it.
        assert_eq!(lead_for(3.0), RING_S);
        assert!((lead_for(1.0) - 0.6).abs() < 1e-6);
        assert_eq!(lead_for(0.0), 0.0);
    }
}
