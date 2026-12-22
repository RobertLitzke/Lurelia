//! Serpents: a body posed along a path through the world.
//!
//! A snake's rig is one chain of bones, the head at the root and the tail tip
//! at the far end. Nothing swings: the motion is the path. The mover leads the
//! head and the head leaves a track (`Track`); every point behind it lies on
//! that track at its own distance, so the body goes exactly where the head
//! went. The curves of a crawl stand still on the ground while the body slides
//! through them, a coil is a track that winds inward, and a snake over a rock,
//! up a trunk or along a branch is the same code with the head led somewhere
//! else. What is not in the track is laid over it: loops that cross are
//! stacked (`stack`) and the neck is raised (`raise`).
//!
//! `Spine` is the older, simpler follower, where each point is dragged by the
//! one ahead: the octopus's arms and the trailing limbs of `trail.rs`.

use super::{Pose, Rig};
use glam::{EulerRot, Quat, Vec3};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

/// The bones of a serpent rig in order, head first, with the distance between
/// each pair of joints in model voxels.
#[derive(Clone, Debug)]
pub struct Chain {
    pub bones: Vec<usize>,
    /// `d[i]`: joint `i` to joint `i + 1`, in model voxels.
    pub d: Vec<f32>,
}

/// The chain of a rig whose bones form one line from the root.
pub fn chain(rig: &Rig) -> Chain {
    let mut bones = vec![0usize];
    while let Some(next) = rig.bones.iter().position(|b| b.parent == Some(*bones.last().unwrap())) {
        bones.push(next);
        if bones.len() > rig.bones.len() {
            break;
        }
    }
    let d = bones.windows(2).map(|w| (rig.bones[w[1]].joint - rig.bones[w[0]].joint).length()).collect();
    Chain { bones, d }
}

impl Chain {
    pub fn n(&self) -> usize {
        self.bones.len()
    }

    /// Metres from joint `i` to joint `i + 1` at this voxel size.
    pub fn seg(&self, i: usize, vox: f32) -> f32 {
        self.d.get(i).copied().unwrap_or(0.0) * vox
    }

    /// Nose to tail, metres.
    pub fn length(&self, vox: f32) -> f32 {
        self.d.iter().sum::<f32>() * vox
    }
}

/// The path a serpent's body lies along: one world point per bone, head first.
#[derive(Clone, Debug)]
pub struct Spine {
    pub pts: Vec<Vec3>,
    /// Phase of the travelling wave, in cycles; the mover advances it by the
    /// distance travelled so the wave stays tied to the ground.
    pub phase: f32,
}

impl Spine {
    /// Stretched straight out behind a head at `head` facing `yaw` (the model
    /// faces -Z, so the body runs the other way).
    pub fn straight(ch: &Chain, vox: f32, head: Vec3, yaw: f32) -> Self {
        let back = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let mut pts = Vec::with_capacity(ch.n());
        let mut p = head;
        pts.push(p);
        for i in 0..ch.n().saturating_sub(1) {
            p += back * ch.seg(i, vox);
            pts.push(p);
        }
        Self { pts, phase: 0.0 }
    }

    /// Where the head is now.
    pub fn head(&self) -> Vec3 {
        self.pts.first().copied().unwrap_or(Vec3::ZERO)
    }

    /// Lead the head to `head`: every point behind it is pulled up to its own
    /// distance from the one ahead, so the body follows the head's track.
    pub fn lead(&mut self, ch: &Chain, vox: f32, head: Vec3) {
        if self.pts.is_empty() {
            return;
        }
        self.pts[0] = head;
        for i in 1..self.pts.len() {
            let len = ch.seg(i - 1, vox);
            let d = self.pts[i] - self.pts[i - 1];
            let dir = if d.length_squared() < 1e-8 { Vec3::Z } else { d.normalize() };
            self.pts[i] = self.pts[i - 1] + dir * len;
        }
    }

