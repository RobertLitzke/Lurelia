//! Karts meeting each other.
//!
//! A kart's chassis spheres are sized for terrain and leave its wheels
//! outside them, so karts don't meet by them (`vehicle::meet`). To another
//! kart a kart is its footprint on the ground: a rectangle from its
//! wheelbase, track and tyres. Two footprints are tested as boxes in the
//! ground plane, pushed apart by mass (never into a wall: `clear`), and given an
//! impulse with a little bounce and some friction along the contact, so
//! karts rubbing side by side cost each other speed and a hit from behind
//! passes speed forward. Only the yaw is turned, and by no more than
//! `YAW_MAX` a contact: a tap on a rear corner turns a kart, it doesn't spin
//! it. Spinning is what weapons are for.
//!
//! Running into someone isn't much of a penalty. A kart that is spun out, or
//! far slower than the one that runs into it, is shoved: carried along in
//! front and off to one side until it is out of the way, with hardly any
//! speed passed either way (`shoves`), so whoever shot it loses little and
//! it gets none of its own back. In any other hit from behind, the kart
//! behind loses less than it gives (`REAR_LOSS`).
//!
//! How big a hit feels is its `blow`: how hard it was times how square. A
//! nose straight into a tail or the middle of a side is all of it; a
//! clipped corner or a rub along the side is next to none. A kart that
//! takes a slam (`SLAM`) is drawn hopping off the road (`Vehicle::bounce`).
//! It is only drawn: where it is, how it drives and what its driver sees
//! from the seat stay level.

use super::Vehicle;
use crate::world::store::Store;
use glam::{Vec2, Vec3};

/// Restitution between karts: a little bounce.
const BOUNCE: f32 = 0.3;
/// Sliding friction along the contact.
const RUB: f32 = 0.3;
/// The most a contact turns a kart, rad/s.
const YAW_MAX: f32 = 1.5;
/// Karts further apart in height than this pass without touching, metres,
/// so one landing from a hop doesn't stand on another.
const HEIGHT_GAP: f32 = 0.8;
/// Bumpers: how far the footprint reaches past the tyres front and back.
const NOSE: f32 = 0.1;

/// A kart's footprint: its centre on the ground, its forward and right
/// (unit, on the ground), and half its width and length.
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    pub c: Vec2,
    pub f: Vec2,
    pub r: Vec2,
    pub half: Vec2,
}

impl Footprint {
    pub fn of(v: &Vehicle) -> Footprint {
        let s = &v.spec;
        let fwd = v.forward();
        let f = Vec2::new(fwd.x, fwd.z).normalize_or(Vec2::NEG_Y);
        let half = match s.bump_box {
            Some([w, l]) => Vec2::new(w * 0.5, l * 0.5),
            None => Vec2::new((s.track + s.tyre_width) * 0.5, s.wheelbase * 0.5 + s.wheel_radius + NOSE),
        };
        Footprint { c: Vec2::new(v.b.pos.x, v.b.pos.z), f, r: Vec2::new(-f.y, f.x), half }
    }

    fn corners(&self) -> [Vec2; 4] {
        let (x, z) = (self.r * self.half.x, self.f * self.half.y);
        [self.c + x + z, self.c - x + z, self.c - x - z, self.c + x - z]
    }

    /// Whether `p` is inside, with `pad` metres to spare.
    fn holds(&self, p: Vec2, pad: f32) -> bool {
        let d = p - self.c;
        d.dot(self.r).abs() <= self.half.x + pad && d.dot(self.f).abs() <= self.half.y + pad
    }

    /// Half its extent along `axis`.
    fn reach(&self, axis: Vec2) -> f32 {
        self.half.x * self.r.dot(axis).abs() + self.half.y * self.f.dot(axis).abs()
    }
}

