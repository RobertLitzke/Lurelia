//! A body with nothing holding it up (ANIMATION.md "Limp bodies"): an
//! animal's rig handed to the shared limp body (lur_body::limp), which does
//! the falling and settling. This turns the rig's bones, in model voxels,
//! into points in metres, and the parts' turns back into a `Pose`.
//!
//! All of it happens in the animal's own frame: x and z turned with the yaw
//! it had when it went limp, y up, the origin where its feet were
//! (`Look::pos`). The caller says where the ground is in that frame, and
//! moves the frame (`shift`) if it wants `Look::pos` to follow the body.

use super::{forward, Plan, Pose, Rig, Role};
use crate::world::noise::Rng;
use glam::{EulerRot, Vec3};
use lur_body::limp::{BoneIn, Point};

pub use lur_body::limp::STEP;

/// How far a joint of each role bends from where it stands at rest, in any
/// direction, radians.
fn limit(role: Role) -> f32 {
    match role {
        Role::Leg => 1.5,
        Role::Arm => 1.7,
        Role::Neck => 1.2,
        Role::Head => 0.9,
        Role::Tail => 1.2,
        // A serpent's body bends freely but not into a knot.
        Role::Spine => 0.6,
        Role::Wing => 1.5,
        Role::Ear => 0.6,
        Role::Jaw => 0.35,
        Role::Root => std::f32::consts::PI,
    }
}

/// Where a body is taken hold of. Whatever is held, the rest of the body
/// hangs from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grip {
    /// The back of the neck, as a cat carries a kitten: the joint between
    /// neck and head, or the head's own if there is no neck.
    Scruff,
    /// The middle of the back.
    Back,
    /// Any one point of the body, joint or outside, by its number: wherever
    /// a mouth closed on it (`Limp::nearest` finds one).
    Point(usize),
}

#[derive(Clone, Debug)]
pub struct Limp {
    body: lur_body::Limp,
    /// The root joint's place at rest, metres from the model pivot.
    root_rest: Vec3,
}

impl Limp {
    /// Limp from this moment, in the pose it was in. `voxel` is the model's
    /// voxel edge (times any morph scale), `pivot` its pivot in model voxels.
    pub fn new(rig: &Rig, voxel: f32, pivot: Vec3, pose: &Pose) -> Limp {
        let n = rig.bones.len();
        let parent = |b: usize| rig.bones[b].parent.filter(|&p| p < b);
        // Tucked joints are a shell's business; the body goes limp out of it.
        let mut pose = pose.clone();
        pose.tuck.clear();
        if pose.bones.len() != n {
            pose.bones.resize(n, Vec3::ZERO);
        }
        let mut fk = Vec::new();
        forward(rig, &pose, voxel, pivot, &mut fk);
        let bones: Vec<BoneIn> = (0..n)
            .map(|b| {
                let bone = &rig.bones[b];
                // A tip carried on from its parent's joint through its own,
                // for a part with nothing but its joint (a rig made in code,
                // or a part too thin to have an outside).
                let from = parent(b).map_or(bone.joint + Vec3::Y, |p| rig.bones[p].joint);
                let along = (bone.joint - from).try_normalize().unwrap_or(Vec3::NEG_Y) * 2.0;
                BoneIn {
                    parent: parent(b),
                    rigid: bone.rigid,
                    limit: limit(bone.role),
                    tag: bone.role as u8,
                    turn: fk[b].1,
                    joint: Point { now: fk[b].0, rest: (bone.joint - pivot) * voxel },
                    hull: bone.hull.iter().map(|h| Point { now: fk[b].0 + fk[b].1 * ((*h - bone.joint) * voxel), rest: (*h - pivot) * voxel }).collect(),
                    tip: Some(Point { now: fk[b].0 + fk[b].1 * (along * voxel), rest: (bone.joint + along - pivot) * voxel }),
                }
            })
            .collect();
        Limp { body: lur_body::Limp::new(&bones, voxel * 0.5), root_rest: (rig.bones[0].joint - pivot) * voxel }
    }

