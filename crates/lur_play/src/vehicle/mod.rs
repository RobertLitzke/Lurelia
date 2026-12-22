//! Four wheels: a rigid body on four sprung wheels, for the dune buggy and
//! whatever follows it (an ATV, karts). Independent of `Ride` and of the
//! keys: a `Vehicle` is driven by `Controls`, which the player's keys fill
//! in ride/drive.rs and a bot or a gamepad could fill the same way. A parked
//! car and the one being driven are the same struct.
//!
//! Each 60 Hz step runs `SUBSTEPS` substeps: the springs are soft, but the
//! bump stop and the tyres are stiff, and substeps are the cheap cure. The
//! ground under each wheel is read once a step, as a plane.

mod assist;
mod body;
pub mod trick;
pub mod bot;
pub mod draw;
mod grip;
mod kart;
#[cfg(any(test, feature = "testing"))]
pub mod course;
#[cfg(test)]
mod lab;
pub mod lights;
mod rail;
pub use rail::Rail;
pub mod seat;
pub mod spec;
pub mod touch;
pub mod tune;
pub mod wheel;

pub use body::Body;
pub use spec::{Catalogue, Handling, Spec, Steering};

use crate::world::noise::smoothstep;
use crate::world::store::{Cell, Store, VoxelRead, Window, WindowBuf};
use glam::{Quat, Vec3};
use wheel::Contact;

/// Seconds a drift's boost holds the boosted top speed, for each tier of
/// charge it fired with.
const DRIFT_KICK_SECS: f32 = 0.84;
/// The share of its own top speed that a drift's boost, a boost pad and the
/// BOOST item add on top of `Spec::boost_speed` (`Vehicle::boost_for`). A
/// landing, a rocket start and Shift don't.
const FAST_TOP: f32 = 0.05;
/// The drag a road's surface puts on a kart's wheels (hardpack's): what is
/// over it is rough ground's, which `Spec::rough` scales.
const ROAD_DRAG: f32 = 0.25;
/// The levels a drift charges, one each `Spec::drift_charge` seconds.
pub const DRIFT_TIERS: u32 = 3;
/// How far a drifting kart's body is drawn leaning out of the turn,
/// radians, and how much further each tier.
const DRIFT_LEAN: f32 = 0.06;
const DRIFT_LEAN_TIER: f32 = 0.014;
/// How far an ATV's rider leans, radians for each g, and the most they do.
const RIDER_LEAN: f32 = 0.3;
const RIDER_BACK: f32 = 0.24;
/// Seconds after a boost begins that `Vehicle::surge` stops counting: the
/// driver is back upright and the exhaust's flare is over well before.
pub const SURGE_DONE: f32 = 1.0;

/// On a flight this many seconds long from lip to landing, a kart turns its
/// nose to its landing (`Vehicle::nose_for`) and sticks to it
/// (`Vehicle::stick_to`). An ordinary jump is about a second and is left as
/// it is. Off the ground for `OFF_GROUND`, it isn't just over a bump.
const LONG_AIR: f32 = 1.2;
const OFF_GROUND: f32 = 0.1;
/// Seconds after such a flight that a bounce counts as more of it.
const FLEW_SECS: f32 = 2.0;
/// After such a flight, for this long from touching down, a kart leaves the
/// ground no faster than this, m/s.
const STICK_SECS: f32 = 1.8;
const STICK_BOUNCE: f32 = 0.5;
/// How far ahead along its path it looks for the ground and how often,
/// seconds; how far either side of there the slope is taken over, metres;
/// and the steepest it turns to, radians.
const NOSE_AHEAD: f32 = 1.25;
const NOSE_STEP: f32 = 0.05;
const NOSE_SPAN: f32 = 2.5;
const NOSE_MOST: f32 = 0.6;

pub const SUBSTEPS: usize = 4;
/// Seconds clear of animals before running into one costs speed again.
const BRUSH_SECS: f32 = 0.5;

/// What the driver (or a bot) asks of the car this step.
#[derive(Clone, Copy, Default, Debug)]
pub struct Controls {
    /// 0 to 1.
    pub throttle: f32,
    /// 0 to 1: brake while rolling forward, reverse once stopped.
    pub brake: f32,
    /// -1 (full left) to 1 (full right), of the lock at this speed.
    pub steer: f32,
    pub handbrake: bool,
    /// Held loads the springs; let go to hop.
    pub hop: bool,
    pub boost: bool,
    /// Air control: 1 noses down, 1 rolls right.
    pub pitch: f32,
    pub roll: f32,
    /// The trick key (trick.rs): pressed in the air, a whole turn.
    pub trick: bool,
}

/// One wheel's state, for the physics and for drawing it.
#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    /// Where it hangs from, in the body frame.
    pub mount: Vec3,
    pub rear: bool,
    pub left: bool,
    /// Hub below the mount along the body's down, metres, and as it was a
    /// step ago (for drawing between steps).
    pub t: f32,
    pub prev_t: f32,
    pub contact: Option<Contact>,
    pub down: bool,
    /// Load on the tyre, newtons.
    pub load: f32,
    pub slip: f32,
    pub slide: f32,
    pub spin: f32,
    /// Compression, metres, and its rate.
    pub x: f32,
    pub x_dot: f32,
    /// The wheel's turn about its axle, radians, now and a step ago.
    pub roll: f32,
    pub prev_roll: f32,
    omega: f32,
}

/// A kart drift under way: which way (1 right, -1 left), for how long, and
/// the speed it carries, which a drift sheds only slowly.
#[derive(Clone, Copy, Debug)]
pub struct Drift {
    pub dir: f32,
    pub t: f32,
    pub keep: f32,
}

/// Something the car did this step, for the HUD, the sound and the dust.
#[derive(Clone, Debug, Default)]
pub struct Events {
    pub note: Option<String>,
    /// Hit the bump stop or landed hard: how hard, m/s.
    pub thump: f32,
    /// Struck rock with the chassis: how hard, m/s.
    pub crash: f32,
    pub clean_landing: bool,
    /// A drift's boost fired this step: how many tiers it had charged.
    pub drift_boost: f32,
    /// A flight of more than `LANDED_AIR` seconds came to an end this step,
    /// once the landing was settled (three wheels down, or 0.3 s passed).
    pub landed: Option<Landed>,
}

/// A landing after a flight: seconds in the air, the hardest the springs
/// were struck while it settled (m/s), and whether it was clean (upright
/// and soft enough for a kart's landing boost).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landed {
    pub air: f32,
    pub impact: f32,
    pub clean: bool,
    /// The air tricks it came down on, counted only on a clean landing.
    pub tricks: trick::Tricks,
}

/// Air time, seconds, that makes a landing worth reporting (`Events::landed`).
pub const LANDED_AIR: f32 = 0.5;
/// The drawn squash of a kart's body on its springs as it lands: metres of
/// drop for each m/s the springs were struck at, the most it drops, and its
/// spring's rate (Hz) and damping. Drawn only.
const SQUASH_PER: f32 = 0.03;
const SQUASH_MOST: f32 = 0.16;
const SQUASH_HZ: f32 = 3.2;
const SQUASH_DAMP: f32 = 0.42;

pub struct Vehicle {
    pub spec: Spec,
    pub b: Body,
    pub prev_pos: Vec3,
    pub prev_rot: Quat,
    pub wheels: [Wheel; 4],
    /// The front wheels' angle, radians, positive to the left.
    pub steer: f32,
    pub prev_steer: f32,
    preload: f32,
    hop_was: bool,
    /// The kart's drift, and seconds of drift boost left.
    pub drift: Option<Drift>,
    /// A kart's tyres' friction on the ground under it last step, surface and
    /// water taken in (0 in the air): what a bot can feel of a slick road.
    pub ground_mu: f32,
    pub kick_t: f32,
    /// Seconds since a boost last began, and how big it was (its seconds,
    /// as `kick_t` was set): a kart's driver is thrown back in the seat and
    /// its exhaust flares (draw.rs, fx/hooks.rs). Drawn only.
    pub surge: f32,
    pub surge_k: f32,
    kick_seen: f32,
    /// Seconds left of `FAST_TOP` more top speed (`boost_for`).
    pub fast_t: f32,
    pub air_time: f32,
    /// The angle a kart on a long flight turns its nose to (`nose_for`).
    nose_to: Option<f32>,
    /// Seconds it goes on doing so after one, off any bounce.
    flew: f32,
    /// An air trick under way (trick.rs), whether the trick key was pressed
    /// in this flight and is still held, and the key a step ago.
    pub spin: Option<trick::Spin>,
    trick_armed: bool,
    trick_was: bool,
    /// The tricks finished in this flight, and those it touched down with.
    pub tricks: trick::Tricks,
    landed_tricks: trick::Tricks,
    /// Seconds left of sticking to the ground it came down on.
    stick_t: f32,
    /// Gliding (race/course.rs): its nose and its bank steer it, so they
    /// are the driver's however long it is up.
    pub gliding: bool,
    pub grounded: usize,
    /// Extra on the spec's gravity, as a multiple (1: none). A race sets it
    /// on a low-gravity stretch.
    pub gravity_k: f32,
    /// Touched down after a jump: seconds since, and the hardest impact.
    landing: Option<(f32, f32, f32)>,
    upset: f32,
    pub righting: f32,
    /// The last place it had four wheels down and was upright.
    pub last_good: Option<(Vec3, Quat)>,
    good_t: f32,
    /// The drawn chassis' extra roll and pitch, and their rates.
    vis: [f32; 4],
    pub prev_vis: [f32; 2],
    /// The rider's own lean on top of the chassis (roll and its rate, pitch
    /// and its rate), and last step's angles (`rider_lean`).
    rider: [f32; 4],
    prev_rider: [f32; 2],
    prev_vel: Vec3,
    /// The engine: revs 0 (idle) to 1, and how hard it is working.
    pub rpm: f32,
    pub load: f32,
    pub boosting: bool,
    /// The brakes were on last step (the brake pedal while rolling forward,
    /// the throttle while rolling back, or the handbrake): the brake lights.
    pub braking: bool,
    /// Water over the floor, metres.
    pub wade: f32,
    pub stalled: bool,
    still: f32,
    pub asleep: bool,
    /// Waiting at the edge of the loaded world.
    pub waiting: bool,
    /// Whether the ground is drawn sloped (the last step's): the chassis
    /// meets the same ground the wheels do.
    slopes: bool,
    /// A kart: the ground just ahead is steeper than any road
    /// (`kart::STEEP`), so it is met as a wall and not climbed.
    steep: bool,
    /// A kart spun out: its tyres hardly grip (`kart::LOOSE`), so it slides
    /// on, and anyone who runs into it shoves it aside (touch.rs).
    pub loose: bool,
    /// How battered a kart is drawn, 0 (whole) to 3 (a race's `Harm::wear`).
    pub wear: u8,
    /// Seconds since which another kart's shove, and an animal, count as
    /// the same bump still: no second knock, and no more speed lost.
    nudged: f32,
    brushed: f32,
    /// A hop it is drawn making when another kart slams into it.
    pub(crate) bounce: Bounce,
    pub events: Events,
    /// The body drawn sunk on its springs after a landing, metres, now and
    /// a step ago, and how fast it moves (`SQUASH_*`). Drawn only.
    pub squash: f32,
    pub prev_squash: f32,
    squash_v: f32,
    /// The buffers `Window` copies each step's voxels into, kept between steps.
    window: WindowBuf,
    /// The ribbon it is riding (rail.rs), if any.
    pub rail: Option<Rail>,
}

/// A hop that is only drawn (draw.rs): how far off the road a kart is shown
/// over where it really is, m, now and a step ago, and how fast it rises.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Bounce {
    up: f32,
    prev: f32,
    vel: f32,
}

impl Bounce {
    /// Start one at `vel` m/s, or leave the one under way if it is higher.
    fn hop(&mut self, vel: f32) {
        self.vel = self.vel.max(vel);
    }

    #[cfg(test)]
    fn hopping(&self) -> bool {
        self.vel > 0.0 || self.up > 0.0
    }

    fn step(&mut self, gravity: f32, dt: f32) {
        self.prev = self.up;
        if self.up > 0.0 || self.vel > 0.0 {
            self.vel -= gravity * dt;
            self.up += self.vel * dt;
            if self.up <= 0.0 {
                (self.up, self.vel) = (0.0, 0.0);
            }
        }
    }

    /// How far up it is drawn, `alpha` of the way through the step.
    pub fn at(&self, alpha: f32) -> f32 {
        self.prev + (self.up - self.prev) * alpha
    }
}

/// The yaw (the game's convention: forward is (-sin, -cos)) of a body
/// orientation's forward.
pub fn yaw_of(rot: Quat) -> f32 {
    crate::util::yaw_of(rot * Vec3::NEG_Z)
}

/// The ground under `q` (voxel tops, within a couple of metres above it and
/// six below): where a car is set down or a driver steps out.
pub fn draw_ground(store: &Store, q: Vec3) -> Option<f32> {
    wheel::height(store, q.x, q.z, q.y + 2.0, 8.0, false).map(|(h, _)| h)
}

/// The ground under `p` (x, z), searching down from a little above `near`
/// and then from high up: where a car is set down on a grid or back on a
/// track.
pub fn ground(store: &Store, p: glam::Vec2, near: f32) -> f32 {
    let at = |y: f32| draw_ground(store, Vec3::new(p.x, y, p.y));
    at(near + 6.0).or_else(|| (0..40).rev().find_map(|k| at(k as f32 * 8.0))).unwrap_or(near)
}

/// The yaw of a car facing along `d`, a direction on the ground (x, z).
pub fn yaw_along(d: glam::Vec2) -> f32 {
    (-d.x).atan2(-d.y)
}

/// Two cars touching, as a race has them: two karts by their footprints
/// (`touch::karts`; with `store`, neither is pushed into a wall), any other
/// pair by their chassis spheres (`bump`), which makes no blow.
pub fn meet(a: &mut Vehicle, b: &mut Vehicle, store: Option<&Store>) -> touch::Met {
    if a.spec.handling == Handling::Kart && b.spec.handling == Handling::Kart {
        touch::karts(a, b, store)
    } else {
        touch::Met { hard: bump(a, b), ..Default::default() }
    }
}

/// Two cars touching: their chassis spheres pushed apart and an impulse
/// between them at the contact, so a nudge turns the car it hits. Returns
/// how hard they met, m/s.
fn bump(a: &mut Vehicle, b: &mut Vehicle) -> f32 {
    if (a.b.pos - b.b.pos).length() > 6.0 {
        return 0.0;
    }
    let mut hardest = 0.0f32;
    for i in 0..a.spec.collide.len() {
        for j in 0..b.spec.collide.len() {
            let (sa, sb) = (a.spec.collide[i], b.spec.collide[j]);
            let ca = a.b.pos + a.b.rot * Vec3::new(sa[0], sa[1], sa[2]);
            let cb = b.b.pos + b.b.rot * Vec3::new(sb[0], sb[1], sb[2]);
            let d = ca - cb;
            let dist = d.length();
            let reach = sa[3] + sb[3];
            if dist >= reach || dist < 1e-4 {
                continue;
            }
            let n = d / dist;
            let pen = reach - dist;
            let p = cb + n * sb[3];
            a.b.pos += n * pen * 0.5;
            b.b.pos -= n * pen * 0.5;
            let vn = (a.b.point_vel(p) - b.b.point_vel(p)).dot(n);
            if vn >= 0.0 {
                continue;
            }
            hardest = hardest.max(-vn);
            let k = |body: &Body| {
                let r = p - body.pos;
                1.0 / body.mass + n.dot(body.inv_i(r.cross(n)).cross(r))
            };
            let j = -(1.2 * vn) / (k(&a.b) + k(&b.b));
            a.b.impulse(p, n * j);
            b.b.impulse(p, -n * j);
        }
    }
    if hardest > 0.0 {
        a.asleep = false;
        b.asleep = false;
    }
    hardest
}

impl Vehicle {
    /// Whether the chassis is clear of rock where it stands.
    pub fn fits(&self, store: &Store) -> bool {
        self.spec.collide.iter().all(|s| {
            let c = self.b.pos + self.b.rot * Vec3::new(s[0], s[1], s[2]);
            body::push_out(store, c, s[3], self.slopes, None).is_none_or(|(_, pen)| pen < 0.08)
        })
    }

    /// A car of `spec` standing on its wheels with its contact patches at
    /// `ground` height under `at`, facing `yaw`.
    pub fn new(spec: Spec, at: Vec3, yaw: f32) -> Vehicle {
        let rot = Quat::from_rotation_y(yaw);
        let ride = spec.wheel_radius + spec.com_height;
        let pos = Vec3::new(at.x, at.y + ride, at.z);
        let wheels = std::array::from_fn(|i| {
            let rear = i >= 2;
            let t = spec.travel - spec.corner(rear).sag;
            Wheel {
                mount: spec.mount(i),
                rear,
                left: i.is_multiple_of(2),
                t,
                prev_t: t,
                contact: None,
                down: false,
                load: 0.0,
                slip: 0.0,
                slide: 0.0,
                spin: 0.0,
                x: 0.0,
                x_dot: 0.0,
                roll: 0.0,
                prev_roll: 0.0,
                omega: 0.0,
            }
        });
        Vehicle {
            b: Body {
                pos,
                rot,
                vel: Vec3::ZERO,
                ang: Vec3::ZERO,
                mass: spec.mass,
                inertia: Vec3::from(spec.inertia),
            },
            spec,
            prev_pos: pos,
            prev_rot: rot,
            wheels,
            steer: 0.0,
            prev_steer: 0.0,
            preload: 0.0,
            hop_was: false,
            drift: None,
            ground_mu: 0.0,
            kick_t: 0.0,
            surge: SURGE_DONE,
            surge_k: 0.0,
            kick_seen: 0.0,
            fast_t: 0.0,
            nose_to: None,
            flew: 0.0,
            spin: None,
            trick_armed: false,
            trick_was: false,
            tricks: trick::Tricks::default(),
            landed_tricks: trick::Tricks::default(),
            stick_t: 0.0,
            gliding: false,
            air_time: 0.0,
            grounded: 0,
            gravity_k: 1.0,
            landing: None,
            upset: 0.0,
            righting: 0.0,
            last_good: None,
            good_t: 0.0,
            vis: [0.0; 4],
            prev_vis: [0.0; 2],
            rider: [0.0; 4],
            prev_rider: [0.0; 2],
            prev_vel: Vec3::ZERO,
            rpm: 0.0,
            load: 0.0,
            boosting: false,
            braking: false,
            wade: 0.0,
            stalled: false,
            still: 0.0,
            asleep: false,
            waiting: false,
            slopes: false,
            steep: false,
            loose: false,
            wear: 0,
            nudged: 0.0,
            brushed: 0.0,
            bounce: Bounce::default(),
            events: Events::default(),
            squash: 0.0,
            prev_squash: 0.0,
            squash_v: 0.0,
            window: WindowBuf::default(),
            rail: None,
        }
    }