/// Whether a kart's footprint is out of the rock: its corners and the
/// middles of its sides, at the height of its centre (above the kerbs and
/// the road's voxel steps, below the top of any wall), are all in open air.
pub fn clear(store: &Store, v: &Vehicle) -> bool {
    let f = Footprint::of(v);
    let y = (v.b.pos.y / crate::world::gen::VOXEL).floor() as i32;
    let (x, z) = (f.r * f.half.x, f.f * f.half.y);
    [f.c + x + z, f.c - x + z, f.c - x - z, f.c + x - z, f.c + x, f.c - x, f.c + z, f.c - z].iter().all(|p| {
        let q = (*p / crate::world::gen::VOXEL).floor();
        !store.solid(q.x as i32, y, q.y as i32)
    })
}

/// A kart shoves another it is moving into, nose first, at more than
/// `SHOVE_SPEED` m/s, if that one is spun out or slower than `SHOVE_SLOWER`
/// of its speed.
const SHOVE_SPEED: f32 = 6.0;
const SHOVE_SLOWER: f32 = 0.6;
/// The share of the difference in their speeds a shove takes off the kart
/// behind and gives the one in front, each step, and how fast it sends the
/// one in front sideways, m/s, and how much of that it gets each step: over
/// about a seventh of a second, so it is a push and not a jerk.
const SHOVE_COST: f32 = 0.01;
const SHOVE_GIVE: f32 = 0.015;
const SHOVE_ASIDE: f32 = 5.0;
const SHOVE_PUSH: f32 = 0.6;
/// How big a blow is a slam, m/s (`Race::slammed`). The kart that takes it
/// is drawn hopping at `POP` m/s, `POP_MORE` more for each m/s over that,
/// `POP_MOST` at most.
pub const SLAM: f32 = 6.0;
const POP: f32 = 2.0;
const POP_MORE: f32 = 0.2;
const POP_MOST: f32 = 4.4;
/// Seconds after a shove's last touch before another is a new knock, and how
/// hard one still going on counts as: too soft to be heard.
const SHOVE_SECS: f32 = 0.3;
const SHOVE_ON: f32 = 0.1;
/// In another hit from behind, the kart behind takes this share of what it
/// would as equals, the one in front the rest, and it is turned this share
/// as much.
const REAR_LOSS: f32 = 0.6;
const REAR_TURN: f32 = 0.3;

/// A hit is square as far as the kart that made it was going straight into
/// the other (the cosine of the angle off it), from none at the first of
/// these to all at the second, times how much of the narrower of the two
/// was in line with the other, the same way.
const STRAIGHT: [f32; 2] = [0.6, 0.95];
const IN_LINE: [f32; 2] = [0.2, 0.7];

/// Two karts touching.
#[derive(Clone, Copy, Debug, Default)]
pub struct Met {
    /// How hard, m/s along the contact. 0 if they didn't.
    pub hard: f32,
    /// `hard`, by how square it was. 0 while one hit goes on.
    pub blow: f32,
    /// Whether the first kart ran into the second, and not the other way.
    pub by_first: bool,
}

/// How square a hit is, 0 to 1, and whether it was `a` that ran into `b`:
/// the one going faster toward the other along `n` (from `b` to `a`).
fn square(a: &Vehicle, b: &Vehicle, fa: &Footprint, fb: &Footprint, n: Vec2) -> (f32, bool) {
    let flat = |v: &Vehicle| Vec2::new(v.b.vel.x, v.b.vel.z);
    let (into_b, into_a) = (-flat(a).dot(n), flat(b).dot(n));
    let by_a = into_b >= into_a;
    let (v, into) = if by_a { (flat(a), into_b) } else { (flat(b), into_a) };
    let along = n.perp();
    let (ra, rb) = (fa.reach(along), fb.reach(along));
    let line = (ra + rb - (fa.c - fb.c).dot(along).abs()) / (2.0 * ra.min(rb)).max(0.01);
    let part = |x: f32, [none, all]: [f32; 2]| super::smoothstep(none, all, x);
    (part(into / v.length().max(0.01), STRAIGHT) * part(line, IN_LINE), by_a)
}

