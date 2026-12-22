//! Creature animation (ANIMATION.md): rigid voxel parts on a bone tree.
//!
//! A library creature with a `rig` is sliced at load into one part model per
//! bone (`slice.rs`), and, if it is big enough to leave bones, again into the
//! skeleton inside it (`bones.rs`). `limp.rs` is an animal's body with
//! nothing holding it up; `ragdoll.rs` is the shooter figure's.
//!
//! Each frame a `Pose` (a root offset and one rotation per
//! bone) is run through forward kinematics, and every part is drawn as its own
//! entity instance. A creature without an `Anim` component is drawn at rest.

pub mod bones;
pub mod carrion;
pub mod facets;
pub mod figure;
pub mod flesh;
pub mod flight;
pub mod life;
pub mod limp;
pub mod motors;
pub mod ragdoll;
pub mod sheet;
pub mod slice;
pub mod spine;
pub mod stride;
pub mod trail;
pub mod undead;

use crate::library::{CreatureDef, Op};
use crate::models::Instance;
use glam::{EulerRot, Quat, Vec3};
use std::collections::HashMap;

pub use crate::defs::rig::{Plan, RigDef, Role};

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub role: Role,
    pub parent: Option<usize>,
    /// Model voxel units.
    pub joint: Vec3,
    /// The part model drawn for this bone.
    pub model: usize,
    /// -1 left, 1 right, 0 middle.
    pub side: f32,
    pub pair: u32,
    /// Its pose in flight, if the rig stands at rest (`BoneDef::spread`).
    pub spread: Option<Vec3>,
    /// Never turns on its joint (`BoneDef::rigid`).
    pub rigid: bool,
    /// Its own smooth surface (`BoneDef::loose`).
    pub loose: bool,
    /// A few voxels on the outside of the part, model voxel units: what
    /// touches the ground when the body lies on it (anim/limp.rs). Empty
    /// for a rig made in code, which falls back on its joints.
    pub hull: Vec<Vec3>,
}

#[derive(Clone, Debug)]
pub struct Rig {
    pub plan: Option<Plan>,
    pub bones: Vec<Bone>,
    pub activities: HashMap<String, life::ActDef>,
    /// Height of the lowest voxel, in model voxels: a perched bird stands
    /// on feet that hang this far above the model's floor.
    pub floor: f32,
    /// The soft body, if any bone has flesh (flesh.rs).
    pub soft: Option<flesh::Soft>,
    /// How far the body tips back when it sits (`RigDef::sit_up`); 0 for
    /// the plan's own sit.
    pub sit_up: f32,
    /// How far the body tips forward in flight (`RigDef::fly_tip`).
    pub fly_tip: f32,
    /// How far the neck leans forward in flight (`RigDef::fly_neck`).
    pub fly_neck: f32,
    /// How much of `fly_tip` the head turns back up in flight: 1 keeps it as
    /// drawn, less lets it lead forward with the body (a mesh bird's `fly_head`).
    pub fly_head: f32,
    /// How far the body crouches as it feeds, a share of the hip height
    /// (`RigDef::feed_crouch`).
    pub feed_crouch: f32,
    /// The head's pitch on the neck as it feeds (`RigDef::feed_head`).
    pub feed_head: Option<f32>,
    /// How far the neck bones bend down as it feeds, radians, in place of
    /// the graze motor's 1.3 (a mesh file's `feed_neck`: the flamingo's long
    /// neck needs more to put the bill in the water).
    pub feed_neck: Option<f32>,
    /// How a perched bird folds its wings, when not flight.rs's own fold:
    /// (pitch, yaw, up) of the inner wing and of the tip on it, for the
    /// right wing (side +1). Only a faceted mesh sets it (facets.rs).
    pub wing_fold: Option<[[f32; 3]; 2]>,
    /// How this body lies on its back afloat, per bone (pitch, yaw, roll),
    /// in place of `swim::back_pose`'s by role; the root's entry is unused
    /// (the roll over is the swim's own). Only a faceted mesh sets it
    /// (facets.rs): the otter's paws folded on its chest.
    pub back_pose: Option<Vec<Vec3>>,
    /// Planted feet (`RigDef::stride`, stride.rs).
    pub stride: Option<crate::defs::rig::StrideDef>,
}