    /// Every point of the body, in the frame.
    pub fn points(&self) -> &[Vec3] {
        self.body.points()
    }

    /// Going over where it stood: a turn about its own length onto one side
    /// (or, for something that stands upright, any way at all), and a little
    /// of its own in every point so no two fall alike.
    pub fn topple(&mut self, rig: &Rig, seed: u32) {
        let mut rng = Rng::new(seed.wrapping_mul(0x9e37_79b9) | 1);
        let middle = self.middle();
        let serpent = rig.plan == Some(Plan::Serpent);
        // The body's long axis as it stands now.
        let along = self.body.turn(0) * Vec3::Z;
        let spin = if serpent {
            Vec3::ZERO
        } else if rig.plan == Some(Plan::Biped) {
            // A person goes over any way at all.
            let a = rng.unit() * std::f32::consts::TAU;
            Vec3::new(a.cos(), 0.0, a.sin()) * (2.0 + rng.unit())
        } else {
            // Hard enough that a broad animal goes right over rather than
            // folding down onto its belly with its legs out.
            let side = if seed & 1 == 0 { 1.0 } else { -1.0 };
            along * side * (5.0 + rng.unit() * 1.5)
        };
        for i in 0..self.body.points().len() {
            let wobble = Vec3::new(rng.signed(), rng.signed() * 0.3, rng.signed()) * 0.4;
            let v = spin.cross(self.body.points()[i] - middle) + wobble;
            self.body.set_velocity(i, v);
        }
        self.wake();
        // Feet that held the ground would keep a big animal propped up on
        // splayed legs as it went down, and it ended on its belly. They
        // slide out from under it instead, for the half second of the fall.
        self.body.slip_for(0.5);
    }

    /// Thrown: the body set turning at up to `rate` radians a second, about
    /// an axis of its own. Whatever carries it through the world (a box
    /// thrown by a blast, flung.rs) does the rest.
    pub fn tumble(&mut self, rate: f32, seed: u32) {
        let mut rng = Rng::new(seed ^ 0x51ed | 1);
        let middle = self.middle();
        let spin = Vec3::new(rng.signed(), rng.signed(), rng.signed()).normalize_or_zero() * rate.min(9.0);
        for i in 0..self.body.points().len() {
            let v = spin.cross(self.body.points()[i] - middle);
            self.body.add_velocity(i, v);
        }
        self.wake();
    }

    /// Take hold of it at `grip`, at `at` in the frame, or let it go. The
    /// held point goes where it is held and the rest of the body hangs from
    /// it, swinging as the hand moves, or lies along the ground behind it if
    /// the hand is lower than the body is long.
    pub fn hold(&mut self, rig: &Rig, grip: Option<(Grip, Vec3)>) {
        match grip {
            Some((g, at)) => self.body.hold_point(Some(self.point(rig, g)), at),
            None => self.body.hold_point(None, Vec3::ZERO),
        }
    }

    /// Hold the joint of bone `b` at `at`.
    pub fn hold_bone(&mut self, b: usize, at: Vec3) {
        let i = self.body.joint_point(b);
        self.body.hold_point(Some(i), at);
    }

    /// Which point `grip` is.
    fn point(&self, rig: &Rig, grip: Grip) -> usize {
        match grip {
            Grip::Point(i) => i.min(self.body.points().len() - 1),
            g => self.body.joint_point(grip_bone(rig, g)),
        }
    }

    /// The point of the body nearest `at` (frame metres) on a part of one of
    /// these roles, or on any part if none of them has one: where a mouth
    /// reaching for it at `at` closes.
    pub fn nearest(&self, at: Vec3, roles: &[Role]) -> Grip {
        Grip::Point(self.body.nearest(at, &|tag| roles.iter().any(|r| *r as u8 == tag)))
    }

