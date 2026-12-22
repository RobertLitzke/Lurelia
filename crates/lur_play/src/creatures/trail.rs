//! Trails that lead to an animal.
//!
//! A herd or pack goes on living while nobody is near it (roam.rs moves its
//! middle along its trips), and its feet lay prints only while it is drawn
//! and close (walk.rs). So each keeps the way it has come, `Way`, and when
//! the player gets near a stretch of it that no feet have marked, the prints
//! are laid then, as old as the walking of it: faint where it passed this
//! morning, fresh toward the herd. Following them up ends at the herd, which
//! is really there and still going.
//!
//! A herd first met has no way yet, so it is given one (`Way::before`): the
//! last few hours, from where it lay up, by water if there is any, to where it
//! stands, along the survey's links (roam.rs `came_by`).
//!
//! Where it lay up there are beds, the grass pressed flat, one an animal; and
//! along the way a grazer leaves droppings.

use super::sign::{tread_of, Foot, Marks, Step, Takes};
use crate::world::noise::hash32;
use crate::world::store::Store;
use glam::Vec3;
use std::collections::VecDeque;

/// How far apart the kept places are, metres, and how many are kept: about
/// half a kilometre of a herd's way.
const PLACE_M: f32 = 6.0;
const PLACES: usize = 90;
/// A way older than this is not worth laying: everything on it has worn off.
const OLD_H: f32 = 14.0;
/// A stretch this near the player is laid. Prints are drawn to 45 m.
pub const LAY_M: f32 = 62.0;
/// At most this many of a herd are walked over it: past that the prints lie
/// on each other.
const FEET: usize = 6;

/// One place on the way.
#[derive(Clone, Copy, Debug)]
struct Place {
    /// On the ground plane, y 0.
    at: Vec3,
    /// When, in hours of game clock since the world was opened.
    when: f32,
    /// It lay up here.
    rest: bool,
    /// Its marks are down, laid here or by its own feet.
    laid: bool,
    /// How many of the herd have been walked over the stretch up to here.
    walked: u8,
}

/// The way a herd has come, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Way {
    places: VecDeque<Place>,
    /// It has been given the hours before it was first thought about.
    pub begun: bool,
}

/// What walked it.
#[derive(Clone, Copy, Debug)]
pub struct Walkers {
    pub group: u32,
    pub members: usize,
    pub foot: Foot,
    pub height: f32,
    pub half_w: f32,
    /// It eats plants, so it leaves droppings worth seeing.
    pub grazes: bool,
}

impl Way {
    /// The herd is at `at` now. `marked` if its own feet leave prints here.
    pub fn go(&mut self, at: Vec3, when: f32, rest: bool, marked: bool) {
        let at = Vec3::new(at.x, 0.0, at.z);
        if let Some(l) = self.places.back_mut() {
            let d = l.at.distance_squared(at);
            if d < PLACE_M * PLACE_M {
                l.when = when;
                l.rest |= rest;
                l.laid |= marked;
                return;
            }
            // Set down somewhere else altogether: not a way it walked.
            if d > (PLACE_M * 12.0).powi(2) {
                self.places.clear();
            }
        }
        if self.places.len() >= PLACES {
            self.places.pop_front();
        }
        self.places.push_back(Place { at, when, rest, laid: marked, walked: 0 });
    }

    /// Give it the `hours` before now, spent coming along `points`, oldest
    /// first, from where it lay up. They go before anything it has done since.
    pub fn before(&mut self, points: &[Vec3], now: f32, hours: f32) {
        self.begun = true;
        let len: f32 = points.windows(2).map(|p| p[0].distance(p[1])).sum();
        if len < PLACE_M {
            return;
        }
        let since = std::mem::take(&mut self.places);
        let mut gone = 0.0;
        for p in points.windows(2) {
            let d = p[0].distance(p[1]);
            for k in 0..(d / PLACE_M).ceil() as usize {
                let g = gone + k as f32 * PLACE_M;
                self.places.push_back(Place {
                    at: p[0].lerp(p[1], k as f32 * PLACE_M / d),
                    when: now - hours * (1.0 - g / len),
                    rest: g == 0.0,
                    laid: false,
                    walked: 0,
                });
            }
            gone += d;
        }
        self.places.extend(since);
        while self.places.len() > PLACES {
            self.places.pop_front();
        }
    }

