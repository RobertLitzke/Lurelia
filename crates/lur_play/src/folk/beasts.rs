//! A town's dogs, cats and hens. They keep to its streets and yards, and
//! have no needs or hunters: they are the town's, not the country's
//! (creatures/). Models and coats come from their library entries, their
//! gaits from the same motors as every other animal's.

use super::tread::{flat, Tread};
use super::{Around, Town};
use crate::anim::{motors, Plan, Pose, Rig};
use crate::models::Model;
use crate::util::Rng;
use crate::world::noise::{hash32, smoothstep};
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dog,
    Cat,
    Hen,
    Cock,
}

impl Kind {
    pub fn of(name: &str) -> Kind {
        match name {
            n if n.contains("cat") => Kind::Cat,
            n if n.contains("hen") => Kind::Hen,
            n if n.contains("cock") => Kind::Cock,
            _ => Kind::Dog,
        }
    }

    fn fowl(self) -> bool {
        matches!(self, Kind::Hen | Kind::Cock)
    }

    /// Walking and running speeds, m/s.
    fn paces(self) -> (f32, f32) {
        match self {
            Kind::Dog => (1.35, 5.0),
            Kind::Cat => (0.65, 4.5),
            Kind::Hen | Kind::Cock => (0.4, 2.4),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Stand,
    Sit,
    /// Nose or bill to the ground.
    Peck,
    /// Along `path`.
    Go,
    /// At the heels of the live person with this number.
    Heel(usize),
    /// Over to the player, to be looked at.
    Greet,
    /// Away from something.
    Bolt(Vec3),
}

pub struct Beast {
    pub kind: Kind,
    /// Which of the town's animals it is.
    pub who: usize,
    /// The creature entry's model.
    pub model: usize,
    home: Vec2,
    pub body: Tread,
    doing: Doing,
    left: f32,
    path: Vec<Vec2>,
    s: f32,
    rng: Rng,
    phase: f32,
    walk: f32,
    level: f32,
    feed: f32,
    wag: f32,
    look: (f32, f32),
    t: f32,
    met: f32,
    voice: f32,
    size: f32,
    pub pose: Pose,
    pub prev: Pose,
    /// Drawn this much, 0 to 1.
    pub shown: f32,
}

/// Where a town's animals belong, worked out from its seed: hens by the
/// doors away from the middle, dogs and cats by any.
pub fn homes(life: &crate::world::town::life::TownLife, name: &str, n: u32, seed: u32) -> Vec<Vec2> {
    let kind = Kind::of(name);
    if life.doors.is_empty() {
        return Vec::new();
    }
    let mut by: Vec<&crate::world::town::life::Door> = life.doors.iter().collect();
    if kind.fowl() {
        by.sort_by(|a, b| b.at.distance(life.centre).total_cmp(&a.at.distance(life.centre)));
        by.truncate((life.doors.len() / 2).max(1));
    }
    let mut rng = Rng::new(hash32(seed ^ if kind.fowl() { 9 } else { hash32(name.len() as u32 * 31) }));
    let mut out = Vec::new();
    while out.len() < n as usize {
        let d = by[(rng.unit() * by.len() as f32) as usize % by.len()];
        let side = Vec2::new(-d.out.y, d.out.x) * rng.range(-3.0, 3.0);
        // Hens keep in flocks of four; a cock goes with each of the first.
        let flock = if kind == Kind::Hen { 4.min(n as usize - out.len()) } else { 1 };
        for _ in 0..flock {
            out.push(d.at + d.out * 1.6 + side);
        }
    }
    out
}

impl Beast {
    pub fn new(who: usize, kind: Kind, model: usize, home: Vec2, at: Vec3, seed: u32, bones: usize) -> Beast {
        let mut rng = Rng::new(seed);
        let yaw = rng.unit() * std::f32::consts::TAU;
        Beast {
            kind,
            who,
            model,
            home,
            body: Tread::at(at, yaw),
            doing: if kind == Kind::Cat { Doing::Sit } else { Doing::Stand },
            left: rng.range(1.0, 12.0),
            path: Vec::new(),
            s: 0.0,
            phase: rng.unit(),
            walk: 0.0,
            level: 0.0,
            feed: 0.0,
            wag: 0.0,
            look: (0.0, 0.0),
            t: rng.unit() * 40.0,
            met: rng.range(4.0, 20.0),
            voice: rng.range(5.0, 40.0),
            size: rng.range(0.93, 1.07),
            rng,
            pose: Pose::rest(bones),
            prev: Pose::rest(bones),
            shown: 0.0,
        }
    }

    pub fn scale(&self) -> f32 {
        self.size
    }

    pub fn doing(&self) -> String {
        format!("{:?} for {:.0} s, stuck {:.1}", self.doing, self.left, self.body.stuck)
    }

    pub fn greeting(&self) -> bool {
        self.doing == Doing::Greet
    }

    pub fn scare(&mut self, from: Vec3) {
        self.doing = Doing::Bolt(from);
        self.left = self.rng.range(2.5, 5.0);
    }

    /// What it does next, at a pause.
    fn choose(&mut self, town: &Town, people: &[(usize, Vec3, Vec2)]) {
        let at = flat(self.body.pos);
        let r = self.rng.unit();
        self.left = self.rng.range(3.0, 9.0);
        self.doing = match self.kind {
            Kind::Hen | Kind::Cock => {
                if r < 0.6 {
                    self.left = self.rng.range(1.5, 5.0);
                    Doing::Peck
                } else if r < 0.68 {
                    self.left = self.rng.range(1.0, 2.5);
                    Doing::Stand
                } else {
                    let a = self.rng.unit() * std::f32::consts::TAU;
                    let to = self.home + Vec2::from_angle(a) * self.rng.range(0.5, 4.0);
                    self.go(vec![at, to])
                }
            }
            Kind::Cat => {
                if r < 0.6 {
                    self.left = self.rng.range(20.0, 70.0);
                    Doing::Sit
                } else if r < 0.7 {
                    Doing::Stand
                } else {
                    // Along to another doorstep and to the wall beside it.
                    self.stroll(town, 45.0, 0.45)
                }
            }
            Kind::Dog => {
                if r < 0.22 {
                    self.left = self.rng.range(8.0, 25.0);
                    Doing::Sit
                } else if r < 0.42 {
                    self.left = self.rng.range(2.0, 5.0);
                    Doing::Peck
                } else if let Some(&(who, ..)) = people.iter().filter(|p| p.2.length() > 0.5 && flat(p.1).distance(at) < 14.0).nth((r * 37.0) as usize % 3) {
                    self.left = self.rng.range(20.0, 50.0);
                    Doing::Heel(who)
                } else {
                    self.stroll(town, 70.0, 1.4)
                }
            }
        };
    }

    fn go(&mut self, path: Vec<Vec2>) -> Doing {
        self.path = path;
        self.s = 0.0;
        self.left = 60.0;
        Doing::Go
    }

    fn stroll(&mut self, town: &Town, far: f32, off: f32) -> Doing {
        let doors: Vec<_> = town.life.doors.iter().filter(|d| d.at.distance(self.home) < far).collect();
        let Some(d) = doors.get((self.rng.unit() * doors.len() as f32) as usize) else { return Doing::Stand };
        let to = d.at + d.out * off + Vec2::new(-d.out.y, d.out.x) * if self.rng.unit() < 0.5 { 1.1 } else { -1.1 };
        match town.net.path(flat(self.body.pos), d.kerb) {
            Some(mut p) => {
                p.push(to);
                self.go(p)
            }
            None => Doing::Stand,
        }
    }

    pub fn step(&mut self, rig: &Rig, m: &Model, town: &Town, people: &[(usize, Vec3, Vec2)], cx: &Around, dt: f32) {
        use crate::noises::{emit, Cry, Noise};
        self.body.begin();
        self.t += dt;
        self.left -= dt;
        self.met -= dt;
        self.voice -= dt;
        let at = flat(self.body.pos);
        let to_player = flat(cx.player) - at;
        let near = to_player.length();
        let (slow, fast) = self.kind.paces();
        let rush = cx.player_vel.length();
        // Startled by somebody running at it, or an engine.
        let start = match self.kind {
            Kind::Dog => 0.0,
            Kind::Cat => 1.2 + rush * 0.7,
            Kind::Hen | Kind::Cock => 0.7 + rush * 0.35,
        };
        if near < start && cx.about && rush > 1.0 && !matches!(self.doing, Doing::Bolt(_)) {
            self.scare(cx.player);
            if self.kind.fowl() {
                self.voice = self.voice.min(0.1);
            }
        }
        if self.kind == Kind::Dog && near < 13.0 && near > 1.5 && self.met < 0.0 && cx.about && !cx.greeted && !cx.riding && !matches!(self.doing, Doing::Bolt(_)) {
            self.doing = Doing::Greet;
            self.left = self.rng.range(9.0, 18.0);
            self.met = self.left + self.rng.range(35.0, 90.0);
        }
        if self.left <= 0.0 {
            self.choose(town, people);
        }
        let mut want = Vec2::ZERO;
        let mut gaze: Option<Vec2> = None;
        let (mut level, mut feed, mut wag) = (0.0, 0.0, 0.0);
        match self.doing {
            Doing::Stand => gaze = (near < 9.0).then_some(to_player),
            Doing::Sit => {
                level = 1.0;
                gaze = (near < 7.0).then_some(to_player);
            }
            Doing::Peck => feed = 1.0,
            Doing::Go => {
                let len = super::day::length(&self.path);
                while self.s < len && super::day::along(&self.path, self.s).0.distance(at) < 0.8 {
                    self.s += 0.2;
                }
                if self.s >= len || self.body.stuck > 1.5 {
                    self.left = 0.0;
                } else {
                    want = (super::day::along(&self.path, self.s).0 - at).normalize_or_zero() * slow * self.size;
                }
            }
            Doing::Heel(who) => match people.iter().find(|p| p.0 == who) {
                Some(&(_, p, v)) => {
                    let to = flat(p) - v.normalize_or_zero() * 0.6 + Vec2::new(-v.y, v.x).normalize_or_zero() * 0.8 - at;
                    let d = to.length();
                    if d > 0.6 {
                        want = to / d * (d * 1.4).min(slow * 2.0);
                    } else if v.length() < 0.2 {
                        level = 1.0;
                    }
                    gaze = Some(flat(p) - at);
                    wag = 0.4;
                }
                None => self.left = 0.0,
            },
            Doing::Greet => {
                gaze = Some(to_player);
                wag = 1.0;
                if near > 1.7 {
                    want = to_player / near * (near * 0.9).clamp(slow, slow * 2.2);
                } else if self.left < 6.0 {
                    level = 1.0;
                }
                if near > 22.0 || cx.riding || self.body.stuck > 1.5 {
                    self.left = 0.0;
                }
            }
            Doing::Bolt(from) => {
                let away = (at - flat(from)).normalize_or(Vec2::X);
                // Not in a dead straight line.
                want = Vec2::from_angle((self.t * 1.7).sin() * 0.5).rotate(away) * fast;
                wag = 0.0;
            }
        }
        if self.level > 0.3 {
            // Up off its haunches first.
            want = Vec2::ZERO;
        }
        for &(_, p, _) in people {
            let d = at - flat(p);
            if d.length() < 0.55 {
                want += d.normalize_or(Vec2::X) * 0.6;
            }
        }
        let hw = if self.kind.fowl() { 0.12 } else { 0.18 };
        self.body.step(cx.store, want, hw, if self.kind == Kind::Dog { 0.6 } else { 0.35 }, false, cx.smooth, dt);
        if self.kind.fowl() && self.body.stuck > 1.0 {
            self.left = 0.0;
        }
        let speed = self.body.vel.length();
        if speed > 0.12 {
            let v = self.body.vel;
            self.body.face(v, 8.0, dt);
        } else if let Some(g) = gaze.filter(|g| self.level < 0.2 && crate::util::wrap_angle(super::tread::yaw_to(*g) - self.body.yaw).abs() > 0.9) {
            self.body.face(g, 2.5, dt);
        }

        // The voice: seldom, and only near enough to be seen doing it.
        if self.voice <= 0.0 && cx.about {
            let key = 0x7000_0000 | (self.model as u32) << 12 | hash32(self.home.x.to_bits()) & 0xfff;
            let up = Vec3::Y * 0.3;
            let (cry, next, reach) = match self.kind {
                Kind::Dog => (Some(Cry::Bark), [50.0, 160.0], 60.0),
                Kind::Hen | Kind::Cock => (Some(Cry::Cluck), [7.0, 26.0], 22.0),
                Kind::Cat => (None, [600.0, 900.0], 0.0),
            };
            if let Some(cry) = cry.filter(|_| near < reach) {
                emit(Noise::call(self.body.pos + up, cry, 1.0, self.rng.next(), self.model as u16, key, 0.0));
            }
            self.voice = self.rng.range(next[0], next[1]);
        }

        let ease = |x: &mut f32, to: f32, rate: f32| *x += (to - *x) * (dt * rate).min(1.0);
        ease(&mut self.level, level, 3.5);
        ease(&mut self.feed, if speed < 0.15 { feed } else { 0.0 }, 5.0);
        ease(&mut self.wag, wag, 4.0);
        let look = gaze.map_or((0.0, 0.0), |g| (crate::util::wrap_angle(super::tread::yaw_to(g) - self.body.yaw).clamp(-1.0, 1.0), if self.kind == Kind::Dog && near < 3.0 { 0.3 } else { 0.0 }));
        ease(&mut self.look.0, look.0, 5.0);
        ease(&mut self.look.1, look.1, 5.0);

        // The pose.
        let voxel = m.voxel * self.size;
        let leg = (motors::hip(rig) * voxel).max(0.03);
        ease(&mut self.walk, (speed / (0.5 * slow)).min(1.0), 8.0);
        let gait = motors::gait_for(rig.plan, speed, leg);
        self.phase = (self.phase + speed * dt / (gait.cycle_for(rig.plan) * leg).max(0.05)).fract();
        let mut p = motors::posture(rig, self.level, !self.kind.fowl(), leg);
        motors::gait(rig, &mut p, gait, self.phase, self.walk, leg);
        // A bird dips and comes up between pecks.
        let feed = if self.kind.fowl() { self.feed * smoothstep(-0.2, 0.5, (self.t * 3.1).sin() + 0.4 * (self.t * 0.9).sin()) } else { self.feed };
        motors::graze(rig, &mut p, feed, self.t);
        motors::look(rig, &mut p, self.look.0, self.look.1);
        motors::ears(rig, &mut p, 0.0, if gaze.is_some() { 0.8 } else { 0.2 });
        if self.wag > 0.02 {
            for (i, b) in rig.bones.iter().enumerate() {
                if b.role == crate::anim::Role::Tail {
                    p.bones[i].y += (self.t * 15.0).sin() * 0.55 * self.wag;
                }
            }
        }
        if self.kind.fowl() {
            motors::fold_wings(rig, &mut p);
            // The head goes forward in jerks as it walks.
            if rig.plan != Some(Plan::Biped) {
                motors::look(rig, &mut p, 0.0, 0.12 * (self.phase * std::f32::consts::TAU * 2.0).sin() * self.walk);
            }
        }
        motors::breathe(&mut p, self.t, 3.0, leg);
        self.prev = std::mem::replace(&mut self.pose, p);
        self.shown = (self.shown + dt * 2.0).min(1.0);
    }
}