    /// Where the point at `grip` is now, in the frame.
    pub fn grip_at(&self, rig: &Rig, grip: Grip) -> Vec3 {
        self.body.points()[self.point(rig, grip)]
    }

    /// A pull on it at `grip`: that point is given `dv` metres a second.
    pub fn tug(&mut self, rig: &Rig, grip: Grip, dv: Vec3) {
        let i = self.point(rig, grip);
        self.body.add_velocity(i, dv);
        self.wake();
    }

    /// Move the frame by `by` (frame metres): the body stays where it is in
    /// the world, so every point is that much less in the new frame.
    pub fn shift(&mut self, by: Vec3) {
        self.body.shift(by);
    }

    pub fn wake(&mut self) {
        self.body.wake();
    }

    pub fn settled(&self) -> bool {
        self.body.settled()
    }

    /// The middle of the body, frame metres.
    pub fn middle(&self) -> Vec3 {
        self.body.middle()
    }

    /// The lowest and highest any point of it is, frame metres.
    pub fn span_y(&self) -> (f32, f32) {
        self.body.span_y()
    }

    /// One step of `dt` seconds. `ground` is the height of the ground under
    /// a point, in the frame; `push` is any acceleration besides gravity on
    /// every point, metres a second squared (the frame's own, turned round,
    /// when the frame is a moving thing).
    pub fn step(&mut self, dt: f32, ground: &dyn Fn(Vec3) -> f32, push: Vec3) {
        self.body.step(dt, ground, push);
    }

    /// Step it where it lies until it is still.
    pub fn run_out(&mut self, ground: &dyn Fn(Vec3) -> f32) {
        self.body.run_out(ground);
    }

    /// Step it `n` times on flat ground. True once it is still.
    pub fn run(&mut self, n: u32) -> bool {
        for _ in 0..n {
            if self.body.settled() {
                break;
            }
            self.body.step(lur_body::limp::STEP, &flat, Vec3::ZERO);
        }
        self.body.settled()
    }

    /// The pose this body is in, in the frame it was made in.
    pub fn pose(&self, rig: &Rig) -> Pose {
        let n = rig.bones.len();
        let mut pose = Pose::rest(n);
        for b in 0..n {
            let r = self.body.turn(b);
            let local = match rig.bones[b].parent.filter(|&p| p < b) {
                // A rigid bone turns with its parent and is drawn so.
                Some(_) if rig.bones[b].rigid => continue,
                Some(p) => self.body.turn(p).inverse() * r,
                None => r,
            };
            let (y, x, z) = local.to_euler(EulerRot::YXZ);
            pose.bones[b] = Vec3::new(x, y, z);
        }
        pose.root = self.body.joint(0) - self.root_rest;
        pose
    }
}

/// The bone that is taken hold of at `grip`.
pub fn grip_bone(rig: &Rig, grip: Grip) -> usize {
    let find = |role: Role| rig.bones.iter().position(|b| b.role == role);
    match grip {
        Grip::Scruff => find(Role::Head).or_else(|| find(Role::Neck)).unwrap_or(0),
        Grip::Back | Grip::Point(_) => 0,
    }
}

/// Flat ground at the frame's own floor.
pub fn flat(_: Vec3) -> f32 {
    0.0
}

/// A body let go where it stood and run to a standstill on flat ground:
/// what bones that have been lying in a field look like. The same seed
/// always gives the same pose.
pub fn settled(rig: &Rig, voxel: f32, pivot: Vec3, seed: u32) -> Pose {
    // Nobody saw it fall, so it starts most of the way over onto a side
    // and settles from there.
    let mut start = Pose::rest(rig.bones.len());
    if rig.plan != Some(Plan::Serpent) {
        let side = if seed & 1 == 0 { 1.0 } else { -1.0 };
        start.bones[0].z = side * (1.0 + (seed >> 1 & 7) as f32 * 0.05);
    }
    let mut l = Limp::new(rig, voxel, pivot, &start);
    let (lo, _) = l.span_y();
    l.shift(Vec3::new(0.0, lo - voxel * 0.5, 0.0));
    l.topple(rig, seed);
    l.run_out(&flat);
    l.pose(rig)
}

