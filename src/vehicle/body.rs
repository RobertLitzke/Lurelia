//! The rigid body: integration, and the chassis kept out of solid voxels.
//!
//! The chassis is a handful of spheres (`Spec::collide`). Each one that is
//! inside rock is pushed out along the way out, and an impulse at the
//! contact takes away the speed into the rock, with friction along it. The
//! impulse acts at the contact, not the centre, so a clipped corner turns the
//! car instead of stopping it dead. A kart is the exception (`Glance`): what it
//! meets slides it along and never spins it.

use crate::world::store::{Cell, VoxelRead};
use glam::{Quat, Vec3};

/// Position, orientation and their rates. `rot` takes the body frame to
/// the world; `ang` is the angular velocity in the world frame.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    pub ang: Vec3,
    pub mass: f32,
    /// Diagonal inertia in the body frame.
    pub inertia: Vec3,
}

/// How a kart meets the world (`Body::collide`).
#[derive(Clone, Copy)]
pub struct Glance {
    /// The ground's up.
    pub up: Vec3,
    /// How far under the centre of mass its tyres' bottoms are, metres.
    pub foot: f32,
    /// What stands no higher than this over them is ground for the wheels
    /// to roll up, not a wall.
    pub step: f32,
}

/// How fast a wall turns a kart's nose along it: this many rad/s for each
/// radian between them, up to `TURN_MOST`, and how much of the way there each
/// contact takes the yaw rate.
const TURN: f32 = 6.0;
const TURN_MOST: f32 = 2.5;
const TURN_SHARE: f32 = 0.3;
/// Slower than this along a wall, m/s, the kart's nose is left alone.
const TURN_SPEED: f32 = 2.0;
/// What a kart clips nearly head on (a tooth in a wall, a post, a trunk) it
/// is moved aside from, if the part of it that hit would be clear `CLIP_AHEAD`
/// further on within `CLIP_ASIDE` metres sideways: `CLIP_STEP` metres of it a
/// substep, keeping `CLIP_KEEP` of its speed. Head on is this much of its
/// speed straight into it; short of that it slides.
const CLIP_HEAD_ON: f32 = 0.5;
const CLIP_AHEAD: f32 = 1.0;
const CLIP_ASIDE: [f32; 4] = [0.15, 0.3, 0.45, 0.6];
const CLIP_STEP: f32 = 0.12;
const CLIP_KEEP: f32 = 0.985;
/// A wall's friction on a kart.
const GLANCE_RUB: f32 = 0.08;

impl Body {
    /// The inverse inertia applied to a world-frame vector.
    pub fn inv_i(&self, v: Vec3) -> Vec3 {
        let b = self.rot.inverse() * v;
        self.rot * (b / self.inertia)
    }

    /// Velocity of the body point at world position `p`.
    pub fn point_vel(&self, p: Vec3) -> Vec3 {
        self.vel + self.ang.cross(p - self.pos)
    }

    /// Semi-implicit Euler over `h` with force `f` and torque `t` (world).
    pub fn integrate(&mut self, f: Vec3, t: Vec3, h: f32) {
        self.vel += f / self.mass * h;
        // Torque in the body frame, with the gyroscopic term.
        let tb = self.rot.inverse() * t;
        let wb = self.rot.inverse() * self.ang;
        let iw = wb * self.inertia;
        let wb = wb + (tb - wb.cross(iw)) / self.inertia * h;
        self.ang = self.rot * wb;
        // A runaway spin is a bug somewhere, not a car: cap it.
        self.ang = self.ang.clamp_length_max(25.0);
        self.vel = self.vel.clamp_length_max(80.0);
        self.pos += self.vel * h;
        let w = self.ang;
        let dq = Quat::from_xyzw(w.x, w.y, w.z, 0.0) * self.rot;
        self.rot = Quat::from_xyzw(self.rot.x + 0.5 * h * dq.x, self.rot.y + 0.5 * h * dq.y, self.rot.z + 0.5 * h * dq.z, self.rot.w + 0.5 * h * dq.w).normalize();
    }

    /// An impulse `j` at world point `p`.
    pub fn impulse(&mut self, p: Vec3, j: Vec3) {
        self.vel += j / self.mass;
        self.ang += self.inv_i((p - self.pos).cross(j));
    }

