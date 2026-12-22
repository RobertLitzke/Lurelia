//! What a world's `world.json` parses into: `WorldDef` and the smaller blocks
//! it holds, and `Pos`, the way a place is written in a world's files.

use super::*;

/// The vehicles of a world.json that names none: the ATV goes anywhere.
pub fn default_vehicles() -> Vec<String> {
    vec!["atv".into()]
}

/// A world's `zoo` block (creatures/zoo.rs).
#[derive(Deserialize, Clone, Debug, Default)]
pub struct ZooDef {
    /// Creatures to pen, by name or by the name of an ancestor (`like`):
    /// "deer" takes in the elk and the mule deer. Empty is every creature.
    /// `VG_ZOO=name,name` overrides it.
    #[serde(default)]
    pub only: Vec<String>,
}

/// The dressing of a world's turfed river and lake banks (`bank_dress`).
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct BankDress {
    /// The plants set on the bank face, beyond what the biome there grows.
    /// They stand on ground too steep for them elsewhere.
    #[serde(default)]
    pub plants: Vec<BankPlant>,
    /// The material of the loose stone at the foot of a steep bank.
    #[serde(default)]
    pub foot: Option<String>,
    /// How much of the foot it covers, 0 to 1; 0.4 if left out.
    #[serde(default)]
    pub foot_share: Option<f32>,
}

/// One plant of a `BankDress`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct BankPlant {
    pub plant: String,
    /// Plants per square metre inside its patches, which cover about half
    /// the bank.
    pub density: f32,
    /// How far above the water it grows, metres, lowest and highest.
    pub rise: [f32; 2],
}

