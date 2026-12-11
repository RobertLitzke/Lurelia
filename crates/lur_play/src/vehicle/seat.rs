//! A bot at the wheel of a kart: one of the shooter's robot builds
//! (`brain::avatar`), sat in the seat with its hands on the wheel and its
//! feet on the pedals, posed on its own rig.
//!
//! The pose is worked out from where the seat, wheel and pedals are on the
//! kart (`SEAT`, `WHEEL`, `PEDALS`, in the kart's body frame before it is
//! drawn bigger) and the build's own bones: the pelvis goes on the seat,
//! leaning back, and each arm and leg is a two-bone chain bent to reach its
//! hand or foot (`reach`). So a build with longer arms or a walker's knees
//! sits in the same seat without a pose of its own. The hands follow the
//! wheel round as it turns, and the head looks a little into the turn.

use crate::anim::{push_parts_at, Pose, Rig};
use crate::brain::avatar::Body;
use crate::models::{Instance, Model};
use glam::{EulerRot, Quat, Vec3};

/// Where the pelvis joint sits on a kart, its body frame (metres, before
/// `draw::KART_SIZE`): over the bucket seat, a little forward of its back.
pub const SEAT: Vec3 = Vec3::new(0.0, 0.11, 0.24);
/// How far the driver leans back in the seat, radians.
const RECLINE: f32 = 0.22;
/// The steering wheel's centre on a kart, and its tilt back from upright.
/// The column runs up to it from the cowl (draw.rs).
pub const WHEEL: Vec3 = Vec3::new(0.0, 0.36, -0.11);
pub const WHEEL_TILT: f32 = 0.75;
/// The wheel rim's radius, metres, and where on it the hands hold, radians
/// either side of the top.
pub const RIM: f32 = 0.11;
pub const GRIP: f32 = 1.0;
/// The pedals, either side of the middle.
const PEDALS: Vec3 = Vec3::new(0.11, -0.05, -0.5);
/// How far the neck and head are drawn down toward the pelvis (`Pose::tuck`):
/// the robots' necks are long, made to show over a gun held at the chest,
/// and over a steering wheel they read as stretched.
const NECK_TUCK: f32 = 0.06;
const HEAD_TUCK: f32 = 0.14;
/// How far the head turns into the bend at full lock, radians.
const LOOK: f32 = 0.4;
/// How far the steering wheel turns for each radian of the road wheels
/// (draw.rs): a kart's full lock is a little over a quarter turn.
pub const WHEEL_TURNS: f32 = 2.5;
/// The most the hands follow the wheel round, radians.
const HANDS_TURN: f32 = 1.3;

/// A seated driver: the build's two rigs (the uniform and the rest), the
/// sizes to place them by, and the bones the pose bends.
#[derive(Clone, Debug)]
pub struct Rider {
    base: Rig,
    paint: Rig,
    voxel: f32,
    pivot: Vec3,
    /// The uniform's tint: the kart's colour.
    plate: [f32; 4],
    bones: Bones,
}

/// Indices of the bones the seat poses, by name; None where the build
/// hasn't got one.
#[derive(Clone, Copy, Debug, Default)]
struct Bones {
    pelvis: usize,
    neck: Option<usize>,
    head: Option<usize>,
    /// Upper, lower and end bone of each limb: arm, forearm, hand; thigh,
    /// shin, foot. Left then right.
    arms: [Option<[usize; 3]>; 2],
    legs: [Option<[usize; 3]>; 2],
}

impl Bones {
    fn of(rig: &Rig) -> Bones {
        let find = |n: &str| rig.bones.iter().position(|b| b.name == n);
        let chain = |a: &str, b: &str, c: &str| Some([find(a)?, find(b)?, find(c)?]);
        Bones {
            pelvis: find("pelvis").unwrap_or(0),
            neck: find("neck"),
            head: find("head"),
            arms: [chain("arm_l", "fore_l", "hand_l"), chain("arm_r", "fore_r", "hand_r")],
            legs: [chain("thigh_l", "shin_l", "foot_l"), chain("thigh_r", "shin_r", "foot_r")],
        }
    }
}