    /// Push the chassis spheres out of solid voxels. Returns the hardest
    /// speed into the rock among them, m/s (0 for none). `glance` (the
    /// kart) meets a wall as a barrier it glances along: pushed only across
    /// the ground and through the centre of mass, so a wall never lifts,
    /// rolls or spins it, with no bounce and little friction, and its nose
    /// is turned along the wall. A low edge is no wall at all. Anything
    /// flatter is floor, pushing straight up: never a slant between the two,
    /// which turns speed into a kerb into speed upward. `walls` meets walls
    /// only: the kart's tyres, which leave the floor to the wheels.
    pub fn collide(&mut self, store: &impl VoxelRead, spheres: &[[f32; 4]], slopes: bool, glance: Option<Glance>, walls: bool) -> f32 {
        let mut hardest = 0.0f32;
        for s in spheres {
            let c = self.pos + self.rot * Vec3::new(s[0], s[1], s[2]);
            // The height, at this sphere, of the tallest thing the wheels
            // roll up: on the plane of the tyres' bottoms, so it tilts as
            // the kart does on a bank.
            let low = glance.map(|g| {
                let body_up = self.rot * Vec3::Y;
                let d = c - self.pos;
                let down = d - body_up * d.dot(body_up) - body_up * g.foot;
                self.pos.y + down.y + g.step
            });
            let Some((n, pen)) = push_out(store, c, s[3], slopes, low) else { continue };
            let p = c - n * s[3];
            let (mut n, mut pen) = (n, pen);
            if let Some(Glance { up, .. }) = glance {
                if n.dot(up) < 0.7 {
                    let flat = (n - up * n.dot(up)).normalize_or(n);
                    pen *= flat.dot(n).max(0.0);
                    n = flat;
                    self.pos += n * pen * 0.8;
                    let clear = |q: Vec3| push_out(store, q, s[3], slopes, low).is_none_or(|(m, _)| m.dot(up) >= 0.7);
                    if !self.step_aside(c, n, up, clear) {
                        hardest = hardest.max(self.slide_along(n, up));
                    }
                    continue;
                } else if walls {
                    continue;
                } else {
                    pen *= n.dot(up);
                    n = up;
                }
            }
            self.pos += n * pen * 0.8;
            let r = p - self.pos;
            let v = self.point_vel(p);
            let vn = v.dot(n);
            if vn >= 0.0 {
                continue;
            }
            hardest = hardest.max(-vn);
            let k = 1.0 / self.mass + n.dot(self.inv_i(r.cross(n)).cross(r));
            let e = if -vn > 3.0 && glance.is_none() { 0.15 } else { 0.0 };
            let jn = -(1.0 + e) * vn / k;
            self.impulse(p, n * jn);
            // Friction along the rock.
            let v = self.point_vel(p);
            let vt = v - n * v.dot(n);
            let len = vt.length();
            if len > 1e-4 {
                let t = vt / len;
                let kt = 1.0 / self.mass + t.dot(self.inv_i(r.cross(t)).cross(r));
                let jt = (len / kt).min(0.45 * jn);
                self.impulse(p, -t * jt);
            }
        }
        hardest
    }

    /// A kart whose sphere at `c` has run nearly head on into something, its
    /// way out `n`: moved aside from it if that gets past (`CLIP_ASIDE`),
    /// `clear` being whether the sphere would be clear at a point. Returns
    /// whether it was.
    fn step_aside(&mut self, c: Vec3, n: Vec3, up: Vec3, clear: impl Fn(Vec3) -> bool) -> bool {
        let along = self.vel - up * self.vel.dot(up);
        let v = along.length();
        if v < TURN_SPEED || -along.dot(n) < CLIP_HEAD_ON * v {
            return false;
        }
        let way = along / v;
        let right = way.cross(up);
        // Away from the side of the kart that hit.
        let aside = if (c - self.pos).dot(right) > 0.0 { -right } else { right };
        let Some(d) = CLIP_ASIDE.into_iter().find(|&d| clear(c + aside * d + way * CLIP_AHEAD)) else { return false };
        self.pos += aside * d.min(CLIP_STEP);
        self.vel *= CLIP_KEEP;
        self.ang -= up * self.ang.dot(up) * TURN_SHARE;
        true
    }

