//! The edges of a race: the walk down the grid before it, and what happens
//! after the line.
//!
//! Before the countdown of a race's first start the camera walks the grid:
//! it slides along the side of the grid from the front row to the back, past
//! each rival with its name and kart on the screen, and settles behind each
//! person's own kart as the lamps begin (`Ride::shot` holds each seat's
//! camera). Space skips it, anybody's.
//! A restart, a time trial and a headless race go straight to the countdown
//! (`KART_WALK=on` forces the walk, `off` stops it).
//!
//! A kart that crosses the line for the last time throws up a burst of gold
//! and drives on, a lap of honour at a cruise, its driver's own brain at the
//! wheel: the player's kart too, the camera circling it. A finished rival is
//! drawn faint and touches nobody, and glitter falls off every finished kart,
//! so none of them is mistaken for one still racing.
//!
//! A photo finish: the player crossing within `PHOTO_S` of a rival, ahead or
//! behind (one still to come is judged by its speed). The juice layer
//! flashes, all but stops the world for a moment and gives the margin.

use super::laps::put_back;
use super::{driver_style, Race, Wheel};
use crate::fx::Cue;
use crate::juice::RaceMoment as Moment;
use crate::ride::Ride;
use crate::vehicle::bot::Driver;
use crate::vehicle::{Controls, Vehicle};
use crate::world::store::Store;
use glam::{Vec2, Vec3};

/// Seconds the walk spends on each kart, how long it rests on the player's,
/// and how long it takes to settle behind them.
const WALK_PER: f32 = 0.8;
const WALK_REST: f32 = 0.5;
const WALK_SETTLE: f32 = 1.4;
/// Where the walk's camera stands: metres out from the middle of the grid,
/// over the road, and ahead of the kart it looks at.
const WALK_SIDE: f32 = 6.5;
const WALK_UP: f32 = 1.4;
const WALK_AHEAD: f32 = 4.0;
/// The chase camera the walk settles into: metres behind the player's kart
/// and over it, and how far ahead of it it looks.
const CHASE_BACK: f32 = 6.4;
const CHASE_UP: f32 = 1.9;
const CHASE_LOOK: f32 = 12.0;

/// A finished kart's cruise, a share of its top speed.
const CRUISE: f32 = 0.6;
/// Seconds between the glitter falling off a finished kart.
const TRAIL_S: f32 = 0.12;
/// A finished kart this far off the road is put back on it.
const CRUISE_LOST: f32 = 14.0;

/// Seconds between the player and a rival at the line that make a photo
/// finish.
pub(super) const PHOTO_S: f32 = 0.3;

