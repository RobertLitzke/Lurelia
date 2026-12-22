//! How a townsperson holds themselves over the walk `anim::figure` gives
//! them: sitting, talking with their hands, minding a basket or a stick, and
//! turning to look.

use super::looks::Look;
use crate::anim::{motors, Pose, Rig};
use glam::Vec3;

/// Where the limbs are among the humanoid's bones.
#[derive(Clone, Copy, Debug)]
pub struct Limbs {
    arm: [usize; 2],
    fore: [usize; 2],
    hand: [usize; 2],
    thigh: [usize; 2],
    shin: [usize; 2],
    chest: usize,
}

impl Limbs {
    pub fn of(rig: &Rig) -> Limbs {
        let at = |n: &str| rig.bones.iter().position(|b| b.name == n).unwrap_or(0);
        let two = |n: &str| [at(&format!("{n}_l")), at(&format!("{n}_r"))];
        Limbs { arm: two("arm"), fore: two("fore"), hand: two("hand"), thigh: two("thigh"), shin: two("shin"), chest: at("chest") }
    }
}

/// What they are doing on top of standing or walking, each 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Manner {
    pub sit: f32,
    /// How far the seat's top is over the feet, metres.
    pub seat: f32,
    pub talk: f32,
    pub listen: f32,
    /// The head's turn on the body and tilt.
    pub look: (f32, f32),
    pub t: f32,
}

pub fn over(p: &mut Pose, rig: &Rig, l: &Limbs, look: &Look, m: &Manner) {
    let mix = |b: &mut Vec3, to: Vec3, w: f32| *b = b.lerp(to, w);
    if m.sit > 0.0 {
        let hip = rig.bones[l.thigh[0]].joint.y * look.voxel;
        let w = m.sit * m.sit * (3.0 - 2.0 * m.sit);
        p.root = p.root.lerp(Vec3::new(0.0, m.seat + 0.085 - hip, 0.0), w);
        for (k, side) in [(0, -1.0), (1, 1.0)] {
            mix(&mut p.bones[l.thigh[k]], Vec3::new(1.45, 0.0, side * 0.04), w);
            mix(&mut p.bones[l.shin[k]], Vec3::new(-1.48, 0.0, 0.0), w);
            mix(&mut p.bones[l.arm[k]], Vec3::new(0.45, 0.0, side * 0.08), w);
            mix(&mut p.bones[l.fore[k]], Vec3::new(0.75, 0.0, 0.0), w);
        }
    }
    let laden = look.basket || look.cane;
    if laden && m.sit < 0.5 {
        // The loaded arm swings little, and what it carries hangs level.
        let k = if look.basket { 0.25 } else { 0.55 };
        p.bones[l.arm[1]].x *= k;
        p.bones[l.fore[1]].x *= k;
        let lean = p.bones[l.arm[1]].x + p.bones[l.fore[1]].x;
        p.bones[l.hand[1]].x = -lean * if look.basket { 1.0 } else { 0.6 };
    }
    if m.talk > 0.0 {
        // The free hand comes up and marks the words; both, now and then.
        let (a, b) = ((m.t * 2.7).sin(), (m.t * 3.9 + 1.0).sin());
        let k = if laden { 0 } else { 1 };
        let side = if k == 1 { 1.0 } else { -1.0 };
        mix(&mut p.bones[l.arm[k]], Vec3::new(0.50 + 0.16 * a, 0.0, side * (0.20 + 0.06 * b)), m.talk);
        mix(&mut p.bones[l.fore[k]], Vec3::new(1.25 + 0.28 * b, -0.2 * side, 0.0), m.talk);
        if !laden && (m.t * 0.31).sin() > 0.35 {
            mix(&mut p.bones[l.arm[0]], Vec3::new(0.35 + 0.10 * b, 0.0, -0.14), m.talk * 0.8);
            mix(&mut p.bones[l.fore[0]], Vec3::new(1.05 + 0.2 * a, 0.2, 0.0), m.talk * 0.8);
        }
        p.bones[l.chest].y += 0.05 * a * m.talk;
    }
    // A nod now and then, talking or listening.
    let nod = ((m.t * 0.8).sin() - 0.55).max(0.0) * (m.t * 7.0).sin() * 0.22;
    motors::look(rig, p, m.look.0, m.look.1 + nod * m.listen.max(m.talk * 0.6));
}
