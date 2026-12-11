//! The two items that move karts without hurting them (`arms.rs` has the
//! rest):
//!
//! - Gravity well: lobbed up the road or dropped behind, it lands, and after
//!   `well_arm_s` pulls every kart within `well_radius` toward its middle for
//!   `well_s`. No damage and no spin: it drags a kart off its line, off the
//!   apex, into a wall or onto someone's goo. The pull is a push on the
//!   kart's speed, so the tyres fight it with their grip, and it wins near
//!   the middle and in a corner, where the grip is already spent.
//! - Terrain ripple: a narrow crest of raised voxels running up the road at
//!   `ripple_speed`, in the lane it was fired from, over hills and round
//!   corners. A kart it catches is thrown up `ripple_lift` m/s (2 to 3 m,
//!   about a second in the air) and loses its drift. The crest is drawn as
//!   the top of the ground it runs over heaving up, blocks in that
//!   material's colour standing on it, rather than written into the voxels,
//!   which would remesh a chunk every step.
//!
//! Neither is a hit: a shield and overdrive turn the ripple, and nothing
//! turns the well.

use super::arms::ground_top;
use crate::defs::kart::ItemRules;
use crate::vehicle::bot::{Place, Track};
use glam::{Vec2, Vec3};

/// What a thrown well falls with, m/s², and the most it flies before it is
/// given up on (over a drop with no ground near).
const WELL_G: f32 = 20.0;
const WELL_AIR_MAX: f32 = 4.0;
/// Within this of the middle the pull eases off, so a kart parked on a well
/// is not shaken about it.
const WELL_CORE: f32 = 1.5;
/// How far above or below a well a kart can be and still be pulled: a deck
/// over it is out of reach.
const WELL_REACH_Y: f32 = 4.0;

/// The crest: half its depth along the road and half its width across it,
/// metres, and how far above or below it a kart can be and be caught.
pub const RIPPLE_DEPTH: f32 = 2.0;
pub const RIPPLE_HALF: f32 = 2.0;
const RIPPLE_REACH_Y: f32 = 2.5;
/// Metres before the end of its run the crest sinks back into the road.
pub const RIPPLE_SINK: f32 = 30.0;

pub struct Well {
    pub at: Vec3,
    vel: Vec3,
    /// Seconds since it landed; None while it flies.
    pub t: Option<f32>,
    air: f32,
    /// The kart that threw it, which it leaves alone: thrown ahead, it
    /// lands in its own kart's path.
    pub by: usize,
}

impl Well {
    pub fn new(at: Vec3, vel: Vec3, by: usize) -> Well {
        Well { at, vel, t: None, air: 0.0, by }
    }

    /// Whether it pulls now.
    pub fn pulling(&self, r: &ItemRules) -> bool {
        self.t.is_some_and(|t| t >= r.well_arm_s && t < r.well_arm_s + r.well_s)
    }

    /// A step of `dt`: falling until it meets the ground, then sitting out
    /// its time. False once it is spent.
    pub fn step(&mut self, store: &crate::world::store::Store, r: &ItemRules, dt: f32) -> bool {
        if let Some(t) = self.t {
            self.t = Some(t + dt);
            return t + dt < r.well_arm_s + r.well_s;
        }
        self.vel.y -= WELL_G * dt;
        let next = self.at + self.vel * dt;
        if let Some(top) = ground_top(store, next.x, next.z, next.y) {
            if next.y <= top {
                self.at = Vec3::new(next.x, top, next.z);
                self.vel = Vec3::ZERO;
                self.t = Some(0.0);
                crate::noises::emit(crate::noises::Noise::at(crate::noises::Kind::Clank, self.at, 0.5));
                return true;
            }
        }
        self.at = next;
        self.air += dt;
        self.air < WELL_AIR_MAX
    }

    /// The pull on a kart at `p`, m/s².
    pub fn pull(&self, p: Vec3, r: &ItemRules) -> Vec3 {
        well_pull(self.at, p, r)
    }
}

/// The pull of a well at `at` on a kart at `p`, m/s²: toward the middle,
/// strongest near it and gone at `well_radius`.
fn well_pull(at: Vec3, p: Vec3, r: &ItemRules) -> Vec3 {
    let to = Vec2::new(at.x - p.x, at.z - p.z);
    let d = to.length();
    if d >= r.well_radius || d < 1e-3 || (p.y - at.y).abs() > WELL_REACH_Y {
        return Vec3::ZERO;
    }
    let k = (1.0 - d / r.well_radius).sqrt() * (d / WELL_CORE).min(1.0);
    let way = to / d;
    Vec3::new(way.x, 0.0, way.y) * r.well_pull * k
}

