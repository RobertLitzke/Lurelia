//! Materials: what a voxel is made of, its texture recipe, and its colours.

use super::*;

crate::util::named! {
    /// The texture pattern verbs a recipe may name (`pattern`). What each
    /// paints is in lur_voxel_render's render/recipes.rs.
    pub enum TexPattern {
        Flat = "flat",
        Noise = "noise",
        Speckle = "speckle",
        Strata = "strata",
        Columns = "columns",
        Cracks = "cracks",
        Blotch = "blotch",
        Planks = "planks",
        Coursed = "coursed",
        Glass = "glass",
        Ripples = "ripples",
        Grain = "grain",
        Rings = "rings",
        Thatch = "thatch",
        Gravel = "gravel",
        Stars = "stars",
    }
}

crate::util::named! {
    /// The broad colour fields a material may take part in (`tint`).
    pub enum Tint {
        /// Like grass.
        Meadow = "meadow",
        Leaves = "leaves",
        /// Calm style only.
        Needles = "needles",
    }
}

/// When a `night_glow` lamp is lit.
#[derive(Deserialize, Clone, Copy, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LampDef {
    /// How dark it must be before it is lit: 0 at the first dusk, 1 at full night.
    #[serde(default)]
    pub dusk: f32,
    /// The hour it goes out, 21 to 25.5 (half past one in the morning), to the
    /// nearest three quarters; left out, dawn.
    #[serde(default)]
    pub until: Option<f32>,
}

impl LampDef {
    /// Six bits for the shader (scene.wgsl `lamp_lit`): sevenths of dusk, then
    /// the hour it goes out in steps of 0.75 from 21, 7 for never.
    pub fn bits(&self) -> u32 {
        let dusk = (self.dusk.clamp(0.0, 1.0) * 7.0).round() as u32;
        let until = self.until.map_or(7, |h| ((h - 21.0) / 0.75).round().clamp(0.0, 6.0) as u32);
        dusk | until << 3
    }
}

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct Recipe {
    /// Texture pattern verb.
    pub pattern: TexPattern,
    pub base: [f32; 3],
    #[serde(default)]
    pub alt: Option<[f32; 3]>,
    /// Pattern cells across one metre tile.
    #[serde(default = "default_scale")]
    pub scale: f32,
    #[serde(default = "crate::defaults::one")]
    pub contrast: f32,
    /// Colours for the calm style; the pattern is softened there automatically.
    #[serde(default)]
    pub calm: Option<CalmColours>,
}

pub(super) fn default_scale() -> f32 {
    4.0
}

/// How wide a patch of one coat is by default, in metres.
pub(super) fn default_blob() -> f32 {
    60.0
}

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct CalmColours {
    pub base: [f32; 3],
    #[serde(default)]
    pub alt: Option<[f32; 3]>,
    /// A different pattern verb for the calm style only.
    #[serde(default)]
    pub pattern: Option<TexPattern>,
    /// Scales the recipe's contrast in the calm style (crack lines included).
    #[serde(default)]
    pub contrast: Option<f32>,
    /// Pattern cells per metre in the calm style, when it differs.
    #[serde(default)]
    pub scale: Option<f32>,
}

/// One flower through a ground's grass (`bloom` in its file).
#[derive(Deserialize, Debug, Clone, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BloomDef {
    /// `white` (daisy), `blue` (lupine), `yellow` (balsamroot), `red`
    /// (paintbrush) or `orange` (poppy).
    pub flower: String,
    /// Share of the tufts that flower, on average.
    pub share: f32,
}

/// Small things lying or growing on a ground besides its own rule
/// (`scatter` in its file, mesh/sprites.rs `LITTER`): fallen leaves,
/// pebbles, shells, a clump of rushes. Not `deny_unknown_fields`, so a key
/// added here later leaves older builds reading the rest.
#[derive(Deserialize, Debug, Clone, schemars::JsonSchema)]
pub struct ScatterDef {
    /// The sprite, one of mesh/sprites.rs `LITTER` (`leaf_litter`,
    /// `pebbles`, `rushes`...). A name the build doesn't know is skipped.
    pub sprite: String,
    /// The chance a 1 m square of this ground holds one, on average. Broad
    /// patches tens of metres across run from none to twice this.
    pub share: f32,
    /// Only within this many metres above the water beside it (sea, lake
    /// or river): wrack and shells on a strand line, rushes at the edge.
    #[serde(default)]
    pub shore: Option<f32>,
}

