//! A creature's rig and activities, as its library entry gives them. The
//! rig is built and moved in anim/.

use serde::Deserialize;
use std::collections::HashMap;

crate::util::named! {
    /// What a bone is, which decides how the motors move it (ANIMATION.md).
    pub enum Role {
        Root = "root",
        Spine = "spine",
        Neck = "neck",
        Head = "head",
        Jaw = "jaw",
        Tail = "tail",
        Leg = "leg",
        Arm = "arm",
        Wing = "wing",
        Ear = "ear",
    }
}

crate::util::named! {
    /// Body plans: posture tables and default activities. A rig that names
    /// none moves as a quadruped.
    pub enum Plan {
        Quadruped = "quadruped",
        Hopper = "hopper",
        Biped = "biped",
        Bird = "bird",
        Serpent = "serpent",
        Fish = "fish",
        Cetacean = "cetacean",
        Sprawler = "sprawler",
        /// Named in ANIMATION.md, with no motors yet: it moves as a quadruped.
        Flutterer = "flutterer",
        Ray = "ray",
        /// Eight legs out to the sides and two claws, walking sideways.
        Crab = "crab",
        /// A body and eight arms, each posed along a path of its own.
        Octopus = "octopus",
    }
}

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct RigDef {
    #[serde(default)]
    pub plan: Option<Plan>,
    /// Parents before children; the first bone is the root.
    pub bones: Vec<BoneDef>,
    /// Rows of the activity table that differ from the plan's defaults
    /// (life.rs): activity name -> { time: [lo, hi], next: { name: weight } }.
    #[serde(default)]
    pub activities: HashMap<String, ActDef>,
    /// How far the body tips back when it sits, radians: past about 1 the
    /// animal sits bolt upright on its haunches with its fore paws drawn up
    /// to its chest (a prairie dog or a meerkat on lookout). Left out, it
    /// sits the plan's usual way.
    #[serde(default)]
    pub sit_up: Option<f32>,
    /// How far a bird drawn in its perched stance tips its body forward in
    /// flight, radians, so it flies level; the head turns back up by the
    /// same so the bill still points ahead. Left out, it flies as drawn.
    #[serde(default)]
    pub fly_tip: Option<f32>,
    /// How far a bird's neck bones lean forward in flight, radians, so a
    /// long neck drawn upright stretches out ahead; the head turns back by
    /// the same. Only bones with the `neck` role move. Left out, the neck
    /// flies as drawn.
    #[serde(default)]
    pub fly_neck: Option<f32>,
    /// How far the body crouches as it feeds or drinks, a share of the hip
    /// height (0.08 bends the legs a little): a canid at a kill. Each leg
    /// bends at its middle joint to keep its foot where it stood (motors.rs
    /// `crouch`). Left out, it feeds standing.
    #[serde(default)]
    pub feed_crouch: Option<f32>,
    /// How far the head pitches down on the neck as it feeds, radians, in
    /// place of the graze motor's 0.55 (1.1 without a neck bone). Negative
    /// lifts it against the neck's drop: a canid's neck slopes forward at
    /// rest, so the same drop that brings a deer's muzzle down curls its
    /// head back under its chest.
    #[serde(default)]
    pub feed_head: Option<f32>,
    /// Planted feet and a gait with weight in it (lur_play anim/stride.rs),
    /// for two or four legs of one or two bones: each foot stays where it was set down while
    /// the body passes over it, and the head, hips and body answer the
    /// feet. `{}` takes the defaults. Left out, the legs swing from the
    /// motors' sine gait.
    #[serde(default)]
    pub stride: Option<StrideDef>,
}

/// A rig's `stride` block.
#[derive(Deserialize, Clone, Debug, Default, schemars::JsonSchema)]
pub struct StrideDef {
    /// How far the head nods as each forefoot lands at a walk, radians.
    /// Left out, 0.07: a horse's or a deer's nod. A canter nods deeper and
    /// a trot carries the head steady.
    #[serde(default)]
    pub nod: Option<f32>,
    /// How high a foot is lifted at a walk, a share of the hip height.
    /// Left out, 0.12. Faster gaits lift higher.
    #[serde(default)]
    pub lift: Option<f32>,
}

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct BoneDef {
    pub name: String,
    pub role: Role,
    #[serde(default)]
    pub parent: Option<String>,
    /// Joint position in model voxel units. The root's defaults to the centre
    /// of its voxels.
    #[serde(default)]
    pub joint: Option<[f32; 3]>,
    /// Boxes (`from` inclusive, `to` exclusive) whose voxels this bone takes
    /// from the root or from its parent.
    #[serde(default)]
    pub claims: Vec<[[i32; 3]; 2]>,
    /// "l" or "r".
    #[serde(default)]
    pub side: Option<String>,
    /// Leg pair, front to back (0 = front).
    #[serde(default)]
    pub pair: Option<u32>,
    /// Layers of the parent's voxels next to this part drawn with it too, to
    /// hide gaps when the joint bends.
    #[serde(default)]
    pub overlap: u32,
    /// How soft the part is, 0 rigid (the default) to 1 all flesh: it sags
    /// where the animal lies and lags as it moves (flesh.rs).
    #[serde(default)]
    pub flesh: f32,
    /// The bone's angles in flight, (pitch, yaw, roll) radians in its
    /// parent's frame, for a flier whose rest pose is standing on the ground
    /// (pterosaurs: forelimbs as legs, the wing finger folded up the arm).
    /// Flight opens toward these and beats on top of them (flight.rs).
    #[serde(default)]
    pub spread: Option<[f32; 3]>,
    /// Never turns on its joint: no motor moves it, so it stays where its
    /// parent puts it. For a piece split off only to fit the 32^3 window
    /// (the salt tortoise's shell quarters).
    #[serde(default)]
    pub rigid: bool,
    /// Baked as a smooth surface of its own instead of joined to the body,
    /// for a sheet that lies against other parts at rest and swings away
    /// from them (a pterosaur's wing panel, a frill over the shoulders).
    /// Where it touches the rest at rest there is no surface, so without
    /// this the parts it uncovers show holes (decimate.rs `bake_body`).
    #[serde(default)]
    pub loose: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Stand,
    Walk,
    Graze,
    Look,
    Sit,
    Lie,
    /// Off to the nearest water and head down at the edge (walk.rs finds the
    /// water; here it is a graze-like overlay once there).
    Drink,
}

/// Every activity, in the order of the enum (`Act as usize` indexes tables).
pub const ACTS: [Act; 7] = [Act::Stand, Act::Walk, Act::Graze, Act::Look, Act::Sit, Act::Lie, Act::Drink];

/// One number per activity, in ACTS order (an individual's habits).
pub type Habits = [f32; ACTS.len()];

impl Act {
    pub fn name(self) -> &'static str {
        match self {
            Act::Stand => "stand",
            Act::Walk => "walk",
            Act::Graze => "graze",
            Act::Look => "look",
            Act::Sit => "sit",
            Act::Lie => "lie",
            Act::Drink => "drink",
        }
    }
    pub fn parse(s: &str) -> Option<Act> {
        ACTS.iter().copied().find(|a| a.name() == s)
    }
}

/// One row of a species' activity table, as written in a rig's `activities`.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct ActDef {
    /// Seconds, low and high.
    pub time: [f32; 2],
    /// Activity name -> weight.
    #[serde(default)]
    pub next: HashMap<String, f32>,
}
