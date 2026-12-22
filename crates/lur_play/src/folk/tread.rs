//! One body on foot in a town, a person or a dog: where it stands, and a
//! step toward where it wants to go, round what is in the way.

use crate::physics::{drawn_ground_lift, hits_hard};
use crate::world::ground::voxel_ground;
use crate::world::matlib::{self, flag};
use crate::world::store::Store;
use glam::{Vec2, Vec3};

#[derive(Clone, Debug, Default)]
pub struct Tread {
    pub pos: Vec3,
    pub prev: Vec3,
    pub yaw: f32,
    pub prev_yaw: f32,
    pub vel: Vec2,
    /// How far the drawn ground is off the voxels' tops here.
    pub lift: f32,
    /// Which way round it last went, so it does not dither before a wall.
    side: f32,
    /// Seconds it has wanted to move and has not.
    pub stuck: f32,
}

pub fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

pub fn yaw_to(d: Vec2) -> f32 {
    crate::util::yaw_of(Vec3::new(d.x, 0.0, d.y))
}

/// The highest step up taken in one: a stair, a kerb or a doorstep, and not
/// a chair.
const UP: f32 = 0.42;
/// And the deepest down.
const DOWN: f32 = 0.95;

/// The ground to stand on at `p`, for feet near height `y`: dry, and a step
/// up or down at most.
pub fn footing(store: &Store, p: Vec2, y: f32, up: f32) -> Option<f32> {
    let (g, m) = voxel_ground(store, p.x, p.y, y + up + 0.3)?;
    (g - y <= up && y - g <= DOWN && !matlib::has(m, flag::WATER)).then_some(g)
}

/// Whether a person can stand at `p`.
pub fn clear(store: &Store, p: Vec2, y: f32) -> bool {
    footing(store, p, y, UP).is_some_and(|g| !hits_hard(store, Vec3::new(p.x, g.max(y) + 0.45, p.y), 0.18, 1.0))
}

impl Tread {
    pub fn at(pos: Vec3, yaw: f32) -> Tread {
        Tread { pos, prev: pos, yaw, prev_yaw: yaw, side: 1.0, ..Default::default() }
    }

    pub fn begin(&mut self) {
        self.prev = self.pos;
        self.prev_yaw = self.yaw;
    }

    /// Turn toward facing `d`, at `rate` a second.
    pub fn face(&mut self, d: Vec2, rate: f32, dt: f32) {
        if d.length_squared() > 1e-4 {
            self.yaw = crate::util::turn_toward(self.yaw, yaw_to(d), (rate * dt).min(1.0));
        }
    }

    /// One step at up to `want` m/s. `free` is at a door or a seat, where the
    /// body goes through what the walls and the chair would stop. Returns
    /// whether it moved as it wanted.
    #[allow(clippy::too_many_arguments)] // the body's size and the world's
    pub fn step(&mut self, store: &Store, want: Vec2, half_w: f32, height: f32, free: bool, smooth: bool, dt: f32) -> bool {
        self.vel += (want - self.vel) * (dt * 7.0).min(1.0);
        let speed = self.vel.length();
        let mut moved = true;
        if speed > 0.03 {
            let dir = self.vel / speed;
            moved = false;
            let turns = if free { &[0.0][..] } else { &[0.0, 0.5, -0.5, 1.0, -1.0, 1.7, -1.7][..] };
            for &a in turns {
                let d = Vec2::from_angle(a * self.side).rotate(dir);
                let ahead = flat(self.pos) + d * (speed * dt + half_w * 0.6);
                if !free {
                    let Some(g) = footing(store, ahead, self.pos.y, UP) else { continue };
                    if hits_hard(store, Vec3::new(ahead.x, g.max(self.pos.y) + 0.45_f32.min(height * 0.5), ahead.y), half_w * 0.8, height * 0.6) {
                        continue;
                    }
                }
                let v = d * speed * if a == 0.0 { 1.0 } else { 0.8 };
                self.pos += Vec3::new(v.x, 0.0, v.y) * dt;
                if a != 0.0 {
                    self.vel = v;
                    self.side = if a < 0.0 { -self.side } else { self.side };
                }
                moved = true;
                break;
            }
            if !moved {
                self.vel *= 0.5;
            }
        }
        let wants = want.length();
        let went = flat(self.pos - self.prev).length() / dt;
        self.stuck = if wants > 0.2 && went < wants * 0.3 { self.stuck + dt } else { (self.stuck - dt * 2.0).max(0.0) };
        if let Some(g) = footing(store, flat(self.pos), self.pos.y, if free { 0.3 } else { UP }) {
            self.pos.y += (g - self.pos.y) * (dt * 11.0).min(1.0);
            if smooth && !free {
                let l = drawn_ground_lift(store, Vec3::new(self.pos.x, g, self.pos.z));
                self.lift += (l - self.lift) * (dt * 11.0).min(1.0);
            }
        }
        moved
    }
}
