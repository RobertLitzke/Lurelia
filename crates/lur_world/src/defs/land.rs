//! What world files say about the parts of a world that move or carry: its
//! platforms, portals, bat roosts and the air a glider flies in. The code
//! that runs them is in platforms.rs, portals.rs, creatures/roost.rs and
//! ride/glide.rs.

use crate::world::WIND;
use glam::Vec3;
use serde::Deserialize;

/// The ridge wind's usual speed, metres a second.
const WIND_SPEED: f32 = 7.0;

/// One platform as a world states it.
#[derive(Deserialize, Clone, Debug)]
pub struct PlatformDef {
    /// What to call it in warnings, and what a bot route will ask for by
    /// name once the brain can wait for a lift (brain/nav.rs).
    #[serde(default)]
    pub name: String,
    /// The middle of it, metres, `[x, z]`.
    pub at: [f32; 2],
    /// Its top surface at home, metres above the floor the world's own spawn
    /// point stands on (as `NavNode::up` and `PickupDef::up` are measured).
    #[serde(default)]
    pub up: f32,
    /// Width, thickness and depth in metres. Thickness is what a rider
    /// stands on top of; half a metre reads as a plate.
    pub size: [f32; 3],
    /// Where it goes from home, as offsets in metres, in order. One entry is
    /// the usual lift: up and back down again.
    #[serde(default)]
    pub path: Vec<[f32; 3]>,
    /// Metres a second.
    #[serde(default = "default_speed")]
    pub speed: f32,
    /// Seconds it rests at each end of the path.
    #[serde(default = "default_wait")]
    pub wait: f32,
    /// `stand` (the default), `near` or `loop`.
    #[serde(default)]
    pub trigger: String,
    /// How close a body has to be for the `near` trigger, metres.
    #[serde(default = "default_near")]
    pub near_m: f32,
    /// `up` is world metres, not metres above the world's spawn floor.
    ///
    /// A world states a lift's height against the spawn floor because that
    /// is the datum everything hand-written shares. A door the chronicle
    /// put on a hillside knows its own absolute height and nothing else, so
    /// it says so. Generated doors set it (`doors_in`), and a world may too:
    /// a ferry or a float on the sea knows the sea's height, not the spawn
    /// floor's.
    #[serde(default)]
    pub absolute: bool,
    /// The library material it is made of, which decides what standing on it
    /// costs: a pan of slag carries its `hurt` wherever it goes. Rock when
    /// left out.
    #[serde(default)]
    pub material: Option<String>,
    /// Its colour, sRGB bytes. Platforms are drawn as models, which are flat
    /// colours rather than textures, so the colour is stated rather than
    /// taken from the material. Plate grey when left out.
    #[serde(default)]
    pub colour: Option<[f32; 3]>,
    /// Gives its own light, 0 to about 1.5, as a material's `glow` does.
    #[serde(default)]
    pub glow: f32,
    /// A library structure drawn as its look instead of a plain plate
    /// (Bonebight's chain ferry): at most 32 voxels each way, centred over
    /// the plate, each material in its calm base colour. The plate (`size`)
    /// is still all that is solid, so make it the deck.
    #[serde(default)]
    pub model: Option<String>,
    /// Metres the model's bottom sits below the plate's: a hull under a deck.
    #[serde(default)]
    pub model_drop: f32,
    /// A faceted mesh drawn in place of `model`'s voxels, from
    /// `library/meshes/props/NAME.json` (anim/facets.rs `load_prop`), on the
    /// model's pivot. Older builds ignore it and draw the voxels.
    #[serde(default)]
    pub mesh: Option<String>,
    /// It floats: the whole path goes down with the tide, so a ferry stated
    /// at high water stays on the water at low.
    #[serde(default)]
    pub floats: bool,
}

fn default_speed() -> f32 {
    3.0
}
fn default_wait() -> f32 {
    2.0
}
fn default_near() -> f32 {
    3.0
}

#[derive(Deserialize, Clone, Debug)]
pub struct PortalDef {
    pub name: String,
    /// Metres, `[x, z]`.
    pub at: [f32; 2],
    /// Metres above the floor the world's own spawn point stands on.
    #[serde(default)]
    pub up: f32,
    /// How wide it reaches, metres.
    #[serde(default = "default_radius")]
    pub radius: f32,
    /// The portal a body entering this one is sent to, by name.
    #[serde(default)]
    pub to: Option<String>,
    /// The far end sends back here.
    #[serde(default)]
    pub both: bool,
    /// The exit direction: the way a body faces coming out of this portal,
    /// degrees clockwise from north. None for the most open way out.
    #[serde(default)]
    pub bearing: Option<f32>,
    /// Metres a second: a pad that throws whoever steps on it.
    #[serde(default)]
    pub push: Option<[f32; 3]>,
}

fn default_radius() -> f32 {
    1.0
}

/// A roost as the chronicle left it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct RoostDef {
    /// The ground at the mouth, metres.
    pub at: Vec3,
    /// Metres under `at` they come up from.
    pub depth: f32,
    /// Species indices into the world's species list are resolved at load;
    /// these are the names.
    pub species: Vec<String>,
    pub count: u32,
    /// Game hours the colony goes out between.
    pub hours: [f32; 2],
}

/// The air a world gives the glider (world.json `glide`): how strong its
/// thermals are, and the wind that makes ridge lift. The default is the
/// engine's own: full thermals and `WIND` at `WIND_SPEED`.
#[derive(Clone, Copy, Debug)]
pub struct GlideAir {
    pub thermals: f32,
    /// Which way the ridge wind blows (x, z), unit.
    pub ridge: glam::Vec2,
    pub ridge_speed: f32,
}

impl Default for GlideAir {
    fn default() -> Self {
        GlideAir {
            thermals: 1.0,
            ridge: glam::Vec2::new(WIND.x, WIND.y),
            ridge_speed: WIND_SPEED,
        }
    }
}