    /// A kart against a wall whose way out, across the ground, is `n`: its
    /// speed into the wall is taken off it as a whole, and its nose turned
    /// the nearer way along the wall. Returns the speed into it, m/s.
    fn slide_along(&mut self, n: Vec3, up: Vec3) -> f32 {
        let vn = self.vel.dot(n);
        if vn >= 0.0 {
            return 0.0;
        }
        self.vel -= n * vn;
        let along = self.vel - up * self.vel.dot(up);
        let v = along.length();
        if v > 1e-4 {
            self.vel -= along / v * (-vn * GLANCE_RUB).min(v);
        }
        let mut turn = 0.0;
        let fwd = self.rot * Vec3::NEG_Z;
        if v > TURN_SPEED && fwd.dot(n) < 0.0 {
            let way = along / v;
            let way = if way.dot(fwd) < 0.0 { -way } else { way };
            let off = fwd.cross(way).dot(up).atan2(fwd.dot(way));
            turn = (off * TURN).clamp(-TURN_MOST, TURN_MOST);
        }
        let yaw = self.ang.dot(up);
        self.ang += up * (turn - yaw) * TURN_SHARE;
        -vn
    }
}

/// The way out of solid voxels for a sphere at `c` of radius `r`, and how
/// deep it is in: the push from every voxel it overlaps, summed, so a sphere
/// on a flat floor of many voxels is pushed straight up. With `slopes`, the
/// ground is the drawn slope the wheels roll on: the open tops of the voxel
/// steps under it, which stand up to a voxel proud of it, are not met. Nor is
/// an open voxel top at or under `low`.
pub fn push_out(store: &impl VoxelRead, c: Vec3, r: f32, slopes: bool, low: Option<f32>) -> Option<(Vec3, f32)> {
    let lo = ((c - Vec3::splat(r)) * 4.0).floor();
    let hi = ((c + Vec3::splat(r)) * 4.0).floor();
    let mut sum = Vec3::ZERO;
    let mut deepest = 0.0f32;
    for y in lo.y as i32..=hi.y as i32 {
        for z in lo.z as i32..=hi.z as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                if !matches!(store.cell(x, y, z), Cell::Solid | Cell::Water) {
                    continue;
                }
                let bmin = Vec3::new(x as f32, y as f32, z as f32) * 0.25;
                let q = c.clamp(bmin, bmin + Vec3::splat(0.25));
                let d = c - q;
                let dist = d.length();
                if dist >= r {
                    continue;
                }
                // The centre inside the voxel: out through the top, which is
                // nearly always the way out of ground.
                // A kart's is out through the side unless it is low enough to
                // roll up: pushed up, it would climb a wall.
                let inside = match low {
                    Some(l) if bmin.y + 0.25 > l => {
                        let away = c - (bmin + Vec3::splat(0.125));
                        Vec3::new(away.x, 0.0, away.z).normalize_or(Vec3::X)
                    }
                    _ => Vec3::Y,
                };
                let mut n = if dist > 1e-4 { d / dist } else { inside };
                // An open voxel top below the centre is a step in the ground,
                // which the drawn slope smooths over: ride up it rather than
                // meet its edge as a wall, which kicks the car over.
                let top = bmin.y + 0.25;
                let open = !matches!(store.cell(x, y + 1, z), Cell::Solid | Cell::Water);
                if open && low.is_some_and(|l| top <= l) {
                    continue;
                }
                if c.y >= top && open {
                    if slopes {
                        continue;
                    }
                    n = Vec3::Y;
                }
                let pen = r - dist;
                sum += n * pen;
                deepest = deepest.max(pen);
            }
        }
    }
    if slopes {
        // The drawn ground under the sphere, met as a floor.
        if let Some((h, _)) = super::wheel::height_under(store, c.x, c.z, c.y + 0.25, r + 0.75, true, false, low.is_some()) {
            let pen = h - (c.y - r);
            // For a kart, nothing taller than it rolls up is a floor.
            if pen > 0.0 && low.is_none_or(|l| h <= l + 0.05) {
                sum += Vec3::Y * pen;
                deepest = deepest.max(pen);
            }
        }
    }
    if deepest <= 0.0 {
        return None;
    }
    Some((sum.normalize_or(Vec3::Y), deepest))
}