    /// Take a new tune (the file changed), keeping where the car is.
    pub fn retune(&mut self, spec: Spec) {
        for (i, w) in self.wheels.iter_mut().enumerate() {
            w.mount = spec.mount(i);
        }
        self.b.mass = spec.mass;
        self.b.inertia = Vec3::from(spec.inertia);
        self.spec = spec;
        self.asleep = false;
    }

    pub fn pos(&self) -> Vec3 {
        self.b.pos
    }

    pub fn up(&self) -> Vec3 {
        self.b.rot * Vec3::Y
    }

    pub fn forward(&self) -> Vec3 {
        self.b.rot * Vec3::NEG_Z
    }

    pub fn heading(&self) -> f32 {
        yaw_of(self.b.rot)
    }

    /// Speed along the car's own forward, m/s.
    pub fn v_fwd(&self) -> f32 {
        self.b.vel.dot(self.forward())
    }

    /// The steering lock at this speed, radians. A kart's is no more than
    /// its grip can turn it with, so full lock is the tightest it holds.
    pub fn lock(&self) -> f32 {
        let s = &self.spec;
        let v = self.v_fwd().abs();
        let k = smoothstep(0.0, s.top_speed, v);
        let lock = (s.lock + (s.lock_fast - s.lock) * k).to_radians();
        if s.handling == Handling::Kart && v > 1.0 {
            lock.min((s.wheelbase * kart::reach(s, v) / (v * v)).atan())
        } else {
            lock
        }
    }

    /// The pose to draw, `alpha` of the way from the last step to this one.
    pub fn pose(&self, alpha: f32) -> (Vec3, Quat) {
        (self.prev_pos.lerp(self.b.pos, alpha), self.prev_rot.slerp(self.b.rot, alpha))
    }

    /// Put the car back on its wheels at the last place it had them all
    /// down, or upright where it is.
    pub fn reset(&mut self) {
        let (p, r) = self.last_good.unwrap_or((self.b.pos + Vec3::Y * 0.5, Quat::from_rotation_y(self.heading())));
        self.b.pos = p + Vec3::Y * 0.3;
        self.b.rot = r;
        self.b.vel = Vec3::ZERO;
        self.b.ang = Vec3::ZERO;
        self.prev_pos = self.b.pos;
        self.prev_rot = r;
        self.righting = 0.0;
        self.upset = 0.0;
        self.asleep = false;
        for w in &mut self.wheels {
            w.contact = None;
        }
    }

    /// How long until a car in the air comes down, at most `NOSE_AHEAD`
    /// seconds, and the angle of the ground it will come down on, along the
    /// way it is going, up positive: where its path as it falls meets the
    /// ground. Level if that is more than `NOSE_AHEAD` off. No steeper
    /// than `NOSE_MOST` down or half that up, so a kerb or a wall in the way
    /// doesn't stand it on end.
    fn nose_for(&self, store: &Store) -> (f32, f32) {
        let flat = Vec3::new(self.b.vel.x, 0.0, self.b.vel.z);
        if flat.length() < 1.0 {
            return (0.0, 0.0);
        }
        let g = self.spec.gravity * self.gravity_k;
        let steps = (NOSE_AHEAD / NOSE_STEP) as i32;
        let hit = (1..=steps).map(|k| k as f32 * NOSE_STEP).find_map(|t| {
            let q = self.b.pos + self.b.vel * t - Vec3::Y * (0.5 * g * t * t);
            let h = draw_ground(store, q)?;
            (h >= q.y).then_some((t, Vec3::new(q.x, h, q.z)))
        });
        let Some((t, q)) = hit else { return (NOSE_AHEAD, 0.0) };
        (t, self.slope_at(store, q).map_or(0.0, |s| s.atan().clamp(-NOSE_MOST, NOSE_MOST * 0.5)))
    }

    /// How steep the ground round `q` is along the way the car is going: the
    /// rise per metre over `NOSE_SPAN` either side.
    fn slope_at(&self, store: &Store, q: Vec3) -> Option<f32> {
        let way = Vec3::new(self.b.vel.x, 0.0, self.b.vel.z).try_normalize()?;
        let (a, b) = (draw_ground(store, q + way * NOSE_SPAN)?, draw_ground(store, q - way * NOSE_SPAN)?);
        Some((a - b) / (2.0 * NOSE_SPAN))
    }

    /// Just down from a long flight, the springs throw a kart back up off a
    /// slope, to bounce down it. Its speed away from ground falling at
    /// `slope` along its way is held to `STICK_BOUNCE`; the rest of its
    /// speed is left alone.
    fn stick_to(&mut self, slope: Option<f32>, dt: f32) {
        self.stick_t = (self.stick_t - dt).max(0.0);
        let way = Vec3::new(self.b.vel.x, 0.0, self.b.vel.z).try_normalize();
        // A steep rise is a wall or a kerb, not what it landed on.
        let (Some(way), Some(slope)) = (way, slope.filter(|s| s.abs() < 1.0)) else { return };
        let n = (Vec3::Y - way * slope).normalize();
        let away = self.b.vel.dot(n);
        if away > STICK_BOUNCE {
            self.b.vel -= n * (away - STICK_BOUNCE);
        }
    }

    /// Whether the world has streamed in under the car and 0.6 s ahead of
    /// it at its speed. Until it has, `step` holds the car where it is.
    pub fn ground_loaded(&self, store: &Store) -> bool {
        let v = |p: Vec3| ((p.x * 4.0).floor() as i32, (p.y * 4.0).floor() as i32, (p.z * 4.0).floor() as i32);
        let ahead = self.b.pos + Vec3::new(self.b.vel.x, 0.0, self.b.vel.z) * 0.6;
        let (ax, ay, az) = v(ahead);
        let (px, py, pz) = v(self.b.pos);
        // Past the world's edge nothing will ever load: waiting there froze
        // a kart run wide toward Gannet Harbor's edge for good.
        let ready = |x: i32, y: i32, z: i32| store.loaded(x, y, z) || store.outside(x, z);
        ready(px, py, pz) && ready(ax, ay, az)
    }

    /// One fixed step of `dt` seconds. `level` is the water's surface here.
    pub fn step(&mut self, c: &Controls, store: &Store, level: f32, slopes: bool, dt: f32) {
        self.slopes = slopes;
        self.prev_pos = self.b.pos;
        self.prev_rot = self.b.rot;
        self.prev_steer = self.steer;
        self.prev_vis = [self.vis[0], self.vis[2]];
        self.prev_rider = [self.rider[0], self.rider[2]];
        self.prev_squash = self.squash;
        for w in &mut self.wheels {
            w.prev_t = w.t;
            w.prev_roll = w.roll;
        }
        self.events = Events::default();
        self.nudged = (self.nudged - dt).max(0.0);
        self.brushed = (self.brushed - dt).max(0.0);
        self.bounce.step(self.spec.gravity, dt);
        if self.rail.is_some() {
            self.spin = None;
            self.tricks = trick::Tricks::default();
            self.trick_was = c.trick;
            self.boosting = c.boost || self.kick_t > 0.0;
            self.asleep = false;
            self.waiting = false;
            self.rail_step(c, dt);
            return;
        }

        // The world hasn't streamed in under or ahead of the car: wait at the
        // edge of it, as the bike does.
        self.waiting = !self.ground_loaded(store);
        // Paused there, keeping its speed: it carries on as it was once the
        // ground arrives, instead of stopping dead in the middle of a lap.
        if self.waiting {
            return;
        }

        self.boosting = c.boost || self.kick_t > 0.0;
        let input = c.throttle > 0.0 || c.brake > 0.0 || c.steer != 0.0 || c.hop || c.handbrake;
        if self.asleep && !input && !self.ground_moved(store, level, slopes) {
            return;
        }
        self.asleep = false;

        // Steering, eased toward what is asked so a key press is not a step.
        // Drifting, the wheels stay turned into the drift: the keys only
        // tighten or widen it.
        let ask = match self.drift {
            Some(d) => d.dir * (0.5 + 0.5 * (c.steer * d.dir).clamp(-1.0, 1.0)),
            None => c.steer.clamp(-1.0, 1.0),
        };
        let want = -ask * self.lock();
        // A kart's lock shrinks with speed, and the rate with it, so the
        // wheel takes as long to reach full lock fast as slow.
        let pace = if self.spec.handling == Handling::Kart { self.lock() / self.spec.lock.to_radians().max(0.01) } else { 1.0 };
        let rate = self.spec.steer_rate.to_radians() * dt * pace;
        self.steer += (want - self.steer).clamp(-rate, rate);

        // Whether this is a long flight is known as soon as it is off the
        // ground, from where it will come down, so the keys never get to
        // turn it.
        self.nose_to = None;
        self.flew = (self.flew - dt).max(0.0);
        if self.spec.handling != Handling::Kart || self.gliding {
            self.flew = 0.0;
        } else if self.grounded == 0 && (self.air_time > OFF_GROUND || self.flew > 0.0) {
            let (lands, nose) = self.nose_for(store);
            if self.air_time > OFF_GROUND && self.air_time + lands > LONG_AIR {
                self.flew = FLEW_SECS;
            }
            self.nose_to = (self.flew > 0.0).then_some(nose);
        }
        // An air trick: a press of the key in the air arms it, and while it
        // is held each whole turn starts as the last one ends. Not gliding,
        // where the nose steers, nor while it is being turned upright.
        let press = c.trick && !self.trick_was;
        self.trick_was = c.trick;
        if self.grounded > 0 || self.gliding || self.righting > 0.0 {
            self.trick_armed = false;
        } else {
            self.trick_armed = c.trick && (self.trick_armed || press);
            if self.spin.is_none() && self.trick_armed && self.air_time > OFF_GROUND {
                self.spin = Some(trick::Spin::new(trick::TrickKind::from_keys(c)));
            }
        }
        let under = if self.stick_t > 0.0 { self.slope_at(store, self.b.pos) } else { None };

        // Every voxel the step reads, copied out once: the wheels read the
        // same few thousand many times over (each ground sample smooths over
        // the columns round it), and from the store each is a hash lookup.
        let (lo, hi) = self.reach(dt);
        let mut win = Window::new(store, lo, hi, std::mem::take(&mut self.window));
        if self.spec.wade > 0.0 {
            win.dry();
        }
        let store = &win;
        self.probe(store, level, slopes);
        let h = dt / SUBSTEPS as f32;
        let mut thump = 0.0f32;
        let mut crash = 0.0f32;
        // A kart's wheels are small and its springs short: a voxel step
        // drawn sloped is a ramp shorter than a step's travel at speed, so it
        // reads the ground every substep rather than miss the ramp and meet
        // the step's face.
        let kart = self.spec.handling == Handling::Kart;
        for i in 0..SUBSTEPS {
            if kart && i > 0 {
                self.probe(store, level, slopes);
            }
            let (t, k) = self.substep(c, store, level, h);
            thump = thump.max(t);
            crash = crash.max(k);
        }
        self.window = win.into_buf();
        self.events.thump = thump;
        self.events.crash = crash;
        // A trick that strikes the ground or a wall with the body is over,
        // so it doesn't go on turning on its roof.
        if crash > 0.0 && self.spin.is_some() {
            self.spin = None;
            self.trick_armed = false;
        }
        self.stick_to(under, dt);
        self.after(c, dt);
    }

    /// The voxels a step can read, as a box (inclusive): the wheels' ground
    /// searches and the chassis spheres, wherever the body gets to in the
    /// step. A read outside it is only slower.
    fn reach(&self, dt: f32) -> ([i32; 3], [i32; 3]) {
        let s = &self.spec;
        let ext = s
            .collide
            .iter()
            .map(|c| Vec3::new(c[0], c[1], c[2]).length() + c[3])
            .chain(self.wheels.iter().map(|w| w.mount.length() + s.wheel_radius))
            .fold(0.0f32, f32::max);
        let go = self.b.vel.length() * dt + 0.25;
        // Round a wheel's hub: its ground samples (0.4 m out), and the slope
        // smoothing of each, which reads three voxels round the sample and
        // four up and down.
        let side = ext + go + 1.5;
        let below = ext + go + 2.0 * s.travel + s.wheel_radius + 3.0;
        let above = ext + go + 1.5;
        let p = self.b.pos;
        let v = |q: Vec3| (q * 4.0).floor().as_ivec3().to_array();
        (v(p - Vec3::new(side, below, side)), v(p + Vec3::new(side, above, side)))
    }