    /// Put every point back at its own distance from the one ahead, without
    /// moving the head. Letting the body down onto the ground, and easing it
    /// toward a shape, both stretch it a little; this takes that back out.
    pub fn tighten(&mut self, ch: &Chain, vox: f32) {
        let head = self.head();
        self.lead(ch, vox, head);
    }

    /// Let the body down onto the ground: each point eases toward the surface
    /// under it plus `lift`. Easing rather than snapping keeps the body from
    /// flicking as it crosses a voxel step.
    pub fn settle(&mut self, ground: &dyn Fn(f32, f32) -> Option<f32>, lift: f32, k: f32) {
        for p in &mut self.pts {
            if let Some(g) = ground(p.x, p.z) {
                p.y += (g + lift - p.y) * k.clamp(0.0, 1.0);
            }
        }
    }

    /// Ease the whole body toward another path (a coil, a branch): used where
    /// the shape is given rather than followed.
    pub fn ease(&mut self, target: &[Vec3], k: f32) {
        let k = k.clamp(0.0, 1.0);
        for (p, t) in self.pts.iter_mut().zip(target) {
            *p = p.lerp(*t, k);
        }
    }
}

/// The pose that lays a chain rig along `pts` (one point per chain bone, head
/// first). Bones outside the chain are left at rest.
#[allow(clippy::too_many_arguments)]
pub fn pose_along(rig: &Rig, ch: &Chain, vox: f32, pivot: Vec3, at: Vec3, yaw: f32, pts: &[Vec3]) -> Pose {
    let mut pose = Pose::rest(rig.bones.len());
    if ch.n() < 2 || pts.len() < ch.n() {
        return pose;
    }
    // Into the creature's own frame: the shader turns the whole body by `yaw`.
    let inv = Quat::from_rotation_y(-yaw);
    let local: Vec<Vec3> = pts.iter().map(|p| inv * (*p - at)).collect();
    // A bone's rest offset to its child runs down +Z (the head is at the
    // front, -Z), so each bone's rotation is the one that turns +Z onto the
    // step from its own point to the next.
    let mut global = Vec::with_capacity(ch.n());
    for i in 0..ch.n() - 1 {
        let d = local[i + 1] - local[i];
        let u = if d.length_squared() < 1e-8 { Vec3::Z } else { d.normalize() };
        global.push(Quat::from_euler(EulerRot::YXZ, u.x.atan2(u.z), -u.y.clamp(-1.0, 1.0).asin(), 0.0));
    }
    // The tail tip carries on as the bone before it.
    global.push(*global.last().unwrap());
    for (k, &b) in ch.bones.iter().enumerate() {
        let q = match k {
            0 => global[0],
            _ => global[k - 1].inverse() * global[k],
        };
        let (y, x, z) = q.to_euler(EulerRot::YXZ);
        pose.bones[b] = Vec3::new(x, y, z);
    }
    // The root is placed so the head lands on the first point.
    let root = rig.bones[ch.bones[0]].joint;
    pose.root = local[0] - (root - pivot) * vox;
    pose
}

/// Lay one limb of a rig along `pts`, writing its bones into `pose`. The
/// chain `ch` hangs off a parent turned by `parent_rot` in the creature's
/// frame, and `pts` holds one point per bone and one more for the tip, in the
/// creature's frame, the first on the limb's own joint. Unlike `pose_along`
/// the limb need not run down +Z at rest: each bone is turned from the way it
/// points in the model onto the way the path runs. An octopus's arms are
/// limbs like this, one per arm.
pub fn pose_limb(rig: &Rig, ch: &Chain, parent_rot: Quat, pts: &[Vec3], pose: &mut Pose) {
    let n = ch.n();
    if n == 0 || pts.len() < n + 1 {
        return;
    }
    // Which way each bone points at rest; the last one carries on as the
    // bone before it, having no joint beyond it to point at.
    let joint = |k: usize| rig.bones[ch.bones[k]].joint;
    let rest: Vec<Vec3> = (0..n)
        .map(|k| {
            let d = if k + 1 < n {
                joint(k + 1) - joint(k)
            } else if n > 1 {
                joint(k) - joint(k - 1)
            } else {
                Vec3::Z
            };
            d.normalize_or(Vec3::Z)
        })
        .collect();
    let mut parent = parent_rot;
    for k in 0..n {
        let d = pts[k + 1] - pts[k];
        let u = if d.length_squared() < 1e-8 { parent * rest[k] } else { d.normalize() };
        let global = Quat::from_rotation_arc(rest[k], u);
        let (y, x, z) = (parent.inverse() * global).to_euler(EulerRot::YXZ);
        if let Some(e) = pose.bones.get_mut(ch.bones[k]) {
            *e = Vec3::new(x, y, z);
        }
        parent = global;
    }
}