/// A world's own settings file (`worlds/<name>/world.json`).
#[derive(Deserialize, Clone, Debug)]
pub struct WorldDef {
    pub name: String,
    pub size_m: f32,
    #[serde(default = "default_height")]
    pub height_m: f32,
    pub sea_level_m: f32,
    pub seed: u32,
    /// Which generation of seed keys this world was laid out with. Leaving it
    /// out means the current one, which keys an event by its kind and year
    /// and a biome's plant, feature or collectible by its name. `1` is the
    /// older scheme, which counts an event's place in the year-sorted list
    /// and a use's place in its biome's list: adding one in the middle moved
    /// everything after it. The worlds written before the change say `1` so
    /// their land stays where it was; a new world should leave this out.
    #[serde(default)]
    pub seeds: Option<u32>,
    /// Bedrock bands by weight, e.g. [["basalt", 0.6], ["tuff", 0.4]].
    #[serde(default)]
    pub rock: Vec<(String, f32)>,
    /// Where the player starts, metres, and the compass bearing they face.
    #[serde(default)]
    pub spawn: Option<[f32; 2]>,
    /// The spawn as a place the chronicle found (`Pos`), for a world whose
    /// land is generated: it wins over `spawn`, and `spawn_bearing` turns
    /// with it.
    #[serde(default)]
    pub spawn_at: Option<Pos>,
    /// Metres above the bare ground the spawn point stands on, for a world
    /// whose spawn is inside a building rather than on the land. The ground
    /// at the spawn is the land under the structure, so a deck raised on a
    /// plinth needs to say so or the player is pushed up through the
    /// building and comes out on its roof. It is also the height every bot
    /// nav node measures from (`NavNode::up`).
    #[serde(default)]
    pub spawn_up: f32,
    #[serde(default)]
    pub spawn_bearing: f32,
    /// The biome used where no other matches.
    pub default_biome: String,
    /// The biome used under the sea where no other matches.
    #[serde(default)]
    pub seabed_biome: Option<String>,
    /// The library biomes this world may use. Every library biome competes
    /// for every cell, so a world names its own; leaving it out means all of them.
    #[serde(default)]
    pub biomes: Option<Vec<String>>,
    /// Rock formations by height, oldest (lowest) first: [material, base height
    /// in metres]. Each runs up to the next one's base. When given, bare rock
    /// shows these horizontal layers instead of the random `rock` bands.
    #[serde(default)]
    pub strata: Vec<(String, f32)>,
    /// How far (m) each strata boundary wanders up and down across the world,
    /// each by its own amount, so bands pinch and swell instead of running
    /// level and even everywhere. 0 (the default) keeps them flat.
    #[serde(default)]
    pub strata_swell: f32,
    /// Strata (by material name) that are level lines such as old water
    /// marks rather than rock beds: they stay put when beds swell or fold.
    #[serde(default)]
    pub strata_level: Vec<String>,
    /// How much of the cut banks of rivers and lakes is turfed over, 0 to 1:
    /// the face takes the biome's ground and earth in place of bare rock
    /// bands, from the water up to the lip (gen/column.rs `bank_map`). For
    /// green country; 0 (the default) leaves the strata showing, as a
    /// canyon or a chalk stream should.
    #[serde(default)]
    pub bank_turf: f32,
    /// What grows on those turfed banks and lies at their foot (flora.rs
    /// `dress_banks`, gen/column.rs `bank_material`). Read only where
    /// `bank_turf` is over 0.
    #[serde(default)]
    pub bank_dress: Option<BankDress>,
    /// Materials the mesher draws with bevelled edges in this world only, as
    /// if their library entry said `"facet": true`: every corner is placed by
    /// surface nets, so square edges get a chamfer and a one-voxel step (a
    /// stair, the stepped side of a blast hole) becomes a slanted face. The
    /// arenas use it on their walls and decks. Applied by
    /// `worldload::library_for`; B / `--blocky` still turns it off.
    #[serde(default)]
    #[allow(dead_code)] // read from the raw JSON by worldload, before a WorldDef exists
    pub round_edges: Vec<String>,
    /// How the menus show the world, where the folder's name in capitals is
    /// not it ("CTF Box" for `ctfbox`).
    #[serde(default)]
    #[allow(dead_code)] // read from the raw JSON by launch::info, without loading the world
    pub title: Option<String>,
    /// A sentence on what the place is, shown under the launch screen's list
    /// with the world picked. Left out, the opening of story.md is used.
    #[serde(default)]
    #[allow(dead_code)] // launch::info
    pub blurb: Option<String>,
    /// `false` keeps the world off the menus' list (a bench, a test);
    /// `--world` still opens it.
    #[serde(default)]
    #[allow(dead_code)] // launch::info
    pub listed: Option<bool>,
    /// How fast abandoned buildings decay here (1 a wet climate; a desert
    /// keeps its timber, about 0.35). Multiplies their age for decay, on top
    /// of the climate's `crumble` (world/ruin.rs).
    #[serde(default = "crate::defaults::one")]
    pub weathering: f32,
    /// How much moss old stonework grows (0 in a desert). Multiplies the
    /// climate's `moss` (world/ruin.rs).
    #[serde(default = "crate::defaults::one")]
    pub moss: f32,
    /// True: ruins weather by the climate where they stand, from their
    /// habitat's `ruin` block or, failing that, worked out from the
    /// habitat's `wet` and the world's warmth (world/ruin.rs). False (the
    /// default): only a biome's own `ruin` block changes anything.
    #[serde(default)]
    pub ruin_climate: bool,
    /// How much plant life takes ruins here, a multiplier on the climate's
    /// `overgrowth` (world/ruin.rs), so a world can keep its landmarks in
    /// view. 1 by default.
    #[serde(default = "crate::defaults::one")]
    pub overgrowth: f32,
    /// The parts of the year this world has, by name ("spring", "summer",
    /// "autumn", "winter"). The year turns from one to the next in that
    /// order, about once a day, and a world that names one season never
    /// turns at all. Leaving it out gives summer alone, which is every world
    /// the engine had before there were seasons.
    #[serde(default)]
    pub seasons: Vec<String>,
    /// The season a new game in this world opens in; the first its calendar
    /// has, going round from summer, if left out.
    #[serde(default)]
    pub start_season: Option<String>,
    /// The ways of playing this world allows, by name (modes.rs: walk,
    /// bike, glide, climb, rope, screenshot, camera). Leaving it out allows all.
    #[serde(default)]
    pub modes: Option<Vec<String>>,
    /// The games this world is built for, its own first: `["ctf", "team"]`
    /// (explore, deathmatch, team, ctf, race). The launch screen offers
    /// these and no others, and opens on the first. Left out, the world is
    /// one to explore, plus whatever its `shooter` and `race` blocks allow.
    /// Read by `launch::info`, before the world is loaded.
    #[serde(default)]
    #[allow(dead_code)]
    pub games: Vec<String>,
    /// The vehicles here, by library name (library/vehicles): `["sand_rail"]`.
    /// The first is the one U brings unless the launch screen picks another.
    /// Left out, the world has the ATV (`default_vehicles`); `[]` is no
    /// driving, whatever `modes` says.
    #[serde(default = "default_vehicles")]
    pub vehicles: Vec<String>,
    /// A race here (`RaceDef`): the launch screen offers RACE, and starts it.
    #[serde(default)]
    pub race: Option<RaceDef>,
    /// A zoo here (creatures/zoo.rs): every library creature (or the
    /// ones `only` names) in a pen of its own, in place of the biomes'
    /// animals.
    #[serde(default)]
    pub zoo: Option<ZooDef>,
    /// Height (m) above which ground turns to snow; default 72. A warm world
    /// with tall towers sets it out of reach.
    #[serde(default)]
    pub snow_line_m: Option<f32>,
    /// The sun's path here (sunpath.rs): the latitude and
    /// how the light falls. Latitude 42 if left out, the summer sun 62
    /// degrees up at noon.
    #[serde(default)]
    pub sun: Option<SunDef>,
    /// How plants are placed: "v1" (or left out) by each biome's list in
    /// order; "v2" by the ground each plant suits, tallest layer first, each
    /// layer shading the next (flora.rs `place_by_site`, docs/PLANTS.md).
    #[serde(default)]
    pub plants: Option<String>,
    /// Fill (placement v2 only): on top of what each biome lists, plants
    /// from the world's own pool (every plant some biome here lists) that
    /// suit the biome's habitat join it, at this share of its listed
    /// density, layer by layer. 0 or unset, the default: lists only.
    #[serde(default)]
    pub fill: Option<f32>,
    /// Draw each realm's look where it comes through (`RealmDef::ground`,
    /// `mist`): ground swaps in blobs, mist. Off unless set.
    #[serde(default)]
    pub realm_looks: bool,
    /// The realm the chronicle's strangeness (`Fields::strange`) stands
    /// for in this world: `bloom` (the skystone; the default), or `fae`
    /// where it is the faerie change (Hemlow), `dinosaur` where it is the
    /// old country (Saurischia).
    #[serde(default)]
    pub strange_realm: Option<String>,
    /// Which worlds its life comes from, as shares (`library/realms/`):
    /// `{"real": 0.5, "dinosaur": 0.5}`. Unset: all `real`. Read by fill,
    /// which draws only species of a biome's realms into it.
    #[serde(default)]
    pub realms: Option<std::collections::BTreeMap<String, f32>>,
    /// The glider's air here: `{"thermals": 0.2, "ridge_from": 180,
    /// "ridge_speed": 9}`. Thermals scale the engine's (1, the default);
    /// `ridge_from` is the bearing the ridge wind blows from, for a world
    /// whose cliffs the engine's own wind runs along rather than into.
    #[serde(default)]
    pub glide: Option<GlideDef>,
    /// Diamond dust: ice crystals sparkling in the air round you on clear
    /// days, as a rate (1 is a fair glitter; 0, the default, none).
    #[serde(default)]
    pub diamond_dust: f32,
    /// Snow on whatever faces up (tree tops, ledges, roofs) that never goes,
    /// 0 to 1, for a snowbound world; the season's own lying snow adds to it.
    #[serde(default)]
    pub snow_cover: f32,
    /// Rime in every animal's coat all year, 0 to 1: a pale blue frost
    /// patching the backs and tops of fur, feathers and bark, for a world
    /// where the cold never leaves the living (Jokulgil). Glowing parts
    /// stay clear. 0, the default, none.
    #[serde(default)]
    pub frost_coats: f32,
    /// The compass bearing, degrees, that a lured fx (`lure` in its def)
    /// drifts toward whatever the wind: up the valley to the ice. None, the
    /// default, and nothing is lured.
    #[serde(default)]
    pub lure_bearing: Option<f32>,
    /// How far the grass has gone over to straw whatever the season, 0 to 1,
    /// for a dry country (a steppe arena); the season's own straw adds to it.
    #[serde(default)]
    pub straw: f32,
    /// How strong the northern lights get on the best night (0 = never;
    /// world/aurora.rs). Each night draws its own share of it.
    #[serde(default)]
    pub aurora: f32,
    /// How strongly the ground mirrors the sky at a grazing angle in the heat
    /// of the day (0 = never, the default; 1 = a salt pan at noon): the
    /// far flat goes to sky-coloured water and what stands on it floats over
    /// its own upside-down image (post.wgsl `mirage`).
    #[serde(default)]
    pub mirage: f32,
    /// The sea's colour here; the engine's own jade-teal if left out.
    /// Biomes may give their own (`water`), at most two per world.
    #[serde(default)]
    pub water: Option<crate::library::WaterColour>,
    /// What it is like to be under that water (docs/UNDERWATER.md): how far
    /// you can see and how fast the sunlight fades with depth.
    #[serde(default)]
    pub underwater: Underwater,
    /// The tide (world/tide.rs): `{"range": 2.5}` is two and a half metres
    /// between high and low water, high at six. `sea_level_m` is high water.
    /// Leaving it out is a still sea; a world with no open sea reaching the
    /// edge of the map has none whatever this says.
    #[serde(default)]
    pub tide: Option<crate::world::tide::TideDef>,
    /// Waves breaking on the shore (world/surf.rs): `{"height": 1.2}` is
    /// breakers a little over a metre high on a fair day. Leaving it out is a
    /// sea that only laps.
    #[serde(default)]
    pub surf: Option<crate::world::surf::SurfDef>,
    /// Which kinds of day this world gets, and how often: kind name
    /// ("sun", "heat", "clouds", "rain", "snow", "fog") to a weight
    /// (world/weather.rs). A kind left out of a block that has anything in it
    /// never happens here, so a desert lists everything but snow. Leaving the
    /// block out gives every kind at its own default.
    #[serde(default)]
    pub weather: std::collections::BTreeMap<String, f32>,
    /// The kind of day a new game in this world opens on; the commonest kind
    /// its climate allows if left out.
    #[serde(default)]
    pub start_weather: Option<String>,
    /// The hour a new game in this world starts at (world/clock.rs, 5.2 to
    /// 18.8); mid-afternoon if left out. Hemlow starts in the evening.
    #[serde(default)]
    pub start_hour: Option<f32>,
    /// A map floating in open space (Starfall): no ground under it, the
    /// clock held at the hour it opens on, and the sky drawn black with
    /// stars all the way round, below the horizon too, with no clouds.
    #[serde(default)]
    pub space: bool,
    /// How hard this world pulls and toward what (world/gravity.rs):
    /// `{"g": 0.3}` is a third of the engine's own, and under 0.6 a body in
    /// the air can be steered. Leaving it out is the engine's own, straight
    /// down.
    #[serde(default)]
    pub gravity: crate::world::gravity::Gravity,
    /// The rules of the shooter played here (shooter/). A world with
    /// this block starts in a gun's hands; one without never gets a gun.
    #[serde(default)]
    pub shooter: Option<ShooterDef>,
    /// Pieces of the world that move: lifts, doors, a ferry
    /// (platforms.rs).
    #[serde(default)]
    pub platforms: Vec<crate::defs::land::PlatformDef>,
    /// Places that act on whoever steps into them: teleporters and jump
    /// pads (portals.rs).
    #[serde(default)]
    pub portals: Vec<crate::defs::land::PortalDef>,
    /// Added to every point before the land's noise is read (landmass,
    /// subside): a world trimmed after it was made, its features moved by
    /// minus this, keeps the same coast and islands under them.
    #[serde(default)]
    pub noise_at: [f32; 2],
    /// The worlds beside this one, which it is built to meet at its edges
    /// (`world/seam.rs`).
    #[serde(default)]
    pub neighbours: super::seam::Neighbours,
}