/// How grass grows on a ground material (`grass` in its file). The defaults
/// are what every grass material had before: thin cover in the bare patches,
/// thick in the lush ones, and tufts from about a hand to knee high.
#[derive(Deserialize, Debug, Clone, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GrassDef {
    /// Share of columns with a tuft where the meadow noise is at its lowest.
    #[serde(default = "grass_sparse")]
    pub sparse: f32,
    /// Share of columns with a tuft where it is at its highest.
    #[serde(default = "grass_dense")]
    pub dense: f32,
    /// Height of the shortest grass, in the old minimum's units: 3.0 makes
    /// the short grass three times as tall. The long grass of a meadow adds
    /// 1.7 on top of it whatever this is.
    #[serde(default = "crate::defaults::one")]
    pub short: f32,
}

pub(super) fn grass_sparse() -> f32 {
    0.10
}

pub(super) fn grass_dense() -> f32 {
    0.85
}

/// A material's `sprites`: a rule by name, or a rule with a leaf shape.
#[derive(Deserialize, Clone, Debug, PartialEq, schemars::JsonSchema)]
#[serde(untagged)]
pub enum Sprites {
    Rule(String),
    Full {
        rule: String,
        #[serde(default)]
        shape: Option<String>,
    },
}

impl Sprites {
    pub fn rule(&self) -> &str {
        match self {
            Sprites::Rule(r) | Sprites::Full { rule: r, .. } => r,
        }
    }
    pub fn shape(&self) -> Option<&str> {
        match self {
            Sprites::Rule(_) => None,
            Sprites::Full { shape, .. } => shape.as_deref(),
        }
    }
}

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct MaterialDef {
    /// The id the entry asks for in its file (`"id"`), 17..254, or none.
    /// Each world keeps the ids its materials ask for where it can; entries
    /// without one (and any that clash in a world) take free ids at load.
    #[serde(rename = "id", default)]
    pub file_id: Option<u16>,
    /// The voxel id in the world being built, set by `Library::assign_ids`;
    /// 0 when this world has no room for it. Saves store names, not ids.
    #[serde(skip, default)]
    pub id: crate::world::material::Mat,
    /// Set on a material generated for a plant's coat (`coat_materials`):
    /// the material it was copied from, and the plant whose coat it is.
    /// Nothing in the library files sets either.
    #[serde(skip, default)]
    pub coat_of: Option<String>,
    #[serde(skip, default)]
    pub coat_plant: Option<String>,
    pub name: String,
    /// Names this material had before others were merged into it
    /// (`reedmace_head` into `cattail_head`). Anything that still names one,
    /// a save above all, gets this material: a world that reaches an old name
    /// reaches it, and `Library::material` and `matlib::id_of` answer to it.
    #[serde(default)]
    pub was: Vec<String>,
    /// The material this one is a variant of (inherit.rs), already merged
    /// in: its recipes merge key by key, and `shade` and `hue` repaint what it
    /// takes from the parent. A darker bed of the same rock, the same paint in
    /// another colour, the same texture with a flag of its own.
    #[serde(default)]
    #[allow(dead_code)] // read by the catalogue and people
    pub like: Option<String>,
    /// What grows on the material as sprites (mesh/sprites.rs `SPRITE_RULES`):
    /// `"grass"`, `"fern"`, `"needles"`, `"cattail head"`, or for leaves a
    /// shape as well, `{"rule": "leaves", "shape": "broad"}`. Left out, nothing
    /// grows on it, whatever it is called; a world's ground with a `grass`
    /// block still grows short dry tufts.
    #[serde(default)]
    pub sprites: Option<Sprites>,
    #[serde(default = "default_version")]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    /// Rock the mesher rounds like a tree crown (surface nets): free-standing
    /// natural forms such as hoodoos. Never for ground the land is made of.
    #[serde(default)]
    pub round: bool,
    /// What it is like to drive on (world/surface.rs: hardpack, rock,
    /// sand_wet, sand_soft, grass, mud, snow). Guessed from the name if
    /// left out.
    #[serde(default)]
    pub surface: Option<crate::world::surface::Surface>,
    /// Rounded rock drawn in flat facets like sloped ground, not soft blobs:
    /// the corners sit on the plain voxel surface (no blur) and the light
    /// is softened toward the face as on hillsides. Implies `round`.
    #[serde(default)]
    pub facet: bool,
    /// Faceted only where the surface is stepped: a corner where every face
    /// that meets it runs flat for two voxels (the edge of a box, a wall
    /// corner, the foot of a wall) stays square, and a staggered edge of
    /// one-voxel pieces is bevelled. For built things; implies `facet`. The
    /// arenas set it per world (`round_edges` in world.json).
    #[serde(default)]
    pub bevel_steps: bool,
    /// A door: it swings open where a body walks into it (lur_play
    /// platforms.rs). Left out, a material whose name starts `door_` is one.
    #[serde(default)]
    pub door: Option<bool>,
    /// Only the bright, blue-green specks of its texture give light, not the
    /// rock between them (glow-worm ceilings, the lantern film).
    #[serde(default)]
    pub glow_specks: bool,
    /// Its `glow` is a lamp behind it: dark by day, lit from dusk to dawn.
    #[serde(default)]
    pub night_glow: bool,
    /// With `night_glow`: when that lamp is lit, so a street's windows come
    /// on one by one through dusk and go out one by one. Left out, it burns
    /// from dusk to dawn.
    #[serde(default)]
    pub lamp: Option<LampDef>,
    /// An fx (`library/fx/`) that comes off this material on still evenings
    /// and through the night, wherever a plant or structure wears it near
    /// the camera: the arolla elders' lantern cones let go lantern seeds
    /// (fx/ambient.rs).
    #[serde(default)]
    pub sheds: Option<String>,
    /// An fx that falls off this material all day, every season, wherever
    /// a plant wears it near the camera: the petals of Xtabentun's groves,
    /// whose ipes never stop flowering (fx/ambient.rs `rain`).
    #[serde(default)]
    pub rains: Option<String>,
    /// It lights what is round it after dark, wherever a structure holds it
    /// (world/glow.rs). `glow` alone only makes the material itself bright.
    #[serde(default)]
    pub casts: Option<CastsDef>,
    /// A thin stem the mesher draws as an octagon instead of a square
    /// (vines, culms, canes, poles): the edges along the stem are bevelled.
    /// Default: the leaf of a vine and the stem of bamboo, canes or kelp.
    #[serde(default)]
    pub tube: Option<bool>,
    /// Ground that the mesher smooths into slopes.
    #[serde(default)]
    pub smooth: bool,
    /// Ground whose border with other ground is drawn sharp, not blended with
    /// noise (paving, road surfaces).
    #[serde(default)]
    pub crisp: bool,
    /// Thin growth that bodies pass through (hanging vines): drawn like any
    /// voxel, but physics never collides with it.
    #[serde(default)]
    pub passable: bool,
    /// A half-height block, like a slab: it fills the lower half of its
    /// voxel and leaves the upper half open, so a body standing on it
    /// stands an eighth of a metre up. The mesher draws it half height and
    /// physics stands on its top. Ray casts still treat it as a whole voxel.
    #[serde(default)]
    pub slab: bool,
    /// Flashes in the sun texel by texel. Default: the name contains "glass".
    #[serde(default)]
    pub glints: Option<bool>,
    /// Broad colour fields across the land: "meadow" (like grass), "leaves" or
    /// "needles" (calm style only). Default none.
    #[serde(default)]
    pub tint: Option<Tint>,
    /// The two colours this material drifts between across the land, tens of
    /// metres at a time: a meadow going from sage to dry ochre, a canopy from
    /// cool to warm. Declared as colours and shipped to the shader as the
    /// multiply that takes the material's own texture to each end, so a
    /// material need not match its drift to its pattern by hand.
    ///
    /// Without it a material takes the ramp its `tint` class gives it, which
    /// is the same ramp for every meadow in every world.
    #[serde(default)]
    pub drift: Option<Drift>,
    /// How thick and how long the grass tufts on this ground grow
    /// (mesh/sprites.rs). Without it a material whose name holds GRASS takes
    /// the defaults below: a thin steppe and a hay meadow grew alike. Any
    /// other ground that has one grows short dry tufts in its own colour.
    #[serde(default)]
    pub grass: Option<GrassDef>,
    /// One kind of wildflower standing through this ground's own grass: a
    /// `share` of the tufts (0 to 1, thicker and thinner in drifts) drawn as
    /// that `flower` instead. Kitehold's buried stream beds are prairie grass
    /// with lupine, paintbrush or poppies through it, so they read as waves
    /// of one colour in the tan grass, not as a different ground.
    #[serde(default)]
    pub bloom: Option<BloomDef>,
    /// Small things scattered over this ground on top of whatever its
    /// `sprites` rule grows (its grass keeps growing): a list of
    /// `{"sprite": "leaf_litter", "share": 0.3}`, each in patches of its own.
    #[serde(default)]
    pub scatter: Vec<ScatterDef>,
    /// Leaves or needles: the bike brushes through and a rope won't hold.
    /// Default: a plant material whose name says leaf, needle, frond,
    /// canopy, bush or shrub.
    #[serde(default)]
    pub foliage: Option<bool>,
    /// Water drawn as solid voxels (rivers): walking creatures keep out.
    #[serde(default)]
    pub water: bool,
    /// Flat ground that a shower floods from edge to edge instead of in
    /// puddles: a salt pan or a playa, where an inch of water turns the
    /// whole flat into a mirror of the sky (scene.wgsl `damp_ground`).
    #[serde(default)]
    pub floods: bool,
    /// How long it holds the wet after rain, against ordinary ground at 1:
    /// moss, peat and thatch hold it (2 or so) and stay dark for hours after
    /// the rest has dried; glass, metal and glazed tile shed it (0.3). The
    /// one number the surface wet (world/damp.rs) is read through on this
    /// material (scene.wgsl `damp_ground`, under the WET HOLDS experiment).
    #[serde(default)]
    pub holds: Option<f32>,
    /// Moss painted flat over its faces in patches: thickest on what faces
    /// up, streaking down the sides, thin under overhangs (scene.wgsl
    /// `moss_over`). No voxels are added, so bark and cliff rock take it
    /// without growing a crust. `{"share": 0.4}`, with `color` to change the
    /// moss from its olive green.
    #[serde(default)]
    pub moss: Option<MossDef>,
    /// A net of raised ridges over its top faces, metres across, on top of
    /// its own texture: the pressure ridges of a salt pan, the big polygons
    /// of a dry lake. The texture repeats every metre, so a crack pattern
    /// alone is one tone to the horizon (scene.wgsl `pans_over`).
    /// `{"size": 9}`, with `strength` 0 to 1 (0.5) for how plain it is.
    #[serde(default)]
    pub pans: Option<PansDef>,
    /// Grows the grass understory on its top faces (scene.wgsl
    /// `understory`). Default: the name says grass (world/named.rs).
    #[serde(default)]
    pub understory: Option<bool>,
    /// Bare rock to the site fields (site.rs: what grows where), as a
    /// granite dome or a basalt flow is and paving is not. Default: the
    /// name says a rock and no built thing (world/named.rs).
    #[serde(default)]
    pub rock: Option<bool>,
    /// Volcanic ground (cinders, ash, lava crust), which pioneers take
    /// after an eruption as after a fire. Default: the name says so
    /// (world/named.rs).
    #[serde(default)]
    pub volcanic: Option<bool>,
    /// How a foot meets it, for prints and footstep sounds
    /// (creatures/sign.rs): snow, mud, sand, litter, needles, moss, wood,
    /// gravel, grass, stone or soil. Default: read from the name.
    #[serde(default)]
    pub tread: Option<String>,
    /// See-through, like clear window glass: drawn over what stands behind
    /// it, which shows through, and lets the sun in. Still solid to walk
    /// into and to shoot. Inherited through `like`, so dark glass built on
    /// clear glass sets it false.
    #[serde(default)]
    pub see_through: bool,
    /// Its detail sprites grow under the sea as well as over it: eelgrass and
    /// the other drowned meadows, which are otherwise hidden at the
    /// waterline like land grass.
    #[serde(default)]
    pub underwater: bool,
    /// Its detail sprites lie flat on the sea's surface above where they
    /// grow, whatever the depth: lily pads and the other floating leaves.
    #[serde(default)]
    pub floating: bool,
    /// Gives its own light (bioluminescent moss, cave ceilings): drawn bright
    /// in shade and at night, strength 0 (none) to about 1.5.
    #[serde(default)]
    pub glow: f32,
    /// Damage a second to anything standing in it: molten slag, lava, acid.
    /// A property of the stuff rather than a hazard listed per world, so a
    /// pool of it bites wherever it is put -- the arena's own slag pit and
    /// an imported map's lava alike. 0 to 63; over about 20 is instant
    /// death rather than a thing to run across.
    #[serde(default)]
    pub hurt: f32,
    pub texture: Recipe,
    #[serde(default)]
    pub top: Option<Recipe>,
    #[serde(default)]
    pub bottom: Option<Recipe>,
}