/// Lying on one side, every limb let go onto the ground: the pose an animal
/// that sleeps that way is in. `side` is -1 or 1. All at once, which is up to
/// 30 ms: in play it is worked out over a second (`let_down`).
pub fn on_side(rig: &Rig, voxel: f32, pivot: Vec3, side: f32, seed: u32) -> Pose {
    let mut l = let_down(rig, voxel, pivot, side, seed);
    l.run_out(&flat);
    l.pose(rig)
}

/// The body `on_side` lets fall, before it has: put over on its side just
/// above flat ground. `Limp::run` it until it is still.
pub fn let_down(rig: &Rig, voxel: f32, pivot: Vec3, side: f32, seed: u32) -> Limp {
    let mut start = Pose::rest(rig.bones.len());
    // Put over onto the side first, about the middle of the body, so it
    // starts out lying rather than having to fall there.
    start.bones[0] = Vec3::new(0.0, 0.0, side * std::f32::consts::FRAC_PI_2);
    let mut l = Limp::new(rig, voxel, pivot, &start);
    let (lo, _) = l.span_y();
    l.shift(Vec3::new(0.0, lo - voxel * 0.5, 0.0));
    let mut rng = Rng::new(seed | 1);
    // A little give in every point, so no two sleepers lie the same way.
    for i in 0..l.points().len() {
        let v = Vec3::new(rng.signed(), 0.0, rng.signed()) * 0.2;
        l.body.set_velocity(i, v);
    }
    l
}

