//! Cave kinds: what a hollow under the land is like, the way a biome says
//! what the land over it is like (`library/caves/`, docs/CAVES.md).
//!
//! A carving event (`lava_tube`, `passage`, `cenote`, a `network` with a
//! `height`) names one with `"cave"`, and every tube it lays carries it. The
//! kind then says how the hollow is shaped (its cross-section, how it pinches
//! and opens out along its length), what it is made of, what grows from its
//! roof and floor, how dark it is and what lives in it. A tube with no kind
//! is carved as it always was.
//!
//! Kinds inherit (`"like": "limestone_cave"`), and `shape`, `pacing` and
//! `light` merge key by key, so a new kind can be a few lines over an old one.

use super::*;

#[derive(Deserialize, Clone, Debug)]
pub struct CaveDef {
    pub name: String,
    #[serde(default = "default_version")]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    #[serde(default)]
    #[allow(dead_code)] // read by people
    pub notes: String,
    /// The kind this one starts from (inherit.rs); already merged in.
    #[serde(default)]
    #[allow(dead_code)] // read by the catalogue and people
    pub like: Option<String>,
    /// The cross-section and its roughness.
    #[serde(default)]
    pub shape: CaveShape,
    /// How the passage pinches and opens out along its length.
    #[serde(default)]
    pub pacing: CavePacing,
    /// The rock all round the hollow (an event's own `wall` wins).
    #[serde(default)]
    pub wall: Option<MatName>,
    /// The top of the floor: a skin a voxel or two deep (gravel, silt, ash).
    #[serde(default)]
    pub floor: Option<MatName>,
    /// What covers the roof in patches where the event names no lining of
    /// its own (glow-worms): all of a `passage`, a `cave_system`'s rooms.
    #[serde(default)]
    pub lining: Option<MatName>,
    /// What grows from the roof and the floor, generated as the hollow is
    /// carved (gen/cave.rs).
    #[serde(default)]
    pub formations: Vec<Formation>,
    /// Built in repeating bays (a crypt, a catacomb): arches across it,
    /// pillars where it is wide, niches in the walls.
    #[serde(default)]
    pub bays: Option<CaveBays>,
    #[serde(default)]
    pub light: CaveLight,
    /// What lives in it: wanted in place of the biome's lists while the
    /// player is in a cave of this kind.
    #[serde(default)]
    pub creatures: Vec<CreatureUse>,
}

/// The cross-section of a passage, as multiples of the event's radius `r`.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct CaveShape {
    /// Half-width across, times r.
    pub wide: f32,
    /// Half-height from the centre line up to the roof, times r.
    pub tall: f32,
    /// How far below the centre line the floor lies, times r. The floor is
    /// level across and does not move as the passage opens out, so what an
    /// event places on it stays put: 0.55 is where it has always been.
    pub floor: f32,
    /// Strata dip: the section leans this many metres sideways for each
    /// metre up, so one wall overhangs and the other steps back.
    pub tilt: f32,
    /// How far the wall wanders off its section, as a share of r.
    pub rough: f32,
    /// The size of the wall's bumps: the noise's frequency per metre.
    pub grain: f32,
    /// Ledges along both walls (a lava tube's benches, where the flow stood
    /// for a while): below `bench_at` (a share of the height from floor to
    /// roof) the passage is narrower by `bench` (a share of its width).
    pub bench: f32,
    pub bench_at: f32,
    /// Built rather than worn: the walls stand straight up to the centre
    /// line and a vault springs from there. It ends in a flat wall.
    pub vault: bool,
}

impl Default for CaveShape {
    fn default() -> Self {
        CaveShape { wide: 1.0, tall: 1.0, floor: 0.55, tilt: 0.0, rough: 0.18, grain: 0.35, bench: 0.0, bench_at: 0.3, vault: false }
    }
}

/// Pinch and release: the passage's size swings between `squeeze` and
/// `swell` times its radius, the swings `every` metres apart on average.
/// `rooms` makes the swell rarer and steeper: tight going that opens all at
/// once into a room.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct CavePacing {
    pub squeeze: f32,
    pub swell: f32,
    pub every: f32,
    /// 0: an even swing; toward 1, mostly squeeze with sudden rooms.
    pub rooms: f32,
}

impl Default for CavePacing {
    fn default() -> Self {
        CavePacing { squeeze: 1.0, swell: 1.0, every: 40.0, rooms: 0.0 }
    }
}