impl WorldDef {
    /// True when this world was laid out with the first seed scheme, whose
    /// keys count a thing's place in a list (see `seeds`).
    pub fn seeds_v1(&self) -> bool {
        self.seeds.unwrap_or(SEEDS_NOW) < 2
    }

    /// The parts of the year this world has: whatever `seasons` names, else
    /// the single `season` where an older world states one, else summer.
    pub fn calendar(&self) -> crate::world::season::Calendar {
        use crate::world::season::Calendar;
        if self.seasons.is_empty() {
            return Calendar::default();
        }
        Calendar::from_names(&self.seasons)
    }
}

/// world.json `glide`.
#[derive(Deserialize, Clone, Debug)]
pub struct GlideDef {
    #[serde(default)]
    pub thermals: Option<f32>,
    #[serde(default)]
    pub ridge_from: Option<f32>,
    #[serde(default)]
    pub ridge_speed: Option<f32>,
}

impl GlideDef {
    pub fn air(&self) -> crate::defs::land::GlideAir {
        let mut a = crate::defs::land::GlideAir::default();
        if let Some(t) = self.thermals {
            a.thermals = t;
        }
        if let Some(b) = self.ridge_from {
            // Blowing from the bearing, so toward its opposite (0 north = -z).
            let r = b.to_radians();
            a.ridge = glam::Vec2::new(-r.sin(), r.cos());
        }
        if let Some(s) = self.ridge_speed {
            a.ridge_speed = s;
        }
        a
    }
}