impl MaterialDef {
    /// Whether this is a door (`door`).
    pub fn is_door(&self) -> bool {
        self.door.unwrap_or_else(|| self.name.starts_with("door_"))
    }
}

/// Moss painted over a material's faces (`MaterialDef::moss`).
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MossDef {
    /// Share of its faces under moss, 0 to 1.
    pub share: f32,
    /// The moss's colour (sRGB); default an olive moss green.
    #[serde(default)]
    pub color: Option<[u8; 3]>,
}

/// Ridges that divide a ground into big polygons (`pans`).
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PansDef {
    /// How far across one polygon is, metres (1 to 60).
    pub size: f32,
    /// How plain the ridges and the difference in tone between polygons
    /// are, 0 to 1; 0.5 if left out.
    #[serde(default)]
    pub strength: Option<f32>,
}

/// The light a glowing material throws on its surroundings (`casts`).
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CastsDef {
    /// How far it reaches, metres.
    pub reach: f32,
    /// How bright it is at the light: 1 is about open daylight on a grey day.
    pub strength: f32,
    /// Its colour, sRGB bytes; the texture's `base` when left out.
    #[serde(default)]
    pub colour: Option<[f32; 3]>,
    /// Voxels within this many metres of each other are one light.
    #[serde(default = "default_gap")]
    pub gap: f32,
    /// A flame: how much its light wavers, 0 (steady) to 1.
    #[serde(default)]
    pub flicker: f32,
    /// A soft halo in the air round it, metres across; 0 for none.
    #[serde(default)]
    pub halo: f32,
    /// It grows or burns by itself, so it stays lit in an empty ruin.
    #[serde(default)]
    pub always: bool,
}