    /// Lay the marks of every stretch near `player` that has none yet.
    /// `now` is on the clock `go` was told. Returns how many marks went down.
    /// Every place a foot is tried comes off `budget`, and it stops when that
    /// is gone, to go on from there next time: finding the ground under one
    /// costs far more than the mark, and most on grass fold into another.
    pub fn lay(&mut self, w: &Walkers, now: f32, player: Vec3, soft: f32, store: &Store, marks: &mut Marks, budget: &mut usize) -> usize {
        let mut put = 0;
        let near = |p: Vec3| Vec3::new(p.x - player.x, 0.0, p.z - player.z).length_squared() < LAY_M * LAY_M;
        for i in 1..self.places.len() {
            let (a, b) = (self.places[i - 1], self.places[i]);
            if b.laid || *budget == 0 || !(near(a.at) && near(b.at)) {
                continue;
            }
            // Ground that has not streamed in yet: next time.
            let Some(_) = ground(store, b.at.x, b.at.z, player.y) else { continue };
            let age = now - b.when;
            if !(0.0..OLD_H).contains(&age) {
                self.places[i].laid = true;
                continue;
            }
            let feet = w.members.min(FEET) as u8;
            let mut k = b.walked;
            while k < feet && *budget > 0 {
                put += stretch(w, k as u32, a.at, b.at, age, soft, store, player.y, marks, budget);
                k += 1;
            }
            self.places[i].walked = k;
            if k < feet {
                break;
            }
            self.places[i].laid = true;
            if b.rest {
                put += beds(w, b.at, age, store, player.y, marks);
                *budget = budget.saturating_sub(w.members.min(FEET * 2));
            }
        }
        put
    }
}

/// The drawn ground at (x, z), looked for from well over the player's own
/// height, and what it is.
fn ground(store: &Store, x: f32, z: f32, y: f32) -> Option<(Vec3, crate::world::material::Mat)> {
    let (g, m) = super::terrain::voxel_ground(store, x, z, y + 40.0)?;
    let p = Vec3::new(x, g, z);
    Some((p + Vec3::Y * crate::physics::drawn_ground_lift(store, p), m))
}

/// 0 to 1, the same for the same herd, place and use.
fn roll(w: &Walkers, at: Vec3, k: u32) -> f32 {
    let q = |v: f32| (v * 4.0).round() as i32 as u32;
    (hash32(w.group ^ hash32(q(at.x)).wrapping_add(hash32(q(at.z) ^ 0x9e37)) ^ hash32(k.wrapping_mul(0x5bd1))) >> 8) as f32 / (1 << 24) as f32
}

/// The marks animal `k` of the herd left between `a` and `b`.
#[allow(clippy::too_many_arguments)]
fn stretch(w: &Walkers, k: u32, a: Vec3, b: Vec3, age: f32, soft: f32, store: &Store, y: f32, marks: &mut Marks, budget: &mut usize) -> usize {
    let along = b - a;
    let len = along.length();
    let fwd = along / len.max(0.1);
    let across = Vec3::new(-fwd.z, 0.0, fwd.x);
    let yaw = (-fwd.x).atan2(-fwd.z);
    let mut stride = (w.height * 0.75).clamp(0.25, 1.6);
    // Grass pressed flat is one patch wider than a stride (sign.rs `trample`).
    if super::terrain::voxel_ground(store, b.x, b.z, y + 40.0).is_some_and(|(_, m)| tread_of(m).takes == Takes::Bends) {
        stride = stride.max(0.25 + 0.3 * w.height.min(2.5));
    }
    let mut put = 0;
    // Each keeps its own line, which wanders a little.
    let lane = (roll(w, Vec3::ZERO, k) - 0.5) * (1.0 + w.half_w * 3.0 * (w.members as f32).sqrt().min(4.0));
    let (from, to) = (lane + (roll(w, a, k + 40) - 0.5) * 0.8, lane + (roll(w, b, k + 40) - 0.5) * 0.8);
    let n = (len / stride).ceil() as u32;
    *budget = budget.saturating_sub(n as usize);
    for s in 0..n {
        let t = (s as f32 + roll(w, a, k + 80)) / n as f32;
        let left = if (s + k) % 2 == 0 { 0.7 } else { -0.7 };
        let p = a + along * t + across * (from + (to - from) * t + left * w.half_w);
        let Some((pos, m)) = ground(store, p.x, p.z, y) else { continue };
        put += marks.lay_worn(
            &Step {
                pos,
                yaw,
                foot: w.foot,
                height: w.height,
                weight: 0.0,
            },
            m,
            soft,
            age,
        ) as usize;
    }
    if w.grazes && roll(w, b, k + 120) < 0.12 {
        let p = a + along * roll(w, b, k + 160) + across * (from + 0.4);
        if let Some((pos, m)) = ground(store, p.x, p.z, y) {
            put += marks.lay_worn(
                &Step {
                    pos,
                    yaw,
                    foot: Foot::Dung,
                    height: w.height,
                    weight: 0.0,
                },
                m,
                soft,
                age,
            ) as usize;
        }
    }
    put
}