/// Unwrap the angles of `pose` onto those of `prev`, so drawing between
/// the two does not go the long way round. Returns false if any joint jumped
/// further than drawing between them could make sense of (a turn passing
/// straight up through the pole of the angles), when the caller should not
/// draw between them at all.
pub fn follow(pose: &mut Pose, prev: &Pose) -> bool {
    use std::f32::consts::{PI, TAU};
    let mut smooth = pose.bones.len() == prev.bones.len();
    for (e, p) in pose.bones.iter_mut().zip(&prev.bones) {
        e.y += ((p.y - e.y) / TAU).round() * TAU;
        e.z += ((p.z - e.z) / TAU).round() * TAU;
        if (*e - *p).abs().max_element() > PI * 0.4 {
            smooth = false;
        }
    }
    smooth
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Library;
    use lur_body::limp::MOST_STEPS;

    /// Every rigged creature in the library, sliced as worldload does it,
    /// with its voxel edge and pivot, and its skeleton's rig if it has one.
    fn rigs() -> Vec<(String, Rig, f32, Vec3, Option<Rig>)> {
        let (lib, errors) = Library::load(&crate::library::data_root());
        let errors: Vec<_> = errors.iter().filter(|e| e.contains("creatures")).collect();
        assert!(errors.is_empty(), "{errors:?}");
        lib.creatures
            .iter()
            .filter_map(|c| {
                let def = c.rig.as_ref()?;
                let names: Vec<&String> = c.colors.keys().collect();
                let resolve = |n: &str| {
                    if n == "air" {
                        Some(0u8)
                    } else {
                        names.iter().position(|x| x.as_str() == n).map(|k| k as u8 + 1)
                    }
                };
                let dims = crate::anim::slice::Dims(c.grid);
                let whole = crate::world::shape::compile_slots(&c.ops, c.grid, &resolve).1;
                let s = crate::anim::slice::slice(def, &c.ops, &whole, dims, &|n| resolve(n).is_some(), c.voxel, c.half_w, c.height);
                let bones = crate::creatures::age::Stages::resolve(&c.ages, c.height).bones.then(|| {
                    let (cells, _) = crate::anim::bones::skeletonise(&s, 250, 251, c.voxel, c.half_w, c.height);
                    let mut r = s.rig.clone();
                    crate::anim::bones::set_hulls(&mut r, crate::anim::bones::hulls(&s, &cells));
                    r
                });
                Some((c.name.clone(), s.rig, c.voxel, dims.pivot(), bones))
            })
            .collect()
    }

    fn find(name: &str) -> (Rig, f32, Vec3, Option<Rig>) {
        let (_, r, v, p, b) = rigs().into_iter().find(|r| r.0 == name).unwrap_or_else(|| panic!("no {name}"));
        (r, v, p, b)
    }

    /// The hip height of a standing animal, metres: what "lying down" is
    /// measured against.
    fn stands(rig: &Rig, voxel: f32, pivot: Vec3) -> f32 {
        let l = Limp::new(rig, voxel, pivot, &Pose::rest(rig.bones.len()));
        l.span_y().1
    }

    /// The highest point of a body posed as `pose`, frame metres.
    fn top(rig: &Rig, voxel: f32, pivot: Vec3, pose: &Pose) -> f32 {
        Limp::new(rig, voxel, pivot, pose).span_y().1
    }

    /// The whole reason for this file: a four-legged skeleton let go in a
    /// field ends up lying on the ground, not standing on its legs.
    #[test]
    fn skeletons_lie_down() {
        let mut checked = 0;
        for (name, rig, voxel, pivot, bones) in rigs() {
            let Some(bones) = bones else { continue };
            // A sprawler is about as wide as it is tall, so lying on its side
            // is no lower than standing.
            if rig.plan.is_some_and(|p| !matches!(p, Plan::Quadruped | Plan::Hopper)) {
                continue;
            }
            // Measured at the root joint, the middle of the body, which on
            // its side is half the animal's width off the ground. One wider
            // than its legs are long (an ankylosaur) lies no lower than it
            // stands, so this cannot tell for it.
            let standing = Limp::new(&bones, voxel, pivot, &Pose::rest(bones.bones.len()));
            let tall = standing.points()[0].y;
            let half_w = standing.points().iter().map(|p| p.x.abs()).fold(0.0, f32::max);
            if half_w > tall * 0.6 {
                continue;
            }
            for seed in 0..6u32 {
                let pose = settled(&bones, voxel, pivot, seed);
                let high = Limp::new(&bones, voxel, pivot, &pose).points()[0].y;
                // Two thirds, not a half: a triceratops on its side is propped
                // up at the front by its frill.
                assert!(high < tall * 0.66, "{name} seed {seed}: its middle is {high:.2} m up, standing it is {tall:.2} m");
                for e in &pose.bones {
                    assert!(e.is_finite(), "{name} seed {seed}: {e:?}");
                }
            }
            checked += 1;
        }
        assert!(checked > 10, "only {checked} skeletons");
    }

    /// Down to the ground and no further: nothing of a settled body is in
    /// the floor, and something of it is on it.
    #[test]
    fn a_body_rests_on_the_ground() {
        for name in ["deer", "coyote", "rabbit", "bear"] {
            let (rig, voxel, pivot, _) = find(name);
            for seed in 0..4u32 {
                let mut l = Limp::new(&rig, voxel, pivot, &Pose::rest(rig.bones.len()));
                l.topple(&rig, seed);
                l.run_out(&flat);
                assert!(l.settled(), "{name} seed {seed}: still moving");
                let (lo, _) = l.span_y();
                assert!(lo > -0.01 && lo < voxel * 1.5, "{name} seed {seed}: lowest point at {lo:.3}");
            }
        }
    }

    /// A body held up by the scruff hangs below the hand that holds it.
    #[test]
    fn held_by_the_scruff_it_hangs() {
        let (rig, voxel, pivot, _) = find("rabbit");
        let mut l = Limp::new(&rig, voxel, pivot, &Pose::rest(rig.bones.len()));
        let at = Vec3::new(0.0, 1.5, 0.0);
        l.hold(&rig, Some((Grip::Scruff, at)));
        for _ in 0..120 {
            l.step(STEP, &flat, Vec3::ZERO);
        }
        let m = l.middle();
        assert!(m.y < at.y - 0.05, "the middle of it is at {m:?}, not below the scruff at {at:?}");
        let off = Vec3::new(m.x - at.x, 0.0, m.z - at.z).length();
        assert!(off < (at.y - m.y) * 0.6, "it sticks out sideways from the hand: {m:?}");
        assert!(l.grip_at(&rig, Grip::Scruff).distance(at) < 0.01, "it slipped out of the hand");
    }

    /// Taken by whatever point is nearest a hand reaching in from behind
    /// and above, a body hangs below that point, whichever it is.
    #[test]
    fn held_anywhere_it_hangs_from_there() {
        for name in ["rabbit", "coyote", "deer"] {
            let (rig, voxel, pivot, _) = find(name);
            let mut l = Limp::new(&rig, voxel, pivot, &Pose::rest(rig.bones.len()));
            // Reaching for the rump: a model faces -Z, so behind is +Z.
            let (lo, hi) = l.span_y();
            let reach = Vec3::new(0.0, hi, l.points().iter().map(|p| p.z).fold(f32::MIN, f32::max));
            let grip = l.nearest(reach, &[Role::Root, Role::Spine]);
            let Grip::Point(i) = grip else { panic!("{name}: {grip:?}") };
            let at = l.points()[i] + Vec3::Y * (hi - lo + 1.0);
            l.hold(&rig, Some((grip, at)));
            for _ in 0..150 {
                l.step(STEP, &flat, Vec3::ZERO);
            }
            assert!(l.grip_at(&rig, grip).distance(at) < 0.01, "{name}: it slipped out of the hand");
            let m = l.middle();
            assert!(m.y < at.y - 0.05, "{name}: its middle {m:?} is not below the hand {at:?}");
            let off = Vec3::new(m.x - at.x, 0.0, m.z - at.z).length();
            assert!(off < (at.y - m.y) * 0.5, "{name}: it sticks out sideways from the hand, middle {m:?}, hand {at:?}");
        }
    }

    /// A body held by the scruff lower than it is long lies along the
    /// ground behind the hand when the hand moves off: a deer dragged.
    #[test]
    fn dragged_it_trails() {
        let (rig, voxel, pivot, _) = find("deer");
        let mut l = Limp::new(&rig, voxel, pivot, &Pose::rest(rig.bones.len()));
        l.topple(&rig, 3);
        l.run_out(&flat);
        let start = l.grip_at(&rig, Grip::Scruff);
        let mut at = Vec3::new(start.x, 0.5, start.z);
        for _ in 0..150 {
            at.x += 1.2 * STEP;
            l.hold(&rig, Some((Grip::Scruff, at)));
            l.step(STEP, &flat, Vec3::ZERO);
        }
        let m = l.middle();
        assert!(m.x < at.x - 0.3, "the body is not behind the hand: middle {m:?}, hand {at:?}");
        assert!(l.span_y().0 > -0.01, "it was dragged through the floor");
    }

    /// An animal asleep on its side has its legs on the ground, not up in
    /// the air.
    #[test]
    fn asleep_on_its_side_the_legs_are_down() {
        for name in ["coyote", "cougar", "bear"] {
            let (rig, voxel, pivot, _) = find(name);
            let tall = stands(&rig, voxel, pivot);
            let pose = on_side(&rig, voxel, pivot, 1.0, 5);
            let mut fk = Vec::new();
            forward(&rig, &pose, voxel, pivot, &mut fk);
            for (b, bone) in rig.bones.iter().enumerate() {
                if bone.role == Role::Leg {
                    assert!(fk[b].0.y < tall * 0.6, "{name}: {} is held up at {:.2} m of {tall:.2}", bone.name, fk[b].0.y);
                }
            }
            // And it is over, not sitting up.
            assert!(top(&rig, voxel, pivot, &pose) < tall * 0.85, "{name} is not lying down");
        }
    }

    /// Every creature goes limp and settles without coming apart, turning a
    /// joint past its stop or going to NaN.
    #[test]
    fn every_creature_settles_in_one_piece() {
        // Every creature with a part in the floor is listed, not the first.
        let mut sunk: Vec<String> = Vec::new();
        for (name, rig, voxel, pivot, _) in rigs() {
            let mut l = Limp::new(&rig, voxel, pivot, &Pose::rest(rig.bones.len()));
            l.topple(&rig, 11);
            l.run_out(&flat);
            let pose = l.pose(&rig);
            assert!(pose.root.is_finite(), "{name}: root {:?}", pose.root);
            for (b, (angle, lim)) in l.body.bends().into_iter().enumerate() {
                assert!(angle < lim + 0.05, "{name}: part {b} bent {angle:.2} past {lim:.2}");
            }
            // Drawn from its turns, nothing of it is in the floor.
            let mut fk = Vec::new();
            forward(&rig, &pose, voxel, pivot, &mut fk);
            let mut worst: Option<(f32, &str)> = None;
            for (b, bone) in rig.bones.iter().enumerate() {
                for h in &bone.hull {
                    let y = (fk[b].0 + fk[b].1 * ((*h - bone.joint) * voxel)).y;
                    if y <= -voxel * 1.5 - 0.01 && worst.is_none_or(|(w, _)| y < w) {
                        worst = Some((y, &bone.name));
                    }
                }
            }
            if let Some((y, part)) = worst {
                sunk.push(format!("{name}: {part} is drawn {y:.3} m into the floor (voxel {voxel:.3})"));
            }
        }
        assert!(sunk.is_empty(), "{}", sunk.join("
"));
    }

    /// Not a check: how every creature settles, one line each (steps taken,
    /// last movement, lowest point, how high its middle ends and how far it
    /// is over). `cargo test --release limp::tests::report -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore]
    fn report() {
        for (name, rig, voxel, pivot, _) in rigs() {
            let stand = Limp::new(&rig, voxel, pivot, &Pose::rest(rig.bones.len())).points()[0].y;
            for seed in 0..3u32 {
                let mut l = Limp::new(&rig, voxel, pivot, &Pose::rest(rig.bones.len()));
                l.topple(&rig, seed);
                let mut steps = 0;
                let mut last = 0.0f32;
                while !l.settled() && steps < MOST_STEPS {
                    let before = l.points().to_vec();
                    l.step(STEP, &flat, Vec3::ZERO);
                    last = before.iter().zip(l.points()).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                    steps += 1;
                }
                let pose = l.pose(&rig);
                let mut fk = Vec::new();
                forward(&rig, &pose, voxel, pivot, &mut fk);
                let mut drawn = (f32::MAX, String::new());
                for (b, bone) in rig.bones.iter().enumerate() {
                    for h in &bone.hull {
                        let y = (fk[b].0 + fk[b].1 * ((*h - bone.joint) * voxel)).y;
                        if y < drawn.0 {
                            drawn = (y, bone.name.clone());
                        }
                    }
                }
                let up = l.body.turn(0) * Vec3::Y;
                eprintln!(
                    "{name:>22} {seed}: steps {steps:>3} last {last:.4} sim-low {:+.3} drawn-low {:+.3} ({}) root {:.2}/{stand:.2} tilt {:.0} voxel {voxel:.3}",
                    l.span_y().0,
                    drawn.0,
                    drawn.1,
                    l.points()[0].y,
                    up.y.clamp(-1.0, 1.0).acos().to_degrees()
                );
            }
        }
    }

    /// No two fall alike, and one seed always falls the same way.
    #[test]
    fn no_two_settle_alike() {
        let (rig, voxel, pivot, _) = find("deer");
        let a = settled(&rig, voxel, pivot, 1);
        let b = settled(&rig, voxel, pivot, 2);
        assert_ne!(a.bones, b.bones);
        assert_eq!(settled(&rig, voxel, pivot, 1).bones, a.bones);
    }
}