impl Rider {
    /// Build `body` driving, its uniform in `colour` (linear RGB, as the
    /// HUD's kart colours are).
    pub fn new(body: &Body, colour: [f32; 4]) -> Rider {
        Rider {
            bones: Bones::of(&body.rig),
            base: body.base.clone(),
            paint: body.paint.clone(),
            voxel: body.voxel,
            pivot: body.pivot,
            // The colour's alpha would read as the tint's white flash (scene.wgsl
            // `tint.w`) and paint the uniform white, as a HUD colour carries 1.
            plate: crate::brain::avatar::plate([colour[0], colour[1], colour[2], 0.0]),
        }
    }

    /// Where a bone's joint is on the build at rest, metres from the pelvis
    /// joint.
    fn joint(&self, i: usize) -> Vec3 {
        let rig = &self.base;
        (rig.bones[i].joint - rig.bones[self.bones.pelvis].joint) * self.voxel
    }

    /// The pose sat in the kart with the steering wheel turned `wheel`
    /// radians, as draw.rs turns it.
    pub fn pose(&self, wheel: f32) -> Pose {
        let rig = &self.base;
        let n = rig.bones.len();
        let mut q = vec![Quat::IDENTITY; n];
        // Leaning back: the whole body turns about the pelvis.
        let lean = Quat::from_rotation_x(RECLINE);
        q[self.bones.pelvis] = lean;
        // The head kept level and looking a little into the turn.
        if let Some(nk) = self.bones.neck {
            q[nk] = Quat::from_rotation_x(-RECLINE * 0.7);
        }
        if let Some(h) = self.bones.head {
            q[h] = Quat::from_rotation_y(-wheel / WHEEL_TURNS * LOOK);
        }
        // Points on the kart, in the pelvis's own frame.
        let local = |p: Vec3| lean.inverse() * (p - SEAT);
        // The wheel's grips, turned with it.
        let wq = Quat::from_rotation_x(WHEEL_TILT) * Quat::from_rotation_z(wheel.clamp(-HANDS_TURN, HANDS_TURN));
        for (k, side) in [(0usize, -1.0f32), (1, 1.0)] {
            if let Some([a, b, c]) = self.bones.arms[k] {
                let ang = std::f32::consts::FRAC_PI_2 - side * GRIP;
                let grip = WHEEL + wq * Vec3::new(RIM * ang.cos(), RIM * ang.sin(), 0.0);
                // The wrist a hand's breadth short of the rim, back toward
                // the driver.
                let grip = grip + Vec3::new(side * 0.02, -0.02, 0.05);
                // Elbows out to the side and a little down and forward:
                // with any backward lean in it, a bent arm tucked its elbow
                // in behind the hip.
                let pole = Vec3::new(side, -0.35, -0.25);
                self.reach(&mut q, [a, b, c], local(grip), lean.inverse() * pole, None);
            }
            if let Some([a, b, c]) = self.bones.legs[k] {
                let foot = Vec3::new(side * PEDALS.x, PEDALS.y, PEDALS.z);
                // The knees go the way they bend at rest: up, for a leg
                // whose knee is in front of the line from hip to foot.
                let pole = self.knee_side(a, b, c);
                self.reach(&mut q, [a, b, c], local(foot), pole, Some(Quat::from_rotation_x(0.9)));
            }
        }
        let mut pose = Pose::rest(n);
        pose.tuck = vec![0.0; n];
        if let Some(nk) = self.bones.neck {
            pose.tuck[nk] = NECK_TUCK;
        }
        if let Some(h) = self.bones.head {
            pose.tuck[h] = HEAD_TUCK;
        }
        for (i, r) in q.iter().enumerate() {
            let (y, x, z) = r.to_euler(EulerRot::YXZ);
            pose.bones[i] = Vec3::new(x, y, z);
        }
        pose
    }

