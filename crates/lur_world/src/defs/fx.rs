//! The kinds of particle, as `library/fx/` gives them. fx/mod.rs throws them.

use serde::Deserialize;

/// How a particle is drawn.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// A soft round puff facing the camera: dust, smoke, mist, breath.
    #[default]
    Puff,
    /// A small solid square, turning: grit, chips of stone or wood.
    Chip,
    /// A line along its own flight: sparks, droplets.
    Streak,
    /// A flat oval that tumbles as it falls: a leaf, a petal.
    Leaf,
}

impl Shape {
    /// Solid shapes write depth and need no sorting; soft ones blend.
    pub fn solid(self) -> bool {
        matches!(self, Shape::Chip | Shape::Leaf)
    }

    pub fn code(self) -> u32 {
        match self {
            Shape::Puff => 0,
            Shape::Chip => 1,
            Shape::Streak => 2,
            Shape::Leaf => 3,
        }
    }
}

fn count_one() -> [u32; 2] {
    [1, 1]
}
fn white() -> [u8; 3] {
    [255, 255, 255]
}
fn cone() -> f32 {
    30.0
}
fn gravity() -> f32 {
    9.8
}
fn near_fade() -> f32 {
    1.2
}

/// One kind of particle and how a burst of it is thrown: a library entry
/// under `library/fx/`.
#[derive(Deserialize, Debug, Clone)]
pub struct FxDef {
    pub name: String,
    #[serde(default = "crate::defaults::one_u")]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    #[serde(default)]
    #[allow(dead_code)] // for an author reading the library
    pub notes: String,
    #[serde(default)]
    pub shape: Shape,
    /// How many a burst throws, fewest and most.
    #[serde(default = "count_one")]
    pub count: [u32; 2],
    /// Speed out along the burst's direction, m/s, slowest and fastest.
    #[serde(default)]
    pub speed: [f32; 2],
    /// How far from that direction a particle may leave, degrees: 0 is a
    /// jet, 90 a hemisphere, 180 everywhere.
    #[serde(default = "cone")]
    pub cone_deg: f32,
    /// Seconds each lives, shortest and longest.
    pub life: [f32; 2],
    /// Radius in metres at birth and at death.
    pub size: [f32; 2],
    /// Each particle's size is scaled by up to this much either way.
    #[serde(default)]
    pub size_jitter: f32,
    /// Downward pull, m/s². Negative rises (smoke, breath).
    #[serde(default = "gravity")]
    pub gravity: f32,
    /// How fast the air takes the speed off it, per second.
    #[serde(default)]
    pub drag: f32,
    /// How much it is carried by the wind, 0 to 1.
    #[serde(default)]
    pub wind: f32,
    /// How fast it drifts toward the world's `lure_bearing`, m/s, whatever
    /// the wind is doing: Jokulgil's lantern seeds go up the valley to the
    /// ice. Nothing on a world without one.
    #[serde(default)]
    pub lure: f32,
    /// Lands on the ground and lies there till its life is out, instead of
    /// falling through it.
    #[serde(default)]
    pub settle: bool,
    /// With `settle`: the share of its speed it keeps when it strikes the
    /// ground hard enough, bouncing up again rather than lying there, and
    /// tinkling as it does (`Fx::clinks`). 0 lies where it lands. A build
    /// from before it lets it lie at once.
    #[serde(default)]
    pub bounce: f32,
    /// The most of this kind alive at once; a new one past it takes the
    /// oldest one's place. 0 for no cap of its own (`MAX_PARTICLES` still
    /// holds).
    #[serde(default)]
    pub most: u32,
    /// A sideways swing as it falls, m/s: how a leaf comes down.
    #[serde(default)]
    pub flutter: f32,
    /// Its colour, sRGB. With `material` this multiplies the material's own
    /// colour instead, so white is the material as it is.
    #[serde(default = "white")]
    pub color: [u8; 3],
    /// Take the colour of the material the burst came off (the caller says
    /// which): grit from the ground it was kicked out of, chips from the wall.
    #[serde(default)]
    pub material: bool,
    /// Its opacity at birth, 0 to 1.
    #[serde(default = "crate::defaults::one")]
    pub alpha: f32,
    /// Gives its own light, a multiplier on its colour: sparks. Unlit.
    #[serde(default)]
    pub glow: f32,
    /// Gone within this many metres of the camera, so a puff at your feet or
    /// at the muzzle doesn't fill the view.
    #[serde(default = "near_fade")]
    pub near_fade: f32,
    /// A `leaf` drawn as a sheet of cloth instead: a big rectangle that
    /// rolls slowly about its middle and ripples in folds as it goes,
    /// rather than an oval spinning fast (Los Almendros' rising sheets).
    /// A key, not a shape, so builds from before it still draw a leaf.
    #[serde(default)]
    pub cloth: bool,
}