pub struct Ripple {
    pub by: usize,
    /// Where the crest is round the lap, metres, and across the road from
    /// the centreline; +1 up the road, -1 back down it.
    pub s: f32,
    lane: f32,
    pub dir: f32,
    /// Metres run, and the road's top under the crest.
    pub run: f32,
    pub y: f32,
    /// The karts it has caught (bit k), each only once.
    pub caught: u32,
    /// Across the crest, a column every `RIPPLE_COL` m from its left edge:
    /// the ground's top there and the colour of the material on top, so it
    /// is drawn as the ground itself heaving up.
    pub cols: Vec<(f32, [f32; 3])>,
}

/// The width of a column of the ripple's crest, metres.
pub const RIPPLE_COL: f32 = 0.5;

impl Ripple {
    pub fn new(by: usize, s: f32, lane: f32, dir: f32, y: f32) -> Ripple {
        Ripple { by, s, lane, dir, run: 0.0, y, caught: 0, cols: Vec::new() }
    }

    /// Its lane at `s`, inside the road's edges.
    fn lane_at(&self, track: &Track, s: f32) -> f32 {
        let room = (track.width_at(s) * 0.5 - RIPPLE_HALF * 0.5).max(0.0);
        self.lane.clamp(-room, room)
    }

    /// A step of `dt` along the road. False once it has run its range.
    pub fn step(&mut self, store: &crate::world::store::Store, track: &Track, r: &ItemRules, dt: f32) -> bool {
        let len = track.length.max(1.0);
        self.s = (self.s + self.dir * r.ripple_speed * dt).rem_euclid(len);
        self.run += r.ripple_speed * dt;
        let (c, _, right) = self.frame(track);
        let road = track.height_at(self.s).unwrap_or(self.y);
        self.y = ground_top(store, c.x, c.y, road).unwrap_or(road);
        let v = crate::world::gen::VOXEL;
        self.cols.clear();
        let mut x = -RIPPLE_HALF + RIPPLE_COL * 0.5;
        while x < RIPPLE_HALF {
            let p = c + right * x;
            let top = ground_top(store, p.x, p.y, self.y).unwrap_or(self.y);
            let below = ((top - v * 0.5) / v).floor() as i32;
            let mat = store.get((p.x / v).floor() as i32, below, (p.y / v).floor() as i32).unwrap_or(0);
            self.cols.push((top, crate::world::matlib::top_colour(mat)));
            x += RIPPLE_COL;
        }
        self.run < r.ripple_range
    }

    /// The crest's middle (x, z), the way it runs and its right, level.
    pub fn frame(&self, track: &Track) -> (Vec2, Vec2, Vec2) {
        let (p, d) = track.at(self.s);
        let right = Vec2::new(-d.y, d.x);
        (p + right * self.lane_at(track, self.s), d * self.dir, right)
    }

    /// How tall the crest stands, 0 to 1: full until it sinks near the end.
    pub fn height(&self, r: &ItemRules) -> f32 {
        ((r.ripple_range - self.run) / RIPPLE_SINK).clamp(0.0, 1.0)
    }

    /// Whether a kart at `place` and height `y` is on the crest.
    pub fn catches(&self, track: &Track, place: Place, y: f32) -> bool {
        let len = track.length.max(1.0);
        let along = ((place.s - self.s + len * 0.5).rem_euclid(len) - len * 0.5).abs();
        along < RIPPLE_DEPTH && (place.off - self.lane_at(track, self.s)).abs() < RIPPLE_HALF && (y - self.y).abs() < RIPPLE_REACH_Y
    }
}

/// Metres between the rail's glowing pieces.
pub const RAIL_STEP: f32 = 1.5;

/// A slipstream rail: the racing line (`Track::line_at`) lit from
/// `rail_behind` behind its kart to `rail_ahead` in front, moving with it.
pub struct Rail {
    pub by: usize,
    /// Seconds left, and where its kart is round the lap.
    pub left: f32,
    pub s: f32,
    /// The lit pieces this step: where each is, how far along the rail
    /// from its back end, metres, and the road's up there (off world up on
    /// a loop or a wall ride).
    pub points: Vec<(Vec3, f32, Vec3)>,
}

impl Rail {
    pub fn new(by: usize, s: f32, r: &ItemRules) -> Rail {
        Rail { by, left: r.rail_s, s, points: Vec::new() }
    }