    /// The ground under every wheel, once a step.
    fn probe(&mut self, store: &impl VoxelRead, level: f32, slopes: bool) {
        let s = &self.spec;
        let (r, travel) = (s.wheel_radius, s.travel);
        let kart = s.handling == Handling::Kart;
        let up = self.up();
        let fwd = self.forward();
        if kart {
            let v = Vec3::new(self.b.vel.x, 0.0, self.b.vel.z);
            let way = if v.length() > 1.0 { v.normalize() } else { Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::NEG_Z) };
            let foot = self.b.pos.y - r - s.com_height;
            self.steep = [-1.0f32, 0.0, 1.0].iter().any(|&a| {
                let q = self.b.pos + Quat::from_rotation_y(a) * way * kart::LOOK;
                wheel::height_under(store, q.x, q.z, foot + 2.0 * kart::LOOK, 4.0 * kart::LOOK, slopes, true, true).is_some_and(|(h, _)| h - foot > kart::STEEP * kart::LOOK)
            });
        }
        let climb = self.climb();
        let s = &self.spec;
        for w in &mut self.wheels {
            let mount = self.b.pos + self.b.rot * w.mount;
            let hub = mount - up * w.t;
            // Look from a little above the tyre's top to well below full droop.
            // A kart's from over the tallest step it rolls up, which its
            // own low mount is under.
            let over = if kart { kart::STEP + 0.02 - r } else { r * 0.6 };
            let from = mount.y.max(hub.y + over);
            let reach = (from - hub.y) + travel + r + 1.5;
            // A small wheel rolls on with the slope it was on, and a little
            // more; ground above that is a kerb's face, met by the chassis.
            // Off the ground, it may come down on anything below its hub.
            let limit = (s.climb > 0.0).then(|| match w.contact {
                Some(c) if c.n.y > 0.3 => {
                    let d = hub - c.point;
                    let on = c.point.y - (c.n.x * d.x + c.n.z * d.z) / c.n.y;
                    on.max(hub.y - r) + climb
                }
                _ => hub.y,
            });
            w.contact = wheel::probe(store, hub, fwd, r, from, reach, level, slopes, limit, self.spec.wade > 0.0, kart);
        }
    }

    /// The car has run into an animal of `bulk` kilograms: it loses a little
    /// speed, more to a big one, and only once however long they touch or
    /// however many there are in the herd. Returns whether this was the
    /// first of it.
    pub fn brush(&mut self, bulk: f32) -> bool {
        let first = self.brushed <= 0.0;
        self.brushed = BRUSH_SECS;
        if first {
            let (share, most) = if self.spec.handling == Handling::Kart { (0.3, 0.1) } else { (1.0, 0.35) };
            self.b.vel *= 1.0 - (bulk / self.spec.mass * share).min(most);
        }
        first
    }

    /// How much of a rise the wheels roll onto, metres (0: any the tyre's
    /// shape takes).
    fn climb(&self) -> f32 {
        if self.spec.handling == Handling::Kart && !self.steep {
            self.spec.climb.max(kart::STEP)
        } else {
            self.spec.climb
        }
    }

    /// Whether the ground under a sleeping car has changed (dug out, built on).
    fn ground_moved(&self, store: &Store, level: f32, slopes: bool) -> bool {
        let s = &self.spec;
        let up = self.up();
        self.wheels.iter().any(|w| {
            let mount = self.b.pos + self.b.rot * w.mount;
            let hub = mount - up * w.t;
            let now = wheel::probe(
                store,
                hub,
                self.forward(),
                s.wheel_radius,
                mount.y.max(hub.y + s.wheel_radius * 0.6),
                s.travel + s.wheel_radius + 2.0,
                level,
                slopes,
                None,
                s.wade > 0.0,
                s.handling == Handling::Kart,
            );
            match (now, w.contact) {
                (Some(a), Some(b)) => (a.point.y - b.point.y).abs() > 0.02,
                (None, None) => false,
                _ => true,
            }
        })
    }

    /// One substep: forces, integration, collision. Returns the hardest
    /// bump-stop hit and chassis strike, m/s.
    #[allow(clippy::needless_range_loop)] // four wheels read and written by index
    fn substep(&mut self, c: &Controls, store: &impl VoxelRead, level: f32, h: f32) -> (f32, f32) {
        let s = &self.spec;
        let kart = s.handling == Handling::Kart;
        let g = s.gravity * self.gravity_k;
        let up = self.up();
        let fwd = self.forward();
        let mut f = Vec3::new(0.0, -g * s.mass, 0.0);
        let mut t = Vec3::ZERO;
        let v_fwd = self.b.vel.dot(fwd);
        let speed = self.b.vel.length();

        // Springs first: every tyre's load is needed before the grip.
        let mut springs: [Option<wheel::Spring>; 4] = [None, None, None, None];
        let mut thump = 0.0f32;
        for (i, w) in self.wheels.iter().enumerate() {
            let Some(con) = &w.contact else { continue };
            let corner = s.corner(w.rear);
            let mount = self.b.pos + self.b.rot * w.mount;
            let vm = self.b.point_vel(mount);
            springs[i] = wheel::suspend(con, mount, up, vm, s.wheel_radius, s.travel, corner.k, corner.mass, (s.damp_bump, s.damp_rebound, s.damp_knee), kart, h);
            if let Some(sp) = &springs[i] {
                if sp.x > s.travel {
                    thump = thump.max(sp.x_dot);
                }
            }
        }
        // Anti-roll bars: load moved from the less compressed side to the more.
        for axle in [0usize, 2] {
            if let (Some(l), Some(r)) = (springs[axle].as_ref().map(|l| (l.x, l.force)), springs[axle + 1].as_ref().map(|r| (r.x, r.force))) {
                let k = s.anti_roll * s.corner(axle == 2).k * (l.0 - r.0);
                springs[axle].as_mut().unwrap().force = (l.1 + k).max(0.0);
                springs[axle + 1].as_mut().unwrap().force = (r.1 - k).max(0.0);
            }
        }
        // A held hop loads the springs: the car squats into them.
        if c.hop && self.grounded > 0 && s.drift_boost <= 0.0 {
            f -= up * s.mass * g * 0.35 * self.preload;
        }

        // The drivetrain, shared among the driven wheels that are down.
        let depth = self.wheels.iter().filter_map(|w| w.contact.map(|c| c.depth)).fold(0.0f32, f32::max);
        let r = s.wheel_radius;
        let wade = if s.wade > 0.0 { s.wade } else { r };
        let drown = (1.0 - (depth - wade) / (0.5 * wade)).clamp(0.0, 1.0);
        self.stalled = drown <= 0.0;
        let top = s.top_speed + if self.boosting { s.boost_speed } else { 0.0 } + if self.fast_t > 0.0 { s.top_speed * FAST_TOP } else { 0.0 };
        let mut drive = 0.0;
        let mut brake = 0.0;
        if c.throttle > 0.0 {
            if v_fwd < -0.8 {
                brake = c.throttle;
            } else {
                drive = s.force.min(s.power * 1000.0 / v_fwd.abs().max(1.0)) * c.throttle * ((top - v_fwd) / 3.0).clamp(0.0, 1.0);
                if self.boosting && v_fwd < top {
                    drive += s.boost_force;
                }
            }
        }
        if c.brake > 0.0 {
            if v_fwd > 0.8 {
                brake = brake.max(c.brake);
            } else if c.throttle == 0.0 {
                drive = -s.force * if kart { kart::REVERSE } else { 0.6 } * c.brake * ((s.reverse_speed + v_fwd) / 2.0).clamp(0.0, 1.0);
            }
        }
        drive *= drown;
        let driven: Vec<usize> = (0..4).filter(|&i| springs[i].is_some() && (s.driven == spec::Driven::All || self.wheels[i].rear)).collect();
        // Nothing asked and barely moving: the brakes hold it, as an automatic
        // with a hill hold does, so a parked car stays parked on a dune.
        let hold = c.throttle == 0.0 && c.brake == 0.0 && speed < 2.0;
        // Let roll, the drag is `coast` times as much.
        let coast = if c.throttle == 0.0 { s.coast } else { 1.0 };
        self.braking = brake > 0.05 || (c.handbrake && speed > 1.0);
        let brake_total = s.brake * 9.81 * s.mass * brake;

        let corner_m = s.mass * 0.25;
        // The kart's tyres as one (kart.rs): their loads, ground and grip
        // gathered here, the push worked out after.
        let (mut k_load, mut k_n, mut k_mu, mut k_drag) = (0.0f32, Vec3::ZERO, 0.0f32, 0.0f32);
        for i in 0..4 {
            let Some(sp) = &springs[i] else { continue };
            let w = &self.wheels[i];
            let con = w.contact.unwrap();
            let mount = self.b.pos + self.b.rot * w.mount;
            let hub = mount - up * sp.t;
            let n = con.n;
            let patch = hub - n * r;
            // The tyre's push acts a little above the patch: less leverage
            // to roll the car over than a real tyre has.
            let lift = s.roll_lever * (self.b.pos - patch).dot(n).max(0.0);
            let at = patch + n * lift;
            f += up * sp.force;
            t += (hub - self.b.pos).cross(up * sp.force);
            if kart {
                let feel = con.surface.feel();
                let wet = (con.depth / r).clamp(0.0, 1.0);
                let speed = self.b.point_vel(patch).length();
                let load = sp.force.max(1.0);
                k_load += sp.force;
                k_n += n * load;
                k_mu += s.grip * feel.grip * (1.0 - 0.3 * wet) * load * if self.loose { kart::LOOSE } else { 1.0 };
                // What the ground drags past a road's, by the kart's share
                // of it (`Spec::rough`).
                let road = feel.drag.min(ROAD_DRAG);
                k_drag += (road + ((feel.drag - road) + feel.soft / (1.0 + speed / 6.0) + 3.0 * wet) * s.rough) * load;
                continue;
            }

            let steer = if w.rear { 0.0 } else { self.steer };
            let heading = self.b.rot * (Quat::from_rotation_y(steer) * Vec3::NEG_Z);
            let fl = (heading - n * heading.dot(n)).normalize_or(fwd);
            let sd = n.cross(fl).normalize_or(self.b.rot * Vec3::X);
            let feel = con.surface.feel();
            // Water takes the bite out of a tyre and drags at it.
            let wet = (con.depth / r).clamp(0.0, 1.0);
            let loose = if w.rear && self.drift.is_some() { s.drift_grip } else { 1.0 };
            let mu = s.grip * feel.grip * (1.0 - 0.3 * wet) * loose;
            let v = self.b.point_vel(at);
            let plane = (feel.drag + feel.soft / (1.0 + v.length() / 6.0) + 3.0 * wet) * coast;
            let share = if driven.contains(&i) {
                let rear_share: f32 = if s.driven != spec::Driven::All {
                    1.0
                } else if w.rear {
                    1.2
                } else {
                    0.8
                };
                drive / driven.len() as f32 * rear_share
            } else {
                0.0
            };
            let bshare = if w.rear { 0.4 } else { 0.6 } * 0.5;
            let ask = grip::Ask {
                drive: share,
                brake: brake_total * bshare,
                locked: c.handbrake && w.rear,
                hold,
            };
            let gr = grip::slip(s, ask, sp.force, v, fl, sd, mu, feel.peak, plane, corner_m, h);
            f += gr.force;
            t += (at - self.b.pos).cross(gr.force);
            let w = &mut self.wheels[i];
            w.slip = gr.slip;
            w.slide = gr.slide;
            w.spin = gr.spin;
            w.omega = if w.rear && c.handbrake { 0.0 } else { gr.v_long / r * (1.0 + gr.spin * 2.0) };
        }
        if kart && k_load > 0.0 {
            let weight = k_n.length().max(1e-3);
            self.ground_mu = k_mu / weight;
            let ground = kart::Ground {
                n: k_n / weight,
                load: k_load,
                mu: k_mu / weight,
                drag: k_drag / weight * coast,
                g,
            };
            let drift = self.drift.map(|d| (d.dir, c.steer * d.dir));
            let ask = kart::Ask {
                steer: self.steer,
                drive,
                brake: brake_total,
                hold,
                drift,
            };
            let out = kart::tyres(s, &self.b, &ground, &ask, h);
            f += out.force;
            t += out.torque;
            for (i, w) in self.wheels.iter_mut().enumerate() {
                if springs[i].is_some() {
                    w.slip = out.slip;
                    w.slide = out.slide;
                    w.spin = if driven.contains(&i) { out.spin } else { 0.0 };
                    w.omega = out.v_long / r * (1.0 + w.spin * 2.0);
                }
            }
        }
        for (i, w) in self.wheels.iter_mut().enumerate() {
            match &springs[i] {
                Some(sp) => {
                    w.t = sp.t;
                    w.x = sp.x;
                    w.x_dot = sp.x_dot;
                    w.load = sp.force;
                    w.down = true;
                }
                None => {
                    // Off the ground: the wheel drops to full droop on its spring.
                    w.t += (s.travel - w.t) * (h * 12.0).min(1.0);
                    w.x = 0.0;
                    w.x_dot = 0.0;
                    w.load = 0.0;
                    w.down = false;
                    w.slide = 0.0;
                    w.slip = 0.0;
                    w.spin = if c.throttle > 0.0 && (s.driven == spec::Driven::All || w.rear) { 1.0 } else { 0.0 };
                    w.omega *= 1.0 - (h * 0.5).min(1.0);
                    if w.spin > 0.0 {
                        w.omega += (s.top_speed / r - w.omega) * (h * 1.5).min(1.0);
                    }
                }
            }
            w.roll = (w.roll + w.omega * h) % std::f32::consts::TAU;
        }
        let down = springs.iter().filter(|s| s.is_some()).count();

        // Air drag, and down-force with the wheels down.
        f -= self.b.vel * self.b.vel.length() * s.drag * coast;
        if down >= 3 {
            f -= up * s.downforce * v_fwd * v_fwd;
        }
        let near = self.wheels.iter().filter(|w| w.contact.is_some()).count();
        if down == 0 && near >= 2 && self.air_time < 0.5 {
            f -= Vec3::Y * s.stick * s.mass;
        }
        // Water: drag, and the car floats once it is deep enough.
        let floor = self.b.pos.y - (r + s.com_height) + 0.1;
        let sub = (level - floor).clamp(0.0, 1.6);
        self.wade = sub;
        if sub > 0.0 {
            // A vehicle made to wade (a kart through a ford) is lifted only
            // past its wading depth and drags less: it splashes through
            // rather than being stopped in it.
            let (lift, drag) = if s.wade > 0.0 { ((sub - s.wade * 0.6).max(0.0), 0.35) } else { (sub, 1.2) };
            f += Vec3::Y * s.mass * g * (lift / 1.3) * 0.95;
            f -= self.b.vel * s.mass * drag * sub.min(1.0);
            t -= self.b.ang * s.inertia[0] * 2.0 * sub.min(1.0);
            // Far deeper than it wades: afloat, its engine drowned.
            if s.wade > 0.0 && sub > s.wade * 1.6 {
                self.stalled = true;
            }
        }

        // Assists. The kart's tyres steer its yaw and hold its drift.
        if let Some(d) = self.drift.filter(|_| down >= 2 && !kart) {
            // Held at the drift's angle to the way it is going: the keys
            // tighten it (more angle) or widen it, and the nose is steered
            // to that angle rather than let go, so it neither spins nor
            // scrubs off its speed.
            let flat = Vec3::new(self.b.vel.x, 0.0, self.b.vel.z);
            if flat.length() > 2.0 {
                let (vd, f) = (flat.normalize(), Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(fwd));
                let slip = vd.cross(f).y.atan2(vd.dot(f));
                let angle = s.drift_angle.to_radians() * (0.75 + 0.35 * (c.steer * d.dir).clamp(-1.0, 1.0));
                let r = self.b.ang.dot(up);
                let r_path = v_fwd * self.steer.tan() / s.wheelbase;
                t += up * ((-d.dir * angle - slip) * 45.0 + (r_path - r) * 6.0) * s.inertia[1];
            }
        } else if !kart {
            t += assist::yaw_damp(s, &self.b, self.steer, v_fwd);
        }
        // Kept on with only one axle down: over a crest the front leaves
        // first and the rear springs, still loaded, kick the tail up, and
        // undamped that is a nose-first landing.
        if down >= 1 {
            t += assist::settle(s, &self.b);
        }
        {
            let (sum, k) = self.wheels.iter().filter_map(|w| w.contact.map(|c| c.n)).fold((Vec3::ZERO, 0), |(a, k), n| (a + n, k + 1));
            let n = if k > 0 { sum.normalize_or(Vec3::Y) } else { Vec3::Y };
            t += assist::upright(s, &self.b, n);
        }
        if down == 0 {
            let below = self.wheels.iter().find_map(|w| w.contact.map(|c| c.n));
            t += match (&self.spin, self.nose_to) {
                (Some(sp), _) => assist::spin(s, &self.b, sp.axis(&self.b), sp.rate()),
                (None, Some(nose)) => assist::fly(s, &self.b, c, nose),
                (None, None) => assist::air(s, &self.b, c, below),
            };
        }
        if self.righting > 0.0 {
            let (rt, lift) = assist::right_up(s, &self.b);
            t += rt;
            f += lift;
        }

        self.b.integrate(f, t, h);
        if let Some(sp) = &mut self.spin {
            sp.left -= self.b.ang.dot(sp.axis(&self.b)) * h;
            if sp.left <= trick::SPIN_DONE {
                // Square at the end of the turn: what is left of the
                // turning goes, so it doesn't carry on past level.
                let axis = sp.axis(&self.b);
                self.b.ang -= axis * self.b.ang.dot(axis);
                self.tricks.add(sp.kind);
                self.spin = None;
            }
        }
        if kart {
            // Lifted to halfway back to where the spring sits at rest, so it
            // is not left wound up to throw the kart off the top.
            let over: [f32; 4] = std::array::from_fn(|i| match &springs[i] {
                Some(sp) if sp.x > s.travel => sp.x - s.travel + 0.5 * (s.travel - s.corner(i >= 2).sag),
                _ => 0.0,
            });
            Self::climb_out(&mut self.b, s, over);
        }
        // A drift carries its speed: it is shed at 1.5 m/s a second, not
        // scrubbed off by the sliding tyres.
        if let Some(d) = self.drift.as_mut().filter(|_| down >= 2 && !kart) {
            d.keep = (d.keep - 1.5 * h).min(top);
            let flat = Vec3::new(self.b.vel.x, 0.0, self.b.vel.z);
            let speed = flat.length();
            if speed > 1.0 && speed < d.keep {
                let lift = flat * (d.keep / speed - 1.0);
                self.b.vel += lift;
            }
        }
        // The tyres meet what stands beside them (a trunk, a post) as the
        // chassis does: a sphere in each wheel, its bottom well above the
        // ground the wheel rolls on, so it never takes the wheel's load.
        let r = s.wheel_radius;
        let tyres = self.wheels.iter().map(|w| [w.mount.x, w.mount.y - w.t + 0.3 * r, w.mount.z, 0.7 * r]);
        let crash = if kart {
            let up = self.wheels.iter().filter_map(|w| w.contact.map(|c| c.n)).sum::<Vec3>().normalize_or(Vec3::Y);
            let foot = self.wheels.iter().map(|w| w.t - w.mount.y).sum::<f32>() / 4.0 + r;
            let glance = Some(body::Glance { up, foot, step: self.climb() });
            let tyres: Vec<[f32; 4]> = tyres.collect();
            self.b.collide(store, &s.collide, self.slopes, glance, false).max(self.b.collide(store, &tyres, self.slopes, glance, true))
        } else {
            let spheres: Vec<[f32; 4]> = s.collide.iter().copied().chain(tyres).collect();
            self.b.collide(store, &spheres, self.slopes, None, false)
        };
        // Foliage drags at the chassis as it pushes through.
        let centre = self.b.pos + up * 0.6;
        if matches!(
            store.cell((centre.x * 4.0).floor() as i32, (centre.y * 4.0).floor() as i32, (centre.z * 4.0).floor() as i32),
            Cell::Foliage
        ) {
            self.b.vel *= 1.0 - (1.5 * h).min(1.0);
        }
        (thump, crash)
    }

    /// Bookkeeping once a step: landings, the hop, righting, the engine.
    fn after(&mut self, c: &Controls, dt: f32) {
        let down = self.wheels.iter().filter(|w| w.down).count();
        let was = self.grounded;
        self.grounded = down;
        let up = self.up();
        let fwd = self.forward();

        // The hop: on a kart a hop and drift (kart_hop); otherwise Space held
        // loads the springs and letting go pops.
        if self.spec.drift_boost > 0.0 {
            self.kart_hop(c, down, dt);
        } else {
            if c.hop && down >= 2 {
                self.preload = (self.preload + dt / 0.4).min(1.0);
            }
            if !c.hop && self.hop_was && down >= 2 {
                let pop = self.spec.hop + (self.spec.hop_loaded - self.spec.hop) * self.preload;
                self.b.vel += up * pop;
                self.preload = 0.0;
            } else if !c.hop {
                self.preload = 0.0;
            }
            self.hop_was = c.hop;
        }
        let s = &self.spec;

        // Air time, and how the landing went.
        if down == 0 {
            self.air_time += dt;
        } else if was == 0 && self.air_time > 0.0 {
            let impact = self.wheels.iter().map(|w| w.x_dot).fold(0.0f32, f32::max);
            self.landing = Some((0.0, impact, self.air_time));
            // A trick nearly round when it touched down still counts.
            if let Some(sp) = self.spin.take() {
                if sp.left <= trick::SPIN_SLACK {
                    self.tricks.add(sp.kind);
                }
            }
            self.landed_tricks = std::mem::take(&mut self.tricks);
            // The body sinks on its springs, the harder the deeper.
            if self.air_time > OFF_GROUND {
                self.squash_v = self.squash_v.max(impact.max(1.0) * SQUASH_PER * SQUASH_HZ * std::f32::consts::TAU);
            }
            if self.air_time > LONG_AIR && self.flew > 0.0 {
                self.stick_t = STICK_SECS;
            }
            self.air_time = 0.0;
            if impact > 3.0 {
                self.events.thump = self.events.thump.max(impact);
            }
        }
        if let Some((t, impact, air)) = &mut self.landing {
            *t += dt;
            *impact = self.wheels.iter().map(|w| w.x_dot).fold(*impact, f32::max);
            if down >= 3 && *t < 0.3 {
                if *air > 0.5 {
                    if *impact < s.clean_impact && up.y > 0.8 {
                        // A kart's landing boost grows with the hang time,
                        // as kart games give it: up to four times the kick,
                        // held at the boosted top speed a while.
                        // Each air trick landed adds to it (trick.rs).
                        let tricks = self.landed_tricks;
                        if s.handling == Handling::Kart {
                            let k = (1.0 + 2.0 * (*air - 0.5)).clamp(1.0, 4.0);
                            self.b.vel += fwd * s.clean_kick * k * tricks.kick();
                            let more = trick::TRICK_SECS * tricks.count().min(trick::TRICK_MOST) as f32;
                            self.kick_t = self.kick_t.max((*air * 0.6).min(1.5) + more);
                        } else {
                            self.b.vel += fwd * s.clean_kick * tricks.kick();
                        }
                        self.events.clean_landing = true;
                        self.events.note = Some(match tricks.name() {
                            Some(name) => format!("{name}   CLEAN LANDING   {:.1} S AIR", air),
                            None => format!("CLEAN LANDING   {:.1} S AIR", air),
                        });
                    } else {
                        self.events.note = Some(format!("{:.1} S AIR", air));
                    }
                }
                if *air > LANDED_AIR {
                    let clean = self.events.clean_landing;
                    let tricks = if clean { self.landed_tricks } else { trick::Tricks::default() };
                    self.events.landed = Some(Landed { air: *air, impact: *impact, clean, tricks });
                }
                self.landing = None;
            } else if *t >= 0.3 {
                // Never settled on three wheels: a bad landing.
                if *air > LANDED_AIR {
                    self.events.landed = Some(Landed { air: *air, impact: *impact, clean: false, tricks: trick::Tricks::default() });
                }
                self.landing = None;
            }
        }
        // The drawn squash: a damped spring back to nothing, never above
        // the ride height.
        {
            let w = std::f32::consts::TAU * SQUASH_HZ;
            self.squash_v += (-self.squash * w * w - 2.0 * SQUASH_DAMP * w * self.squash_v) * dt;
            self.squash = (self.squash + self.squash_v * dt).clamp(-0.03, SQUASH_MOST);
            if self.squash >= SQUASH_MOST {
                self.squash_v = self.squash_v.min(0.0);
            }
        }

        // On its side or roof and nearly stopped for a second: turn it back.
        let slow = self.b.vel.length() < 2.5;
        if up.y < 0.4 && slow && down < 3 {
            self.upset += dt;
        } else {
            self.upset = 0.0;
        }
        if self.upset > 1.0 && self.righting <= 0.0 {
            self.righting = 3.0;
            self.events.note = Some("RIGHTING".into());
        }
        if self.righting > 0.0 {
            self.righting -= dt;
            if up.y > 0.92 {
                self.righting = 0.0;
            }
        }
        // Remember the last place it stood properly, to be put back there.
        if down == 4 && up.y > 0.85 {
            self.good_t += dt;
            if self.good_t > 0.5 {
                self.good_t = 0.0;
                self.last_good = Some((self.b.pos, Quat::from_rotation_y(self.heading())));
            }
        }

        // The drawn chassis leans with the acceleration, on a spring.
        let acc = self.b.rot.inverse() * ((self.b.vel - self.prev_vel) / dt);
        self.prev_vel = self.b.vel;
        let g = 9.81;
        // Drifting, it leans out of the turn instead, further each tier:
        // drawn only, the physics never sees it.
        let roll_to = match (&self.drift, down > 0) {
            (Some(d), true) => d.dir.signum() * (DRIFT_LEAN + DRIFT_LEAN_TIER * self.drift_tier() as f32),
            (None, true) => -acc.x / g * s.visual_roll,
            _ => 0.0,
        };
        let pitch_to = if down > 0 { acc.z / g * s.visual_pitch } else { 0.0 };
        let spring = |x: f32, v: f32, to: f32| {
            let w = std::f32::consts::TAU * 1.8;
            let v = v + (-(x - to) * w * w - 2.0 * 0.5 * w * v) * dt;
            ((x + v * dt).clamp(-0.12, 0.12), v)
        };
        (self.vis[0], self.vis[1]) = spring(self.vis[0], self.vis[1], roll_to.clamp(-0.12, 0.12));
        // A boost beginning: kick_t set higher than it ran down to.
        if self.kick_t > self.kick_seen + 0.05 {
            self.surge = 0.0;
            self.surge_k = self.kick_t;
        } else {
            self.surge = (self.surge + dt).min(SURGE_DONE);
        }
        self.kick_seen = self.kick_t;
        (self.vis[2], self.vis[3]) = spring(self.vis[2], self.vis[3], pitch_to.clamp(-0.1, 0.1));

        // Someone sitting on it rather than in it moves their weight about:
        // into the turn, back as it pulls away or leaves the ground, forward
        // as it brakes.
        let lean_to = if down > 0 {
            [-acc.x / g * RIDER_LEAN, -acc.z / g * RIDER_LEAN * 0.8]
        } else {
            [0.0, RIDER_BACK]
        };
        for (k, to) in lean_to.into_iter().enumerate() {
            let w = std::f32::consts::TAU * 1.3;
            let (x, v) = (self.rider[2 * k], self.rider[2 * k + 1]);
            let v = v + (-(x - to.clamp(-RIDER_BACK, RIDER_BACK)) * w * w - 1.6 * w * v) * dt;
            (self.rider[2 * k], self.rider[2 * k + 1]) = ((x + v * dt).clamp(-0.3, 0.3), v);
        }

        // The engine: revs through four gears with the road speed, flaring
        // when the wheels spin or leave the ground under throttle.
        let frac = (self.v_fwd().abs() / s.top_speed).clamp(0.0, 1.2);
        let g4 = (frac * 4.0).min(3.95);
        let in_gear = g4 - g4.floor();
        let spin = self.wheels.iter().filter(|w| w.rear || s.driven == spec::Driven::All).map(|w| w.spin).fold(0.0f32, f32::max);
        let want = if self.stalled {
            0.0
        } else {
            let base = if frac < 0.02 { 0.0 } else { 0.25 + 0.75 * in_gear };
            (base + c.throttle * 0.35 * (1.0 - base) + spin * c.throttle * 0.6).min(1.0)
        };
        self.rpm += (want - self.rpm) * (dt * 6.0).min(1.0);
        let load_to = if self.stalled { 0.0 } else { c.throttle.max(c.brake * 0.5) };
        self.load += (load_to - self.load) * (dt * 8.0).min(1.0);

        // Asleep: still, on its wheels, nothing asked. Woken by input or by
        // the ground under it changing.
        let input = c.throttle > 0.0 || c.brake > 0.0 || c.steer != 0.0 || c.hop;
        if !input && down == 4 && self.b.vel.length() < 0.05 && self.b.ang.length() < 0.05 && self.wade <= 0.0 {
            self.still += dt;
            if self.still > 0.5 {
                self.asleep = true;
                self.b.vel = Vec3::ZERO;
                self.b.ang = Vec3::ZERO;
            }
        } else {
            self.still = 0.0;
        }
    }

    /// A kart's Space: a hop on the press, and held with the steering over
    /// at speed, a drift that charges boost; letting go fires it.
    fn kart_hop(&mut self, c: &Controls, down: usize, dt: f32) {
        let (charge, boost, hop) = (self.spec.drift_charge, self.spec.drift_boost, self.spec.hop);
        let (up, fwd) = (self.up(), self.forward());
        if c.hop && !self.hop_was && down >= 2 {
            self.b.vel += up * hop;
        }
        self.hop_was = c.hop;
        self.kick_t = (self.kick_t - dt).max(0.0);
        self.fast_t = (self.fast_t - dt).max(0.0);
        let v = self.v_fwd();
        match &mut self.drift {
            None => {
                if c.hop && down >= 3 && c.steer.abs() > 0.3 && v > 8.0 {
                    let keep = Vec3::new(self.b.vel.x, 0.0, self.b.vel.z).length();
                    self.drift = Some(Drift { dir: c.steer.signum(), t: 0.0, keep });
                }
            }
            Some(d) => {
                // On the kart model a drift charges fastest steered into the
                // turn, as kart games charge it, and one knocked round past
                // 70 degrees is lost.
                let kart = self.spec.handling == Handling::Kart;
                let keys = (c.steer * d.dir).clamp(0.0, 1.0);
                if down >= 2 {
                    d.t += dt * if kart { 0.4 + 0.6 * keys } else { 1.0 };
                }
                // Measured across the kart's own floor, not the world's, so
                // a drift on a steep bank isn't judged by its shadow.
                let flat = self.b.vel - up * self.b.vel.dot(up);
                let lost = kart && flat.length() > 2.0 && flat.normalize().dot((fwd - up * fwd.dot(up)).normalize_or(fwd)) < 0.34;
                if lost {
                    d.t = 0.0;
                }
                if !c.hop || v < 5.0 || lost {
                    // The boost grows with the whole drift, not in steps:
                    // from one charge (the first tier) to the full three,
                    // its kick goes from `boost` to twice that and its
                    // seconds from `DRIFT_KICK_SECS` to three times.
                    let held = (d.t / charge.max(0.1)).min(DRIFT_TIERS as f32);
                    if !c.hop && held >= 1.0 {
                        self.b.vel += fwd * boost * (0.5 + 0.5 * held);
                        self.boost_for(DRIFT_KICK_SECS * held);
                        self.events.drift_boost = held;
                    }
                    self.drift = None;
                }
            }
        }
    }

    /// A kart's wheels `over` metres past the end of their travel (run up a
    /// kerb or a steep bit of ramp): the body is lifted and turned out of the
    /// ground by as much, without being given any speed to fly on with.
    fn climb_out(b: &mut Body, s: &Spec, over: [f32; 4]) {
        if over.iter().all(|&o| o <= 0.0) {
            return;
        }
        let mean = |i: usize, j: usize| (over[i] + over[j]) * 0.5;
        let (right, up, back) = (b.rot * Vec3::X, b.rot * Vec3::Y, b.rot * Vec3::Z);
        // Wheels 0 and 1 are the front, 0 and 2 the left.
        let lift = over.iter().sum::<f32>() / 4.0;
        let pitch = (mean(0, 1) - mean(2, 3)) / s.wheelbase;
        let roll = (mean(1, 3) - mean(0, 2)) / s.track;
        b.pos += up * lift;
        b.rot = (Quat::from_axis_angle(right, pitch) * Quat::from_axis_angle(back, roll) * b.rot).normalize();
    }

    /// Hold the boosted top speed, `FAST_TOP` higher, for `secs`: a drift's
    /// boost, a boost pad's or the BOOST item's.
    pub fn boost_for(&mut self, secs: f32) {
        self.kick_t = secs;
        self.fast_t = secs;
    }

    /// The boost a drift has charged so far: 0 to `DRIFT_TIERS`.
    pub fn drift_tier(&self) -> u32 {
        self.drift.map_or(0, |d| (d.t / self.spec.drift_charge.max(0.1)).floor().min(DRIFT_TIERS as f32) as u32)
    }

    /// How far a rider sat on it leans (roll, pitch; back is positive),
    /// `alpha` of the way through the step.
    pub fn rider_lean(&self, alpha: f32) -> (f32, f32) {
        let l = |a: f32, b: f32| a + (b - a) * alpha;
        (l(self.prev_rider[0], self.rider[0]), l(self.prev_rider[1], self.rider[2]))
    }

    /// The drawn chassis' extra lean, `alpha` of the way through the step.
    pub fn visual_lean(&self, alpha: f32) -> (f32, f32) {
        let l = |a: f32, b: f32| a + (b - a) * alpha;
        (l(self.prev_vis[0], self.vis[0]), l(self.prev_vis[1], self.vis[2]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::material::{DIRT, GRASS, STONE};
    use crate::world::store::Voxels;

    /// Ground at `top(x, z)` metres with `skin` on top, over chunk ranges
    /// (8 m chunks) in x and z.
    fn land(top: impl Fn(f32, f32) -> f32, skin: crate::world::material::Mat, cxs: (i32, i32), czs: (i32, i32)) -> Store {
        let mut s = Store::default();
        for cz in czs.0..czs.1 {
            for cx in cxs.0..cxs.1 {
                for cy in 0..12 {
                    s.chunks.insert((cx, cy, cz), Voxels::Uniform(0));
                }
            }
        }
        for x in cxs.0 * 32..cxs.1 * 32 {
            for z in czs.0 * 32..czs.1 * 32 {
                let h = (top(x as f32 / 4.0 + 0.125, z as f32 / 4.0 + 0.125) * 4.0).round() as i32;
                for y in 0..h.max(1) {
                    s.set(x, y, z, if y + 1 == h { skin } else { STONE });
                }
            }
        }
        s
    }

    fn run(v: &mut Vehicle, s: &Store, c: Controls, secs: f32, slopes: bool, mut each: impl FnMut(&Vehicle, f32)) {
        let dt = 1.0 / 60.0;
        for i in 0..(secs / dt) as i32 {
            v.step(&c, s, -100.0, slopes, dt);
            each(v, i as f32 * dt);
        }
    }

    /// Yaw -90 degrees faces +X.
    const EAST: f32 = -std::f32::consts::FRAC_PI_2;

    /// Dropped from a metre, it settles and is still within a second or so,
    /// without bouncing away or creeping.
    #[test]
    fn a_dropped_car_comes_to_rest() {
        let s = land(|_, _| 4.0, DIRT, (-2, 2), (-2, 2));
        let mut v = Vehicle::new(Spec::default(), Vec3::new(0.0, 5.0, 0.0), EAST);
        let mut peak_after = 0.0f32;
        run(&mut v, &s, Controls::default(), 2.0, false, |v, t| {
            if t > 1.2 {
                peak_after = peak_after.max(v.b.vel.length());
            }
        });
        assert!(peak_after < 0.15, "still moving at {peak_after} m/s after 1.2 s");
        assert_eq!(v.grounded, 4);
        assert!(v.up().y > 0.99);
        let at = v.pos();
        assert!(at.x.abs() < 0.1 && at.z.abs() < 0.1, "drifted to {at}");
        // Resting on its springs, the belly clear of the ground.
        let floor = at.y - 4.0;
        assert!(floor > 0.2 && floor < 0.5, "centre of mass {floor} m up");
    }

    /// Parked on a 20 degree slope, pointing up it or across it, it stays.
    #[test]
    fn parked_on_a_slope_it_does_not_creep() {
        let tan = 20f32.to_radians().tan();
        let s = land(|x, _| 30.0 + x * tan, GRASS, (-3, 3), (-3, 3));
        for (yaw, name) in [(EAST, "up"), (0.0, "across")] {
            let mut v = Vehicle::new(Spec::default(), Vec3::new(0.0, 30.4, 0.0), yaw);
            run(&mut v, &s, Controls::default(), 1.5, true, |_, _| {});
            let a = v.pos();
            run(&mut v, &s, Controls::default(), 3.0, true, |_, _| {});
            let moved = (v.pos() - a).length();
            assert!(moved < 0.05, "{name} the slope: crept {moved} m in 3 s");
        }
    }

    /// From rest on hardpack: 0 to 60 km/h and the top speed in a band.
    #[test]
    fn pace_is_in_its_band() {
        let s = land(|_, _| 2.0, DIRT, (-1, 120), (-1, 1));
        let mut v = Vehicle::new(Spec::default(), Vec3::new(0.0, 2.0, 0.0), EAST);
        run(&mut v, &s, Controls::default(), 0.5, false, |_, _| {});
        let mut sixty = None;
        let mut top = 0.0f32;
        run(&mut v, &s, Controls { throttle: 1.0, ..Default::default() }, 22.0, false, |v, t| {
            if sixty.is_none() && v.v_fwd() > 60.0 / 3.6 {
                sixty = Some(t);
            }
            top = top.max(v.v_fwd());
        });
        let sixty = sixty.expect("never reached 60 km/h");
        assert!((1.8..4.5).contains(&sixty), "0-60 km/h in {sixty} s");
        assert!((27.0..32.0).contains(&top), "top speed {top} m/s");
        assert!(v.up().y > 0.98 && v.pos().z.abs() < 1.0, "wandered: z {}", v.pos().z);
    }

    /// Flat at 4 m, then a kicker: 2 m curving up into a 30% ramp that
    /// tops out 1.8 m up at x = 48, and a drop back to the flat.
    fn ramp_at(x: f32, _z: f32) -> f32 {
        if (40.0..42.0).contains(&x) {
            let t = x - 40.0;
            4.0 + 0.3 * t * t / 4.0
        } else if (42.0..48.0).contains(&x) {
            4.3 + (x - 42.0) * 0.3
        } else {
            4.0
        }
    }

    /// Prints a ramp run, for tuning: `TUNE=atv KMH=50 cargo test ramp_trace -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn ramp_trace() {
        let slopes = lur_base::knob::SLOPES.is_set();
        let s = land(ramp_at, DIRT, (-1, 30), (-2, 2));
        let spec = lur_base::knob::TUNE.get().map_or_else(Spec::default, |n| Catalogue::load(&crate::library::data_root()).get(n));
        let kmh: f32 = lur_base::knob::KMH.or(60.0);
        let mut v = Vehicle::new(spec, Vec3::new(0.0, 4.0, 0.0), EAST);
        run(&mut v, &s, Controls::default(), 0.5, slopes, |_, _| {});
        v.b.vel = v.forward() * (kmh / 3.6);
        let secs: f32 = lur_base::knob::SECS.or(4.0);
        run(&mut v, &s, Controls::default(), secs, slopes, |v, t| {
            let f = v.forward();
            println!(
                "t {t:4.2} x {:6.2} y {:5.2} v {:5.2} pitch {:6.3} up.y {:5.2} down {} x {:?}",
                v.pos().x,
                v.pos().y,
                v.v_fwd(),
                f.y.asin(),
                v.up().y,
                v.grounded,
                v.wheels.map(|w| (w.x * 100.0).round() / 100.0)
            );
        });
    }

    /// A dune: flat at 4 m, then a smooth hump `high` metres up over `long`
    /// metres starting at x = 40.
    fn dune(high: f32, long: f32) -> impl Fn(f32, f32) -> f32 {
        move |x, _| {
            let t = (x - 40.0) / long;
            if (0.0..1.0).contains(&t) {
                4.0 + high * 0.5 * (1.0 - (t * std::f32::consts::TAU).cos())
            } else {
                4.0
            }
        }
    }

    /// Over a dune at `kmh` with the throttle held: the worst nose-down
    /// pitch against the ground under it on touching down, degrees, and the
    /// least up.y.
    fn dune_run(spec: &Spec, high: f32, long: f32, kmh: f32, trace: bool) -> (f32, f32) {
        let s = land(dune(high, long), DIRT, (-1, 30), (-2, 2));
        let mut v = Vehicle::new(spec.clone(), Vec3::new(10.0, 4.0, 0.0), EAST);
        run(&mut v, &s, Controls::default(), 0.5, true, |_, _| {});
        v.b.vel = v.forward() * (kmh / 3.6);
        let gas = Controls { throttle: 0.4, ..Default::default() };
        let (mut nose, mut min_up, mut was) = (0.0f32, 1.0f32, 4);
        let ground = dune(high, long);
        run(&mut v, &s, gas, 4.0, true, |v, t| {
            let pitch = v.forward().y.asin().to_degrees();
            if v.pos().x > 40.0 {
                if was == 0 && v.grounded > 0 {
                    let x = v.pos().x;
                    let slope = ((ground(x + 0.5, 0.0) - ground(x - 0.5, 0.0)) / 1.0).atan().to_degrees();
                    nose = nose.min(pitch - slope);
                }
                min_up = min_up.min(v.up().y);
            }
            was = v.grounded;
            if trace && v.pos().x > 36.0 && v.pos().x < 40.0 + long + 12.0 {
                println!("t {t:4.2} x {:6.2} y {:5.2} v {:5.2} pitch {pitch:6.1} down {} rate {:5.2} ground {:5.2}", v.pos().x, v.pos().y, v.v_fwd(), v.grounded, v.b.ang.dot(v.b.rot * Vec3::X), dune(high, long)(v.pos().x, 0.0));
            }
        });
        (nose, min_up)
    }

    /// Prints a dune run for a spec: `TUNE=beach_buggy KMH=35 cargo test dune_trace -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn dune_trace() {
        let name = lur_base::knob::TUNE.get().unwrap_or("beach_buggy").to_string();
        let kmh: f32 = lur_base::knob::KMH.or(35.0);
        let root = crate::library::data_root();
        let spec = Catalogue::load(&root).get(&name);
        let (nose, up) = dune_run(&spec, 1.5, 10.0, kmh, true);
        println!("nose {nose:.1} deg  min up {up:.2}");
        for (h, l) in [(1.0, 8.0), (1.5, 10.0), (2.0, 10.0), (2.5, 14.0)] {
            for kmh in [25.0, 35.0, 45.0, 60.0] {
                let (nose, up) = dune_run(&spec, h, l, kmh, false);
                println!("dune {h} m x {l} m at {kmh} km/h: nose {nose:5.1} deg  min up {up:.2}");
            }
        }
    }

    /// Tilted runs: a dune met at an angle, and full lock across a side
    /// slope, printing the least up.y and the biggest roll rate.
    /// `TUNE=beach_buggy cargo test tilt_trace -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn tilt_trace() {
        let name = lur_base::knob::TUNE.get().unwrap_or("beach_buggy").to_string();
        let root = crate::library::data_root();
        let spec = Catalogue::load(&root).get(&name);
        let verbose = lur_base::knob::V.get();
        for (h, l) in [(1.0f32, 8.0f32), (1.5, 10.0), (2.0, 10.0)] {
            for angle in [20.0f32, 40.0, 60.0] {
                for kmh in [35.0f32, 50.0, 70.0] {
                    // The ridge runs at `angle` off square to the track.
                    let (sa, ca) = angle.to_radians().sin_cos();
                    let s = land(move |x, z| dune(h, l)(40.0 + (x - 40.0) * ca + z * sa, 0.0), DIRT, (-1, 30), (-6, 6));
                    let mut v = Vehicle::new(spec.clone(), Vec3::new(10.0, 4.0, 0.0), EAST);
                    run(&mut v, &s, Controls::default(), 0.5, true, |_, _| {});
                    v.b.vel = v.forward() * (kmh / 3.6);
                    let gas = Controls { throttle: 0.4, ..Default::default() };
                    let (mut min_up, mut rr) = (1.0f32, 0.0f32);
                    let tag = format!("{h}/{angle}/{kmh}");
                    run(&mut v, &s, gas, 4.0, true, |v, t| {
                        min_up = min_up.min(v.up().y);
                        rr = rr.max(v.b.ang.dot(v.forward()).abs());
                        if verbose.as_deref() == Some(tag.as_str()) {
                            let r = v.b.rot * Vec3::X;
                            println!("t {t:4.2} x {:6.2} z {:5.2} up {:5.2} roll {:6.1} pitch {:6.1} down {} w {:?} spd {:5.1}", v.pos().x, v.pos().z, v.up().y, r.y.asin().to_degrees(), v.forward().y.asin().to_degrees(), v.grounded, v.b.ang, v.b.vel.length());
                        }
                    });
                    println!("dune {h} m at {angle} deg, {kmh} km/h: min up {min_up:5.2}  roll rate {rr:4.1}");
                }
            }
        }
        // Full lock across a 15 degree side slope.
        for kmh in [30.0f32, 45.0, 60.0] {
            let tan = 15f32.to_radians().tan();
            let s = land(move |_, z| 20.0 + z * tan, DIRT, (-8, 8), (-8, 8));
            let mut v = Vehicle::new(spec.clone(), Vec3::new(0.0, 20.5, 0.0), EAST);
            run(&mut v, &s, Controls::default(), 0.5, true, |_, _| {});
            v.b.vel = v.forward() * (kmh / 3.6);
            let mut min_up = 1.0f32;
            for steer in [1.0f32, -1.0] {
                run(&mut v, &s, Controls { throttle: 0.6, steer, ..Default::default() }, 2.0, true, |v, _| min_up = min_up.min(v.up().y));
            }
            println!("lock on a side slope at {kmh} km/h: min up {min_up:5.2}");
        }
    }

    /// The beach buggy over a dune at 35-60 km/h, square or at an angle,
    /// lands on its wheels, not on its nose or over on its side.
    #[test]
    fn the_buggy_lands_dunes_on_its_wheels() {
        let root = crate::library::data_root();
        let spec = Catalogue::load(&root).get("beach_buggy");
        for kmh in [35.0, 45.0, 60.0] {
            let (nose, up) = dune_run(&spec, 1.5, 10.0, kmh, false);
            assert!(nose > -25.0 && up > 0.6, "{kmh} km/h: landed {nose} deg nose down, up.y {up}");
        }
        let s = land(|x, z| dune(1.5, 10.0)(40.0 + (x - 40.0) * 0.94 + z * 0.34, 0.0), DIRT, (-1, 30), (-6, 6));
        let mut v = Vehicle::new(spec, Vec3::new(10.0, 4.0, 0.0), EAST);
        run(&mut v, &s, Controls::default(), 0.5, true, |_, _| {});
        v.b.vel = v.forward() * (50.0 / 3.6);
        let mut min_up = 1.0f32;
        run(&mut v, &s, Controls { throttle: 0.4, ..Default::default() }, 4.0, true, |v, _| min_up = min_up.min(v.up().y));
        assert!(min_up > 0.6, "a dune at 20 degrees tipped it to up.y {min_up}");
    }

    /// Over `ground` from x = 0 at `kmh`, coasting: the air time, the
    /// nose's pitch (degrees, up positive) when the first wheel touches past
    /// x = `lip`, whether that wheel was a rear one, whether any landing was
    /// clean, and the least up.y.
    fn jump(spec: &Spec, ground: impl Fn(f32, f32) -> f32, lip: f32, kmh: f32) -> (f32, f32, bool, bool, f32) {
        let s = land(ground, DIRT, (-1, 30), (-2, 2));
        let mut v = Vehicle::new(spec.clone(), Vec3::new(0.0, 4.0, 0.0), EAST);
        run(&mut v, &s, Controls::default(), 0.5, true, |_, _| {});
        v.b.vel = v.forward() * (kmh / 3.6);
        let (mut air, mut pitch, mut rear, mut clean, mut min_up, mut was) = (0.0f32, None, false, false, 1.0f32, 4);
        run(&mut v, &s, Controls::default(), 6.0, true, |v, _| {
            air = air.max(v.air_time);
            if v.pos().x > lip && was == 0 && v.grounded > 0 && pitch.is_none() {
                pitch = Some(v.forward().y.asin().to_degrees());
                rear = v.wheels.iter().any(|w| w.down && w.rear);
            }
            clean |= v.events.clean_landing;
            min_up = min_up.min(v.up().y);
            was = v.grounded;
        });
        (air, pitch.expect("never landed"), rear, clean, min_up)
    }

    /// The ATV gets more air off a ramp than the heavy kart it is tuned from,
    /// holds its nose up through the flight and lands rear wheels first; over
    /// a dune, onto its back slope, that is a clean landing.
    #[test]
    fn the_atv_flies_further_and_lands_tail_first() {
        let root = crate::library::data_root();
        let cat = Catalogue::load(&root);
        let (kart_air, ..) = jump(&cat.get("kart_heavy"), ramp_at, 48.0, 50.0);
        let (air, pitch, rear, _, min_up) = jump(&cat.get("atv"), ramp_at, 48.0, 50.0);
        assert!(air > kart_air + 0.05, "atv {air} s in the air, heavy kart {kart_air} s");
        assert!((2.0..15.0).contains(&pitch), "atv touched down {pitch} deg nose up");
        assert!(rear && min_up > 0.8, "atv touched down front first, or tipped to up.y {min_up}");
        let (air, _, rear, clean, min_up) = jump(&cat.get("atv"), dune(2.5, 20.0), 50.0, 60.0);
        assert!(air > 0.5 && rear && clean && min_up > 0.8, "dune: {air} s air, rear first {rear}, clean {clean}, up.y {min_up}");
    }

    /// The ATV rolls up a voxel step at walking pace, where a kart meets it
    /// as a kerb.
    #[test]
    fn the_atv_climbs_a_voxel_step() {
        let root = crate::library::data_root();
        let spec = Catalogue::load(&root).get("atv");
        let s = land(|x, _| if x > 10.0 { 4.25 } else { 4.0 }, DIRT, (-1, 30), (-2, 2));
        let mut v = Vehicle::new(spec, Vec3::new(4.0, 4.0, 0.0), EAST);
        run(&mut v, &s, Controls::default(), 0.5, false, |_, _| {});
        run(&mut v, &s, Controls { throttle: 0.5, ..Default::default() }, 4.0, false, |_, _| {});
        assert!(v.pos().x > 13.0 && v.pos().y > 4.3, "stuck at x {} y {}", v.pos().x, v.pos().y);
    }

    /// A 30% ramp at 60 km/h is a jump, and the car comes down on its wheels.
    #[test]
    fn a_ramp_is_a_jump_that_lands() {
        let ramp = ramp_at;
        let s = land(ramp, DIRT, (-1, 30), (-2, 2));
        for slopes in [false, true] {
            let mut v = Vehicle::new(Spec::default(), Vec3::new(0.0, 4.0, 0.0), EAST);
            run(&mut v, &s, Controls::default(), 0.5, slopes, |_, _| {});
            v.b.vel = v.forward() * (60.0 / 3.6);
            let (mut air, mut min_up) = (0.0f32, 1.0f32);
            run(&mut v, &s, Controls::default(), 5.0, slopes, |v, _| {
                air = air.max(v.air_time);
                min_up = min_up.min(v.up().y);
            });
            assert!(air > 0.4, "slopes {slopes}: {air} s in the air");
            assert!(min_up > 0.6, "slopes {slopes}: tipped to up.y {min_up}");
            assert_eq!(v.grounded, 4, "slopes {slopes}: not on its wheels");
        }
    }

    /// Full lock at top speed on hardpack slides or turns, but never rolls.
    #[test]
    fn full_lock_at_speed_does_not_roll_it() {
        let s = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let mut v = Vehicle::new(Spec::default(), Vec3::new(-60.0, 2.0, 0.0), EAST);
        run(&mut v, &s, Controls::default(), 0.5, false, |_, _| {});
        v.b.vel = v.forward() * 28.0;
        let mut min_up = 1.0f32;
        let mut turned = 0.0f32;
        let h0 = v.heading();
        run(
            &mut v,
            &s,
            Controls {
                throttle: 1.0,
                steer: 1.0,
                ..Default::default()
            },
            3.0,
            false,
            |v, _| {
                min_up = min_up.min(v.up().y);
                turned = turned.max((v.heading() - h0).abs());
            },
        );
        assert!(min_up > 0.7, "tipped to up.y {min_up}");
        assert!(turned > 0.5, "turned only {turned} rad");
    }

    /// Off a cliff onto its roof, it is righted.
    #[test]
    fn an_upturned_car_is_righted() {
        let s = land(|_, _| 4.0, DIRT, (-2, 2), (-2, 2));
        let mut v = Vehicle::new(Spec::default(), Vec3::new(0.0, 6.0, 0.0), EAST);
        v.b.rot = Quat::from_rotation_z(std::f32::consts::PI) * v.b.rot;
        run(&mut v, &s, Controls::default(), 7.0, false, |_, _| {});
        assert!(v.up().y > 0.85, "still upset: up.y {}", v.up().y);
    }

    fn the_kart() -> Spec {
        Catalogue::load(&crate::library::data_root()).get("kart")
    }

    /// A kart settled on `s` at `at`, facing `yaw`, then set going at `v`
    /// m/s; returns it and the height it rides at.
    fn kart_at(s: &Store, at: Vec3, yaw: f32, v: f32, slopes: bool) -> (Vehicle, f32) {
        let mut k = Vehicle::new(the_kart(), at, yaw);
        run(&mut k, s, Controls::default(), 0.5, slopes, |_, _| {});
        k.b.vel = k.forward() * v;
        let y = k.pos().y;
        (k, y)
    }

    /// A loop on flat ground at y 4: in from the west along +X, round a
    /// circle of radius 8 in the x-y plane, out 10 m to the south (+Z), and
    /// on east along the ground.
    fn a_loop() -> std::sync::Arc<crate::world::fields::Ribbon> {
        let (r, jog) = (8.0f32, 10.0f32);
        let mut pts = Vec::new();
        let mut x = -12.0;
        while x < 0.0 {
            pts.push([x, 4.0, 0.0, 0.0, 1.0, 0.0]);
            x += 0.5;
        }
        let k = 200;
        for i in 0..=k {
            let u = i as f32 / k as f32;
            let th = u * std::f32::consts::TAU;
            let z = jog * (u - (std::f32::consts::TAU * u).sin() / std::f32::consts::TAU);
            pts.push([r * th.sin(), 4.0 + r * (1.0 - th.cos()), z, -th.sin(), th.cos(), 0.0]);
        }
        let mut x = 0.5;
        while x < 20.0 {
            pts.push([x, 4.0, jog, 0.0, 1.0, 0.0]);
            x += 0.5;
        }
        std::sync::Arc::new(crate::world::fields::Ribbon { from: 0.0, to: 0.0, half: 4.0, step: 0.0, pts })
    }

    /// A kart driven at a loop is taken onto it, goes over on its back at
    /// the top, and comes off the far end on the ground, still going.
    #[test]
    fn a_kart_goes_round_a_loop() {
        let s = land(|_, _| 4.0, DIRT, (-4, 4), (-4, 4));
        let ribbon = a_loop();
        let (mut k, _) = kart_at(&s, Vec3::new(-22.0, 4.0, 1.5), EAST, 20.0, true);
        let c = Controls { throttle: 1.0, ..Controls::default() };
        let (mut boarded, mut upside_down, mut left) = (false, false, None);
        let dt = 1.0 / 60.0;
        for _ in 0..(8.0 / dt) as i32 {
            let was = k.riding();
            k.step(&c, &s, -100.0, true, dt);
            boarded |= k.board(&ribbon);
            upside_down |= k.riding() && k.up().y < -0.9;
            if was && !k.riding() && left.is_none() {
                left = Some((k.pos(), k.b.vel));
            }
        }
        assert!(boarded, "never taken onto the loop");
        assert!(upside_down, "never over on its back");
        let (at, vel) = left.expect("never came off the loop");
        assert!((at.z - 10.0).abs() < 2.0 && (at.y - 4.0).abs() < 1.5, "came off at {at}");
        assert!(vel.x > 10.0, "came off at {vel} m/s");
        assert!(k.grounded >= 2 && k.up().y > 0.9, "not on its wheels after: up {}", k.up());
    }

    /// A kart thrown up over a loop's start, too high there to be taken
    /// on, is taken on when it comes down onto the straight run into the
    /// loop, and goes round it.
    #[test]
    fn a_kart_coming_down_onto_a_loops_run_in_boards_it() {
        let s = land(|_, _| 4.0, DIRT, (-4, 4), (-4, 4));
        let ribbon = a_loop();
        let (mut k, _) = kart_at(&s, Vec3::new(-15.0, 4.0, 1.0), EAST, 15.0, true);
        k.b.pos.y += 4.5;
        k.prev_pos = k.b.pos;
        let c = Controls { throttle: 1.0, ..Controls::default() };
        let dt = 1.0 / 60.0;
        let (mut boarded_at, mut upside_down) = (None, false);
        for _ in 0..(4.0 / dt) as i32 {
            k.step(&c, &s, -100.0, true, dt);
            if k.board(&ribbon) && boarded_at.is_none() {
                boarded_at = Some(k.pos().x);
            }
            upside_down |= k.riding() && k.up().y < -0.9;
        }
        let x = boarded_at.expect("never taken onto the loop");
        assert!(x > -12.0 && x < 0.0, "taken on at x {x}, off the run in");
        assert!(upside_down, "never over on its back");
    }

    /// A kart run into a wall 2.5 m high glances along it at a shallow
    /// angle and stops square on, and either way stays on its wheels:
    /// never lifted, rolled or thrown back.
    #[test]
    fn a_kart_meets_a_wall_on_its_wheels() {
        let s = land(|_, z| if z >= 3.0 { 4.5 } else { 2.0 }, DIRT, (-1, 12), (-2, 2));
        for slopes in [false, true] {
            for (deg, v) in [(15.0f32, 28.0f32), (30.0, 25.0), (60.0, 20.0), (90.0, 15.0)] {
                let yaw = EAST - deg.to_radians();
                let (mut k, y0) = kart_at(&s, Vec3::new(10.0, 2.0, 0.0), yaw, v, slopes);
                let (mut rise, mut min_up, mut max_roll) = (0.0f32, 1.0f32, 0.0f32);
                run(&mut k, &s, Controls { throttle: 1.0, ..Default::default() }, 2.0, slopes, |k, _| {
                    rise = rise.max(k.pos().y - y0);
                    min_up = min_up.min(k.up().y);
                    max_roll = max_roll.max((k.b.rot * Vec3::X).y.asin().to_degrees().abs());
                });
                let tag = format!("slopes {slopes}, {deg} deg at {v} m/s");
                assert!(rise < 0.15, "{tag}: lifted {rise:.2} m");
                assert!(min_up > 0.95 && max_roll < 8.0, "{tag}: tipped to up.y {min_up:.2}, roll {max_roll:.0}");
                assert!(k.pos().z < 3.0, "{tag}: through the wall to z {}", k.pos().z);
                if deg <= 30.0 {
                    // Along the wall, keeping most of its speed.
                    let along = k.b.vel.x;
                    assert!(along > 0.6 * v, "{tag}: down to {along:.1} m/s along the wall");
                }
            }
        }
    }

    /// A one-voxel step across its path at speed, square or at a slant: the
    /// kart steps up it (`climb_out`) or hops it, and is never thrown up.
    /// `KTRACE=true/0/30` (slopes, the step's angle, m/s) traces one run.
    #[test]
    fn a_kart_is_not_thrown_by_a_step() {
        for slopes in [false, true] {
            for deg in [0.0f32, 30.0, 60.0] {
                let (sn, cs) = deg.to_radians().sin_cos();
                let s = land(move |x, z| if (x - 40.0) * cs + z * sn > 0.0 { 2.25 } else { 2.0 }, DIRT, (-1, 12), (-3, 3));
                for v in [10.0f32, 20.0, 30.0] {
                    let (mut k, y0) = kart_at(&s, Vec3::new(10.0, 2.0, 0.0), EAST, v, slopes);
                    let (mut rise, mut min_up, mut air, mut most_air) = (0.0f32, 1.0f32, 0.0f32, 0.0f32);
                    run(&mut k, &s, Controls { throttle: 0.5, ..Default::default() }, 2.5, slopes, |k, _| {
                        // Measured against whatever ground it is over.
                        let top = if (k.pos().x - 40.0) * cs + k.pos().z * sn > 0.0 { 0.25 } else { 0.0 };
                        rise = rise.max(k.pos().y - y0 - top);
                        min_up = min_up.min(k.up().y);
                        air = if k.grounded == 0 { air + 1.0 / 60.0 } else { 0.0 };
                        most_air = most_air.max(air);
                        if lur_base::knob::KTRACE.get().is_some_and(|t| t == format!("{slopes}/{deg}/{v}")) && (36.0..44.0).contains(&k.pos().x) {
                            eprintln!(
                                "x {:6.2} y {:5.2} vy {:5.2} vx {:5.2} pitch {:5.1} down {} crash {:4.1} wheels {:?}",
                                k.pos().x,
                                k.pos().y - y0,
                                k.b.vel.y,
                                k.b.vel.x,
                                k.forward().y.asin().to_degrees(),
                                k.grounded,
                                k.events.crash,
                                k.wheels.map(|w| (w.contact.map_or(-9.0, |c| ((c.point.y - 2.0) * 100.0).round()), w.contact.map_or(-9.0, |c| c.n.y.acos().to_degrees().round())))
                            );
                        }
                    });
                    let tag = format!("slopes {slopes}, step at {deg} deg, {v} m/s");
                    // Drawn sloped, the step is a ramp of about 14 degrees,
                    // and square on at full speed that is a hop: a small one.
                    assert!(rise < 0.35 && most_air < 0.3, "{tag}: thrown up {rise:.2} m, {most_air:.2} s in the air");
                    assert!(min_up > 0.85, "{tag}: tipped to up.y {min_up:.2}");
                }
            }
        }
    }

    /// Edges beside the road, met at a shallow angle at speed: a voxel high,
    /// it is driven over with hardly any speed lost; two voxels or more, or
    /// broken up into teeth or posts, it is slid along. Neither spins it.
    #[test]
    fn an_edge_never_spins_a_kart() {
        let cases: [(&str, fn(f32, f32) -> f32, bool); 5] = [
            ("low edge", |_, z| if z >= 3.0 { 2.25 } else { 2.0 }, true),
            ("low teeth", |x, z| if z >= 3.0 + (x * 0.5).floor().rem_euclid(2.0) * 0.5 { 2.25 } else { 2.0 }, true),
            ("ledge", |_, z| if z >= 3.0 { 2.5 } else { 2.0 }, false),
            ("toothed wall", |x, z| if z >= 3.0 + (x * 0.5).floor().rem_euclid(2.0) * 0.25 { 4.0 } else { 2.0 }, false),
            ("posts", |x, z| if z >= 3.0 && (z >= 4.0 || x.rem_euclid(3.0) < 0.5) { 4.0 } else { 2.0 }, false),
        ];
        for (what, top, over) in cases {
            let s = land(top, STONE, (-1, 14), (-2, 4));
            for slopes in [false, true] {
                for deg in [5.0f32, 12.0, 20.0] {
                    let v = 26.0;
                    let (mut k, _) = kart_at(&s, Vec3::new(10.0, 2.0, 0.0), EAST - deg.to_radians(), v, slopes);
                    let (mut turned, mut rate, mut min_up) = (0.0f32, 0.0f32, 1.0f32);
                    let start = k.forward();
                    run(&mut k, &s, Controls { throttle: 1.0, ..Default::default() }, 1.5, slopes, |k, _| {
                        turned = turned.max(k.forward().angle_between(start).to_degrees());
                        rate = rate.max(k.b.ang.y.abs());
                        min_up = min_up.min(k.up().y);
                    });
                    let tag = format!("{what}, slopes {slopes}, {deg} deg");
                    let speed = k.b.vel.length();
                    if lur_base::knob::KTRACE.is("edge") {
                        eprintln!("{tag}: turned {turned:.0}, {rate:.1} rad/s, {speed:.1} m/s, z {:.1}, up {min_up:.2}", k.pos().z);
                        continue;
                    }
                    assert!(turned < deg + 25.0 && rate < 4.0, "{tag}: spun {turned:.0} deg, {rate:.1} rad/s");
                    assert!(min_up > 0.9, "{tag}: tipped to up.y {min_up:.2}");
                    assert!(speed > if over { 0.9 } else { 0.6 } * v, "{tag}: down to {speed:.1} m/s");
                    assert!(k.pos().y < 3.0, "{tag}: up the wall at y {:.1}", k.pos().y);
                    assert!(!over || k.pos().z > 3.5, "{tag}: held off a low edge at z {:.1}", k.pos().z);
                }
            }
        }
    }

    /// A steep bank run into at speed, square or at a slant, is a wall: the
    /// kart doesn't drive up it one step at a time. One as steep as a road
    /// gets it does climb.
    #[test]
    fn a_kart_does_not_climb_a_cliff() {
        for slopes in [false, true] {
            for (deg, climbs) in [(20.0f32, true), (55.0, false), (65.0, false), (75.0, false)] {
                for slant in [0.0f32, 30.0, 60.0] {
                    let g = deg.to_radians().tan();
                    let s = land(move |_, z| 2.0 + ((z - 4.0) * g).clamp(0.0, 10.0), STONE, (-1, 14), (-2, 6));
                    let (mut k, y0) = kart_at(&s, Vec3::new(10.0, 2.0, -6.0), EAST - (90.0 - slant).to_radians(), 30.0, slopes);
                    let mut rise = 0.0f32;
                    run(&mut k, &s, Controls { throttle: 1.0, ..Default::default() }, 1.5, slopes, |k, _| rise = rise.max(k.pos().y - y0));
                    let tag = format!("slopes {slopes}, a {deg} degree bank at a {slant} degree slant");
                    if lur_base::knob::KTRACE.is("cliff") {
                        eprintln!("{tag}: rose {rise:.1} m, at z {:.1}", k.pos().z);
                        continue;
                    }
                    assert!(climbs || rise < 1.5, "{tag}: climbed {rise:.1} m");
                    assert!(!climbs || rise > 2.0, "{tag}: rose only {rise:.1} m");
                }
            }
        }
    }

    /// A slammed kart's hop is drawn and over in well under a second, and
    /// moves nothing of the kart itself.
    #[test]
    fn a_bounce_is_only_drawn() {
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let go = |hop: bool| {
            let (mut k, _) = kart_at(&pad, Vec3::new(-40.0, 2.0, 0.0), EAST, 20.0, false);
            if hop {
                k.bounce.hop(4.4);
            }
            let (mut high, mut secs) = (0.0f32, 0.0f32);
            run(&mut k, &pad, Controls { throttle: 1.0, ..Default::default() }, 1.5, false, |k, t| {
                high = high.max(k.bounce.at(1.0));
                if k.bounce.hopping() {
                    secs = t;
                }
            });
            (k.pos(), k.b.vel, high, secs)
        };
        let (flat, hopped) = (go(false), go(true));
        assert_eq!((flat.0, flat.1), (hopped.0, hopped.1), "the hop moved the kart");
        assert_eq!(flat.2, 0.0);
        assert!(hopped.2 > 0.5 && hopped.2 < 0.8 && hopped.3 < 0.8, "{:.2} m for {:.2} s", hopped.2, hopped.3);
    }

    /// Spun out, a kart slides on instead of its tyres stopping it.
    #[test]
    fn a_loose_kart_slides() {
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let left = |loose: bool| {
            let (mut k, _) = kart_at(&pad, Vec3::new(-40.0, 2.0, 0.0), EAST, 0.0, false);
            // Side on to the way it is going, as halfway through a spin.
            k.b.vel = Vec3::new(0.0, 0.0, 15.0);
            k.loose = loose;
            run(&mut k, &pad, Controls::default(), 0.5, false, |_, _| {});
            k.b.vel.length()
        };
        let (gripping, sliding) = (left(false), left(true));
        assert!(sliding > 11.0 && sliding < 14.5, "sliding {sliding:.1}");
        assert!(sliding > gripping + 3.0, "sliding {sliding:.1}, gripping {gripping:.1}");
    }

    /// Air tricks (trick.rs), on a kart and on the explore buggy: a press of
    /// the key in the air turns it one whole turn of the kind the keys ask
    /// for and it comes down clean on it, paid more than a plain landing; a
    /// key held from the ground does nothing; and one started too late to
    /// finish doesn't count.
    #[test]
    fn an_air_trick_turns_once_and_lands_clean() {
        let s = land(|_, _| 10.0, DIRT, (-1, 18), (-1, 1));
        let dt = 1.0 / 60.0;
        // Launched off flat ground at `up` m/s, the trick key pressed at
        // `press` seconds into the flight (or held from the start), A or D
        // held with it as `roll`: what it landed and how fast it went on.
        let flight = |spec: Spec, up: f32, press: Option<f32>, held: bool, roll: f32| {
            let mut k = Vehicle::new(spec, Vec3::new(0.0, 11.0, 0.0), EAST);
            k.b.vel = Vec3::new(20.0, up, 0.0);
            // Held, it was already down as it left the ground.
            k.trick_was = held;
            let mut landed = None;
            let mut turns = 0;
            for i in 0..240 {
                let t = i as f32 * dt;
                // A tap: the key down for a tenth of a second.
                let trick = held || press.is_some_and(|p| t >= p && t < p + 0.1);
                // A or D held with the trick key, as a driver taps them (held
                // on, they lean a kart on a long flight: `assist::fly`).
                let roll = if trick { roll } else { 0.0 };
                let c = Controls { throttle: 1.0, roll, trick, ..Default::default() };
                k.step(&c, &s, -100.0, true, dt);
                turns = turns.max(k.tricks.count());
                if let Some(l) = k.events.landed {
                    landed = Some((l, k.v_fwd()));
                    break;
                }
            }
            (landed.expect("never landed"), turns)
        };
        // A kart falls much faster than the buggy, so it is thrown higher.
        // The buggy's springs take a 4.5 m/s landing as clean, less than a
        // jump with room for a trick lands at on flat ground: allowed more
        // here, since what is tested is the trick.
        let buggy = Spec { clean_impact: 12.0, ..Spec::default() };
        for (spec, name, up, late) in [(the_kart(), "kart", 12.0, 0.7), (buggy, "buggy", 6.0, 0.75)] {
            let ((plain, plain_v), _) = flight(spec.clone(), up, None, false, 0.0);
            assert!(plain.clean && plain.tricks.count() == 0, "{name}: plain landing {plain:?}");
            let ((flip, flip_v), _) = flight(spec.clone(), up, Some(0.12), false, 0.0);
            assert!(flip.clean, "{name}: the flip didn't land clean: {flip:?}");
            assert_eq!(flip.tricks, trick::Tricks { flips: 1, ..Default::default() }, "{name}");
            assert!(flip_v > plain_v + 0.2, "{name}: a trick pays more ({flip_v:.2} against {plain_v:.2})");
            let ((roll, _), _) = flight(spec.clone(), up, Some(0.12), false, -1.0);
            assert!(roll.clean, "{name}: the roll didn't land clean: {roll:?}");
            assert_eq!(roll.tricks.rolls, 1, "{name}");
            // Held from the ground it was never pressed in the air.
            let ((held, _), turns) = flight(spec.clone(), up, None, true, 0.0);
            assert_eq!((held.tricks.count(), turns), (0, 0), "{name}: a key held from the ground");
            // Pressed just before it comes down: not finished, not counted.
            let ((late, _), _) = flight(spec.clone(), up, Some(late), false, 0.0);
            assert_eq!(late.tricks.count(), 0, "{name}: a trick not finished counted");
        }
    }

    /// On a long flight, with the throttle and the steering held as a driver
    /// holds them, a kart comes down with its nose along the hill and stays
    /// on it: it isn't put on its nose by W, or thrown back up by its
    /// springs. A short hop is left alone, and so is a glide.
    #[test]
    fn a_long_flight_lands_along_the_hill_and_sticks() {
        let hill = |x: f32| 46.0 - 0.3 * x.max(-8.0);
        let s = land(|x, _| hill(x), DIRT, (-1, 18), (-1, 1));
        let keys = Controls { throttle: 1.0, pitch: 1.0, roll: 0.5, ..Default::default() };
        let fly = |up: f32, glide: bool| {
            let mut k = Vehicle::new(the_kart(), Vec3::new(0.0, hill(0.0) + 1.0, 0.0), EAST);
            k.b.vel = Vec3::new(30.0, up, 0.0);
            k.gliding = glide;
            k
        };
        let slope = -(0.3f32.atan());
        let mut k = fly(2.0, false);
        let (mut nose, mut bounce, mut upright) = (None, 0.0f32, 1.0f32);
        run(&mut k, &s, keys, 3.0, true, |k, _| {
            if nose.is_none() && k.grounded > 0 {
                nose = Some(k.forward().y.asin());
            }
            if nose.is_some() {
                bounce = bounce.max(k.pos().y - hill(k.pos().x));
                upright = upright.min(k.up().y);
            }
        });
        let nose = nose.expect("never landed");
        assert!((nose - slope).abs() < 0.2, "came down at {nose:.2} on a slope of {slope:.2}");
        assert!(bounce < 1.0, "bounced {bounce:.2} m off the hill");
        assert!(upright > 0.7, "tipped to {upright:.2}");
        // Neither a short hop nor a glide is taken over.
        let mut hop = fly(-9.0, false);
        run(&mut hop, &s, keys, 0.3, true, |k, _| assert!(k.nose_to.is_none(), "took over a hop"));
        let mut glider = fly(2.0, true);
        run(&mut glider, &s, keys, 1.0, true, |k, _| assert!(k.nose_to.is_none(), "took over a glide"));
    }

    /// Running into an animal costs a kart a little speed once, not again
    /// each step they touch, and again only after it has been clear of them.
    #[test]
    fn an_animal_costs_a_kart_a_little_speed_once() {
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let (mut k, _) = kart_at(&pad, Vec3::new(-40.0, 2.0, 0.0), EAST, 25.0, false);
        let v = k.b.vel.length();
        k.brush(800.0);
        let once = k.b.vel.length();
        assert!(once < v && once >= 0.89 * v, "{v:.1} to {once:.1}");
        for _ in 0..30 {
            k.brush(800.0);
        }
        assert_eq!(k.b.vel.length(), once, "it went on losing speed");
        run(&mut k, &pad, Controls { throttle: 1.0, ..Default::default() }, 0.6, false, |_, _| {});
        let before = k.b.vel.length();
        k.brush(800.0);
        assert!(k.b.vel.length() < before, "a second animal cost nothing");
        // None at all, which is what a shielded kart is told, costs nothing.
        run(&mut k, &pad, Controls { throttle: 1.0, ..Default::default() }, 0.6, false, |_, _| {});
        let before = k.b.vel.length();
        assert!(k.brush(0.0));
        assert_eq!(k.b.vel.length(), before);
    }

    /// Backing up, a kart pulls away twice as hard as it did at the 0.6 of
    /// its force the other cars use, to the same top speed.
    #[test]
    fn a_kart_backs_up_briskly() {
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let (mut k, _) = kart_at(&pad, Vec3::ZERO.with_y(2.0), EAST, 0.0, false);
        let spec = the_kart();
        let back = Controls { brake: 1.0, ..Default::default() };
        run(&mut k, &pad, back, 0.15, false, |_, _| {});
        let a = -k.v_fwd() / 0.15;
        let before = 0.6 * spec.force / spec.mass;
        assert!(a > 1.7 * before && a < 2.1 * before, "backs up at {a:.1} m/s2, where it was {before:.1}");
        run(&mut k, &pad, back, 2.0, false, |_, _| {});
        assert!(-k.v_fwd() <= spec.reverse_speed + 0.1, "backs up at {:.1} m/s", -k.v_fwd());
    }

    #[test]
    fn a_kart_coasts_down_faster_with_coast() {
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let lost = |coast: f32| {
            let mut k = Vehicle::new(Spec { coast, ..the_kart() }, Vec3::new(-40.0, 2.0, 0.0), EAST);
            run(&mut k, &pad, Controls::default(), 0.5, false, |_, _| {});
            k.b.vel = k.forward() * 25.0;
            run(&mut k, &pad, Controls::default(), 2.0, false, |_, _| {});
            25.0 - k.b.vel.length()
        };
        let (plain, more) = (lost(1.0), lost(1.2));
        assert!(more / plain > 1.15 && more / plain < 1.25, "lost {plain:.2} then {more:.2} m/s");
        assert_eq!(the_kart().coast, 1.56);
    }

    /// Full lock at speed on the flat: the kart turns as tightly as its grip
    /// allows, with its nose on its path, and holds the line at an even
    /// rate. The tightness the buggy's slip model never had.
    #[test]
    fn a_kart_holds_full_lock() {
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let spec = the_kart();
        for v in [12.0f32, 20.0, 28.0] {
            let (mut k, _) = kart_at(&pad, Vec3::new(-40.0, 2.0, 0.0), EAST, v, false);
            let (mut slip, mut rates) = (0.0f32, Vec::new());
            run(&mut k, &pad, Controls { throttle: 1.0, steer: 1.0, ..Default::default() }, 3.0, false, |k, t| {
                let vel = Vec3::new(k.b.vel.x, 0.0, k.b.vel.z);
                if t > 0.5 {
                    slip = slip.max(vel.normalize().dot(k.forward()).clamp(-1.0, 1.0).acos().to_degrees());
                    rates.push(k.b.ang.y * vel.length());
                }
            });
            let mean = rates.iter().sum::<f32>() / rates.len() as f32;
            let reach = kart::reach(&spec, k.b.vel.length());
            assert!(slip < 6.0, "{v} m/s: slid {slip:.1} deg off its nose");
            // Turning right, so the yaw rate is negative; its v r is the
            // sideways acceleration, near the grip at speed.
            if v >= 20.0 {
                assert!(-mean > 0.75 * reach && -mean < 1.05 * reach, "{v} m/s: cornering at {:.1} m/s2 of {reach:.1}", -mean);
            }
            let spread = rates.iter().map(|r| (r - mean).abs()).fold(0.0f32, f32::max);
            assert!(spread < 0.2 * mean.abs() + 0.5, "{v} m/s: cornering wavers by {spread:.1} m/s2");
            assert!(k.up().y > 0.95, "{v} m/s: leaned to up.y {}", k.up().y);
        }
    }

    /// Driven into a wall it stops, and does not climb or tunnel through.
    #[test]
    fn a_wall_stops_it() {
        let s = land(|x, _| if x < 30.0 { 4.0 } else { 8.0 }, DIRT, (-1, 8), (-2, 2));
        let mut v = Vehicle::new(Spec::default(), Vec3::new(0.0, 4.0, 0.0), EAST);
        run(&mut v, &s, Controls { throttle: 1.0, ..Default::default() }, 6.0, false, |_, _| {});
        assert!(v.pos().x < 30.0, "through the wall: x {}", v.pos().x);
        assert!(v.pos().y < 6.0, "climbed it: y {}", v.pos().y);
    }

    /// A juniper's trunk hit at 10 to 25 km/h, square or on a corner, or a
    /// sagebrush's stem at 30 to 45 km/h, stops the car, turns it aside or
    /// is driven over: it does not roll the car or throw it in the air.
    /// `TRACE=1` prints each run.
    #[test]
    fn a_trunk_does_not_roll_it() {
        let root = crate::library::data_root();
        let cat = Catalogue::load(&root);
        let trace = lur_base::knob::TRACE.is_set();
        let mut worst = (1.0f32, String::new());
        let mut highest = (0.0f32, String::new());
        // (what, km/h, size in voxels, height in voxels)
        let cases = [("trunk", 10.0f32, 2, 12), ("trunk", 15.0, 2, 12), ("trunk", 25.0, 2, 12), ("stem", 30.0, 1, 3), ("stem", 45.0, 1, 3)];
        for name in ["beach_buggy", "sand_rail"] {
            let spec = cat.get(name);
            for slopes in [false, true] {
                for &(what, kmh, size, tall) in &cases {
                    for off in [-1.1f32, -0.9, -0.7, -0.4, 0.0] {
                        // On flat ground 2 m up, at x 20.
                        let mut s = land(|_, _| 2.0, DIRT, (-1, 6), (-2, 2));
                        let (tx, tz) = (80, (off * 4.0).round() as i32);
                        for x in tx..tx + size {
                            for z in tz - size / 2..tz + size - size / 2 {
                                for y in 8..8 + tall {
                                    s.set(x, y, z, STONE);
                                }
                            }
                        }
                        let mut v = Vehicle::new(spec.clone(), Vec3::new(10.0, 2.0, 0.0), EAST);
                        run(&mut v, &s, Controls::default(), 0.5, slopes, |_, _| {});
                        let y0 = v.pos().y;
                        v.b.vel = v.forward() * kmh / 3.6;
                        let gas = Controls { throttle: 0.3, ..Default::default() };
                        let (mut min_up, mut rise) = (1.0f32, 0.0f32);
                        run(&mut v, &s, gas, 4.0, slopes, |v, _| {
                            min_up = min_up.min(v.up().y);
                            rise = rise.max(v.pos().y - y0);
                        });
                        let line = format!("{name} slopes {slopes} {what} {kmh} km/h off {off}: min up.y {min_up:.2} rise {rise:.2} m, past x {:.1}", v.pos().x);
                        if trace {
                            eprintln!("{line}");
                        }
                        if min_up < worst.0 {
                            worst = (min_up, line.clone());
                        }
                        if rise > highest.0 {
                            highest = (rise, line);
                        }
                    }
                }
            }
        }
        assert!(worst.0 > 0.6, "tipped: {}", worst.1);
        assert!(highest.0 < 1.0, "thrown up: {}", highest.1);
    }

    /// How a library vehicle drives, for tuning it: pace, bumps, cornering
    /// and drifting, printed.
    /// `TUNE=beach_buggy cargo test vehicle_report -- --ignored --nocapture`;
    /// it reads the JSON each run, so edit and run again.
    #[test]
    #[ignore]
    fn vehicle_report() {
        let name = lur_base::knob::TUNE.get().unwrap_or("beach_buggy").to_string();
        let root = crate::library::data_root();
        let spec = Catalogue::load(&root).get(&name);
        let gas = Controls { throttle: 1.0, ..Default::default() };
        let roll_pitch = |v: &Vehicle| {
            let (r, f) = (v.b.rot * Vec3::X, v.b.rot * Vec3::NEG_Z);
            (r.y.asin().to_degrees(), f.y.asin().to_degrees())
        };

        // Pace on flat hardpack.
        let flat = land(|_, _| 2.0, DIRT, (-1, 120), (-1, 1));
        let mut v = Vehicle::new(spec.clone(), Vec3::new(0.0, 2.0, 0.0), EAST);
        run(&mut v, &flat, Controls::default(), 0.5, false, |_, _| {});
        let (mut t100, mut top) = (None, 0.0f32);
        run(&mut v, &flat, gas, 20.0, false, |v, t| {
            if t100.is_none() && v.v_fwd() > 100.0 / 3.6 {
                t100 = Some(t);
            }
            top = top.max(v.v_fwd());
        });
        eprintln!("PACE   0-100 km/h {:?} s   top {:.0} km/h", t100.map(|t| (t * 10.0).round() / 10.0), top * 3.6);

        // One voxel-high bump, a metre and a half long, across the track or
        // under the left wheels only, hit at speed with the throttle off.
        for (label, left_only) in [("BUMP", false), ("SIDE BUMP", true)] {
            let ground = land(
                move |x, z| {
                    let on = (40.0..41.5).contains(&x) && (!left_only || z < 0.0);
                    if on {
                        4.25
                    } else {
                        4.0
                    }
                },
                DIRT,
                (-1, 30),
                (-2, 2),
            );
            let mut out = Vec::new();
            for kmh in [54.0f32, 108.0] {
                let mut v = Vehicle::new(spec.clone(), Vec3::new(10.0, 4.0, 0.0), EAST);
                run(&mut v, &ground, Controls::default(), 0.5, true, |_, _| {});
                v.b.vel = v.forward() * kmh / 3.6;
                let rest = v.pos().y;
                let (mut roll, mut pitch, mut rise, mut air, mut stops) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0);
                let keep = Controls { throttle: 0.0, ..Default::default() };
                let speed = kmh / 3.6;
                // Hold the speed so both cases meet the bump the same way.
                let secs = (60.0 - 10.0) / speed;
                run(&mut v, &ground, keep, secs, true, |v, _| {
                    let (ro, pi) = roll_pitch(v);
                    roll = roll.max(ro.abs());
                    pitch = pitch.max(pi.abs());
                    rise = rise.max(v.pos().y - rest);
                    if v.grounded < 4 && v.pos().x > 38.0 {
                        air += 1.0 / 60.0;
                    }
                    stops += (v.events.thump > 0.5) as i32;
                });
                out.push(format!("{kmh:3.0}: roll {roll:4.1} pitch {pitch:4.1} deg  rise {rise:.2} m  wheel off {air:.2} s  stops {stops}"));
            }
            eprintln!("{label:9} {}", out.join("  |  "));
        }

        // Rough ground: bumps of a few voxels, every few metres, both ways.
        for (label, amp) in [("ROLLING", 0.12f32), ("ROUGH", 0.25)] {
            let rough = land(
                move |x, z| 4.0 + amp * ((x * 0.7).sin() * (z * 0.9 + 1.0).sin() + 0.5 * (x * 1.9 + z * 0.4).sin()),
                DIRT,
                (-1, 60),
                (-2, 2),
            );
            let mut v = Vehicle::new(spec.clone(), Vec3::new(2.0, 6.0, 0.0), EAST);
            run(&mut v, &rough, Controls::default(), 1.0, true, |_, _| {});
            let (mut n, mut rr, mut pr, mut max_roll, mut max_pitch, mut acc, mut air) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let mut last_vy = v.b.vel.y;
            let mut min_up = 1.0f32;
            let (mut hits, mut stops, mut vsum) = (0, 0, 0.0f32);
            run(&mut v, &rough, gas, 10.0, true, |v, t| {
                if t < 2.0 || v.pos().x > 440.0 {
                    return;
                }
                vsum += v.v_fwd();
                hits += (v.events.crash > 0.5) as i32;
                stops += (v.events.thump > 0.5) as i32;
                let up = v.up();
                let (r, f) = (v.b.rot * Vec3::X, v.b.rot * Vec3::NEG_Z);
                rr += v.b.ang.dot(f).powi(2);
                pr += v.b.ang.dot(r).powi(2);
                let (ro, pi) = roll_pitch(v);
                max_roll = max_roll.max(ro.abs());
                max_pitch = max_pitch.max(pi.abs());
                acc += ((v.b.vel.y - last_vy) * 60.0).powi(2);
                last_vy = v.b.vel.y;
                min_up = min_up.min(up.y);
                if v.grounded == 0 {
                    air += 1.0 / 60.0;
                }
                n += 1.0;
            });
            let n = n.max(1.0);
            eprintln!(
                "{label:7} mean {:.0} km/h  roll rate {:.2}  pitch rate {:.2} rad/s rms  max roll {:.0}  pitch {:.0} deg  vert acc {:.1} m/s2 rms  air {:.1} s  min up {:.2}  strikes {hits}  stops {stops}",
                vsum / n * 3.6,
                (rr / n).sqrt(),
                (pr / n).sqrt(),
                max_roll,
                max_pitch,
                (acc / n).sqrt(),
                air,
                min_up
            );
        }

        // Cornering on a wide flat: full lock at three speeds.
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        for kmh in [40.0f32, 70.0, 100.0] {
            let mut v = Vehicle::new(spec.clone(), Vec3::new(-60.0, 2.0, 0.0), EAST);
            run(&mut v, &pad, Controls::default(), 0.3, false, |_, _| {});
            v.b.vel = v.forward() * kmh / 3.6;
            let (mut max_roll, mut min_up, mut yaw, mut slip) = (0.0f32, 1.0f32, 0.0f32, 0.0f32);
            let hold = Controls {
                throttle: 0.6,
                steer: 1.0,
                ..Default::default()
            };
            run(&mut v, &pad, hold, 2.5, false, |v, t| {
                max_roll = max_roll.max(roll_pitch(v).0.abs());
                min_up = min_up.min(v.up().y);
                if t > 1.0 {
                    yaw = yaw.max(v.b.ang.y.abs());
                    let vel = Vec3::new(v.b.vel.x, 0.0, v.b.vel.z);
                    if vel.length() > 2.0 {
                        slip = slip.max(vel.normalize().dot(v.forward()).clamp(-1.0, 1.0).acos().to_degrees());
                    }
                }
            });
            eprintln!(
                "TURN {kmh:3.0}  max roll {:.0} deg  min up {:.2}  yaw rate {:.2} rad/s  body slip {:.0} deg  end speed {:.0} km/h",
                max_roll,
                min_up,
                yaw,
                slip,
                v.b.vel.length() * 3.6
            );
        }

        // A kart's drift: at 60 km/h, Space held with the steering hard over
        // for 2 s (hopping in), then let go. Does it hold an angle without
        // spinning, charge both tiers, and fire the boost?
        if spec.drift_boost > 0.0 {
            let mut v = Vehicle::new(spec.clone(), Vec3::new(-60.0, 2.0, 0.0), EAST);
            run(&mut v, &pad, Controls::default(), 0.3, false, |_, _| {});
            v.b.vel = v.forward() * 60.0 / 3.6;
            let (mut peak, mut sum, mut n, mut tier, mut spun) = (0.0f32, 0.0f32, 0.0f32, 0u32, false);
            let hold = Controls { throttle: 1.0, steer: 0.8, hop: true, ..Default::default() };
            run(&mut v, &pad, hold, 2.0, false, |v, t| {
                let vel = Vec3::new(v.b.vel.x, 0.0, v.b.vel.z);
                if vel.length() > 2.0 {
                    let a = vel.normalize().dot(v.forward()).clamp(-1.0, 1.0).acos().to_degrees();
                    peak = peak.max(a);
                    spun |= a > 90.0;
                    if t > 0.5 {
                        sum += a;
                        n += 1.0;
                    }
                }
                tier = tier.max(v.drift_tier());
            });
            let before = v.v_fwd();
            let drifting = v.drift.is_some();
            run(&mut v, &pad, Controls { throttle: 1.0, ..Default::default() }, 0.1, false, |_, _| {});
            eprintln!(
                "HOP DRIFT  in a drift at the end {drifting}  mean slip {:.0}  peak {:.0} deg  spun {spun}  tier {tier}  {:.0} -> {:.0} km/h on letting go",
                sum / n.max(1.0),
                peak,
                before * 3.6,
                v.v_fwd() * 3.6
            );
        }

        // A drift as Look steering drives one: at 70 km/h a flick of the
        // handbrake, then the view swings round a corner at `turn` rad/s with
        // the throttle held, and the wheels point where the view does, as
        // ride/drive.rs steers them. Then the view straightens.
        for turn in [0.6f32, 1.0] {
            let mut v = Vehicle::new(spec.clone(), Vec3::new(-60.0, 2.0, 0.0), EAST);
            run(&mut v, &pad, Controls::default(), 0.3, false, |_, _| {});
            v.b.vel = v.forward() * 70.0 / 3.6;
            let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let mut view = v.heading();
            let slip_of = |v: &Vehicle| {
                let vel = Vec3::new(v.b.vel.x, 0.0, v.b.vel.z);
                if vel.length() < 2.0 {
                    return 0.0;
                }
                let f = v.forward();
                (vel.normalize().cross(f).y).atan2(vel.normalize().dot(f)).to_degrees()
            };
            let dt = 1.0 / 60.0;
            let (mut sum, mut n, mut peak, mut spun) = (0.0f32, 0.0f32, 0.0f32, false);
            let mut straight_peak = 0.0f32;
            for i in 0..(5.0 / dt) as i32 {
                let t = i as f32 * dt;
                let flick = t < 0.4;
                if !flick && t < 3.4 {
                    // Turning right: yaw goes negative in this convention.
                    view -= turn * dt;
                }
                let diff = wrap(view - v.heading());
                let steer = if flick {
                    1.0
                } else if diff.abs() < 1.7 {
                    (-diff / v.lock().max(0.05)).clamp(-1.0, 1.0)
                } else {
                    0.0
                };
                let c = Controls {
                    throttle: if flick { 0.5 } else { 1.0 },
                    steer,
                    handbrake: flick,
                    ..Default::default()
                };
                v.step(&c, &pad, -100.0, false, dt);
                let a = slip_of(&v);
                if (0.4..3.4).contains(&t) {
                    sum += a.abs();
                    n += 1.0;
                    peak = peak.max(a.abs());
                }
                if t >= 3.4 {
                    straight_peak = if t > 4.4 { straight_peak.max(a.abs()) } else { straight_peak };
                }
                spun |= a.abs() > 100.0;
            }
            eprintln!(
                "DRIFT {turn:.1} rad/s  mean slip {:.0}  peak {:.0} deg  spun {spun}  slip a second after straightening {:.0}  end {:.0} km/h",
                sum / n.max(1.0),
                peak,
                straight_peak,
                v.b.vel.length() * 3.6
            );
        }
    }

    /// The test circuit: a loop about 450 m round on flat hardpack, with a
    /// hairpin, an S, two long fast bends and a straight, and rolling bumps
    /// a voxel or so high along the back (x < -20).
    fn circuit() -> (Store, bot::Track) {
        let n = 900;
        let pts: Vec<glam::Vec2> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                glam::Vec2::new(85.0 * a.cos() + 10.0 * (2.0 * a).cos(), -(45.0 * a.sin() + 15.0 * (2.0 * a).sin() + 5.0 * (3.0 * a).sin()))
            })
            .collect();
        // An S on the top straight: 80 m of it pushed out to the side and back.
        let base = bot::Track::new(pts.clone(), 12.0);
        let pts: Vec<glam::Vec2> = (0..n)
            .map(|i| {
                let u = (base.along[i] - 95.0) / 80.0;
                if !(0.0..1.0).contains(&u) {
                    return pts[i];
                }
                let d = pts[(i + 1) % n] - pts[(i + n - 1) % n];
                let normal = glam::Vec2::new(-d.y, d.x).normalize();
                let pi = std::f32::consts::PI;
                pts[i] + normal * 9.0 * (2.0 * pi * u).sin() * (pi * u).sin()
            })
            .collect();
        let track = bot::Track::new(pts, 12.0);
        let ground = land(
            |x, z| {
                // BUMPS= scales the back section's bumps (0 for a smooth circuit).
                let k = lur_base::knob::BUMPS.or::<f32>(1.0);
                let bumps = if x < -20.0 { k * 0.15 * ((x * 0.8).sin() * (z * 0.6).sin() + 0.5 * (x * 1.7 + z).sin()) } else { 0.0 };
                2.0 + bumps
            },
            DIRT,
            (-14, 14),
            (-10, 10),
        );
        (ground, track)
    }

    /// The steady bot drives three laps of the circuit in a library
    /// vehicle; prints lap times and everything that went wrong.
    /// `TUNE=beach_buggy cargo test vehicle_laps -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn vehicle_laps() {
        let name = lur_base::knob::TUNE.get().unwrap_or("beach_buggy").to_string();
        let root = crate::library::data_root();
        let spec = Catalogue::load(&root).get(&name);
        let (ground, track) = circuit();
        let tightest = track.curve.iter().fold(0.0f32, |m, k| m.max(k.abs()));
        let (p0, d0) = track.at(0.0);
        let yaw = (-d0.x).atan2(-d0.y);
        let mut car = Vehicle::new(spec, Vec3::new(p0.x, 2.0, p0.y), yaw);
        let mut bot = bot::Driver::new(bot::Style::default());
        let dt = 1.0 / 60.0;
        run(&mut car, &ground, Controls::default(), 0.5, true, |_, _| {});

        let (mut laps, mut lap_start, mut last_s) = (Vec::new(), 0.0f32, 0.0f32);
        let (mut off_t, mut max_off, mut spins, mut flips, mut resets) = (0.0f32, 0.0f32, 0, 0, 0);
        let (mut slow_t, mut upset_t, mut max_roll, mut max_slip, mut vsum, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (mut spinning, mut flipped, mut halfway) = (false, false, false);
        let (mut off_sq, mut short) = (0.0f32, 0.0f32);
        let mut t = 0.0f32;
        // DUMP=file writes the track and the path driven, for plotting.
        let mut dump = lur_base::knob::DUMP.get().map(|_| String::new());
        if let Some(d) = &mut dump {
            for p in &track.points {
                d.push_str(&format!(
                    "T,{},{}
",
                    p.x, p.y
                ));
            }
        }
        while laps.len() < 3 && t < 200.0 {
            let c = bot.drive(&car, &track);
            car.step(&c, &ground, -100.0, true, dt);
            t += dt;
            if let Some(d) = &mut dump {
                d.push_str(&format!(
                    "C,{},{},{},{}
",
                    car.pos().x,
                    car.pos().z,
                    car.v_fwd(),
                    bot.want
                ));
            }
            let pl = bot.place.unwrap();
            // A lap counts once it has been round past halfway, so a cut
            // across the infield is not one.
            halfway |= (track.length * 0.45..track.length * 0.55).contains(&pl.s);
            if last_s > track.length * 0.8 && pl.s < track.length * 0.2 {
                if halfway {
                    laps.push(t - lap_start);
                }
                lap_start = t;
                halfway = false;
            }
            off_sq += pl.off * pl.off;
            short += (bot.want.min(car.spec.top_speed) - car.v_fwd()).max(0.0);
            last_s = pl.s;
            let off = pl.off.abs() - track.width * 0.5;
            if off > 0.0 {
                off_t += dt;
            }
            max_off = max_off.max(off);
            let (r, f) = (car.b.rot * Vec3::X, car.b.rot * Vec3::NEG_Z);
            max_roll = max_roll.max(r.y.asin().to_degrees().abs());
            let vel = Vec3::new(car.b.vel.x, 0.0, car.b.vel.z);
            let slip = if vel.length() > 3.0 {
                vel.normalize().dot(Vec3::new(f.x, 0.0, f.z).normalize()).clamp(-1.0, 1.0).acos().to_degrees()
            } else {
                0.0
            };
            max_slip = max_slip.max(slip);
            if slip > 90.0 && !spinning {
                spins += 1;
            }
            spinning = slip > 60.0;
            let up = car.up().y;
            if up < 0.3 && !flipped {
                flips += 1;
            }
            flipped = up < 0.5;
            vsum += car.v_fwd();
            n += 1.0;
            // Stuck or on its side: put it back on the track where it is,
            // facing the way round, as a race would.
            slow_t = if car.b.vel.length() < 1.0 { slow_t + dt } else { 0.0 };
            upset_t = if up < 0.5 { upset_t + dt } else { 0.0 };
            if slow_t > 3.0 || upset_t > 2.0 {
                resets += 1;
                let (p, d) = track.at(pl.s);
                car = Vehicle::new(car.spec.clone(), Vec3::new(p.x, 2.2, p.y), yaw_along(d));
                slow_t = 0.0;
                upset_t = 0.0;
            }
        }
        if let (Some(d), Some(f)) = (&dump, lur_base::knob::DUMP.get()) {
            std::fs::write(f, d).unwrap();
        }
        let lap = |x: &f32| format!("{x:.1}");
        eprintln!(
            "LAPS {}  ({:.0} m, tightest bend {:.0} m radius)  mean {:.0} km/h  line {:.1} m rms  short of asked {:.1} km/h  off track {:.1} s, {:.1} m at most  spins {spins}  flips {flips}  resets {resets}  max roll {:.0}  max slip {:.0} deg",
            laps.iter().map(lap).collect::<Vec<_>>().join(" "),
            track.length,
            1.0 / tightest,
            vsum / n.max(1.0) * 3.6,
            (off_sq / n.max(1.0)).sqrt(),
            short / n.max(1.0) * 3.6,
            off_t,
            max_off.max(0.0),
            max_roll,
            max_slip
        );
    }

    /// A small repeatable random source for the tournament.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 40) as f32 / (1u64 << 24) as f32
        }
        fn pick(&mut self, n: usize) -> usize {
            ((self.next() * n as f32) as usize).min(n - 1)
        }
    }

    /// Whether a tune is fit to race: a one-voxel bump under one side at
    /// 108 km/h rolls it under 6 degrees, it stays off its roof over rough
    /// ground, and a handbrake drift steered as Look steering does holds
    /// rather than spins.
    fn fit(spec: &Spec) -> Result<(), String> {
        if spec.drift_boost > 0.0 {
            // A kart: paved circuits only, so no bumps or rough ground; its
            // drift must hold without spinning, and charge.
            let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
            let mut v = Vehicle::new(spec.clone(), Vec3::new(-60.0, 2.0, 0.0), EAST);
            run(&mut v, &pad, Controls::default(), 0.3, false, |_, _| {});
            v.b.vel = v.forward() * 60.0 / 3.6;
            let (mut spun, mut tier) = (false, 0);
            run(&mut v, &pad, Controls { throttle: 1.0, steer: 0.8, hop: true, ..Default::default() }, 2.0, false, |v, _| {
                let vel = Vec3::new(v.b.vel.x, 0.0, v.b.vel.z);
                spun |= vel.length() > 2.0 && vel.normalize().dot(v.forward()) < 0.0;
                tier = tier.max(v.drift_tier());
            });
            return if spun {
                Err("spins in a drift".into())
            } else if tier < 2 {
                Err("a drift doesn't charge".into())
            } else {
                Ok(())
            };
        }
        let side = land(|x, z| if (40.0..41.5).contains(&x) && z < 0.0 { 4.25 } else { 4.0 }, DIRT, (-1, 30), (-2, 2));
        let mut v = Vehicle::new(spec.clone(), Vec3::new(10.0, 4.0, 0.0), EAST);
        run(&mut v, &side, Controls::default(), 0.5, true, |_, _| {});
        v.b.vel = v.forward() * 30.0;
        let mut roll = 0.0f32;
        run(&mut v, &side, Controls::default(), 1.7, true, |v, _| roll = roll.max((v.b.rot * Vec3::X).y.asin().to_degrees().abs()));
        if roll > 6.0 {
            return Err(format!("side bump rolls it {roll:.0} deg"));
        }
        let rough = land(|x, z| 4.0 + 0.25 * ((x * 0.7).sin() * (z * 0.9 + 1.0).sin() + 0.5 * (x * 1.9 + z * 0.4).sin()), DIRT, (-1, 60), (-2, 2));
        let mut v = Vehicle::new(spec.clone(), Vec3::new(2.0, 6.0, 0.0), EAST);
        run(&mut v, &rough, Controls::default(), 1.0, true, |_, _| {});
        let mut min_up = 1.0f32;
        run(&mut v, &rough, Controls { throttle: 1.0, ..Default::default() }, 10.0, true, |v, _| {
            if v.pos().x < 440.0 {
                min_up = min_up.min(v.up().y);
            }
        });
        if min_up < 0.3 {
            return Err("over on rough ground".into());
        }
        let pad = land(|_, _| 2.0, DIRT, (-12, 12), (-12, 12));
        let mut v = Vehicle::new(spec.clone(), Vec3::new(-60.0, 2.0, 0.0), EAST);
        run(&mut v, &pad, Controls::default(), 0.3, false, |_, _| {});
        v.b.vel = v.forward() * 70.0 / 3.6;
        let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let mut view = v.heading();
        let dt = 1.0 / 60.0;
        for i in 0..(3.4 / dt) as i32 {
            let t = i as f32 * dt;
            let flick = t < 0.4;
            if !flick {
                view -= dt;
            }
            let diff = wrap(view - v.heading());
            let steer = if flick {
                1.0
            } else if diff.abs() < 1.7 {
                (-diff / v.lock().max(0.05)).clamp(-1.0, 1.0)
            } else {
                0.0
            };
            v.step(
                &Controls {
                    throttle: if flick { 0.5 } else { 1.0 },
                    steer,
                    handbrake: flick,
                    ..Default::default()
                },
                &pad,
                -100.0,
                false,
                dt,
            );
            let vel = Vec3::new(v.b.vel.x, 0.0, v.b.vel.z);
            if vel.length() > 2.0 && vel.normalize().dot(v.forward()) < -0.17 {
                return Err("spins in a drift".into());
            }
        }
        Ok(())
    }

    /// What one race came to for each car (by grid slot): finishing time,
    /// or None for not finishing, and resets.
    struct RaceResult {
        time: [Option<f32>; 3],
        resets: [u32; 3],
        hits: u32,
    }

    /// Three laps, three cars: `specs[i]` driven by `styles[i]`, starting in
    /// slot i of a staggered grid behind the line.
    fn race(ground: &Store, track: &bot::Track, specs: [&Spec; 3], styles: [bot::Style; 3]) -> RaceResult {
        let laps = 3.0;
        let mut cars: Vec<Vehicle> = Vec::new();
        let mut bots: Vec<bot::Driver> = Vec::new();
        let mut progress = [0.0f32; 3];
        for i in 0..3 {
            let s = -7.0 * (i as f32 + 1.0);
            let (p, d) = track.at(s);
            let side = if i % 2 == 0 { 2.5 } else { -2.5 };
            let at = p + glam::Vec2::new(-d.y, d.x) * side;
            cars.push(Vehicle::new(specs[i].clone(), Vec3::new(at.x, 2.2, at.y), (-d.x).atan2(-d.y)));
            let mut b = bot::Driver::new(styles[i]);
            b.lane = side;
            bots.push(b);
            progress[i] = s;
        }
        let mut last_s: Vec<f32> = progress.iter().map(|s| s.rem_euclid(track.length)).collect();
        let mut out = RaceResult {
            time: [None; 3],
            resets: [0; 3],
            hits: 0,
        };
        let (mut slow, mut upset) = ([0.0f32; 3], [0.0f32; 3]);
        let dt = 1.0 / 60.0;
        // Settle on the springs before the start.
        for c in cars.iter_mut() {
            for _ in 0..30 {
                c.step(&Controls::default(), ground, -100.0, true, dt);
            }
        }
        let mut t = 0.0;
        while t < 150.0 && out.time.iter().any(|x| x.is_none()) {
            let places: Vec<bot::Place> = (0..3).map(|i| track.place(cars[i].pos(), bots[i].place)).collect();
            for i in 0..3 {
                if out.time[i].is_some() {
                    // Finished: braking to a stop, out of the race.
                    cars[i].step(&Controls { brake: 0.3, ..Default::default() }, ground, -100.0, true, dt);
                    continue;
                }
                let rivals: Vec<bot::Rival> = (0..3)
                    .filter(|&j| j != i && out.time[j].is_none())
                    .map(|j| bot::Rival {
                        place: places[j],
                        speed: cars[j].v_fwd(),
                        braking: cars[j].braking,
                    })
                    .collect();
                let c = bots[i].race(&cars[i], track, &rivals);
                cars[i].step(&c, ground, -100.0, true, dt);
            }
            for i in 0..3 {
                for j in i + 1..3 {
                    let (a, b) = cars.split_at_mut(j);
                    if meet(&mut a[i], &mut b[0], Some(ground)).hard > 1.0 {
                        out.hits += 1;
                    }
                }
            }
            t += dt;
            for i in 0..3 {
                if out.time[i].is_some() {
                    continue;
                }
                let s = bots[i].place.map_or(0.0, |p| p.s);
                let mut ds = s - last_s[i];
                if ds < -track.length * 0.5 {
                    ds += track.length;
                } else if ds > track.length * 0.5 {
                    ds -= track.length;
                }
                progress[i] += ds;
                last_s[i] = s;
                if progress[i] >= laps * track.length {
                    out.time[i] = Some(t);
                }
                slow[i] = if cars[i].b.vel.length() < 1.0 { slow[i] + dt } else { 0.0 };
                upset[i] = if cars[i].up().y < 0.5 { upset[i] + dt } else { 0.0 };
                if slow[i] > 3.0 || upset[i] > 2.0 {
                    out.resets[i] += 1;
                    let (p, d) = track.at(s);
                    cars[i] = Vehicle::new(cars[i].spec.clone(), Vec3::new(p.x, 2.4, p.y), yaw_along(d));
                    slow[i] = 0.0;
                    upset[i] = 0.0;
                }
            }
        }
        out
    }

    /// The car numbers the tournament tunes, with the range each may take.
    const CAR_KNOBS: &[(&str, f32, f32)] = &[
        ("grip", 1.0, 1.5),
        ("slide", 0.7, 0.95),
        ("power", 120.0, 220.0),
        ("force", 5000.0, 8500.0),
        ("top_speed", 32.0, 44.0),
        ("freq_front", 1.2, 2.2),
        ("freq_rear", 1.2, 2.4),
        ("damp_bump", 0.25, 0.7),
        ("damp_rebound", 0.35, 0.9),
        ("damp_knee", 0.2, 1.0),
        ("anti_roll", 0.0, 0.6),
        ("settle", 3.0, 14.0),
        ("upright", 8.0, 30.0),
        ("downforce", 0.0, 2.0),
        ("yaw_damp", 0.5, 4.0),
        ("lock", 25.0, 40.0),
        ("brake", 0.9, 1.6),
        ("rear_weight", 0.45, 0.65),
    ];

    fn car_knob<'a>(s: &'a mut Spec, key: &str) -> &'a mut f32 {
        match key {
            "grip" => &mut s.grip,
            "slide" => &mut s.slide,
            "power" => &mut s.power,
            "force" => &mut s.force,
            "top_speed" => &mut s.top_speed,
            "freq_front" => &mut s.freq_front,
            "freq_rear" => &mut s.freq_rear,
            "damp_bump" => &mut s.damp_bump,
            "damp_rebound" => &mut s.damp_rebound,
            "damp_knee" => &mut s.damp_knee,
            "anti_roll" => &mut s.anti_roll,
            "settle" => &mut s.settle,
            "upright" => &mut s.upright,
            "downforce" => &mut s.downforce,
            "yaw_damp" => &mut s.yaw_damp,
            "lock" => &mut s.lock,
            "brake" => &mut s.brake,
            "rear_weight" => &mut s.rear_weight,
            _ => unreachable!(),
        }
    }

    /// The bot numbers the tournament tunes, with their ranges.
    const BOT_KNOBS: &[(&str, f32, f32)] = &[
        ("corner_g", 10.0, 19.0),
        ("brake_g", 8.0, 16.0),
        ("look_secs", 0.25, 0.9),
        ("look_add", 2.0, 9.0),
        ("pass_look", 8.0, 30.0),
        ("pass_side", 2.2, 4.5),
    ];

    fn bot_knob<'a>(s: &'a mut bot::Style, key: &str) -> &'a mut f32 {
        match key {
            "corner_g" => &mut s.corner_g,
            "brake_g" => &mut s.brake_g,
            "look_secs" => &mut s.look_secs,
            "look_add" => &mut s.look_add,
            "pass_look" => &mut s.pass_look,
            "pass_side" => &mut s.pass_side,
            _ => unreachable!(),
        }
    }

    /// Two of `knobs` moved by up to 15% each, kept in range; a line saying
    /// what changed.
    fn mutate<T>(x: &mut T, knobs: &[(&str, f32, f32)], get: for<'a> fn(&'a mut T, &str) -> &'a mut f32, rng: &mut Rng) -> String {
        let mut said = Vec::new();
        for _ in 0..2 {
            let (k, lo, hi) = knobs[rng.pick(knobs.len())];
            let v = get(x, k);
            let was = *v;
            // Kept in the range only if it started in it: a vehicle built
            // outside the buggy's ranges (a kart) moves freely.
            let to = was * (1.0 + (rng.next() * 2.0 - 1.0) * 0.15);
            let to = if (lo..=hi).contains(&was) { to.clamp(lo, hi) } else { to };
            // Kept to round numbers: three figures.
            let step = if to >= 100.0 {
                10.0
            } else if to >= 10.0 {
                0.1
            } else {
                0.01
            };
            *v = ((to / step).round() * step * 100.0).round() / 100.0;
            said.push(format!("{k} {was}->{}", *v));
        }
        said.join(", ")
    }

    /// Twenty rounds of three races between three bots in three cars. Each
    /// round every bot drives every car once, from every grid slot, so a
    /// car's points are the car's and a bot's the bot's. Odd rounds tune the
    /// cars: the one with fewest points becomes a variation on the one with
    /// most, if the variation passes `fit`. Even rounds do the same for the
    /// bots' styles.
    /// `cargo test vehicle_tournament -- --ignored --nocapture`; SEED= and
    /// ROUNDS= to vary it.
    #[test]
    #[ignore]
    fn vehicle_tournament() {
        let root = crate::library::data_root();
        let base = Catalogue::load(&root).get(lur_base::knob::TUNE.get().unwrap_or("beach_buggy"));
        let seed = lur_base::knob::SEED.or(0x9e37_79b9_7f4a_7c15u64);
        let rounds = lur_base::knob::ROUNDS.or(20);
        let mut rng = Rng(seed);
        let (ground, track) = circuit();
        let names = ["A", "B", "C"];
        // The file's tune and two fit variations on it.
        let mut cars = [base.clone(), base.clone(), base.clone()];
        for c in cars.iter_mut().skip(1) {
            for _ in 0..8 {
                let mut m = base.clone();
                mutate(&mut m, CAR_KNOBS, car_knob, &mut rng);
                if fit(&m).is_ok() {
                    *c = m;
                    break;
                }
            }
        }
        let steady = bot::Style::default();
        let mut bots = [
            steady,
            bot::Style {
                corner_g: 15.5,
                brake_g: 13.0,
                look_secs: 0.45,
                ..steady
            },
            bot::Style {
                corner_g: 12.5,
                brake_g: 11.0,
                look_secs: 0.6,
                ..steady
            },
        ];
        for round in 1..=rounds {
            let mut car_pts = [0u32; 3];
            let mut bot_pts = [0u32; 3];
            let mut car_time = [0.0f32; 3];
            let mut bot_time = [0.0f32; 3];
            let (mut best, mut resets, mut hits) = (f32::MAX, 0, 0);
            for k in 0..3 {
                // Bot b drives car (b + k) % 3 from grid slot (b + k) % 3.
                let mut seat = [(0usize, 0usize); 3];
                for bo in 0..3 {
                    seat[(bo + k) % 3] = (bo, (bo + k) % 3);
                }
                let specs = [&cars[seat[0].1], &cars[seat[1].1], &cars[seat[2].1]];
                let styles = [bots[seat[0].0], bots[seat[1].0], bots[seat[2].0]];
                let r = race(&ground, &track, specs, styles);
                hits += r.hits;
                let mut order: Vec<usize> = (0..3).collect();
                order.sort_by(|&a, &b| r.time[a].unwrap_or(999.0).total_cmp(&r.time[b].unwrap_or(999.0)));
                for (pos, &slot) in order.iter().enumerate() {
                    let pts = if r.time[slot].is_some() { 3 - pos as u32 } else { 0 };
                    let (bo, ca) = seat[slot];
                    car_pts[ca] += pts;
                    bot_pts[bo] += pts;
                    let tm = r.time[slot].unwrap_or(200.0);
                    car_time[ca] += tm;
                    bot_time[bo] += tm;
                    best = best.min(tm);
                    resets += r.resets[slot];
                }
            }
            let rank = |pts: &[u32; 3], tm: &[f32; 3]| {
                let mut o: Vec<usize> = (0..3).collect();
                o.sort_by(|&a, &b| pts[b].cmp(&pts[a]).then(tm[a].total_cmp(&tm[b])));
                o
            };
            let cars_rank = rank(&car_pts, &car_time);
            let bots_rank = rank(&bot_pts, &bot_time);
            let tuning_cars = round % 2 == 1;
            let change = if tuning_cars {
                let (top, low) = (cars_rank[0], cars_rank[2]);
                let mut said = String::from("no fit variation");
                for _ in 0..6 {
                    let mut m = cars[top].clone();
                    let what = mutate(&mut m, CAR_KNOBS, car_knob, &mut rng);
                    match fit(&m) {
                        Ok(()) => {
                            cars[low] = m;
                            said = format!("car {} <- car {} with {what}", names[low], names[top]);
                            break;
                        }
                        Err(e) => said = format!("rejected ({e}): {what}"),
                    }
                }
                said
            } else {
                let (top, low) = (bots_rank[0], bots_rank[2]);
                let mut m = bots[top];
                let what = mutate(&mut m, BOT_KNOBS, bot_knob, &mut rng);
                bots[low] = m;
                format!("bot {} <- bot {} with {what}", low + 1, top + 1)
            };
            eprintln!(
                "R{round:02} {}  cars A {} B {} C {} ({:.0}/{:.0}/{:.0} s)  bots 1 {} 2 {} 3 {} ({:.0}/{:.0}/{:.0} s)  best {:.1} s  resets {resets}  hits {hits}  | {change}",
                if tuning_cars { "CARS" } else { "BOTS" },
                car_pts[0],
                car_pts[1],
                car_pts[2],
                car_time[0],
                car_time[1],
                car_time[2],
                bot_pts[0],
                bot_pts[1],
                bot_pts[2],
                bot_time[0],
                bot_time[1],
                bot_time[2],
                best
            );
        }
        eprintln!("FINAL CARS (changes from {}.json):", base.name);
        for (i, c) in cars.iter().enumerate() {
            let mut cc = c.clone();
            let mut bb = base.clone();
            let diff: Vec<String> = CAR_KNOBS
                .iter()
                .filter_map(|(k, _, _)| {
                    let (a, b) = (*car_knob(&mut cc, k), *car_knob(&mut bb, k));
                    ((a - b).abs() > 1e-4).then(|| format!("\"{k}\": {a}"))
                })
                .collect();
            eprintln!("  {}: {}", names[i], diff.join(", "));
        }
        eprintln!("FINAL BOTS:");
        for (i, b) in bots.iter().enumerate() {
            eprintln!(
                "  {}: corner_g {:.2} brake_g {:.2} look_secs {:.2} look_add {:.2} pass_look {:.1} pass_side {:.2}",
                i + 1,
                b.corner_g,
                b.brake_g,
                b.look_secs,
                b.look_add,
                b.pass_look,
                b.pass_side
            );
        }
    }
}