    /// Which way a leg's knee bends, as a pole for `reach` in the pelvis's
    /// frame: up and forward for a knee ahead of the line from hip to foot
    /// at rest (a person's, and the walker's), down and back for one behind.
    fn knee_side(&self, a: usize, b: usize, c: usize) -> Vec3 {
        let (h, k, f) = (self.joint(a), self.joint(b), self.joint(c));
        let line = (f - h).normalize_or(Vec3::NEG_Y);
        let off = (k - h) - line * (k - h).dot(line);
        if off.z <= 0.0 {
            Vec3::new(0.0, 1.0, -0.3)
        } else {
            Vec3::new(0.0, -1.0, 0.3)
        }
    }

    /// Bend the chain `[a, b, c]` (upper bone, lower bone, end) so `c`'s
    /// joint reaches `target`, bending toward `pole`; both in the frame of
    /// `a`'s parent, which the chain's parents leave unturned (the pelvis
    /// is the frame here, and the spine stays straight). `end` turns the end
    /// bone to that orientation in the same frame (a foot flat on a pedal);
    /// None keeps it in line with the lower bone.
    fn reach(&self, q: &mut [Quat], [a, b, c]: [usize; 3], target: Vec3, pole: Vec3, end: Option<Quat>) {
        let rig = &self.base;
        let parent = rig.bones[a].parent.unwrap_or(self.bones.pelvis);
        // The parent's turn from the pelvis frame (the neck and spine are
        // straight, so only for an arm on a turned chest would this matter).
        let up = self.frame_of(q, parent);
        let start = self.joint(a);
        let start = self.position_of(q, a, start);
        let (l1, l2) = ((self.joint(b) - self.joint(a)).length(), (self.joint(c) - self.joint(b)).length());
        let d = target - start;
        let dist = d.length().clamp((l1 - l2).abs() + 1e-3, (l1 + l2) * 0.999);
        let dir = d.normalize_or(Vec3::NEG_Y);
        let side = (pole - dir * pole.dot(dir)).normalize_or(Vec3::Y);
        let along = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
        let h = (l1 * l1 - along * along).max(0.0).sqrt();
        let knee = start + dir * along + side * h;
        let end_at = start + dir * dist;
        // Upper bone: from its rest direction to the knee, in its parent's
        // frame.
        let rest_a = (self.joint(b) - self.joint(a)).normalize_or(Vec3::NEG_Y);
        let want_a = up.inverse() * (knee - start).normalize_or(Vec3::NEG_Y);
        let qa = Quat::from_rotation_arc(rest_a, want_a);
        q[a] = qa;
        // Lower bone, in the upper's frame.
        let rest_b = (self.joint(c) - self.joint(b)).normalize_or(Vec3::NEG_Y);
        let want_b = (up * qa).inverse() * (end_at - knee).normalize_or(Vec3::NEG_Y);
        let qb = Quat::from_rotation_arc(rest_b, want_b);
        q[b] = qb;
        q[c] = match end {
            Some(e) => (up * qa * qb).inverse() * e,
            None => Quat::IDENTITY,
        };
    }

    /// A bone's orientation in the pelvis's frame, from the turns so far
    /// down its parents (the pelvis's own lean left out).
    fn frame_of(&self, q: &[Quat], i: usize) -> Quat {
        let rig = &self.base;
        let mut chain = Vec::new();
        let mut at = Some(i);
        while let Some(k) = at {
            if k == self.bones.pelvis {
                break;
            }
            chain.push(k);
            at = rig.bones[k].parent;
        }
        chain.iter().rev().fold(Quat::IDENTITY, |acc, &k| acc * q[k])
    }

    /// A bone's joint in the pelvis's frame with its parents turned.
    fn position_of(&self, q: &[Quat], i: usize, rest: Vec3) -> Vec3 {
        let rig = &self.base;
        let Some(p) = rig.bones[i].parent.filter(|&p| p != self.bones.pelvis) else { return rest };
        let pp = self.position_of(q, p, self.joint(p));
        pp + self.frame_of(q, p) * (rest - self.joint(p))
    }