impl Rig {
    /// Shift part model indices when the models are appended to a longer list.
    pub fn offset_models(&mut self, by: usize) {
        for b in &mut self.bones {
            b.model += by;
        }
    }

    /// Stands at rest and opens its wings to fly (`BoneDef::spread`).
    pub fn spreads(&self) -> bool {
        self.bones.iter().any(|b| b.spread.is_some())
    }

    /// The activity table for a creature with this rig and movement verb's routine.
    pub fn table(&self, routine: life::Routine) -> life::Table {
        life::table(self.plan, &self.activities, routine)
    }
}

/// A root offset (metres, creature frame) and one rotation per bone as
/// (pitch about x, yaw about y, roll about z) radians in the parent's frame;
/// bone 0's rotation tilts the whole body.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose {
    pub root: Vec3,
    pub bones: Vec<Vec3>,
    /// Per bone, how far its joint is pulled toward the root's joint (0 none,
    /// 1 all the way): a tortoise drawing its head and legs into the shell.
    /// Empty means none.
    pub tuck: Vec<f32>,
    /// A soft body's flesh (flesh.rs): how far it has settled, 0 to 1, and
    /// how far the jiggle has thrown it, creature frame, metres.
    pub sag: f32,
    pub jiggle: Vec3,
    /// A bird's wing fold, 0 spread to 1 folded (flight.rs): a faceted wing
    /// with a folded twin (facets.rs `folded`) swaps to it as this closes.
    pub fold: f32,
}

impl Pose {
    pub fn rest(n: usize) -> Self {
        Self {
            root: Vec3::ZERO,
            bones: vec![Vec3::ZERO; n],
            tuck: Vec::new(),
            sag: 0.0,
            jiggle: Vec3::ZERO,
            fold: 0.0,
        }
    }

    /// Make this the rest pose of `n` bones, keeping what it has allocated.
    pub fn set_rest(&mut self, n: usize) {
        self.root = Vec3::ZERO;
        self.bones.clear();
        self.bones.resize(n, Vec3::ZERO);
        self.tuck.clear();
        self.sag = 0.0;
        self.jiggle = Vec3::ZERO;
        self.fold = 0.0;
    }

    pub fn lerp(&self, other: &Pose, t: f32) -> Pose {
        let mut out = Pose::default();
        self.lerp_into(other, t, &mut out);
        out
    }

    /// `lerp`, written over `out`, which keeps what it has allocated: the
    /// draw path makes one of these for every animal in view every frame.
    pub fn lerp_into(&self, other: &Pose, t: f32, out: &mut Pose) {
        let n = self.bones.len().max(other.bones.len());
        let at = |p: &Pose, i: usize| p.bones.get(i).copied().unwrap_or(Vec3::ZERO);
        let tk = |p: &Pose, i: usize| p.tuck.get(i).copied().unwrap_or(0.0);
        out.tuck.clear();
        if !(self.tuck.is_empty() && other.tuck.is_empty()) {
            out.tuck.extend((0..n).map(|i| tk(self, i) + (tk(other, i) - tk(self, i)) * t));
        }
        out.root = self.root.lerp(other.root, t);
        out.bones.clear();
        out.bones.extend((0..n).map(|i| at(self, i).lerp(at(other, i), t)));
        out.sag = self.sag + (other.sag - self.sag) * t;
        out.jiggle = self.jiggle.lerp(other.jiggle, t);
        out.fold = self.fold + (other.fold - self.fold) * t;
    }
}

/// The pose a creature is drawn in, and the one before it, for interpolation
/// between fixed steps. Without `life` the pose is held (contact sheets).
pub struct Anim {
    pub pose: Pose,
    pub prev: Pose,
    pub life: Option<Box<life::Life>>,
    /// Birds: wings and attitude from their flight.
    pub flight: Option<Box<flight::Flight>>,
    /// The dead and the carried: a body with nothing holding it up.
    pub limp: Option<Box<limp::Limp>>,
    /// A soft body's jiggle spring (flesh.rs).
    pub jiggle: flesh::Jiggle,
}

impl Anim {
    pub fn hold(pose: Pose) -> Self {
        Self {
            prev: pose.clone(),
            pose,
            life: None,
            flight: None,
            limp: None,
            jiggle: flesh::Jiggle::default(),
        }
    }