    /// A step of `dt`: the pieces laid again on the road from where its
    /// kart is now (`s`, set by the race). False once it runs out.
    pub fn step(&mut self, store: &crate::world::store::Store, track: &Track, r: &ItemRules, dt: f32) -> bool {
        self.left -= dt;
        self.points.clear();
        let len = track.length.max(1.0);
        let n = ((r.rail_ahead + r.rail_behind) / RAIL_STEP) as usize;
        for i in 0..=n {
            let d = i as f32 * RAIL_STEP;
            let s = (self.s - r.rail_behind + d).rem_euclid(len);
            // Over a ribbon (a loop, a corkscrew, a wall ride) the rail
            // goes round on it, where the karts are, not along the ground
            // under it: as far round it as `s` is through its stretch.
            if let Some(rb) = track.ribbons.iter().find(|rb| (s - rb.from).rem_euclid(len) < (rb.to - rb.from).rem_euclid(len)) {
                let k = (s - rb.from).rem_euclid(len) / (rb.to - rb.from).rem_euclid(len).max(1.0);
                let (p, _, up) = rb.frame(k * rb.length());
                self.points.push((p, d, up));
                continue;
            }
            let (p, w) = track.at(s);
            let q = p + Vec2::new(-w.y, w.x) * track.line_at(s);
            let road = track.height_at(s).unwrap_or(0.0);
            let y = ground_top(store, q.x, q.y, road).unwrap_or(road);
            self.points.push((Vec3::new(q.x, y, q.y), d, Vec3::Y));
        }
        self.left > 0.0
    }

    /// Whether a kart at `place` is riding it.
    pub fn rides(&self, track: &Track, place: Place, r: &ItemRules) -> bool {
        let len = track.length.max(1.0);
        let from_back = (place.s - (self.s - r.rail_behind)).rem_euclid(len);
        from_back <= r.rail_behind + r.rail_ahead && (place.off - track.line_at(place.s)).abs() < r.rail_half
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pull is toward the middle, strongest near it, gone at the edge
    /// and over a deck above.
    #[test]
    fn a_well_pulls_toward_its_middle() {
        let r = ItemRules::default();
        let at = Vec3::new(0.0, 10.0, 0.0);
        let near = well_pull(at, Vec3::new(3.0, 10.5, 0.0), &r);
        let far = well_pull(at, Vec3::new(9.0, 10.5, 0.0), &r);
        assert!(near.x < 0.0 && near.y == 0.0 && near.z.abs() < 1e-5);
        assert!(near.length() > far.length() && far.length() > 0.0);
        assert!(near.length() > 22.0, "the middle outpulls a kart's tyres: {:.1}", near.length());
        assert_eq!(well_pull(at, Vec3::new(r.well_radius + 0.1, 10.0, 0.0), &r), Vec3::ZERO);
        assert_eq!(well_pull(at, Vec3::new(3.0, 16.0, 0.0), &r), Vec3::ZERO);
        assert!(well_pull(at, Vec3::new(0.3, 10.0, 0.0), &r).length() < near.length());
    }

    fn ring() -> Track {
        let pts = (0..200).map(|i| {
            let a = i as f32 / 200.0 * std::f32::consts::TAU;
            Vec2::new(100.0 * a.cos(), -100.0 * a.sin())
        });
        Track::new(pts.collect(), 10.0)
    }

    fn at(s: f32, off: f32) -> Place {
        Place { seg: 0, s, off }
    }

    /// The crest catches a kart in its lane where it is, and not one a lane
    /// over, ahead of it, or on a deck above; round the lap's end too.
    #[test]
    fn a_ripple_catches_karts_on_its_crest() {
        let track = ring();
        let mut rp = Ripple::new(0, 50.0, 2.0, 1.0, 0.0);
        assert!(rp.catches(&track, at(51.0, 2.5), 0.5));
        assert!(!rp.catches(&track, at(51.0, -2.5), 0.5));
        assert!(!rp.catches(&track, at(56.0, 2.0), 0.5));
        assert!(!rp.catches(&track, at(51.0, 2.0), 6.0));
        rp.s = track.length - 0.5;
        assert!(rp.catches(&track, at(0.8, 2.0), 0.0), "across the line");
    }

    /// The rail runs from `rail_behind` behind its kart to `rail_ahead` in
    /// front along the racing line, and only close to the line counts.
    #[test]
    fn a_rail_is_ridden_near_the_line_around_its_kart() {
        let track = ring();
        let r = ItemRules::default();
        let rail = Rail::new(0, 300.0, &r);
        let line = |s: f32| track.line_at(s);
        assert!(rail.rides(&track, at(300.0, line(300.0)), &r));
        assert!(rail.rides(&track, at(300.0 - r.rail_behind + 1.0, line(261.0) + 1.0), &r), "in the wake");
        assert!(rail.rides(&track, at(300.0 + r.rail_ahead - 1.0, line(389.0)), &r));
        assert!(!rail.rides(&track, at(300.0 + r.rail_ahead + 5.0, line(395.0)), &r));
        assert!(!rail.rides(&track, at(300.0, line(300.0) + r.rail_half + 0.5), &r));
    }
}