    /// The driver's instances, sat in a kart at `pos` turned `rot` (the
    /// drawn body's pose), the wheel turned `wheel`. `shells` is where the
    /// avatar's models start. `shadow` as draw.rs `put` takes it.
    #[allow(clippy::too_many_arguments)]
    pub fn instances(&self, wheel: f32, pos: Vec3, rot: Quat, shells: usize, models: &[Model], shadow: f32, out: &mut Vec<(usize, Instance)>) {
        let pose = self.pose(wheel);
        // The model is placed by its pivot: put the pelvis joint on the seat.
        let pelvis = self.base.bones[self.bones.pelvis].joint;
        let at = SEAT - (pelvis - self.pivot) * self.voxel;
        let from = out.len();
        let mut fk = Vec::new();
        push_parts_at(&self.base, shells, &pose, models, self.voxel, 1.0, 1.0, self.pivot, at, 0.0, [1.0, 1.0, 1.0, 0.0], [0.0; 3], &mut fk, out);
        push_parts_at(&self.paint, shells, &pose, models, self.voxel, 1.0, 1.0, self.pivot, at, 0.0, self.plate, [0.0; 3], &mut fk, out);
        for (_, inst) in &mut out[from..] {
            let p = pos + rot * Vec3::new(inst.pos_yaw[0], inst.pos_yaw[1], inst.pos_yaw[2]);
            inst.pos_yaw = [p.x, p.y, p.z, 0.0];
            let r = rot * Quat::from_xyzw(inst.rot[0], inst.rot[1], inst.rot[2], inst.rot[3]);
            inst.rot = [r.x, r.y, r.z, r.w];
            // The parent's turn, which a smooth part's seam follows.
            let pq = Quat::from_xyzw(inst.glow[1], inst.glow[2], inst.glow[3], (1.0 - inst.glow[1] * inst.glow[1] - inst.glow[2] * inst.glow[2] - inst.glow[3] * inst.glow[3]).max(0.0).sqrt());
            let pq = rot * pq;
            let pq = if pq.w < 0.0 { -pq } else { pq };
            inst.glow = [inst.glow[0], pq.x, pq.y, pq.z];
            inst.shift[3] = shadow;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::forward;

    fn bodies() -> crate::brain::avatar::Avatar {
        let (lib, _) = crate::library::Library::load(&crate::library::data_root());
        crate::brain::avatar::build(Some(&lib), &mut crate::models::palette())
    }

    /// Every bot build sat in the kart has its hands on the wheel and its
    /// feet near the pedals, knees above its hips' line rather than through
    /// the floor.
    #[test]
    fn every_build_reaches_the_wheel_and_pedals() {
        let av = bodies();
        assert!(av.bots >= 3, "{} bot builds", av.bots);
        for k in 0..av.bots {
            let body = av.body(k);
            let r = Rider::new(body, [1.0, 0.0, 0.0, 1.0]);
            for wheel in [0.0f32, 1.2, -1.2] {
                let pose = r.pose(wheel);
                let mut fk = Vec::new();
                forward(&r.base, &pose, r.voxel, r.base.bones[r.bones.pelvis].joint, &mut fk);
                let wq = Quat::from_rotation_x(WHEEL_TILT) * Quat::from_rotation_z(wheel);
                for (i, side) in [(0usize, -1.0f32), (1, 1.0)] {
                    let [_, _, hand] = r.bones.arms[i].expect("arms");
                    let ang = std::f32::consts::FRAC_PI_2 - side * GRIP;
                    let grip = WHEEL + wq * Vec3::new(RIM * ang.cos(), RIM * ang.sin(), 0.0);
                    let at = SEAT + fk[hand].0;
                    assert!(at.distance(grip) < 0.14, "build {k} wheel {wheel}: hand {i} at {at} for grip {grip}");
                    let [thigh, shin, foot] = r.bones.legs[i].expect("legs");
                    let f = SEAT + fk[foot].0;
                    assert!(f.distance(Vec3::new(side * PEDALS.x, PEDALS.y, PEDALS.z)) < 0.2, "build {k}: foot {i} at {f}");
                    let knee = SEAT + fk[shin].0;
                    let hip = SEAT + fk[thigh].0;
                    assert!(knee.y > hip.y - 0.05, "build {k}: knee {knee} under hip {hip}");
                }
            }
        }
    }
}