    /// Go limp in the pose it is in now (limp.rs).
    pub fn go_limp(&mut self, rig: &Rig, voxel: f32, pivot: Vec3) -> &mut limp::Limp {
        self.limp.insert(Box::new(limp::Limp::new(rig, voxel, pivot, &self.pose)))
    }

    /// Advance a limp body one step and draw it where it has got to. `ground`
    /// and `push` are as `limp::Limp::step` takes them.
    pub fn step_limp(&mut self, rig: &Rig, dt: f32, ground: &dyn Fn(Vec3) -> f32, push: Vec3) {
        let Some(l) = self.limp.as_mut() else {
            return;
        };
        l.step(dt, ground, push);
        self.show_limp(rig);
    }

    /// Draw the limp body as it is now, drawing between this and the last
    /// pose only where that makes sense (`limp::follow`).
    pub fn show_limp(&mut self, rig: &Rig) {
        let Some(l) = self.limp.as_ref() else {
            return;
        };
        let mut pose = l.pose(rig);
        let smooth = limp::follow(&mut pose, &self.pose);
        self.prev = std::mem::replace(&mut self.pose, pose);
        if !smooth {
            self.prev = self.pose.clone();
        }
    }

    /// A creature that chooses its own activities.
    pub fn alive(rig: &Rig, table: life::Table, seed: u32) -> Self {
        let mut a = Self::hold(Pose::rest(rig.bones.len()));
        a.life = Some(Box::new(life::Life::new(table, seed)));
        a
    }

    /// A bird.
    pub fn flying(rig: &Rig, f: flight::Flight) -> Self {
        let mut a = Self::hold(Pose::rest(rig.bones.len()));
        a.flight = Some(Box::new(f));
        a
    }

    /// Advance a bird one step and compose its pose.
    pub fn step_flight(&mut self, rig: &Rig, voxel: f32, inp: &flight::Input) {
        let Some(f) = self.flight.as_mut() else {
            return;
        };
        f.step(inp);
        self.prev = std::mem::take(&mut self.pose);
        self.pose = f.compose(rig, voxel);
        if self.prev.bones.len() != self.pose.bones.len() {
            self.prev = self.pose.clone();
        }
    }

    pub fn mobility(&self) -> f32 {
        self.life.as_ref().map_or(1.0, |l| l.mobility())
    }

    /// Advance one fixed step and compose the new pose.
    pub fn step(&mut self, rig: &Rig, voxel: f32, inp: &life::Input) {
        let Some(l) = self.life.as_mut() else { return };
        l.step(rig, voxel, inp);
        self.prev = std::mem::take(&mut self.pose);
        self.pose = l.compose(rig, voxel);
        if let Some(soft) = &rig.soft {
            self.pose.jiggle = self.jiggle.step(&self.pose, inp.pos, inp.yaw, soft.height * voxel, inp.dt);
        }
        if self.prev.bones.len() != self.pose.bones.len() {
            self.prev = self.pose.clone();
        }
    }
}

/// Yaw, then pitch, then roll.
pub fn bone_rot(e: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, e.y, e.x, e.z)
}

/// Each bone's joint position (metres, creature frame, from the model pivot)
/// and orientation. Parents come before children.
pub fn forward(rig: &Rig, pose: &Pose, voxel: f32, pivot: Vec3, out: &mut Vec<(Vec3, Quat)>) {
    out.clear();
    for (i, b) in rig.bones.iter().enumerate() {
        let r = if b.rigid { Quat::IDENTITY } else { pose.bones.get(i).map_or(Quat::IDENTITY, |e| bone_rot(*e)) };
        match b.parent.filter(|&p| p < i) {
            None => out.push(((b.joint - pivot) * voxel + pose.root, r)),
            Some(p) => {
                let (pp, pq) = out[p];
                let mut off = (b.joint - rig.bones[p].joint) * voxel;
                if let Some(&t) = pose.tuck.get(i).filter(|t| **t > 0.0) {
                    // Drawn in toward the body's centre, in the parent's frame.
                    off += (rig.bones[0].joint - b.joint) * voxel * t;
                }
                out.push((pp + pq * off, pq * r));
            }
        }
    }
}