/// `x` eased in and out, 0 to 1.
fn ease(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Race {
    /// Whether a race's start walks the grid first.
    pub(super) fn walks(&self) -> bool {
        match lur_base::knob::KART_WALK.get() {
            Some("on") => !self.bots.is_empty(),
            Some("off") => false,
            _ => self.races == 1 && !self.bots.is_empty() && self.pilots.first().is_some_and(|p| p.autopilot.is_none()) && self.trial.is_none() && self.lineup.is_none(),
        }
    }

    /// How long the walk takes.
    fn walk_len(&self) -> f32 {
        self.bots.len() as f32 * WALK_PER + WALK_REST + WALK_SETTLE
    }

    /// The kart the walk is looking at `w` seconds in, and the camera's eye
    /// and aim, settling behind the kart in `ride`.
    fn walk_view(&self, w: f32, ride: &Ride, store: &Store) -> (usize, Vec3, Vec3) {
        let n = self.bots.len();
        // Grid slot k's kart (rivals first, then the people, unless a
        // mutator ordered it otherwise); the walk ends on the kart it settles
        // behind.
        let kart_at = |k: usize| self.grid.get(k).copied().unwrap_or(usize::MAX);
        let at = |k: usize| match self.bot_of(kart_at(k)) {
            Some(i) if k < n => self.bots[i].car.pos(),
            _ => ride.car().map_or(Vec3::ZERO, |c| c.pos()),
        };
        // How far down the grid, in slots: one glide from the front row to
        // the back, eased in and out as a whole, never stopping at a kart.
        let walk = n as f32 * WALK_PER;
        let f = n as f32 * ease(w / walk.max(1e-3));
        // Beside the grid, a little ahead of the slot passing, looking down
        // the middle of the road at it: the karts slide through the frame
        // left and right of the aim rather than the camera turning to each.
        let s = -6.0 * (f + 1.0) + WALK_AHEAD;
        let (p, d) = self.track.at(s);
        let side = Vec2::new(-d.y, d.x);
        let q = p + side * WALK_SIDE;
        let road = self.track.height_at(s).unwrap_or(at(0).y);
        let ground = super::arms::ground_top(store, q.x, q.y, road).map_or(road, |g| g.max(road));
        let mut eye = Vec3::new(q.x, ground + WALK_UP, q.y);
        let s_aim = -6.0 * (f + 1.0);
        let (pa, _) = self.track.at(s_aim);
        let road_aim = self.track.height_at(s_aim).unwrap_or(road);
        let mut aim = Vec3::new(pa.x, road_aim + 0.7, pa.y);
        let settle = n as f32 * WALK_PER + WALK_REST;
        if w > settle {
            let k = ease((w - settle) / WALK_SETTLE);
            let me = at(n);
            let fwd = ride.car().map_or(Vec3::new(d.x, 0.0, d.y), |c| {
                let f = c.forward();
                Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::Z)
            });
            let chase = me - fwd * CHASE_BACK + Vec3::Y * CHASE_UP;
            eye = eye.lerp(chase, k);
            aim = aim.lerp(me + fwd * CHASE_LOOK + Vec3::Y * 0.8, k);
        }
        let near = (f.round() as usize).min(n);
        (if near == n { usize::MAX } else { kart_at(near) }, eye, aim)
    }

    /// One step of the walk, if one is on: each seat's camera moved, the
    /// karts held. Whether it is still on.
    pub(super) fn walk_step(&mut self, wheels: &mut [Wheel], store: &Store, dt: f32) -> bool {
        let Some(w) = self.walk else {
            // Called off after its first step (a bot took the wheel, in a
            // headless run): each camera goes back behind its kart.
            for wh in wheels.iter_mut() {
                wh.ride.shot = None;
            }
            return false;
        };
        let w = w + dt;
        if self.skip_walk || w >= self.walk_len() {
            self.walk = None;
            for wh in wheels.iter_mut() {
                wh.ride.shot = None;
            }
            return false;
        }
        self.walk = Some(w);
        for (h, wh) in wheels.iter_mut().enumerate() {
            let (who, eye, aim) = self.walk_view(w, wh.ride, store);
            // On a person's own kart at the end, the name shown is theirs.
            if h == 0 {
                self.walk_who = if who == usize::MAX { 0 } else { who };
            }
            let was = wh.ride.shot.map_or((eye, aim), |s| s[1]);
            wh.ride.shot = Some([was, (eye, aim)]);
            wh.ride.hold = true;
        }
        true
    }

    /// Controls for a finished kart's lap of honour: its driver's, held to
    /// a cruise, no boosting.
    fn cruise(driver: &mut Driver, car: &Vehicle, track: &crate::vehicle::bot::Track) -> Controls {
        let mut c = driver.race(car, track, &[]);
        if car.v_fwd() > car.spec.top_speed * CRUISE {
            c.throttle = 0.0;
        }
        c.boost = false;
        c
    }

    /// Rival `i`, home, drives on round the course.
    pub(super) fn cruise_bot(&mut self, i: usize, s: f32, off: f32, store: &Store, sea: f32, slopes: bool, dt: f32) {
        let width = self.track.width_at(s);
        let b = &mut self.bots[i];
        if b.ghost || b.car.waiting {
            // Out where the world isn't loaded: it waits there, out of sight.
            return;
        }
        let c = Race::cruise(&mut b.driver, &b.car, &self.track);
        b.car.step(&c, store, super::course::water_level(store, sea, b.car.pos()), slopes, dt);
        let road = self.track.height_at(s).unwrap_or(b.car.pos().y);
        if off.abs() > width * 0.5 + CRUISE_LOST || b.car.pos().y < road - 8.0 {
            put_back(&mut b.car, &self.track, s, store);
        }
    }

    /// Person `h`, home: a driver takes the wheel for the lap of honour.
    pub(super) fn cruise_me(&mut self, h: usize, ride: &mut Ride, s: Option<f32>, store: &Store) {
        if self.pilots[h].cruise.is_none() {
            let brain = self.brains.get(h).copied().unwrap_or_default();
            self.pilots[h].cruise = Some(Driver::new(driver_style(&self.spec, brain, self.level)));
        }
        let (Some(d), Some(car)) = (self.pilots[h].cruise.as_mut(), ride.car()) else { return };
        let c = Race::cruise(d, car, &self.track);
        ride.hold = false;
        ride.auto = Some(c);
        if let (Some(s), Some(car)) = (s, ride.car_mut()) {
            let p = self.track.place_of(car, None);
            let road = self.track.height_at(s).unwrap_or(car.pos().y);
            if p.off.abs() > self.track.width_at(s) * 0.5 + CRUISE_LOST || car.pos().y < road - 8.0 {
                put_back(car, &self.track, s, store);
            }
        }
    }

    /// A kart crossing the line for the last time: the burst over it.
    pub(super) fn finish_burst(&mut self, at: Vec3, fwd: Vec3) {
        crate::fx::cue(&mut self.fx, Cue { name: "finish_burst", at: at + Vec3::Y * 0.8, radius: 1.2, dir: (Vec3::Y * 2.0 + fwd).normalize_or(Vec3::Y) * 9.0, amount: 1.0 });
    }

    /// Glitter off every finished kart now and then.
    pub(super) fn trails(&mut self, w: &[Wheel], dt: f32) {
        self.trail -= dt;
        if self.trail > 0.0 {
            return;
        }
        self.trail = TRAIL_S;
        let mut at: Vec<Vec3> = self.bots.iter().filter(|b| b.home() && !b.ghost && !b.car.waiting).map(|b| b.car.pos()).collect();
        for (p, wh) in self.pilots.iter().zip(w) {
            if let (Some(_), Some(car)) = (p.laps.finish, wh.ride.car()) {
                at.push(car.pos());
            }
        }
        for p in at {
            crate::fx::cue(&mut self.fx, Cue { name: "finish_trail", at: p + Vec3::Y * 0.9, radius: 0.8, dir: Vec3::Y, amount: 1.0 });
        }
    }

    /// Person `h` has just crossed the line: a photo finish, if another
    /// kart crossed it within `PHOTO_S` before, or will at its speed.
    pub(super) fn photo_finish(&mut self, h: usize, total: f32, ordinal: String) {
        let mut best: Option<(usize, f32, bool)> = None;
        for k in (0..self.karts()).filter(|&k| k != h) {
            let l = self.laps_of(k);
            let speed = match self.bot_of(k) {
                Some(i) => self.bots[i].car.v_fwd(),
                // Another person, at the speed their HUD last showed.
                None => self.pilots[k].speed,
            };
            let (gap, ahead) = match l.finish {
                Some(t) => (self.clock - t, false),
                None => ((total - l.progress).max(0.0) / speed.max(1.0), true),
            };
            if gap <= PHOTO_S && best.is_none_or(|(_, g, _)| gap < g) {
                best = Some((k, gap, ahead));
            }
        }
        if let Some((k, margin, ahead)) = best {
            let rival = self.rival(k);
            self.pilots[h].moments.push(Moment::PhotoFinish { ordinal, rival, margin: margin.max(0.01), ahead });
        }
    }
}