/// A kart that takes a blow is drawn hopping, if it is a slam.
fn pop(t: &mut Vehicle, blow: f32) {
    if blow > SLAM {
        t.bounce.hop((POP + POP_MORE * (blow - SLAM)).min(POP_MOST));
    }
}

/// Whether `h`, running into `t`, shoves it (`n` from `t` to `h`): the way
/// it is going and how much faster it is that way.
fn shoves(h: &Vehicle, t: &Vehicle, n: Vec3) -> Option<(Vec3, f32)> {
    let flat = Vec3::new(h.b.vel.x, 0.0, h.b.vel.z);
    let v = flat.length();
    if h.loose || v < SHOVE_SPEED {
        return None;
    }
    let way = flat / v;
    let theirs = t.b.vel.dot(way);
    let slow = if t.loose { theirs < v } else { (-2.0..SHOVE_SLOWER * v).contains(&theirs) };
    (slow && -way.dot(n) > 0.5 && h.forward().dot(way) > 0.5).then_some((way, v - theirs))
}

/// `h` shoves `t`, overlapping it by `pen` along `n`. None, and nothing
/// done, if there is no room for `t` to go. Otherwise how hard they met.
fn shove(h: &mut Vehicle, t: &mut Vehicle, n: Vec3, pen: f32, (way, closing): (Vec3, f32), store: Option<&Store>) -> Option<f32> {
    let was = t.b.pos;
    let fits = |t: &Vehicle| store.is_none_or(|s| clear(s, t));
    t.b.pos -= n * pen;
    if !fits(t) {
        t.b.pos = was;
        return None;
    }
    // To the side it is already on, or the other if that has a wall.
    let right = way.cross(Vec3::Y);
    let side = if (t.b.pos - h.b.pos).dot(right) >= 0.0 { right } else { -right };
    let at = t.b.pos;
    let mut room = |d: Vec3| {
        t.b.pos = at + d * 0.5;
        let ok = fits(t);
        t.b.pos = at;
        ok
    };
    let side = if !room(side) && room(-side) { -side } else { side };
    h.b.vel -= way * closing * SHOVE_COST;
    t.b.vel += way * closing * SHOVE_GIVE;
    t.b.vel += side * (SHOVE_ASIDE - t.b.vel.dot(side)).clamp(0.0, SHOVE_PUSH);
    h.asleep = false;
    t.asleep = false;
    let first = t.nudged <= 0.0;
    t.nudged = SHOVE_SECS;
    Some(if first { closing } else { SHOVE_ON })
}

/// How two footprints overlap: the normal from `b` to `a`, the depth along
/// it, and the contact point. None when they don't.
pub fn overlap(a: &Footprint, b: &Footprint) -> Option<(Vec2, f32, Vec2)> {
    let d = a.c - b.c;
    let mut best: Option<(Vec2, f32)> = None;
    for axis in [a.f, a.r, b.f, b.r] {
        let pen = a.reach(axis) + b.reach(axis) - d.dot(axis).abs();
        if pen <= 0.0 {
            return None;
        }
        if best.is_none_or(|(_, p)| pen < p) {
            best = Some((if d.dot(axis) >= 0.0 { axis } else { -axis }, pen));
        }
    }
    let (n, pen) = best?;
    // The contact: the corners of each inside the other, averaged; with none
    // (edge on edge) the point between them on the line of centres.
    let inside: Vec<Vec2> = a.corners().into_iter().filter(|&p| b.holds(p, 0.02)).chain(b.corners().into_iter().filter(|&p| a.holds(p, 0.02))).collect();
    let p = if inside.is_empty() {
        b.c + n * (b.reach(n) - pen * 0.5)
    } else {
        inside.iter().copied().sum::<Vec2>() / inside.len() as f32
    };
    Some((n, pen, p))
}