/// world.json `sun`: how the sun crosses this world's sky.
#[derive(Deserialize, Clone, Debug)]
pub struct SunDef {
    /// Degrees north; 42 if left out, which puts the summer sun 62 degrees
    /// up at noon. Each season then moves the sun (world/season.rs).
    #[serde(default)]
    pub latitude: Option<f32>,
    /// The lowest sun lighting and shadows are cast from (degrees). A low
    /// sun raises it so the snow is lit and shadows stay a sensible length.
    #[serde(default)]
    pub lift_deg: Option<f32>,
    /// How much wider the shadow filter spreads (1 = as built).
    #[serde(default)]
    pub shadow_soft: Option<f32>,
    /// How far the light is turned cold, 0 to 1: a pale sun, blue shade and
    /// sky, no golden grade (render/daylight.rs `chill`).
    #[serde(default)]
    pub cold: f32,
}

impl SunDef {
    pub fn path(&self) -> crate::sunpath::SunPath {
        let mut p = crate::sunpath::SunPath::DEFAULT;
        if let Some(l) = self.latitude {
            p.latitude = l;
        }
        if let Some(l) = self.lift_deg {
            p.lift_deg = l;
        }
        if let Some(s) = self.shadow_soft {
            p.shadow_soft = s;
        }
        p.cold = self.cold;
        p
    }
}