/// Instances for a rigged creature: one per non-empty part. `at` is the
/// model pivot in the world (bob and ground lift included).
#[allow(clippy::too_many_arguments)]
pub fn push_parts(
    rig: &Rig,
    pose: &Pose,
    models: &[crate::models::Model],
    voxel: f32,
    scale: f32,
    // `head`: head, jaw and ears drawn this much larger again (a juvenile's
    // head is big for its body). Grown about each part's own joint, so the
    // head grows away from the neck; 1 for everything else.
    head: f32,
    pivot: Vec3,
    at: Vec3,
    yaw: f32,
    tint: [f32; 4],
    // Added after the tint multiplies (variety::Repaint): the named coat this
    // one wears, if any.
    shift: [f32; 3],
    fk: &mut Vec<(Vec3, Quat)>,
    out: &mut Vec<(usize, Instance)>,
) {
    push_parts_at(rig, 0, pose, models, voxel, scale, head, pivot, at, yaw, tint, shift, fk, out);
}

/// The same, for a rig whose bones index a block of models that was appended
/// somewhere else: the shooter's bots are built apart from the world's own
/// creatures, so their parts only know where they sit relative to each other
/// (`brain::avatar`).
#[allow(clippy::too_many_arguments)]
pub fn push_parts_at(
    rig: &Rig,
    base: usize,
    pose: &Pose,
    models: &[crate::models::Model],
    voxel: f32,
    scale: f32,
    head: f32,
    pivot: Vec3,
    at: Vec3,
    yaw: f32,
    tint: [f32; 4],
    shift: [f32; 3],
    fk: &mut Vec<(Vec3, Quat)>,
    out: &mut Vec<(usize, Instance)>,
) {
    forward(rig, pose, voxel * scale, pivot, fk);
    let yq = Quat::from_rotation_y(yaw);
    for (bi, (b, &(jp, q))) in rig.bones.iter().zip(fk.iter()).enumerate() {
        let model = b.model + base;
        let Some(pm) = models.get(model) else {
            continue;
        };
        if pm.mesh.quads.is_empty() {
            continue;
        }
        let s = if head != 1.0 && matches!(b.role, Role::Head | Role::Jaw | Role::Ear) {
            scale * head
        } else {
            scale
        };
        let mut w = at + yq * jp;
        // The parent's rotation, for the seam of a smooth part, which
        // follows it (mesh/decimate.rs): x, y, z of the quaternion, w >= 0.
        let pq = b.parent.and_then(|p| fk.get(p)).map_or(Quat::IDENTITY, |f| f.1);
        let pq = if pq.w < 0.0 { -pq } else { pq };
        let flesh = rig.soft.as_ref().map_or([[0.0; 4]; 3], |s| s.instance(rig, pose, &fk[..], voxel * scale, bi));
        // A faceted wing with a folded twin (facets.rs): as the fold closes
        // the spread wing shrinks into its shoulder and the twin, lying on
        // the flank, grows out of it, turning with the body. A rigid spread
        // wing can't stack its feathers the way a folded one does.
        // A wing tip on such a wing shrinks with it, toward the shoulder.
        // Any other bone's twin (the body: round standing, sleek in flight)
        // turns with the bone itself and takes over at once mid-fold, while
        // the wings are moving.
        let twin_of = |m: usize| models.get(m).and_then(|x| x.lod.as_ref()).and_then(|l| l.folded).map(|d| m + d);
        let twin = twin_of(model);
        let wing = b.role == Role::Wing;
        let on_twin = b.parent.filter(|&p| wing && twin_of(rig.bones[p].model + base).is_some());
        let f = pose.fold.clamp(0.0, 1.0);
        let grow = |a: f32, b: f32| {
            let t = ((f - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let mut s_spread = s;
        if let (Some(p), None) = (on_twin, twin) {
            let k = 1.0 - grow(0.45, 0.9);
            if k <= 0.01 {
                continue;
            }
            s_spread = s * k;
            w = at + yq * (fk[p].0 + (jp - fk[p].0) * k);
        }
        if let Some(k) = twin {
            let swap = if f >= 0.6 { 1.0 } else { 0.0 };
            s_spread = s * if wing { 1.0 - grow(0.45, 0.9) } else { 1.0 - swap };
            let s_fold = s * if wing { grow(0.3, 0.8) } else { swap };
            let tq = if b.parent.is_some() { pq } else { q };
            if let (Some(fm), true) = (models.get(k), s_fold > 0.01) {
                out.push((
                    k,
                    Instance {
                        pos_yaw: [w.x, w.y, w.z, yaw],
                        info: [fm.voxel * s_fold, fm.pivot.x, fm.pivot.y, fm.pivot.z],
                        tint,
                        rot: [tq.x, tq.y, tq.z, tq.w],
                        shift: [shift[0], shift[1], shift[2], 0.0],
                        flesh,
                        glow: [0.0, pq.x, pq.y, pq.z],
                        fade: [0.0; 4],
                    },
                ));
            }
            if s_spread <= 0.01 {
                continue;
            }
        }
        let inst = Instance {
            pos_yaw: [w.x, w.y, w.z, yaw],
            info: [pm.voxel * s_spread, pm.pivot.x, pm.pivot.y, pm.pivot.z],
            tint,
            rot: [q.x, q.y, q.z, q.w],
            shift: [shift[0], shift[1], shift[2], 0.0],
            flesh,
            glow: [0.0, pq.x, pq.y, pq.z],
            fade: [0.0; 4],
        };
        // Its feather cards (facets.rs `feathers`) ride on the same instance;
        // the renderer draws them up close only, and not at all with
        // `Settings::feathers` off.
        if let Some(k) = pm.lod.as_ref().and_then(|l| l.feathers).map(|d| model + d) {
            out.push((k, inst));
        }
        out.push((model, inst));
    }
}

/// Problems with a creature's rig, for `--validate`.
pub fn validate(c: &CreatureDef, out: &mut Vec<String>) {
    let what = format!("creature {}", c.name);
    if c.grid.iter().any(|n| !(32..=96).contains(n)) {
        out.push(format!("{what}: grid {:?}: each side must be 32 to 96 voxels", c.grid));
    }
    let big = c.grid != [32, 32, 32];
    if big && c.rig.is_none() {
        out.push(format!("{what}: a grid bigger than 32^3 needs a rig, since only a rig's parts are drawn"));
    }
    // A fifth value on a colour is how much of it is opaque (see-through
    // wings); it must be 0 to 1.
    for (name, v) in &c.colors {
        if v.get(4).is_some_and(|a| !(0.0..=1.0).contains(a)) {
            out.push(format!("{what}: colour {name}: the fifth value (opacity) must be 0 to 1"));
        }
    }
    if let Some(s) = &c.behaviour.settle {
        if c.behaviour.movement != crate::library::Movement::Flutter {
            out.push(format!("{what}: settle is only read for movement flutter"));
        }
        if s.fly[0] > s.fly[1] || s.rest[0] > s.rest[1] || s.fly[1] <= 0.0 || s.rest[1] <= 0.0 {
            out.push(format!("{what}: settle: fly and rest are [least, most] seconds"));
        }
    }
    let Some(rig) = &c.rig else { return };
    if rig.plan == Some(Plan::Flutterer) {
        out.push(format!("{what}: plan flutterer isn't built yet; it would move as a quadruped"));
    }
    for (name, a) in &rig.activities {
        for n in std::iter::once(name).chain(a.next.keys()) {
            if life::Act::parse(n).is_none() {
                out.push(format!("{what}: unknown activity {n}"));
            }
        }
    }
    if rig.bones.is_empty() {
        out.push(format!("{what}: rig has no bones"));
        return;
    }
    if big {
        // Each part must fit the 32^3 window it is meshed in.
        let resolve = |n: &str| Some(if n == "air" { 0 } else { 1 });
        let (_, whole) = crate::world::shape::compile_slots(&c.ops, c.grid, &resolve);
        let s = slice::slice(rig, &c.ops, &whole, slice::Dims(c.grid), &|_| true, c.voxel, c.half_w, c.height);
        for b in &s.oversize {
            out.push(slice::oversize_problem(&what, b));
        }
    }
    // A serpent is posed along a path, one point per bone (anim/spine.rs), so
    // its bones must be one line from the head.
    if rig.plan == Some(Plan::Serpent) {
        if rig.bones.len() < 4 {
            out.push(format!("{what}: a serpent needs at least four bones to bend"));
        }
        if !rig.bones.iter().enumerate().skip(1).all(|(i, b)| b.parent.as_deref() == Some(rig.bones[i - 1].name.as_str())) {
            out.push(format!("{what}: a serpent's bones must form one chain, each the child of the one before it"));
        }
    }
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for (i, b) in rig.bones.iter().enumerate() {
        if seen.insert(&b.name, i).is_some() {
            out.push(format!("{what}: bone {} named twice", b.name));
        }
        match (&b.parent, i) {
            (None, 0) => {}
            (None, _) => out.push(format!("{what}: bone {} has no parent (only the first bone is the root)", b.name)),
            (Some(p), _) => match seen.get(p.as_str()) {
                Some(&k) if k < i => {}
                _ => out.push(format!("{what}: bone {}: parent {p} must be listed before it", b.name)),
            },
        }
        if i > 0 && b.joint.is_none() {
            out.push(format!("{what}: bone {} needs a joint", b.name));
        }
        if let Some(j) = b.joint {
            if j.iter().zip(c.grid).any(|(v, n)| !(0.0..=n as f32).contains(v)) {
                out.push(format!("{what}: bone {}: joint outside the {:?} grid", b.name, c.grid));
            }
        }
        if let Some(s) = &b.side {
            if s != "l" && s != "r" {
                out.push(format!("{what}: bone {}: side must be l or r", b.name));
            }
        }
    }
    let mut bad = Vec::new();
    walk_parts(&c.ops, &mut |p| {
        if !seen.contains_key(p) && !bad.iter().any(|x: &String| x == p) {
            bad.push(p.to_string());
        }
    });
    for p in bad {
        out.push(format!("{what}: an op's part {p} is not a bone"));
    }
}

fn walk_parts(ops: &[Op], f: &mut dyn FnMut(&str)) {
    for op in ops {
        match op {
            Op::Box { part, .. }
            | Op::Walls { part, .. }
            | Op::Gable { part, .. }
            | Op::Ellipsoid { part, .. }
            | Op::Cylinder { part, .. }
            | Op::Log { part, .. }
            | Op::Disc { part, .. }
            | Op::Dish { part, .. }
            | Op::Segment { part, .. }
            | Op::Set { part, .. } => {
                if let Some(p) = part {
                    f(p);
                }
            }
            Op::RecolourBelow { .. } | Op::Recolour { .. } => {}
            Op::Repeat { ops, .. } => walk_parts(ops, f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain() -> Rig {
        let b = |name: &str, parent: Option<usize>, joint: [f32; 3]| Bone {
            name: name.into(),
            role: Role::Neck,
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
        Rig {
            plan: None,
            activities: HashMap::new(),
            floor: 0.0,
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
            bones: vec![b("body", None, [16.0, 10.0, 16.0]), b("neck", Some(0), [16.0, 12.0, 10.0]), b("head", Some(1), [16.0, 18.0, 10.0])],
        }
    }

    #[test]
    fn children_follow_their_parent() {
        let rig = chain();
        let mut out = Vec::new();
        // Pitch the neck a quarter turn: the head joint, 6 voxels above the
        // neck joint, swings round it and keeps its distance.
        let mut pose = Pose::rest(3);
        pose.bones[1] = Vec3::new(std::f32::consts::FRAC_PI_2, 0.0, 0.0);
        forward(&rig, &pose, 1.0, Vec3::new(16.0, 0.0, 16.0), &mut out);
        let (neck, head) = (out[1].0, out[2].0);
        assert!(((head - neck).length() - 6.0).abs() < 1e-4);
        assert!((head.y - neck.y).abs() < 1e-4, "head should be level with the neck joint after a 90 degree pitch");
        // Tilting the body moves both.
        let mut tilt = Pose::rest(3);
        tilt.bones[0] = Vec3::new(0.3, 0.0, 0.0);
        let mut out2 = Vec::new();
        forward(&rig, &tilt, 1.0, Vec3::new(16.0, 0.0, 16.0), &mut out2);
        assert!((out2[2].0 - out[2].0).length() > 0.1);
        assert!((out2[0].0 - Vec3::new(0.0, 10.0, 0.0)).length() < 1e-4, "the root joint stays put");
    }
}