/// Two karts touching: pushed apart and turned. Returns how hard they met,
/// m/s along the contact. With `store`, neither is pushed into a wall: a
/// kart that would no longer fit stays where it was and the other takes the
/// whole push.
pub fn karts(a: &mut Vehicle, b: &mut Vehicle, store: Option<&Store>) -> Met {
    if (a.b.pos - b.b.pos).length() > 5.0 || (a.b.pos.y - b.b.pos.y).abs() > HEIGHT_GAP {
        return Met::default();
    }
    let (fa, fb) = (Footprint::of(a), Footprint::of(b));
    let Some((n2, pen, p2)) = overlap(&fa, &fb) else { return Met::default() };
    let n = Vec3::new(n2.x, 0.0, n2.y);
    let (square, by_first) = square(a, b, &fa, &fb, n2);
    let met = |hard: f32| Met { hard, blow: if hard > SHOVE_ON { hard * square } else { 0.0 }, by_first };
    let done = match (shoves(a, b, n), shoves(b, a, -n)) {
        (Some(by), None) => shove(a, b, n, pen, by, store),
        (None, Some(by)) => shove(b, a, -n, pen, by, store),
        _ => None,
    };
    if let Some(hard) = done {
        let met = met(hard);
        pop(if by_first { b } else { a }, met.blow);
        return met;
    }
    let (ma, mb) = (a.b.mass, b.b.mass);
    let (mut sa, mut sb) = (mb / (ma + mb), ma / (ma + mb));
    let (pa, pb) = (a.b.pos, b.b.pos);
    a.b.pos += n * pen * sa;
    b.b.pos -= n * pen * sb;
    if let Some(store) = store {
        let (oka, okb) = (clear(store, a), clear(store, b));
        if !oka || !okb {
            a.b.pos = pa;
            b.b.pos = pb;
            (sa, sb) = match (oka, okb) {
                (false, true) => (0.0, 1.0),
                (true, false) => (1.0, 0.0),
                _ => (0.0, 0.0),
            };
            a.b.pos += n * pen * sa;
            b.b.pos -= n * pen * sb;
        }
    }

    // The impulse, at the contact on the plan and at the height between the
    // two centres, so it never lifts either kart.
    let p = Vec3::new(p2.x, (a.b.pos.y + b.b.pos.y) * 0.5, p2.y);
    let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
    let vr = flat(a.b.point_vel(p) - b.b.point_vel(p));
    let vn = vr.dot(n);
    if vn >= 0.0 {
        return Met::default();
    }
    let (ra, rb) = (p - a.b.pos, p - b.b.pos);
    // Inverse effective mass along a direction on the ground, with the yaw
    // only: karts are turned about their up, never rolled by a touch.
    let (ia, ib) = (1.0 / a.b.inertia.y, 1.0 / b.b.inertia.y);
    let k = |d: Vec3| {
        let (ta, tb) = (ra.cross(d).y, rb.cross(d).y);
        1.0 / ma + 1.0 / mb + ta * ta * ia + tb * tb * ib
    };
    let jn = -(1.0 + BOUNCE) * vn / k(n);
    let vt = vr - n * vn;
    let mut j = n * jn;
    if vt.length() > 1e-3 {
        let t = vt / vt.length();
        let jt = (vt.length() / k(t)).min(RUB * jn);
        j -= t * jt;
    }
    let turn = |r: Vec3, j: Vec3, inv: f32| (r.cross(j).y * inv).clamp(-YAW_MAX, YAW_MAX);
    // One behind the other, both facing about the same way, nose to tail.
    let (ga, gb, ta, tb) = if fa.f.dot(fb.f) > 0.5 && n2.dot(fa.f).abs() > 0.7 {
        let (less, more) = (REAR_LOSS, 2.0 - REAR_LOSS);
        if n2.dot(fa.f) < 0.0 { (less, more, REAR_TURN, 1.0) } else { (more, less, 1.0, REAR_TURN) }
    } else {
        (1.0, 1.0, 1.0, 1.0)
    };
    a.b.vel += j / ma * ga;
    b.b.vel -= j / mb * gb;
    a.b.ang.y += turn(ra, j, ia) * ta;
    b.b.ang.y += turn(rb, -j, ib) * tb;
    a.asleep = false;
    b.asleep = false;
    let met = met(-vn);
    pop(if by_first { b } else { a }, met.blow);
    met
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicle::Spec;

    fn kart() -> Spec {
        crate::vehicle::Catalogue::load(&crate::library::data_root()).get("kart")
    }

    fn at(spec: &Spec, x: f32, z: f32, yaw: f32, vel: Vec3) -> Vehicle {
        let mut v = Vehicle::new(spec.clone(), Vec3::new(x, 0.0, z), yaw);
        v.b.vel = vel;
        v
    }

    /// A step of flight and gravity over level ground at `floor`.
    fn fall(v: &mut Vehicle, floor: f32, dt: f32) {
        v.b.vel.y -= v.spec.gravity * dt;
        v.b.pos += v.b.vel * dt;
        if v.b.pos.y <= floor {
            v.b.pos.y = floor;
            v.b.vel.y = 0.0;
        }
        v.nudged = (v.nudged - dt).max(0.0);
    }

    /// A kart pinned against a wall by another is not pushed into it: the
    /// other kart takes the whole push.
    #[test]
    fn a_kart_against_a_wall_is_not_pushed_into_it() {
        use crate::world::material::STONE;
        use crate::world::store::Voxels;
        // Flat ground at 4 m, and a wall 3 m high from x = 3 m east.
        let mut store = Store::default();
        for cz in -2..2 {
            for cx in -2..2 {
                for cy in 0..4 {
                    store.chunks.insert((cx, cy, cz), Voxels::Uniform(0));
                }
            }
        }
        for x in -64..64 {
            for z in -64..64 {
                let top = if x >= 12 { 28 } else { 16 };
                for y in 0..top {
                    store.set(x, y, z, STONE);
                }
            }
        }
        let s = kart();
        let half = Footprint::of(&at(&s, 0.0, 0.0, 0.0, Vec3::ZERO)).half.x;
        let w = half * 2.0;
        let put = |x: f32, vel: Vec3| {
            let mut v = Vehicle::new(s.clone(), Vec3::new(x, 4.0, 0.0), 0.0);
            v.b.vel = vel;
            v
        };
        let mut a = put(3.0 - half - 0.03, Vec3::ZERO);
        assert!(clear(&store, &a), "the kart by the wall should be clear of it to begin with");
        let mut b = put(3.0 - half - 0.03 - w + 0.2, Vec3::new(3.0, 0.0, 0.0));
        let (ax, bx) = (a.b.pos.x, b.b.pos.x);
        karts(&mut a, &mut b, Some(&store));
        assert!(clear(&store, &a), "pushed into the wall: x {} from {ax}", a.b.pos.x);
        assert!(b.b.pos.x < bx - 0.1, "b not pushed back: {} from {bx}", b.b.pos.x);
    }

    /// The footprint covers the wheels: two karts side by side touch when
    /// their tyres do, not 0.2 m later (or, with a `bump_box`, its sides:
    /// the kart is drawn bigger than its wheels).
    #[test]
    fn side_by_side_karts_touch_at_the_tyres() {
        let s = kart();
        let w = s.bump_box.map_or(s.track + s.tyre_width, |b| b[0]);
        let a = Footprint::of(&at(&s, 0.0, 0.0, 0.0, Vec3::ZERO));
        assert!(overlap(&a, &Footprint::of(&at(&s, w - 0.05, 0.0, 0.0, Vec3::ZERO))).is_some());
        assert!(overlap(&a, &Footprint::of(&at(&s, w + 0.05, 0.0, 0.0, Vec3::ZERO))).is_none());
    }

    /// A nose driven into the middle of another kart's side doesn't slip
    /// through: a footprint has no gaps along its side.
    #[test]
    fn a_nose_into_a_side_is_stopped() {
        let s = kart();
        // b faces north (-z) at the origin; a comes at its side from the
        // east, facing west, at 15 m/s.
        let mut a = at(&s, 1.6, 0.0, std::f32::consts::FRAC_PI_2, Vec3::new(-15.0, 0.0, 0.0));
        let mut b = at(&s, 0.0, 0.0, 0.0, Vec3::ZERO);
        let dt = 1.0 / 60.0;
        let floor = a.b.pos.y;
        for _ in 0..30 {
            fall(&mut a, floor, dt);
            fall(&mut b, floor, dt);
            karts(&mut a, &mut b, None);
            let deep = overlap(&Footprint::of(&a), &Footprint::of(&b)).map_or(0.0, |o| o.1);
            assert!(deep < 0.02, "went {deep:.2} m in");
            if (a.b.pos.z - b.b.pos.z).abs() > 1.5 {
                return;
            }
        }
        assert!(a.b.pos.x > b.b.pos.x, "went through: a {:?} b {:?}", a.b.pos, b.b.pos);
    }

    /// A rear-end passes speed forward: the front kart is sped up and the
    /// rear one slowed.
    #[test]
    fn a_rear_end_speeds_up_the_kart_in_front() {
        let s = kart();
        let mut front = at(&s, 0.0, 0.0, 0.0, Vec3::new(0.0, 0.0, -20.0));
        let len = Footprint::of(&front).half.y * 2.0;
        let mut back = at(&s, 0.0, len - 0.05, 0.0, Vec3::new(0.0, 0.0, -25.0));
        let hard = karts(&mut back, &mut front, None).hard;
        assert!(hard > 4.0, "{hard}");
        assert!(-front.b.vel.z > 20.5, "front {}", -front.b.vel.z);
        assert!(25.0 + back.b.vel.z < -front.b.vel.z - 20.0, "the kart behind lost more than it gave");
        assert!(-back.b.vel.z < 24.5, "back {}", -back.b.vel.z);
    }

    /// Run into from behind, a spun-out kart and one far slower are shoved
    /// out of the way: the kart behind keeps nearly all its speed and gets
    /// past, never through it, and the one in front gains little.
    #[test]
    fn a_slow_kart_is_shoved_aside() {
        let s = kart();
        for (loose, v) in [(true, 12.0f32), (true, 0.0), (false, 10.0), (false, 0.0)] {
            for across in [-0.6f32, 0.0, 0.6] {
                let mut front = at(&s, across, 0.0, 0.0, Vec3::new(0.0, 0.0, -v));
                front.loose = loose;
                let len = Footprint::of(&front).half.y * 2.0;
                let mut back = at(&s, 0.0, len - 0.05, 0.0, Vec3::new(0.0, 0.0, -28.0));
                let (dt, mut knocks) = (1.0 / 60.0, 0);
                let mut touching = 0;
                let floor = front.b.pos.y;
                let mut pushed = 0.0f32;
                for _ in 0..90 {
                    fall(&mut front, floor, dt);
                    fall(&mut back, floor, dt);
                    let was = front.b.vel.x;
                    let hard = karts(&mut back, &mut front, None).hard;
                    pushed = pushed.max((front.b.vel.x - was).abs());
                    knocks += u32::from(hard > 1.5);
                    touching += u32::from(hard > 0.0);
                    assert!(overlap(&Footprint::of(&back), &Footprint::of(&front)).is_none_or(|o| o.1 < 0.02), "went through");
                }
                let tag = format!("loose {loose}, {v} m/s, {across} m across");
                // Only drawn off the ground, and never jerked sideways.
                assert_eq!((front.b.pos.y, back.b.pos.y), (floor, floor), "{tag}: left the ground");
                assert!(front.bounce.hopping() && !back.bounce.hopping(), "{tag}: the wrong kart hops, or none");
                assert!(pushed <= SHOVE_PUSH + 1e-3, "{tag}: jerked sideways by {pushed:.1} m/s in a step");
                if std::env::var("KTRACE").is_ok_and(|t| t == "shove") {
                    eprintln!("{tag}: behind {:.1} m/s, in front {:.1}, {touching} steps, {:.1} m aside", -back.b.vel.z, -front.b.vel.z, front.b.pos.x - across);
                }
                let (b, f) = (-back.b.vel.z, -front.b.vel.z);
                assert!(b > 0.75 * 28.0, "{tag}: the kart behind is down to {b:.1} m/s");
                assert!(back.b.pos.z < front.b.pos.z - 2.0, "{tag}: not past it");
                assert!(f < v + 14.0, "{tag}: the kart in front got {:.1} m/s", f - v);
                assert!(touching < 40 && knocks == 1, "{tag}: touching for {touching} steps, {knocks} knocks");
            }
        }
    }

    /// The same closing speed is a big blow straight into a tail or the
    /// middle of a side, less off centre, and next to nothing off a corner
    /// or rubbing along a side. It is the one that ran in that made it.
    #[test]
    fn a_square_hit_is_a_bigger_blow_than_a_glancing_one() {
        use std::f32::consts::FRAC_PI_2;
        let s = kart();
        let f = Footprint::of(&at(&s, 0.0, 0.0, 0.0, Vec3::ZERO));
        let (w, l) = (f.half.x * 2.0, f.half.y * 2.0);
        // Into a kart going the same way from behind, `off` of a width across.
        let behind = |off: f32| {
            let mut t = at(&s, w * off, 0.0, 0.0, Vec3::new(0.0, 0.0, -10.0));
            let mut h = at(&s, 0.0, l - 0.05, 0.0, Vec3::new(0.0, 0.0, -25.0));
            karts(&mut h, &mut t, None)
        };
        // Into the side of one crossing, `off` of a length along it. The
        // one hit is the faster, and still isn't the one that made it.
        let side = |off: f32| {
            let mut t = at(&s, 0.0, l * off, 0.0, Vec3::new(0.0, 0.0, -20.0));
            let mut h = at(&s, w * 0.5 + l * 0.5 - 0.05, 0.0, FRAC_PI_2, Vec3::new(-15.0, 0.0, 0.0));
            karts(&mut t, &mut h, None)
        };
        // Alongside, both fast, leaning in.
        let rub = {
            let mut t = at(&s, 0.0, 0.0, 0.0, Vec3::new(0.0, 0.0, -25.0));
            let mut h = at(&s, w - 0.03, 0.0, 0.0, Vec3::new(-8.0, 0.0, -25.0));
            karts(&mut h, &mut t, None)
        };
        let (full, most, corner) = (behind(0.0), behind(0.4), behind(0.85));
        assert!(full.hard > 14.0 && full.blow > 0.99 * full.hard && full.by_first, "behind: {full:?}");
        assert!(most.blow < full.blow && most.blow > SLAM, "a little off: {most:?}");
        assert!(corner.blow < 0.1 * full.blow, "a corner: {corner:?}");
        let (middle, end) = (side(0.0), side(0.8));
        assert!(middle.blow > 12.0 && !middle.by_first, "into the side: {middle:?}");
        assert!(end.blow < 0.5 * middle.blow, "off the end of the side: {end:?}");
        assert!(rub.hard > 7.0 && rub.blow < 1.0, "a rub: {rub:?}");
        if std::env::var("KTRACE").is_ok_and(|t| t == "square") {
            eprintln!("behind {full:?}, {most:?}, {corner:?}; side {middle:?}, {end:?}; rub {rub:?}");
        }
    }

    /// Shoved at a wall, a kart goes to the side that has room.
    #[test]
    fn a_shove_goes_round_a_wall() {
        use crate::world::material::STONE;
        use crate::world::store::Voxels;
        let mut store = Store::default();
        for cz in -2..2 {
            for cx in -2..2 {
                for cy in 0..4 {
                    store.chunks.insert((cx, cy, cz), Voxels::Uniform(0));
                }
            }
        }
        for x in 12..40 {
            for z in -60..60 {
                for y in 0..28 {
                    store.set(x, y, z, STONE);
                }
            }
        }
        let s = kart();
        let half = Footprint::of(&at(&s, 0.0, 0.0, 0.0, Vec3::ZERO)).half;
        // Just clear of the wall at x = 3 m, and hit a little to its left.
        let put = |x: f32, z: f32, v: f32| {
            let mut k = Vehicle::new(s.clone(), Vec3::new(x, 4.0, z), 0.0);
            k.b.vel = Vec3::new(0.0, 0.0, -v);
            k
        };
        let x = 3.0 - half.x - 0.05;
        let (mut front, mut back) = (put(x, 0.0, 5.0), put(x - 0.3, half.y * 2.0 - 0.05, 25.0));
        front.loose = true;
        karts(&mut back, &mut front, Some(&store));
        assert!(front.b.vel.x < -0.5 * SHOVE_PUSH, "sent into the wall at {:.1} m/s", front.b.vel.x);
    }

    /// Two karts pressed together side by side at speed lose a little to
    /// the rubbing, neither gains, and neither is turned far.
    #[test]
    fn rubbing_side_by_side_costs_a_little_speed() {
        let s = kart();
        let w = s.track + s.tyre_width;
        let mut a = at(&s, 0.0, 0.0, 0.0, Vec3::new(0.0, 0.0, -25.0));
        let mut b = at(&s, w - 0.1, 0.0, 0.0, Vec3::new(0.0, 0.0, -25.0));
        let dt = 1.0 / 60.0;
        for _ in 0..120 {
            // Each steers into the other a little.
            a.b.vel.x += 2.0 * dt;
            b.b.vel.x -= 2.0 * dt;
            a.b.pos += a.b.vel * dt;
            b.b.pos += b.b.vel * dt;
            karts(&mut a, &mut b, None);
            a.b.ang = Vec3::ZERO;
            b.b.ang = Vec3::ZERO;
        }
        for v in [&a, &b] {
            let fwd = -v.b.vel.z;
            assert!(fwd <= 25.01 && fwd > 23.0, "{fwd}");
        }
    }

    /// A corner tap turns a kart, and by no more than YAW_MAX.
    #[test]
    fn a_corner_tap_turns_but_does_not_spin() {
        let s = kart();
        let mut a = at(&s, 0.0, 0.0, 0.0, Vec3::new(0.0, 0.0, -20.0));
        let f = Footprint::of(&a);
        // b's nose clips a's rear right corner, b a little faster.
        let mut b = at(&s, f.half.x * 1.6, f.half.y * 2.0 - 0.1, 0.0, Vec3::new(0.0, 0.0, -26.0));
        karts(&mut a, &mut b, None);
        assert!(a.b.ang.y.abs() > 0.05, "not turned: {}", a.b.ang.y);
        assert!(a.b.ang.y.abs() <= YAW_MAX + 1e-4);
    }

    /// Head on, both are stopped and bounced back a little, and neither is
    /// lifted.
    #[test]
    fn head_on_stops_both_and_lifts_neither() {
        let s = kart();
        let mut a = at(&s, 0.0, 0.0, 0.0, Vec3::new(0.0, 0.0, -20.0));
        let len = Footprint::of(&a).half.y * 2.0;
        let mut b = at(&s, 0.0, -len + 0.05, std::f32::consts::PI, Vec3::new(0.0, 0.0, 20.0));
        karts(&mut a, &mut b, None);
        assert!(a.b.vel.z > 0.0 && a.b.vel.z < 20.0, "{}", a.b.vel.z);
        assert!(b.b.vel.z < 0.0, "{}", b.b.vel.z);
        assert_eq!(a.b.vel.y, 0.0);
        assert_eq!(b.b.vel.y, 0.0);
    }
}