pub(super) fn default_true() -> bool {
    true
}

fn default_height() -> f32 {
    128.0
}

/// A place: coordinates in metres, a name (from the chronicle's `places`, or
/// one an event found: see `seat` and `glaciate`), or so far from a name.
///
/// The last is how anything built on land the generator shaped is placed:
/// `{"from": "fjord_head", "by": [30, -12]}` is 30 m east and 12 m north of
/// wherever the fjord's head came out. A found place may face a way (the
/// head of a fjord faces up its valley); with `as_if`, the offset is read as
/// drawn for a place facing that bearing and turned, in quarter turns, to
/// suit the way this one came out, so a village laid out for a shore to its
/// west still has the water at its feet.
#[derive(Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum Pos {
    At([f32; 2]),
    Named(String),
    Rel {
        from: String,
        by: [f32; 2],
        #[serde(default)]
        as_if: Option<f32>,
    },
    /// By a race track (world.json `race.track`): `along` metres round the
    /// lap from the start line, `left` or `right` metres off the centreline.
    Along {
        along: f32,
        #[serde(default)]
        left: f32,
        #[serde(default)]
        right: f32,
    },
}

/// Under the water of a world (world.json `underwater`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Underwater {
    /// Metres of water that hide about two thirds of what is behind them
    /// (the e-folding distance of the green channel; red fades sooner).
    pub visibility: f32,
    /// How fast direct sunlight fades with depth, per metre.
    pub light: f32,
}

impl Default for Underwater {
    fn default() -> Self {
        Underwater { visibility: 14.0, light: 0.16 }
    }
}