/// Take the turn out of a new pose: every angle is moved by whole turns until
/// it is within half a turn of the pose before it. Euler angles come back from
/// a rotation wrapped to +-PI, so a snake whose heading crosses south would
/// otherwise have its head spin a full turn between two steps — which the
/// interpolation between fixed steps would draw.
pub fn continue_from(pose: &mut Pose, prev: &Pose) {
    for (e, p) in pose.bones.iter_mut().zip(&prev.bones) {
        e.x = p.x + crate::util::wrap_angle(e.x - p.x);
        e.y = p.y + crate::util::wrap_angle(e.y - p.y);
        e.z = p.z + crate::util::wrap_angle(e.z - p.z);
    }
}

/// How fast a joint may turn, radians a second. A path can ask for more than
/// a body can give: a snake crawling out of its own coil drags a hairpin down
/// its length, and the joint it is passing would turn half a radian in a
/// thirtieth of a second. Holding every joint to this rate costs a little lag
/// where the path bends hardest, which reads as a body with weight in it.
pub const JOINT_RATE: f32 = 6.0;

/// Hold a new pose to `JOINT_RATE` from the pose before it.
pub fn ease_joints(pose: &mut Pose, prev: &Pose, dt: f32) {
    let max = JOINT_RATE * dt;
    for (e, p) in pose.bones.iter_mut().zip(&prev.bones) {
        *e = *p + (*e - *p).clamp(Vec3::splat(-max), Vec3::splat(max));
    }
}

/// Where a serpent's head has been, newest first: the live head and then a
/// sample every so often behind it.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pts: VecDeque<Vec3>,
}

impl Track {
    /// A track through `path`, head first.
    pub fn along(path: impl IntoIterator<Item = Vec3>) -> Self {
        Self { pts: path.into_iter().collect() }
    }

    pub fn head(&self) -> Vec3 {
        self.pts.front().copied().unwrap_or(Vec3::ZERO)
    }

    /// Move the head. The place it was is kept once it is `step` metres from
    /// the last place kept.
    pub fn lead(&mut self, head: Vec3, step: f32) {
        match (self.pts.front().copied(), self.pts.get(1).copied()) {
            (Some(now), Some(kept)) if now.distance_squared(kept) < step * step => self.pts[0] = head,
            _ => self.pts.push_front(head),
        }
    }