/// Masonry repeating along a passage, counted from where it begins, in
/// place of what noise would put there (world/cave_bays.rs).
#[derive(Deserialize, Clone, Debug)]
pub struct CaveBays {
    /// Metres from one arch to the next.
    #[serde(default = "default_bay")]
    pub every: f32,
    /// The dressed stone of the arches, pillars and slabs.
    pub mat: MatName,
    /// How thick an arch is along the passage and how far it stands out of
    /// the wall and vault, metres.
    #[serde(default = "default_arch")]
    pub arch: [f32; 2],
    /// A pillar's radius, metres: two rows stand where the passage is over
    /// `aisled` m wide. 0 for none.
    #[serde(default = "default_pillar")]
    pub pillar: f32,
    #[serde(default = "default_aisled")]
    pub aisled: f32,
    /// Niches in each bay of both walls: how wide, tall and deep, metres,
    /// and how many one over the other. 0 for none.
    #[serde(default = "default_niche")]
    pub niche: [f32; 3],
    #[serde(default = "default_rows")]
    pub rows: u32,
    /// The share of the niches closed by a slab, and what lies in some of
    /// the others.
    #[serde(default = "default_closed")]
    pub closed: f32,
    #[serde(default)]
    pub lies: Option<MatName>,
}

fn default_bay() -> f32 {
    3.0
}
fn default_arch() -> [f32; 2] {
    [0.5, 0.35]
}
fn default_pillar() -> f32 {
    0.4
}
fn default_aisled() -> f32 {
    5.5
}
fn default_niche() -> [f32; 3] {
    [1.75, 0.75, 0.75]
}
fn default_rows() -> u32 {
    2
}
fn default_closed() -> f32 {
    0.35
}

/// What grows in a cave. Each kind is drawn by gen/cave.rs.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// A drip: a stalactite from the roof and a blunter stalagmite under
    /// it, joined into a column where they would nearly meet.
    Drip,
    /// Short thin drips from the roof only (lavacicles, straws, icicles).
    Hang,
    /// Fallen roof: blocks lying on the floor, heaped toward the walls.
    Boulder,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Formation {
    pub form: Form,
    pub mat: MatName,
    /// Metres between the places one may grow (a grid, jittered).
    #[serde(default = "default_spacing")]
    pub spacing: f32,
    /// The share of those places that have one.
    #[serde(default = "default_chance")]
    pub chance: f32,
    /// Length from the roof (drip, hang) or size (boulder), metres.
    #[serde(default = "default_length")]
    pub length: [f32; 2],
    /// Radius at the root, metres.
    #[serde(default = "default_radius")]
    pub radius: [f32; 2],
    /// A drip's stalagmite as a share of its stalactite's length.
    #[serde(default = "default_stand")]
    pub stand: f32,
    /// The middle of the passage, as a share of its half-width, where
    /// nothing stands on the floor and what hangs leaves `headroom`.
    #[serde(default = "default_walk")]
    pub walk: f32,
    #[serde(default = "default_headroom")]
    pub headroom: f32,
}

fn default_spacing() -> f32 {
    3.0
}
fn default_chance() -> f32 {
    0.3
}
fn default_length() -> [f32; 2] {
    [0.5, 2.5]
}
fn default_radius() -> [f32; 2] {
    [0.25, 0.6]
}
fn default_stand() -> f32 {
    0.6
}
fn default_walk() -> f32 {
    0.4
}
fn default_headroom() -> f32 {
    2.2
}

/// How a cave of this kind is lit when nothing else lights it, and how
/// dark it is allowed to get (docs/CAVES.md "Darkness by kind").
#[derive(Deserialize, Clone, Debug, serde::Serialize)]
#[serde(default)]
pub struct CaveLight {
    /// The colour of the light the rock gives back with no sun on it.
    pub fill: [u8; 3],
    /// How bright that is, as a share of the open sky's own fill: 0.25 is
    /// a show cave, 0.05 a glow-worm grotto.
    pub level: f32,
    /// How much brighter the floor is than the roof (light comes from the
    /// passage ahead and bounces off the floor): 1 is even.
    pub floor_lift: f32,
    /// Fog colour and how thick it is, per metre.
    pub fog: [u8; 3],
    pub fog_density: f32,
    /// How wet the rock is, 0 to 1: darker and glossier.
    pub wet: f32,
    /// The brightness the eye settles on in here, as a multiple of the
    /// exposure outside: above 1 opens the eye up.
    pub exposure: f32,
}

impl Default for CaveLight {
    fn default() -> Self {
        CaveLight { fill: [150, 150, 150], level: 0.12, floor_lift: 1.3, fog: [20, 20, 22], fog_density: 0.01, wet: 0.3, exposure: 1.6 }
    }
}