fn default_gap() -> f32 {
    2.0
}

/// The ends of a material's broad colour field (`drift`), in sRGB bytes: one
/// pair for both styles, or a pair for each. A style with no pair of its own
/// falls back to the ramp its `tint` class gives it.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(untagged)]
pub enum Drift {
    Both([[f32; 3]; 2]),
    PerStyle {
        #[serde(default)]
        calm: Option<[[f32; 3]; 2]>,
        #[serde(default)]
        classic: Option<[[f32; 3]; 2]>,
    },
}

impl Drift {
    /// The pair for the calm style, and the pair for the classic one.
    pub fn pairs(&self) -> (Option<[[f32; 3]; 2]>, Option<[[f32; 3]; 2]>) {
        match self {
            Drift::Both(p) => (Some(*p), Some(*p)),
            Drift::PerStyle { calm, classic } => (*calm, *classic),
        }
    }
}

/// The colour of water: sRGB bytes where it is shallow (over sand, a metre
/// or two) and where it is deep.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, schemars::JsonSchema)]
pub struct WaterColour {
    pub shallow: [f32; 3],
    pub deep: [f32; 3],
    /// Still, murky water (a swamp, a bayou): no foam along the shore, less
    /// of the sky in it, and the bed lost a hand down. World water only.
    #[serde(default)]
    pub still: bool,
}

impl WaterColour {
    /// Linear RGB, w = 1 (set): (shallow, deep); deep's w is 2 for still water.
    pub fn linear(&self) -> ([f32; 4], [f32; 4]) {
        let f = |c: [f32; 3]| [(c[0] / 255.0).powf(2.2), (c[1] / 255.0).powf(2.2), (c[2] / 255.0).powf(2.2), 1.0];
        let mut d = f(self.deep);
        if self.still {
            d[3] = 2.0;
        }
        (f(self.shallow), d)
    }
}