    /// Forget what lies further back than `len` metres along it.
    pub fn trim(&mut self, len: f32) {
        let mut s = 0.0;
        for i in 1..self.pts.len() {
            s += self.pts[i].distance(self.pts[i - 1]);
            if s > len {
                self.pts.truncate(i + 1);
                return;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.pts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pts.is_empty()
    }

    pub fn point_mut(&mut self, i: usize) -> Option<&mut Vec3> {
        self.pts.get_mut(i)
    }

    pub fn shift(&mut self, by: Vec3) {
        self.pts.iter_mut().for_each(|p| *p += by);
    }

    /// The body's joints on the track, head first.
    pub fn body(&self, ch: &Chain, vox: f32, out: &mut Vec<Vec3>) {
        walk(&self.pts, ch, vox, out);
    }
}

/// Points along a line, each its own bone's length from the one before (as
/// the crow flies, since a bone is straight). Past the end of the line the
/// body runs straight on.
fn walk(line: &VecDeque<Vec3>, ch: &Chain, vox: f32, out: &mut Vec<Vec3>) {
    out.clear();
    let Some(&first) = line.front() else {
        out.resize(ch.n(), Vec3::ZERO);
        return;
    };
    out.push(first);
    let (mut from, mut k, mut dir) = (first, 1, Vec3::Z);
    for i in 1..ch.n() {
        let (p, r) = (out[i - 1], ch.seg(i - 1, vox));
        while k < line.len() && line[k].distance_squared(p) < r * r {
            dir = (line[k] - from).try_normalize().unwrap_or(dir);
            from = line[k];
            k += 1;
        }
        let (d, f) = match line.get(k) {
            Some(&to) => (to - from, from - p),
            None => (dir, from - p),
        };
        // Where the line from `from` along `d` leaves the ball of radius `r`
        // round `p`.
        let (a, b, c) = (d.length_squared(), f.dot(d), f.length_squared() - r * r);
        let t = if a > 1e-12 { (-b + (b * b - a * c).max(0.0).sqrt()) / a } else { 0.0 };
        from += d * t;
        out.push(from);
    }
}

/// Lift the body where it lies over itself: `r` is its radius at its
/// thickest. Whatever is nearer the head is on top, which is how a snake that
/// winds inward ends up with its head on the pile. The joints come back at
/// their own distances along the lifted body.
pub fn stack(pts: &mut Vec<Vec3>, ch: &Chain, vox: f32, r: f32) {
    let n = pts.len();
    // The tail is thin and lifts what lies on it less.
    let thick = |j: usize| r * ((n - j) as f32 / (n as f32 * 0.35)).clamp(0.25, 1.0);
    let mut lift = vec![0.0f32; n];
    for i in (0..n.saturating_sub(4)).rev() {
        for j in i + 3..n - 1 {
            let (a, b) = (pts[j], pts[j + 1]);
            let e = Vec3::new(b.x - a.x, 0.0, b.z - a.z);
            let q = Vec3::new(pts[i].x - a.x, 0.0, pts[i].z - a.z);
            let t = (q.dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let reach = r + thick(j);
            let d2 = (q - e * t).length_squared() / (reach * reach);
            if d2 < 1.0 && (pts[i].y - a.y).abs() < 6.0 * r {
                lift[i] = lift[i].max(lift[j] + 1.9 * thick(j) * (1.0 - d2 * d2));
            }
        }
    }
    if lift.iter().all(|l| *l < 1e-4) {
        return;
    }
    // A backbone does not step up onto a loop: it slopes.
    for _ in 0..2 {
        let was = lift.clone();
        for i in 0..n {
            lift[i] = (was[i.saturating_sub(1)] + 2.0 * was[i] + was[(i + 1).min(n - 1)]) * 0.25;
        }
    }
    let line: VecDeque<Vec3> = pts.iter().zip(&lift).map(|(p, l)| *p + Vec3::Y * *l).collect();
    walk(&line, ch, vox, pts);
}

/// How the front of a serpent is held off the ground.
#[derive(Clone, Copy, Debug, Default)]
pub struct Raise {
    /// 0 lying, 1 right up.
    pub up: f32,
    /// Which way the head looks: the heading, as `x = sin`, `z = cos`.
    pub heading: f32,
    /// How far the neck is drawn back in an S, radians either side.
    pub bend: f32,
    /// 0 to 1: thrown forward, the S straightened out.
    pub strike: f32,
    /// How many joints are off the ground.
    pub joints: usize,
}

/// Raise the front of the body: up off the ground, back in an S and level
/// again at the head. The body behind stays where it lies.
pub fn raise(pts: &mut [Vec3], ch: &Chain, vox: f32, w: &Raise) {
    let nb = w.joints.min(pts.len().saturating_sub(2));
    if w.up < 1e-3 || nb < 2 {
        return;
    }
    let lying: Vec<Vec3> = (0..nb).map(|i| (pts[i] - pts[i + 1]).normalize_or(Vec3::Z)).collect();
    for i in (0..nb).rev() {
        let t = (nb - i) as f32 / nb as f32;
        let climb = 1.35 * (PI * (0.12 + 0.88 * t)).sin().max(0.0) * (1.0 - 0.72 * w.strike);
        let side = w.heading + w.bend * (1.0 - w.strike) * (TAU * t).sin();
        let held = Vec3::new(side.sin() * climb.cos(), climb.sin(), side.cos() * climb.cos());
        let k = w.up * (t * 3.0).min(1.0);
        let dir = lying[i].lerp(held, k).try_normalize().unwrap_or(held);
        pts[i] = pts[i + 1] + dir * ch.seg(i, vox);
    }
}

/// The pose that lays a serpent along `pts`, with its head turned toward
/// `look` by `share` of the way (a snake swims its body from side to side
/// and keeps its face to where it is going). The neck joint stays on its
/// point; it is the head that turns on it, by no more than so many radians
/// from the pose before, if there is one.
#[allow(clippy::too_many_arguments)]
pub fn pose_serpent(rig: &Rig, ch: &Chain, vox: f32, pivot: Vec3, at: Vec3, pts: &[Vec3], look: Vec3, share: f32, was_at: Option<(&Pose, f32)>) -> Pose {
    let mut pose = pose_along(rig, ch, vox, pivot, at, 0.0, pts);
    if ch.n() < 2 || pts.len() < ch.n() {
        return pose;
    }
    let turn = |back: Vec3| Quat::from_euler(EulerRot::YXZ, back.x.atan2(back.z), -back.y.clamp(-1.0, 1.0).asin(), 0.0);
    let was = turn((pts[1] - pts[0]).normalize_or(Vec3::Z));
    let want = turn((-look).normalize_or(pts[1] - pts[0]).normalize_or(Vec3::Z));
    // Never further than a neck turns, and not at all toward something behind
    // it, where which way round is nearer would flick from side to side.
    let off = was.angle_between(want).max(1e-3);
    let k = share.min(0.7 / off).min(1.0) * ((PI - off) / 1.2).clamp(0.0, 1.0);
    let mut head = was.slerp(want, k);
    if let Some((prev, most)) = was_at.and_then(|(p, m)| Some((p.bones.get(ch.bones[0])?, m))) {
        let prev = super::bone_rot(*prev);
        head = prev.slerp(head, (most / prev.angle_between(head).max(1e-4)).min(1.0));
    }
    let euler = |q: Quat| {
        let (y, x, z) = q.to_euler(EulerRot::YXZ);
        Vec3::new(x, y, z)
    };
    let (b0, b1) = (ch.bones[0], ch.bones[1]);
    let neck = was * super::bone_rot(pose.bones[b1]);
    pose.bones[b0] = euler(head);
    pose.bones[b1] = euler(head.inverse() * neck);
    let off = (rig.bones[b1].joint - rig.bones[b0].joint) * vox;
    pose.root = pts[1] - at - head * off - (rig.bones[b0].joint - pivot) * vox;
    pose
}

/// A track wound inward from `out` metres to a coil's middle, head first and
/// facing `heading` as it stops: what a snake that has coiled lies on. The
/// mover winds itself up by the same rule (`coil_radius`).
pub fn coiled(len: f32, r: f32, centre: Vec3, heading: f32, side: f32) -> Track {
    let step = r * 0.4;
    let (mut s, mut a) = (0.0f32, heading);
    // Head first: from the inside out, so the walk is backward.
    let mut p = Vec3::ZERO;
    let mut pts = vec![p];
    while s < len {
        let rad = coil_radius(s, r);
        a -= side * step / rad;
        p -= Vec3::new(a.sin(), 0.0, a.cos()) * step;
        pts.push(p);
        s += step;
    }
    let mid = pts
        .iter()
        .take(((TAU * coil_radius(0.0, r)) / step) as usize + 1)
        .fold((Vec3::ZERO, 0.0), |(q, n), p| (q + *p, n + 1.0));
    let to = centre - mid.0 / mid.1;
    Track::along(pts.into_iter().map(|p| p + to))
}

/// The radius of a coil `s` metres of body out from its middle, for a body of
/// radius `r`: each turn lies partly on the one outside it.
pub fn coil_radius(s: f32, r: f32) -> f32 {
    let inner = 1.7 * r;
    // An Archimedean spiral of pitch 1.1 r: the area it sweeps is s * pitch.
    (inner * inner + s * 1.1 * r / PI).sqrt()
}

/// Does this rig's bones form one chain, as a serpent's must?
pub fn is_chain(rig: &Rig) -> bool {
    rig.bones.len() > 1 && rig.bones.iter().enumerate().skip(1).all(|(i, b)| b.parent == Some(i - 1))
}

/// Where each bone of a chain rig is actually drawn: the pose read back, for
/// tests and for anything that needs a point on the body.
#[allow(dead_code)]
pub fn joints(rig: &Rig, pose: &Pose, vox: f32, pivot: Vec3, at: Vec3, yaw: f32) -> Vec<Vec3> {
    let mut fk = Vec::new();
    super::forward(rig, pose, vox, pivot, &mut fk);
    let yq = Quat::from_rotation_y(yaw);
    fk.iter().map(|(p, _)| at + yq * *p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Bone, Plan, Rig, Role};
    use std::collections::HashMap;

    /// A ten-bone snake, head at z = 3, tail at z = 30, two voxels a segment.
    fn snake() -> (Rig, Chain) {
        let n = 10;
        let bones = (0..n)
            .map(|i| Bone {
                name: format!("b{i}"),
                role: if i == 0 {
                    Role::Head
                } else if i == n - 1 {
                    Role::Tail
                } else {
                    Role::Spine
                },
                parent: (i > 0).then(|| i - 1),
                joint: Vec3::new(16.0, 1.0, 3.0 + 3.0 * i as f32),
                model: 0,
                side: 0.0,
                pair: 0,
                spread: None,
                rigid: false,
                loose: false,
                hull: Vec::new(),
            })
            .collect();
        let rig = Rig {
            soft: None,
            sit_up: 0.0,
            fly_tip: 0.0,
            fly_neck: 0.0,
            fly_head: 1.0,
            feed_crouch: 0.0,
            feed_head: None,
            feed_neck: None,
            stride: None,
            back_pose: None,
            wing_fold: None,
            plan: Some(Plan::Serpent),
            bones,
            activities: HashMap::new(),
            floor: 0.0,
        };
        let ch = chain(&rig);
        (rig, ch)
    }

    #[test]
    fn the_chain_is_read_head_first() {
        let (rig, ch) = snake();
        assert_eq!(ch.bones, (0..rig.bones.len()).collect::<Vec<_>>());
        assert_eq!(ch.d.len(), rig.bones.len() - 1);
        assert!((ch.length(0.05) - 27.0 * 0.05).abs() < 1e-5);
        assert!(is_chain(&rig));
    }

    /// Every bone is drawn on the point the path put it on, however the path
    /// bends and whatever the creature's yaw: this is what makes a snake lie
    /// along the ground instead of through it.
    #[test]
    fn bones_land_on_the_path() {
        let (rig, ch) = snake();
        let vox = 0.05;
        let at = Vec3::new(100.0, 12.0, -40.0);
        for &yaw in &[0.0, 1.1, -2.4] {
            // A path that turns and climbs.
            let mut pts = vec![at];
            for i in 1..ch.n() {
                let a = i as f32 * 0.35;
                let step = Vec3::new(a.sin(), 0.12 * (i as f32 * 0.5).cos(), a.cos()).normalize();
                pts.push(pts[i - 1] + step * ch.seg(i - 1, vox));
            }
            let pose = pose_along(&rig, &ch, vox, Vec3::new(16.0, 0.0, 16.0), at, yaw, &pts);
            let drawn = joints(&rig, &pose, vox, Vec3::new(16.0, 0.0, 16.0), at, yaw);
            for (i, (a, b)) in drawn.iter().zip(&pts).enumerate() {
                assert!((*a - *b).length() < 1e-3, "bone {i} drawn at {a} for path point {b} (yaw {yaw})");
            }
        }
    }

    /// A limb that leaves its parent sideways is drawn on its path too, and
    /// whatever the parent's own turn: the octopus's arms.
    #[test]
    fn a_limb_lands_on_its_path() {
        let b = |name: &str, parent: Option<usize>, joint: [f32; 3]| Bone {
            name: name.into(),
            role: if parent.is_none() { Role::Root } else { Role::Arm },
            parent,
            joint: Vec3::from(joint),
            model: 0,
            side: 0.0,
            pair: 0,
            spread: None,
            rigid: false,
            loose: false,
            hull: Vec::new(),
        };
        let rig = Rig {
            soft: None,
            sit_up: 0.0,
            fly_tip: 0.0,
            fly_neck: 0.0,
            fly_head: 1.0,
            feed_crouch: 0.0,
            feed_head: None,
            feed_neck: None,
            stride: None,
            back_pose: None,
            wing_fold: None,
            plan: Some(Plan::Octopus),
            activities: HashMap::new(),
            floor: 0.0,
            bones: vec![
                b("body", None, [16.0, 2.0, 16.0]),
                b("a0", Some(0), [18.0, 1.0, 16.0]),
                b("a1", Some(1), [21.0, 1.0, 16.0]),
                b("a2", Some(2), [24.0, 1.0, 16.0]),
            ],
        };
        let ch = Chain {
            bones: vec![1, 2, 3],
            d: vec![3.0, 3.0, 3.0],
        };
        let (vox, pivot) = (0.1, Vec3::new(16.0, 0.0, 16.0));
        for &(pitch, yaw) in &[(0.0, 0.0), (0.4, 1.3), (-0.3, -2.6)] {
            let mut pose = Pose::rest(4);
            pose.bones[0] = Vec3::new(pitch, yaw, 0.0);
            let rq = crate::anim::bone_rot(pose.bones[0]);
            let root = (rig.bones[0].joint - pivot) * vox;
            // The path starts on the limb's joint wherever the body has
            // turned it, then curls down and round.
            let mut pts = vec![root + rq * (rig.bones[1].joint - rig.bones[0].joint) * vox];
            for i in 0..3 {
                let a = 0.6 * i as f32;
                pts.push(pts[i] + Vec3::new(a.cos(), -0.3, a.sin()).normalize() * 0.3);
            }
            pose_limb(&rig, &ch, rq, &pts, &mut pose);
            let drawn = joints(&rig, &pose, vox, pivot, Vec3::ZERO, 0.0);
            for k in 0..3 {
                assert!((drawn[k + 1] - pts[k]).length() < 1e-3, "joint {k} drawn at {} for {} (pitch {pitch}, yaw {yaw})", drawn[k + 1], pts[k]);
            }
        }
    }

    /// Leading the head round a circle keeps the body in one piece: every
    /// segment stays its own length.
    #[test]
    fn leading_the_head_keeps_the_body_together() {
        let (_, ch) = snake();
        let vox = 0.05;
        let mut s = Spine::straight(&ch, vox, Vec3::ZERO, 0.0);
        for k in 0..400 {
            let a = k as f32 * 0.04;
            s.lead(&ch, vox, Vec3::new(a.sin() * 1.5, 0.0, a.cos() * 1.5));
        }
        for i in 1..s.pts.len() {
            let d = (s.pts[i] - s.pts[i - 1]).length();
            assert!((d - ch.seg(i - 1, vox)).abs() < 1e-4, "segment {i} is {d} m, not {}", ch.seg(i - 1, vox));
        }
        // And the body trails behind the head, not on top of it.
        assert!((s.pts[0] - *s.pts.last().unwrap()).length() > ch.length(vox) * 0.3);
    }

    /// The body lies on the track, each segment its own length, and a place
    /// the head has left stays under the body: nothing slides sideways.
    #[test]
    fn the_body_follows_in_the_heads_track() {
        let (_, ch) = snake();
        let vox = 0.05;
        let len = ch.length(vox);
        let mut t = Track::along((0..40).map(|i| Vec3::new(0.0, 0.0, -0.05 * i as f32)));
        let (mut p, mut dir) = (Vec3::ZERO, 0.0f32);
        let mut went = Vec::new();
        let mut pts = Vec::new();
        for k in 0..600 {
            dir = 0.9 * (k as f32 * 0.03).sin();
            p += Vec3::new(dir.sin(), 0.0, dir.cos()) * 0.01;
            went.push(p);
            t.lead(p, 0.03);
            t.trim(len * 1.15);
            t.body(&ch, vox, &mut pts);
            for i in 1..pts.len() {
                let d = pts[i].distance(pts[i - 1]);
                assert!((d - ch.seg(i - 1, vox)).abs() < 1e-3, "segment {i} is {d} m");
            }
        }
        for (i, q) in pts.iter().enumerate() {
            let off = went.iter().map(|w| w.distance(*q)).fold(f32::MAX, f32::min);
            assert!(off < 0.012, "joint {i} is {off} m off the way the head went");
        }
        assert!(t.len() < 80, "the track grew to {}", t.len());
        assert!(dir.abs() <= 0.9);
    }

    /// A long thin body wound up fits in a small round, and where it lies
    /// over itself it is lifted clear, still in one piece.
    #[test]
    fn a_coil_is_tight_and_stacked() {
        let ch = Chain {
            bones: (0..26).collect(),
            d: vec![1.0; 25],
        };
        let (vox, r) = (0.052, 0.034);
        let len = ch.length(vox);
        let centre = Vec3::new(5.0, 2.0, -3.0);
        let mut pts = Vec::new();
        coiled(len, r, centre, 0.7, 1.0).body(&ch, vox, &mut pts);
        stack(&mut pts, &ch, vox, r);
        for (i, p) in pts.iter().enumerate() {
            let out = Vec3::new(p.x - centre.x, 0.0, p.z - centre.z).length();
            assert!(out < len * 0.25, "joint {i} is {out} m out");
            assert!(p.y >= centre.y - 1e-3, "joint {i} is under the ground");
            if i > 0 {
                assert!((p.distance(pts[i - 1]) - vox).abs() < 1e-3, "segment {i} came apart");
            }
        }
        assert!(pts[0].y > centre.y + r, "the head is not on the pile: {}", pts[0].y - centre.y);
    }

    /// The neck raised to warn stands well off the ground, and a strike
    /// carries the head further out than it was held.
    #[test]
    fn a_raised_neck_stands_and_strikes() {
        let ch = Chain {
            bones: (0..26).collect(),
            d: vec![1.0; 25],
        };
        let (vox, r) = (0.052, 0.034);
        let held = |strike: f32| {
            let mut pts = Vec::new();
            coiled(ch.length(vox), r, Vec3::ZERO, 0.0, 1.0).body(&ch, vox, &mut pts);
            raise(
                &mut pts,
                &ch,
                vox,
                &Raise {
                    up: 1.0,
                    heading: 0.0,
                    bend: 1.15,
                    strike,
                    joints: 9,
                },
            );
            pts[0]
        };
        let (up, out) = (held(0.0), held(1.0));
        assert!(up.y > 0.15, "the head is {} m up", up.y);
        assert!(out.z > up.z + 0.1, "the strike goes from {} to {}", up.z, out.z);
        assert!(out.y > r, "it strikes the ground: {}", out.y);
    }
}