fn beds(w: &Walkers, at: Vec3, age: f32, store: &Store, y: f32, marks: &mut Marks) -> usize {
    let mut put = 0;
    for k in 0..w.members.min(FEET * 2) as u32 {
        // Spread round the middle by the golden angle, a body apart.
        let (g, r) = (k as f32 * 2.4 + roll(w, at, k), (1.0 + w.height * 1.4) * (k as f32 + 0.4).sqrt());
        let Some((pos, m)) = ground(store, at.x + g.sin() * r, at.z + g.cos() * r, y) else { continue };
        put += marks.bed(pos, g, w.height, m, age) as usize;
    }
    put
}

#[cfg(test)]
mod tests {
    use super::super::sign::{Bed, Kind};
    use super::*;

    fn snow() -> Store {
        let mut store = Store::default();
        for cx in -8..8 {
            for cz in -8..8 {
                store.insert_column(cx, cz, 8, 1, Vec::new());
                for x in 0..32 {
                    for z in 0..32 {
                        store.set(cx * 32 + x, 31, cz * 32 + z, crate::world::material::SNOW);
                    }
                }
            }
        }
        store
    }

    const ELK: Walkers = Walkers {
        group: 7,
        members: 5,
        foot: Foot::Hoof,
        height: 1.6,
        half_w: 0.4,
        grazes: true,
    };

    /// A herd walks 60 m in an hour out of sight; the player comes to where
    /// it started, and its trail leads the way it went, fresher toward it.
    #[test]
    fn a_trail_leads_to_the_herd_and_freshens() {
        let (store, mut way, mut marks) = (snow(), Way::default(), Marks::default());
        for k in 0..=60 {
            way.go(Vec3::new(k as f32 - 30.0, 0.0, 0.0), k as f32 * 0.1, false, false);
        }
        let player = Vec3::new(-20.0, 8.0, 3.0);
        let put = way.lay(&ELK, 6.0, player, 0.0, &store, &mut marks, &mut 40_000);
        assert!(put > 60, "only {put} marks");
        let wear = |lo: f32, hi: f32| {
            let s: Vec<f32> = marks.signs.iter().filter(|s| (lo..hi).contains(&s.pos.x)).map(|s| s.wear).collect();
            s.iter().sum::<f32>() / s.len() as f32
        };
        assert!(wear(-30.0, -15.0) > wear(10.0, 25.0) + 0.1, "no fresher toward the herd");
        for s in marks.signs.iter().filter(|s| s.kind == Kind::Print(Foot::Hoof)) {
            assert!((-s.yaw.sin() - 1.0).abs() < 0.05, "a print faces {} on a trail going +x", s.yaw);
            assert_eq!(s.bed, Bed::Snow);
        }
        // Once only.
        assert_eq!(way.lay(&ELK, 6.0, player, 0.0, &store, &mut marks, &mut 40_000), 0);
    }

    #[test]
    fn its_own_feet_are_not_marked_twice_and_a_jump_is_no_trail() {
        let (store, mut way, mut marks) = (snow(), Way::default(), Marks::default());
        for k in 0..10 {
            way.go(Vec3::new(k as f32 * 7.0 - 30.0, 0.0, 0.0), 0.0, false, true);
        }
        assert_eq!(way.lay(&ELK, 0.1, Vec3::Y * 8.0, 0.0, &store, &mut marks, &mut 40_000), 0);
        way.go(Vec3::new(-28.0, 0.0, 28.0), 0.0, false, false);
        way.go(Vec3::new(40.0, 0.0, -45.0), 0.0, false, false);
        assert_eq!(way.lay(&ELK, 0.1, Vec3::Y * 8.0, 0.0, &store, &mut marks, &mut 40_000), 0, "a trail across a jump");
    }
}
