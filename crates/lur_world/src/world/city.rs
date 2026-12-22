//! Cities imported from map data (`city.json`). Buildings are drawn
//! straight from their footprint polygons when a chunk is generated: walls,
//! window bays by floor, a door on the side facing the street, flat roofs with
//! parapets, hipped and gabled roofs with eaves, porches, chimneys. Nothing is
//! compiled to a voxel array per building, so a city of tens of thousands of
//! buildings costs only its polygons. Street surfaces are decided per voxel
//! column from the street centrelines, so kerbs come out straight; bridge decks
//! and piers are drawn the same way.

use crate::world::material::Mat;
use super::fields::{Fields, BUCKET, CELL};
use crate::util::FxHashMap as HashMap;
use crate::world::chronicle::geom::{in_ring, seg_dist};
use crate::world::material::AIR;
use crate::world::town::junction::{Pad, Surface};
use glam::{Vec2, Vec3};
use serde::Deserialize;

// ---- the file the importer writes -----------------------------------------------------

#[derive(Deserialize, Default)]
pub struct CityFile {
    #[serde(default)]
    pub buildings: Vec<BuildingDef>,
    #[serde(default)]
    pub streets: Vec<StreetDef>,
    #[serde(default)]
    pub decks: Vec<DeckDef>,
    /// x, z, radius, top.
    #[serde(default)]
    pub piers: Vec<[f32; 4]>,
    #[serde(default)]
    pub areas: Vec<AreaDef>,
    /// x, z, plant name.
    #[serde(default)]
    pub trees: Vec<(f32, f32, String)>,
    /// Street name blades and other lettered signs (world/places.rs).
    #[serde(default)]
    pub signs: Vec<SignDef>,
    /// Named stretches of the map: neighbourhoods, parks, streets.
    #[serde(default)]
    pub regions: Vec<RegionDef>,
    /// Junction pads (towns on plan 2), each surface a material name: read
    /// before the street strips.
    #[serde(default)]
    pub pads: Vec<Pad<String>>,
}

/// One sign the importer places: the post goes in as a structure and the
/// board and its lettering are drawn as plates.
#[derive(Deserialize)]
pub struct SignDef {
    pub at: [f32; 2],
    /// The compass bearing the front of the board faces.
    #[serde(default)]
    pub bearing: f32,
    /// A style in `library/signs/`.
    pub style: String,
    pub text: Vec<String>,
}

/// A named area, as a ragged circle or an outline.
#[derive(Deserialize)]
pub struct RegionDef {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub poly: Vec<[f32; 2]>,
    #[serde(default)]
    pub at: Option<[f32; 2]>,
    #[serde(default)]
    pub radius: f32,
    /// How far inside before the HUD names it; a tenth of the way across by
    /// default.
    #[serde(default)]
    pub inside: Option<f32>,
}

/// What a city is made of, and what to make of it instead: a library entry in
/// `library/cities/`, named by the `city` event (`"kit": "faerie"`, else
/// `modern`). The roles are the materials the drawing code asks for by job
/// rather than by name; `remap` catches the names the import file chooses for
/// itself, building by building, which no role covers. A theme is a kit with
/// `"like": "modern"`, a remap and a little ivy -- the same entry either way,
/// so there is nothing a world can set here that another world cannot reuse.
#[derive(Deserialize, Clone, Debug)]
#[allow(dead_code)] // like/version/introduced_by: see below
pub struct Kit {
    #[serde(default)]
    pub name: String,
    /// The kit this one starts from, and the library bookkeeping every entry
    /// carries (library/README.md). Nothing here reads them: `like` is
    /// resolved before the entry is parsed (inherit.rs), and the other two
    /// are for the catalogue. They are fields rather than skipped keys so a
    /// misspelt one is still reported.
    #[serde(default)]
    pub like: Option<String>,
    #[serde(default)]
    pub version: Option<u32>,
    #[serde(default)]
    pub introduced_by: Option<String>,
    /// Road surfaces and the paved areas between them.
    #[serde(default = "d_road")]
    pub road: String,
    #[serde(default = "d_pavement")]
    pub pavement: String,
    /// Window panes, and roof vents and other metalwork.
    #[serde(default = "d_glass")]
    pub glass: String,
    #[serde(default = "d_metal")]
    pub metal: String,
    /// A bridge: the deck underneath, its surface, and the railing.
    #[serde(default = "d_deck")]
    pub deck: String,
    #[serde(default = "d_road")]
    pub deck_top: String,
    #[serde(default = "d_rail")]
    pub rail: String,
    #[serde(default = "d_chimney")]
    pub chimney: String,
    #[serde(default = "d_porch")]
    pub porch_floor: String,
    /// Front doors, one per building by its own roll.
    #[serde(default = "d_doors")]
    pub doors: Vec<String>,
    /// What a building stands on where its floor is above the ground.
    #[serde(default = "d_plinths")]
    pub plinths: Vec<String>,
    /// Library names swapped for others: materials (walls, roofs, roads) and
    /// street tree species alike.
    #[serde(default)]
    pub remap: HashMap<String, String>,
    /// How far ivy climbs the walls, 0 none to 1 most walls covered.
    #[serde(default)]
    pub ivy: f32,
    /// The ivy material (name it with LEAVES so it grows leaf sprites).
    #[serde(default)]
    pub ivy_mat: Option<String>,
    /// Extra street trees: each tree in the import gets this many more beside it
    /// along its row (0.5 = every other one doubles).
    #[serde(default)]
    pub tree_boost: f32,
    /// What a generated town (`town` event, `world/town/`) is made of.
    #[serde(default)]
    pub town: TownKit,
    /// What shows through the windows.
    #[serde(default)]
    pub rooms: RoomKit,
    /// What stands on the streets of a generated town and hangs on its houses.
    #[serde(default)]
    pub dress: DressKit,
    /// Who lives in a generated town (world/town/life.rs).
    #[serde(default)]
    pub folk: super::town::life::FolkKit,
    /// How a plan 2 town's houses are built (`dwelling`).
    #[serde(default)]
    pub look: super::dwelling::Look,
}

/// Street lamps, cafe tables, shop signs and window boxes
/// (`chronicle/events/town_dress.rs`). Whatever a kit leaves out, its towns
/// go without, but for `fronts`, which has a little of everything.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct DressKit {
    /// The structure that lights the streets, and metres between two.
    pub lamp: Option<String>,
    pub lamp_gap: f32,
    /// Structures for a table and its chairs, and materials for their `cloth`
    /// slot (one to a cafe).
    pub cafes: Vec<String>,
    pub cafe_cloth: Vec<String>,
    /// Sign styles: the name over a shopfront, one hung out from the wall,
    /// and a board standing by the tables. Their `centre_m` is above the
    /// shop's floor.
    pub fascia: Option<String>,
    pub hanging: Option<String>,
    pub board: Option<String>,
    /// What the shops and cafes are called; `|` starts a new line.
    pub shop_names: Vec<String>,
    pub cafe_names: Vec<String>,
    /// Window boxes: what share of the houses have them, what they are made
    /// of and the flowers in them (one kind to a house).
    pub boxes: f32,
    pub box_mat: Option<String>,
    pub flowers: Vec<String>,
    /// Structures put out against the front of each type of building
    /// (`town::massing::Type::key`; `house` for a library house), and the
    /// share of buildings that have any.
    pub clutter: HashMap<String, Vec<String>>,
    pub cluttered: f32,
    /// Structures for the yard behind a house, and the share that have one.
    pub yard: Vec<String>,
    pub yards: f32,
    /// What stands in the middle of a square, the market's first, and the
    /// stalls round it.
    pub centre: Vec<String>,
    pub stalls: Vec<String>,
    /// What the fronts of the houses have on and by them.
    pub fronts: FrontKit,
}

/// The small things on a house's front (`fit_fronts`): each number is the
/// share of the houses that have it, each list what it is made of, one to a
/// house. Only buildings with a make (plan 2 towns) have any.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct FrontKit {
    /// A step up to the door, standing out into the street.
    pub stoops: f32,
    /// Its stone: one that isn't `smooth`, or the step slumps to a ramp.
    pub step_mats: Vec<String>,
    /// A mat at the door.
    pub mats: f32,
    pub mat_mats: Vec<String>,
    /// A lantern on the wall beside the door, lit after dark.
    pub lanterns: f32,
    pub lantern_mat: String,
    pub bracket: String,
    /// A box for the post on the other side of it.
    pub mail: f32,
    pub mail_mats: Vec<String>,
    /// Pots by the door and along the wall, and what grows in them.
    pub pots: f32,
    pub pot_mats: Vec<String>,
    pub plants: Vec<String>,
    /// Ivy up the wall.
    pub ivied: f32,
    pub ivy_mat: String,
}

impl Default for FrontKit {
    fn default() -> Self {
        let all = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        FrontKit {
            stoops: 0.3,
            step_mats: all(&["stone_tiles", "stone_tiles", "brick_brown"]),
            mats: 0.4,
            mat_mats: all(&["straw_bound", "kite_cloth_red", "canvas", "kite_cloth_indigo"]),
            lanterns: 0.4,
            lantern_mat: "lantern_glass".into(),
            bracket: "timber_frame".into(),
            mail: 0.4,
            mail_mats: all(&["kite_cloth_red", "kite_cloth_green", "kite_cloth_indigo", "rust_iron"]),
            pots: 0.4,
            pot_mats: all(&["terracotta", "terracotta", "door_wood"]),
            plants: all(&["geranium_flowers", "hedge_leaves", "rose_flowers", "fern"]),
            ivied: 0.12,
            ivy_mat: "ivy_leaves".into(),
        }
    }
}

impl FrontKit {
    fn materials(&self) -> impl Iterator<Item = &String> {
        self.mat_mats.iter().chain(&self.step_mats).chain(&self.mail_mats).chain(&self.pot_mats).chain(&self.plants).chain([&self.lantern_mat, &self.bracket, &self.ivy_mat])
    }
}

impl DressKit {
    /// The materials named.
    pub fn materials(&self) -> impl Iterator<Item = &String> {
        self.cafe_cloth.iter().chain(&self.box_mat).chain(&self.flowers).chain(self.fronts.materials())
    }
}

/// The materials of the rooms behind a building's windows (`room_voxel`).
/// Each building draws its own from the lists; the lamp list is drawn from
/// room by room, one name for each time the lights go on and off.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct RoomKit {
    /// Walls and ceiling of a room nobody lights.
    pub wall: String,
    /// The same where a lamp is lit after dark (`MaterialDef::lamp`).
    pub lamps: Vec<String>,
    /// The lamps and the hearth of a room that can be gone into: lit at
    /// every hour, since there is no daylight in there.
    pub hall_lamp: String,
    pub floors: Vec<String>,
    /// Tables, shelves and beds.
    pub wood: Vec<String>,
    /// Curtains, blinds and bedding.
    pub cloth: Vec<String>,
    /// What stands on shelves and in shop windows.
    pub goods: Vec<String>,
}

impl Default for RoomKit {
    fn default() -> Self {
        let all = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        RoomKit {
            wall: "room_plaster".into(),
            lamps: all(&["room_lamp_early", "room_lamp_evening", "room_lamp_late", "room_lamp_night"]),
            hall_lamp: "hall_lamp".into(),
            floors: all(&["weathered_planks", "maple_planks", "stone_tiles"]),
            wood: all(&["door_wood", "oak_post", "maple_planks"]),
            cloth: all(&["canvas", "kite_cloth_white", "kite_cloth_red", "kite_cloth_green", "kite_cloth_indigo", "kite_cloth_saffron"]),
            goods: all(&["kite_cloth_red", "kite_cloth_saffron", "kite_cloth_green", "kite_cloth_indigo", "straw_bound", "trim_white"]),
        }
    }
}

/// The materials of a generated town, by district style (`grid`, `radial`,
/// `maze`, `suburb`, `village`) where a style changes them. Each list is
/// drawn from at random, so a material named twice comes up twice as often.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct TownKit {
    #[serde(default)]
    pub walls: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub roofs: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub trims: Vec<String>,
    /// Street surfaces: by rank (`main`, `ring`, `street`, `lane`, `close`,
    /// `alley`, `country`), or `<style>_<rank>` for one style only
    /// (`maze_lane`).
    #[serde(default)]
    pub streets: HashMap<String, String>,
    #[serde(default)]
    pub plaza: Option<String>,
    /// A flat roof's covering.
    #[serde(default)]
    pub flat_roof: Option<String>,
    /// The church's walls.
    #[serde(default)]
    pub church: Option<String>,
    /// Street trees (the first) and park trees (any).
    #[serde(default)]
    pub trees: Vec<String>,
    /// Route kits (`library/kits/`) for the field walls, the rail fences and
    /// the town wall.
    #[serde(default)]
    pub field_wall: Option<String>,
    #[serde(default)]
    pub rail: Option<String>,
    #[serde(default)]
    pub town_wall: Option<String>,
    /// Back-yard and garden fences.
    #[serde(default)]
    pub garden: Option<String>,
    /// Hedges between fields.
    #[serde(default)]
    pub hedge: Option<String>,
    /// Library structures for the sheds and shacks in field corners
    /// (`field_shed` and `field_shack` where the kit names none).
    #[serde(default)]
    pub shacks: Vec<String>,
    /// What may stand in the middle of a court (plan 2 towns): `"tree"`,
    /// one of `trees` in a small bed, or a library structure's name. Left
    /// out: a tree, or a well where the kit has no trees.
    #[serde(default)]
    pub court: Vec<String>,
    /// The treads of a stepped lane (plan 2 towns); left out, the lane's
    /// own surface.
    #[serde(default)]
    pub steps: Option<String>,
}

/// What a town or a farm is made of where its kit names nothing. A world
/// reaches the ones its kit needs (`TownKit::defaults_used`).
pub mod town_default {
    pub const PLAZA: &str = "stone_tiles";
    pub const WALL: &str = "stucco_tan";
    pub const ROOF: &str = "slate";
    pub const TRIM: &str = "trim_white";
    pub const TREE: &str = "street_maple";
    pub const STREET: &str = "road_asphalt";
    pub const DRIVE: &str = "pavement";
    /// Route kits.
    pub const FIELD_WALL: &str = "fieldstone_wall";
    pub const FENCE: &str = "timber_fence";
    pub const TOWN_WALL: &str = "dry_stone_wall";
    pub const HEDGE: &str = "hedgerow";
    /// Sheds in field corners.
    pub const SHACKS: [&str; 2] = ["field_shed", "field_shack"];
    /// The region a town paints over its parks, for a biome to take.
    pub const PARK_REGION: &str = "city_park";
}

/// The district styles a kit's `walls` and `roofs` are keyed by.
pub const STYLE_KEYS: [&str; 6] = ["grid", "radial", "maze", "suburb", "village", "ribbon"];

impl TownKit {
    pub fn plaza_mat(&self) -> &str {
        self.plaza.as_deref().unwrap_or(town_default::PLAZA)
    }
    /// The wall materials for a district style: the first of `lists` (the
    /// event's own, then usually the kit's `walls`) that has any for it.
    pub fn walls_for(lists: &[&HashMap<String, Vec<String>>], style: &str) -> Vec<String> {
        Self::list_for(lists, style, town_default::WALL)
    }
    /// The roof materials for a district style, as `walls_for`.
    pub fn roofs_for(lists: &[&HashMap<String, Vec<String>>], style: &str) -> Vec<String> {
        Self::list_for(lists, style, town_default::ROOF)
    }
    fn list_for(lists: &[&HashMap<String, Vec<String>>], style: &str, or: &str) -> Vec<String> {
        lists.iter().find_map(|l| l.get(style).filter(|l| !l.is_empty())).cloned().unwrap_or_else(|| vec![or.to_string()])
    }
    pub fn trim_list(&self) -> Vec<String> {
        if self.trims.is_empty() {
            vec![town_default::TRIM.to_string()]
        } else {
            self.trims.clone()
        }
    }
    /// Street trees (the first), park trees (any) and hedgerow trees (the last).
    pub fn tree_list(&self) -> Vec<String> {
        if self.trees.is_empty() {
            vec![town_default::TREE.to_string()]
        } else {
            self.trees.clone()
        }
    }
    pub fn shack_list(&self) -> Vec<String> {
        if self.shacks.is_empty() {
            town_default::SHACKS.iter().map(|s| s.to_string()).collect()
        } else {
            self.shacks.clone()
        }
    }
    pub fn field_wall_kit(&self) -> &str {
        self.field_wall.as_deref().unwrap_or(town_default::FIELD_WALL)
    }
    pub fn rail_kit(&self) -> &str {
        self.rail.as_deref().unwrap_or(town_default::FENCE)
    }
    pub fn garden_kit(&self) -> &str {
        self.garden.as_deref().unwrap_or(town_default::FENCE)
    }
    pub fn town_wall_kit(&self) -> &str {
        self.town_wall.as_deref().unwrap_or(town_default::TOWN_WALL)
    }
    pub fn hedge_kit(&self) -> &str {
        self.hedge.as_deref().unwrap_or(town_default::HEDGE)
    }
    /// The route kits this kit names for its walls, fences and hedges.
    pub fn route_kits(&self) -> impl Iterator<Item = &String> {
        [&self.field_wall, &self.rail, &self.town_wall, &self.garden, &self.hedge].into_iter().flatten()
    }

    /// The `town_default` entries a town or farm of this kit falls back on:
    /// one for each role the kit leaves out. Walls and roofs count as left
    /// out unless every district style has its own.
    pub fn defaults_used(&self) -> Vec<&'static str> {
        use town_default::*;
        let partial = |m: &HashMap<String, Vec<String>>| STYLE_KEYS.iter().any(|k| m.get(*k).is_none_or(|l| l.is_empty()));
        let mut out = Vec::new();
        let mut want = |left_out: bool, name: &'static str| {
            if left_out {
                out.push(name);
            }
        };
        want(self.plaza.is_none(), PLAZA);
        want(partial(&self.walls), WALL);
        want(partial(&self.roofs), ROOF);
        want(self.trims.is_empty(), TRIM);
        want(self.trees.is_empty(), TREE);
        want(self.field_wall.is_none(), FIELD_WALL);
        want(self.rail.is_none() || self.garden.is_none(), FENCE);
        want(self.town_wall.is_none(), TOWN_WALL);
        want(self.hedge.is_none(), HEDGE);
        out
    }
}

fn d_road() -> String {
    "road_asphalt".into()
}
fn d_pavement() -> String {
    "pavement".into()
}
fn d_glass() -> String {
    "window_glass".into()
}
fn d_metal() -> String {
    "roof_vent".into()
}
fn d_deck() -> String {
    "concrete".into()
}
fn d_rail() -> String {
    "bridge_steel".into()
}
fn d_chimney() -> String {
    "brick_brown".into()
}
fn d_porch() -> String {
    "door_wood".into()
}
fn d_doors() -> Vec<String> {
    ["door_wood", "door_red", "door_blue", "door_green", "door_black", "door_yellow", "door_black"]
        .map(String::from)
        .to_vec()
}
fn d_plinths() -> Vec<String> {
    ["concrete", "brick_brown", "fieldstone"].map(String::from).to_vec()
}

impl Default for Kit {
    fn default() -> Self {
        serde_json::from_str("{}").expect("every field of a city kit has a default")
    }
}

impl Kit {
    /// Every library name this kit reaches, for validation and for a world's
    /// material ids (`worldload::reach`).
    pub fn names(&self) -> impl Iterator<Item = &String> {
        [
            &self.road,
            &self.pavement,
            &self.glass,
            &self.metal,
            &self.deck,
            &self.deck_top,
            &self.rail,
            &self.chimney,
            &self.porch_floor,
        ]
        .into_iter()
        .chain(self.doors.iter())
        .chain(self.plinths.iter())
        .chain(self.ivy_mat.iter())
        .chain(self.remap.values())
        .chain(self.town.walls.values().flatten())
        .chain(self.town.roofs.values().flatten())
        .chain(self.town.trims.iter())
        .chain(self.town.streets.values())
        .chain(self.town.plaza.iter())
        .chain(self.town.flat_roof.iter())
        .chain(self.town.church.iter())
        .chain(self.town.trees.iter())
        .chain(self.town.steps.iter())
        .chain(std::iter::once(&self.rooms.wall))
        .chain(self.rooms.lamps.iter())
        .chain(std::iter::once(&self.rooms.hall_lamp))
        .chain(self.rooms.floors.iter())
        .chain(self.rooms.wood.iter())
        .chain(self.rooms.cloth.iter())
        .chain(self.rooms.goods.iter())
        .chain(self.dress.materials())
    }
}

#[derive(Deserialize)]
pub struct BuildingDef {
    pub id: u64,
    pub style: String,
    pub poly: Vec<[f32; 2]>,
    #[serde(default)]
    pub holes: Vec<Vec<[f32; 2]>>,
    pub height: f32,
    /// How far the roof rises above the wall top, metres. The importer works
    /// it out from the footprint so that the source `height` (which includes the
    /// roof) comes out right; 0 leaves the old guess in place.
    #[serde(default)]
    pub roof_rise: f32,
    pub floor: f32,
    pub roof: String,
    pub wall: String,
    pub roof_mat: String,
    pub trim: String,
    #[serde(default)]
    pub door: usize,
    /// The ridge's direction [x, z], over the longest wall's.
    #[serde(default)]
    pub ridge: Option<[f32; 2]>,
    /// How far the roof overhangs the walls, metres (0.5 when left out).
    #[serde(default)]
    pub eave: Option<f32>,
    /// A plan 2 town's typed building, and what its shutters are made of.
    pub make: Option<super::dwelling::Make>,
    pub shutters: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct StreetDef {
    pub pts: Vec<[f32; 2]>,
    pub width: f32,
    pub mat: String,
    /// Pavement width each side, past the planting strip.
    #[serde(default)]
    pub walk: f32,
    /// Planting strip between the kerb and the pavement, each side.
    #[serde(default)]
    pub strip: f32,
    /// A width that changes along the line: the carriageway's half-width
    /// and the pavement at each point (empty: `width` and `walk` all along).
    #[serde(default)]
    pub halves: Vec<f32>,
    #[serde(default)]
    pub walks: Vec<f32>,
    /// The first (last) point stops square even where it meets another
    /// street: a side street ending at a junction's pad.
    #[serde(default)]
    pub cut: [bool; 2],
}

#[derive(Deserialize, Default)]
pub struct DeckDef {
    pub pts: Vec<[f32; 3]>,
    pub width: f32,
    /// A town bridge, as against a jetty or an imported deck: its rail runs
    /// unbroken round the joints and stops where it meets another deck.
    #[serde(default)]
    pub bridge: bool,
    /// The first (last) point is a bank end: cut square across the deck,
    /// the rail turned outward there.
    #[serde(default)]
    pub ends: [bool; 2],
    /// Per segment: on dry ground, so solid down to it (an abutment, or a
    /// ramp's fill).
    #[serde(default)]
    pub fill: Vec<bool>,
    /// The surface on the filled segments (the street's); the rest take
    /// the kit's `deck_top`.
    #[serde(default)]
    pub top: Option<String>,
    /// A culvert over a stream: no rail, and `top` all along.
    #[serde(default)]
    pub culvert: bool,
    /// `top` all along, over the water too: a town bridge on settled water
    /// is paved as its street from end to end.
    #[serde(default)]
    pub paved: bool,
}

#[derive(Deserialize)]
pub struct AreaDef {
    pub kind: String,
    pub poly: Vec<[f32; 2]>,
}

// ---- the built city -------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Style {
    House,
    Shop,
    Block,
    Industrial,
    Church,
}

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Roof {
    Flat,
    Hip,
    Gable,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Building {
    /// Ring 0 is the outline, counter-clockwise; the rest are courtyards.
    pub rings: Vec<Vec<Vec2>>,
    pub lo: Vec2,
    pub hi: Vec2,
    /// How far outside the outline things are drawn (eaves, porch).
    pub reach: f32,
    pub base: f32,
    /// Height of the raised ground floor above the pad (houses).
    pub plinth: f32,
    pub wall_top: f32,
    pub floor: f32,
    pub style: Style,
    pub roof: Roof,
    /// Roof rise per metre in from the eaves, and its cap.
    pub pitch: f32,
    pub max_rise: f32,
    /// Ridge direction (gables) and the ridge's offset and half-span across it.
    pub axis: Vec2,
    pub ridge: f32,
    pub half_w: f32,
    pub eave: f32,
    pub wall: Mat,
    pub trim: Mat,
    pub roof_mat: Mat,
    pub door_mat: Mat,
    pub plinth_mat: Mat,
    pub door_edge: usize,
    /// Door centre along its edge, metres from the edge's start.
    pub door_t: f32,
    /// Porch depth and half-length, or 0.
    pub porch: (f32, f32),
    /// Chimney centre and top, or top 0 for none.
    pub chimney: (Vec2, f32),
    /// The door has a glazed upper panel.
    pub door_glass: bool,
    pub win_w: f32,
    pub bay: f32,
    pub seed: u32,
    /// Stands on water (a houseboat): a hull under the floor.
    pub afloat: bool,
    pub room: Room,
    /// Window boxes: the box and what grows in it.
    pub flowers: Option<(Mat, Mat)>,
    /// How much ivy is on its walls, as `City::ivy`.
    pub ivy: f32,
    /// What is on and by its front (`fit_fronts`).
    pub fittings: Option<Box<Fittings>>,
    /// How a plan 2 town's typed building is put together.
    pub make: Option<super::dwelling::Make>,
}

/// What the rooms behind a building's windows are made of.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Room {
    pub wall: Mat,
    /// Walls lit after dark, earliest to bed first.
    pub lamps: [Mat; 4],
    pub hall_lamp: Mat,
    pub floor: Mat,
    pub wood: Mat,
    pub cloth: Mat,
    pub goods: [Mat; 6],
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Deck {
    pub a: Vec3,
    pub b: Vec3,
    pub half_w: f32,
    /// One segment of a bridge (`DeckDef::bridge`): the rail is drawn round
    /// its ends too, except where another deck's surface is.
    pub joined: bool,
    /// Cut square across at `a` (`b`), with a short wing of rail turned
    /// outward from each side there.
    pub square: [bool; 2],
    /// The square ends of the bridge it is part of, as a point and the way
    /// into the deck: nothing of it is drawn past them (the round ends of
    /// its joints would show past a square end).
    pub clip: [Option<(Vec2, Vec2)>; 2],
    /// Solid from the deck down to the ground: on the bank.
    pub fill: bool,
    /// Whether it has a rail at all.
    pub rail: bool,
    /// Its surface and its body; 0 takes the city's `deck_top` and `deck`.
    pub top: Mat,
    pub body: Mat,
}

impl Deck {
    /// A plain deck: rails along its sides, round ends, the city's materials.
    pub fn plain(a: Vec3, b: Vec3, half_w: f32) -> Deck {
        Deck { a, b, half_w, joined: false, square: [false; 2], clip: [None; 2], fill: false, rail: true, top: 0, body: 0 }
    }

    /// How far below its surface it may reach: its slab, or down to the
    /// ground under a fill or a wing (no fill is made deeper than this).
    fn depth(&self) -> f32 {
        if self.fill || self.square.iter().any(|&s| s) {
            7.5
        } else {
            1.5
        }
    }

    /// How far outside `half_w` anything of it is drawn: the wings.
    fn reach(&self) -> f32 {
        if self.square.iter().any(|&s| s) && self.rail {
            WING + 0.3
        } else {
            0.0
        }
    }

    /// Is `p` on this deck's surface, at least `inset` m in from its edge
    /// (square ends cut it off)? Its surface height there if so.
    fn surface(&self, p: Vec2, inset: f32) -> Option<f32> {
        let (a, b) = (Vec2::new(self.a.x, self.a.z), Vec2::new(self.b.x, self.b.z));
        let ab = b - a;
        let tu = (p - a).dot(ab) / ab.length_squared().max(1e-6);
        if (tu < 0.0 && self.square[0]) || (tu > 1.0 && self.square[1]) || self.clip.iter().flatten().any(|&(c, n)| (p - c).dot(n) < 0.0) {
            return None;
        }
        let (d, t) = seg_dist(a, b, p);
        (d <= self.half_w - inset).then(|| self.a.y + (self.b.y - self.a.y) * t)
    }

    /// The wing at end `e` on side `s` (-1 or 1): from the rail's end out
    /// and back onto the bank at 45 degrees.
    fn wing(&self, e: usize, s: f32) -> (Vec2, Vec2) {
        let (a, b) = (Vec2::new(self.a.x, self.a.z), Vec2::new(self.b.x, self.b.z));
        let (at, u) = if e == 0 { (a, (b - a).normalize_or_zero()) } else { (b, (a - b).normalize_or_zero()) };
        let n = Vec2::new(-u.y, u.x) * s;
        let c = at + n * (self.half_w - 0.15);
        (c, c + (n - u).normalize_or_zero() * WING)
    }
}

/// How far a bridge's rail turns outward at a bank end, metres.
const WING: f32 = 1.5;

/// How thick a bridge's deck is over the water, metres (other decks are 1).
pub const BRIDGE_SLAB: f32 = 0.75;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Pier {
    pub at: Vec2,
    pub r: f32,
    pub top: f32,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Street {
    pub a: Vec2,
    pub b: Vec2,
    /// Half-width and pavement at `a`; at `b` they are `half_b` and
    /// `walk_b`, changing evenly between (a taper).
    pub half: f32,
    pub strip: f32,
    pub walk: f32,
    pub half_b: f32,
    pub walk_b: f32,
    pub mat: Mat,
    /// The street stops square at `a` (or `b`): an end of its line that
    /// meets no other street, where a round end would wrap the pavement
    /// round it in a loop.
    pub square_a: bool,
    pub square_b: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct City {
    pub buildings: Vec<Building>,
    /// Paved squares and what each is paved with. A square's ground is its
    /// own: a street that runs in ends at its edge, pavement and all.
    pub squares: Vec<(super::town::Square, Mat)>,
    pub decks: Vec<Deck>,
    pub piers: Vec<Pier>,
    pub streets: Vec<Street>,
    /// Trees to plant once the world exists: position, plant name.
    pub trees: Vec<(Vec2, String)>,
    pub glass: Mat,
    pub metal: Mat,
    pub deck: Mat,
    pub deck_top: Mat,
    pub rail: Mat,
    pub pavement: Mat,
    pub chimney: Mat,
    pub porch_floor: Mat,
    pub ivy: f32,
    pub ivy_mat: Mat,
    /// Junction pads, read before the streets.
    pub pads: Vec<Pad<Mat>>,
    grid: HashMap<(i32, i32), Vec<u32>>,
    street_grid: HashMap<(i32, i32), Vec<u32>>,
    pad_grid: HashMap<(i32, i32), Vec<u32>>,
}

const KIND_SHIFT: u32 = 30;
const DECK: u32 = 1 << KIND_SHIFT;
const PIER: u32 = 2 << KIND_SHIFT;
const ID_MASK: u32 = (1 << KIND_SHIFT) - 1;

fn bucket(v: f32) -> i32 {
    (v / BUCKET).floor() as i32
}

impl City {
    /// Is the point inside a building or within `margin` m of its walls?
    pub fn near_building(&self, p: Vec2, margin: f32) -> bool {
        let Some(list) = self.grid.get(&(bucket(p.x), bucket(p.y))) else {
            return false;
        };
        list.iter().filter(|&&id| id & !ID_MASK == 0).any(|&id| {
            let b = &self.buildings[(id & ID_MASK) as usize];
            p.x >= b.lo.x - margin && p.x <= b.hi.x + margin && p.y >= b.lo.y - margin && p.y <= b.hi.y + margin && (inside(&b.rings, p) || nearest_edge(&b.rings, p).0 < margin)
        })
    }

    /// Is the point under (or within `margin` m beside) a bridge deck?
    pub fn under_deck(&self, p: Vec2, margin: f32) -> bool {
        self.decks.iter().any(|d| seg_dist(Vec2::new(d.a.x, d.a.z), Vec2::new(d.b.x, d.b.z), p).0 < d.half_w + margin)
    }

    pub fn is_empty(&self) -> bool {
        self.buildings.is_empty() && self.decks.is_empty() && self.piers.is_empty() && self.streets.is_empty()
    }

    /// Take in another city's buildings, streets, decks, piers and trees
    /// (a second `town` or `city` event). The first city's materials for
    /// glass, decks and the rest stand for both.
    pub fn absorb(&mut self, other: City) {
        if self.buildings.is_empty() && self.streets.is_empty() && self.decks.is_empty() {
            *self = other;
            return;
        }
        // What came before was laid without a kit (a placed bridge's landing,
        // a street carried to a bridge): this city's materials stand.
        if self.buildings.is_empty() && self.deck == AIR && self.pavement == AIR {
            let keep = std::mem::take(self);
            let City { buildings, squares, decks, piers, streets, trees, pads, .. } = keep;
            *self = other;
            self.buildings.splice(0..0, buildings);
            self.decks.splice(0..0, decks);
            self.piers.splice(0..0, piers);
            self.streets.splice(0..0, streets);
            self.trees.splice(0..0, trees);
            self.pads.splice(0..0, pads);
            self.squares.splice(0..0, squares);
            return;
        }
        self.buildings.extend(other.buildings);
        self.decks.extend(other.decks);
        self.piers.extend(other.piers);
        self.streets.extend(other.streets);
        self.pads.extend(other.pads);
        self.squares.extend(other.squares);
        self.trees.extend(other.trees);
    }

    pub fn index(&mut self) {
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::default();
        let add = |g: &mut HashMap<(i32, i32), Vec<u32>>, lo: Vec2, hi: Vec2, id: u32| {
            for bz in bucket(lo.y)..=bucket(hi.y) {
                for bx in bucket(lo.x)..=bucket(hi.x) {
                    g.entry((bx, bz)).or_default().push(id);
                }
            }
        };
        for (k, bl) in self.buildings.iter().enumerate() {
            add(&mut grid, bl.lo - Vec2::splat(bl.reach), bl.hi + Vec2::splat(bl.reach), k as u32);
        }
        for (k, d) in self.decks.iter().enumerate() {
            let (lo, hi) = (Vec2::new(d.a.x.min(d.b.x), d.a.z.min(d.b.z)), Vec2::new(d.a.x.max(d.b.x), d.a.z.max(d.b.z)));
            let r = Vec2::splat(d.half_w + d.reach());
            add(&mut grid, lo - r, hi + r, DECK | k as u32);
        }
        for (k, p) in self.piers.iter().enumerate() {
            add(&mut grid, p.at - Vec2::splat(p.r), p.at + Vec2::splat(p.r), PIER | k as u32);
        }
        let mut sgrid = HashMap::default();
        for (k, s) in self.streets.iter().enumerate() {
            let r = Vec2::splat(s.half.max(s.half_b) + s.strip + s.walk.max(s.walk_b));
            add(&mut sgrid, s.a.min(s.b) - r, s.a.max(s.b) + r, k as u32);
        }
        let mut pgrid = HashMap::default();
        for (k, p) in self.pads.iter().enumerate() {
            add(&mut pgrid, p.at - Vec2::splat(p.reach), p.at + Vec2::splat(p.reach), k as u32);
        }
        self.grid = grid;
        self.street_grid = sgrid;
        self.pad_grid = pgrid;
    }

    /// Items whose bounds may touch the box, metres.
    pub fn near(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<u32> {
        let mut out = Vec::new();
        if self.grid.is_empty() {
            return out;
        }
        for bz in bucket(z0)..=bucket(z1) {
            for bx in bucket(x0)..=bucket(x1) {
                if let Some(list) = self.grid.get(&(bx, bz)) {
                    out.extend(list);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The street surface at a point: a carriageway or path's own material,
    /// the pavement, or 0 (the planting strip and everything off the street).
    /// Decided per voxel column so kerbs are straight. A junction's pad
    /// (plan-2 towns) is asked first: where it draws a carriageway that is
    /// what lies there; its pavement gives way to any street's carriageway.
    pub fn street_at(&self, x: f32, z: f32) -> Mat {
        let p = Vec2::new(x, z);
        if let Some((_, m)) = self.squares.iter().find(|(sq, _)| sq.contains(p, 0.0)) {
            return *m;
        }
        let mut pad_walk = false;
        if let Some(list) = self.pad_grid.get(&(bucket(x), bucket(z))) {
            for &k in list {
                match self.pads[k as usize].at(p) {
                    Some(Surface::Road(m)) => return m,
                    Some(Surface::Walk) => {
                        pad_walk = true;
                        break;
                    }
                    Some(Surface::Defer) => break,
                    None => {}
                }
            }
        }
        let Some(list) = self.street_grid.get(&(bucket(x), bucket(z))) else {
            return if pad_walk { self.pavement } else { 0 };
        };
        let (mut road, mut road_half, mut walk) = (0 as Mat, 0.0f32, 0 as Mat);
        for &k in list {
            let s = &self.streets[k as usize];
            let ab = s.b - s.a;
            let t = (p - s.a).dot(ab) / ab.length_squared().max(1e-6);
            if (t < 0.0 && s.square_a) || (t > 1.0 && s.square_b) {
                continue;
            }
            let (d, tc) = seg_dist(s.a, s.b, p);
            // A taper's width where p is level with it.
            let (half, sw) = if s.half_b == s.half && s.walk_b == s.walk { (s.half, s.walk) } else { (s.half + (s.half_b - s.half) * tc, s.walk + (s.walk_b - s.walk) * tc) };
            if d <= half {
                if half > road_half {
                    road = s.mat;
                    road_half = half;
                }
            } else if sw > 0.0 && d >= half + s.strip && d <= half + s.strip + sw {
                walk = self.pavement;
            }
        }
        if road != 0 {
            road
        } else if pad_walk {
            self.pavement
        } else {
            walk
        }
    }

    /// The lowest and highest heights the items reach, metres.
    pub fn y_range(&self, items: &[u32]) -> (f32, f32) {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for &id in items {
            let k = (id & ID_MASK) as usize;
            match id & !ID_MASK {
                0 => {
                    let b = &self.buildings[k];
                    lo = lo.min(b.base - 1.0);
                    hi = hi.max(b.wall_top + b.max_rise + 1.5).max(b.chimney.1 + 0.5);
                }
                DECK => {
                    let d = &self.decks[k];
                    lo = lo.min(d.a.y.min(d.b.y) - d.depth());
                    hi = hi.max(d.a.y.max(d.b.y) + 1.5);
                }
                _ => {
                    let p = &self.piers[k];
                    lo = lo.min(0.0);
                    hi = hi.max(p.top + 0.5);
                }
            }
        }
        (lo, hi)
    }
}

// ---- geometry -------------------------------------------------------------------------

/// Is `p` inside the outline, counting every ring: inside the outer wall
/// and not in a courtyard.
fn inside(rings: &[Vec<Vec2>], p: Vec2) -> bool {
    rings.iter().fold(false, |odd, r| odd != in_ring(r, p))
}

/// Distance to the nearest wall, which ring and edge it is, how far along the
/// edge the nearest point lies and the edge's length.
fn nearest_edge(rings: &[Vec<Vec2>], p: Vec2) -> (f32, usize, usize, f32, f32) {
    let mut best = (f32::MAX, 0, 0, 0.0, 0.0);
    for (ri, r) in rings.iter().enumerate() {
        let n = r.len();
        for i in 0..n {
            let (a, b) = (r[i], r[(i + 1) % n]);
            let ab = b - a;
            let len = ab.length().max(1e-4);
            let t = ((p - a).dot(ab) / (len * len)).clamp(0.0, 1.0);
            let d = p.distance(a + ab * t);
            if d < best.0 {
                best = (d, ri, i, t * len, len);
            }
        }
    }
    best
}

/// The segments of each street line, its ends squared where it meets no
/// other street or where the file says so (`cut`). `mat` gives each
/// material name's code.
pub fn streets_from(defs: &[StreetDef], mut mat: impl FnMut(&str) -> Mat) -> Vec<Street> {
    let mut streets = Vec::new();
    let mut lines: Vec<std::ops::Range<usize>> = Vec::with_capacity(defs.len());
    for s in defs {
        let m = mat(&s.mat);
        let first = streets.len();
        let n = s.pts.len();
        // Per-point widths only when there is one for every point.
        let half = |k: usize| if s.halves.len() == n { s.halves[k] } else { s.width * 0.5 };
        let walk = |k: usize| if s.walks.len() == n { s.walks[k] } else { s.walk };
        for (k, w) in s.pts.windows(2).enumerate() {
            streets.push(Street {
                a: Vec2::new(w[0][0], w[0][1]),
                b: Vec2::new(w[1][0], w[1][1]),
                half: half(k),
                strip: s.strip,
                walk: walk(k),
                half_b: half(k + 1),
                walk_b: walk(k + 1),
                mat: m,
                square_a: false,
                square_b: false,
            });
        }
        lines.push(first..streets.len());
    }
    square_ends(&mut streets, &lines);
    for (s, r) in defs.iter().zip(&lines) {
        if r.is_empty() {
            continue;
        }
        if s.cut[0] {
            streets[r.start].square_a = true;
        }
        if s.cut[1] {
            streets[r.end - 1].square_b = true;
        }
    }
    streets
}

/// Mark the ends of each street line (`lines`, ranges of `streets`) that
/// meet no other line's carriageway: those stop square.
fn square_ends(streets: &mut [Street], lines: &[std::ops::Range<usize>]) {
    // Each segment filed under every grid cell its reach touches, so an end
    // looks only at the segments near it: a city has tens of thousands of
    // streets.
    const GRID_M: f32 = 32.0;
    let cell = |v: f32| (v / GRID_M).floor() as i32;
    let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::default();
    for (k, o) in streets.iter().enumerate() {
        let reach = o.half + 0.5;
        for x in cell(o.a.x.min(o.b.x) - reach)..=cell(o.a.x.max(o.b.x) + reach) {
            for z in cell(o.a.y.min(o.b.y) - reach)..=cell(o.a.y.max(o.b.y) + reach) {
                grid.entry((x, z)).or_default().push(k);
            }
        }
    }
    let meets = |streets: &[Street], own: &std::ops::Range<usize>, p: Vec2| {
        grid.get(&(cell(p.x), cell(p.y))).is_some_and(|near| {
            near.iter().filter(|k| !own.contains(k)).any(|&k| {
                let o = &streets[k];
                let reach = o.half + 0.5;
                p.x >= o.a.x.min(o.b.x) - reach
                    && p.x <= o.a.x.max(o.b.x) + reach
                    && p.y >= o.a.y.min(o.b.y) - reach
                    && p.y <= o.a.y.max(o.b.y) + reach
                    && seg_dist(o.a, o.b, p).0 <= reach
            })
        })
    };
    for r in lines {
        if r.is_empty() {
            continue;
        }
        let (first, last) = (r.start, r.end - 1);
        // A line under a metre long is a disc (a turning circle), not a street.
        let len: f32 = streets[r.clone()].iter().map(|s| s.a.distance(s.b)).sum();
        // A closed ring has no ends.
        if len < 1.0 || streets[first].a.distance(streets[last].b) < 0.5 {
            continue;
        }
        let sa = !meets(streets, r, streets[first].a);
        let sb = !meets(streets, r, streets[last].b);
        streets[first].square_a = sa;
        streets[last].square_b = sb;
    }
}

fn hash(a: i32, b: i32, s: u32) -> f32 {
    super::noise::unit(super::noise::hash2(a, b, s))
}

// ---- building faces -------------------------------------------------------------------

impl Building {
    /// The top of the roof over `p`, metres, or None where `p` is outside the
    /// walls or over a courtyard (for the map; the eaves are left off).
    pub fn top_at(&self, p: Vec2) -> Option<f32> {
        if p.x < self.lo.x || p.y < self.lo.y || p.x > self.hi.x || p.y > self.hi.y || !inside(&self.rings, p) {
            return None;
        }
        Some(self.roof_line(p, nearest_edge(&self.rings, p).0))
    }

    /// Height of the roof's eave line plane at `p`: the wall top at the walls,
    /// rising inward at the pitch (hip: from every wall; gable: from the two
    /// eave walls toward the ridge), falling outward under the eaves.
    fn roof_line(&self, p: Vec2, d_in: f32) -> f32 {
        match self.roof {
            Roof::Flat => self.wall_top,
            Roof::Hip => self.wall_top + (d_in * self.pitch).min(self.max_rise),
            Roof::Gable if self.make.as_ref().is_some_and(|m| m.lean) => {
                let r = &self.rings[0];
                let n = Vec2::new(-self.axis.y, self.axis.x);
                let v = (p - r[self.door_edge]).dot(n).abs();
                self.wall_top + ((self.half_w * 2.0 - v) * self.pitch).min(self.max_rise)
            }
            Roof::Gable => {
                let n = Vec2::new(-self.axis.y, self.axis.x);
                let v = (p.dot(n) - self.ridge).abs();
                self.wall_top + ((self.half_w - v) * self.pitch).min(self.max_rise)
            }
        }
    }

    /// Is the edge `edge` of the outline a gable end (across the ridge)?
    fn gable_end(&self, edge: usize) -> bool {
        if self.roof != Roof::Gable {
            return false;
        }
        let r = &self.rings[0];
        let d = (r[(edge + 1) % r.len()] - r[edge]).normalize_or_zero();
        d.dot(self.axis).abs() < 0.35
    }
}

/// The window bays along an edge of length `len` on floor `fl`: the width of a
/// bay, half the window's, its sill and head above the floor, and what it is
/// (1 a window, 2 a shopfront).
fn bays(b: &Building, fl: i32, len: f32) -> (f32, f32, f32, f32, u8) {
    if let Some(m) = &b.make {
        let w = m.win[(fl > 0) as usize];
        let span = len - 1.0;
        // At least a window's width of wall between two.
        let bay = span / (span / w.bay.max(1.0)).round().max(1.0);
        return (bay, (w.width * 0.5).min(bay * 0.42), w.y0, w.y1, w.kind);
    }
    let (bay, win, y0, y1, kind): (f32, f32, f32, f32, u8) = match (b.style, fl) {
        (Style::House, _) => (3.0, b.win_w, 0.85, 2.2, 1),
        (Style::Shop, 0) => (3.6, 3.0, 0.35, 3.1, 2),
        (Style::Shop, _) | (Style::Block, _) => (2.5, 1.4, 0.8, 2.5, 1),
        (Style::Industrial, _) => (6.0, 4.0, 3.9, 5.1, 1),
        (Style::Church, _) => (4.0, 1.3, 1.6, 5.6, 1),
    };
    let span = len - 1.2;
    let w = span / (span / (bay * b.bay)).round().max(1.0);
    (w, (win * 0.5).min(w * 0.4), y0, y1, kind)
}

/// Window opening on a wall at height `yin` into floor `fl`, `t` metres along an
/// edge of length `len`. Returns 1 for a window, 2 for a shopfront, 0 for wall.
fn opening(b: &Building, fl: i32, yin: f32, t: f32, len: f32) -> u8 {
    if len < 2.0 || t < 0.6 || t > len - 0.6 {
        return 0;
    }
    let (w, half, y0, y1, kind) = bays(b, fl, len);
    // A typed building's bays fill the wall from half a metre in.
    let t = if b.make.is_some() { t + 0.1 } else { t };
    if yin < y0 || yin >= y1 {
        return 0;
    }
    if ((t - 0.6) % w - w * 0.5).abs() < half {
        kind
    } else {
        0
    }
}

/// Is there a window at `t` on this wall of a typed building? None where
/// another building stands against it, nor over the door or an arch.
fn windowed(b: &Building, fl: i32, ring: usize, edge: usize, t: f32, len: f32) -> bool {
    let Some(m) = &b.make else { return true };
    if ring != 0 {
        return true;
    }
    let foot = if fl == 0 { 0.0 } else { m.ground + (fl - 1) as f32 * b.floor };
    if m.blind.get(edge).is_some_and(|&top| foot < top) {
        return false;
    }
    if edge != b.door_edge {
        return true;
    }
    let (w, half, _, _, kind) = bays(b, fl, len);
    let mid = 0.5 + (((t - 0.5) / w).floor() + 0.5) * w;
    if fl > 0 {
        return !m.hoist || (mid - len * 0.5).abs() > half + 0.8;
    }
    let door = if m.wide.is_some() { m.wide.unwrap().0 + 0.2 } else if m.door && kind != 2 { 0.75 } else { 0.0 };
    if door > 0.0 && (mid - b.door_t).abs() < half + door {
        return false;
    }
    !m.arch.is_some_and(|(at, hw, _)| (mid - at * len).abs() < half + hw + 0.2)
}

/// How far a room goes back behind its window, metres. The rest of the
/// building is solid: nobody can see it, and it costs no faces.
const ROOM_M: f32 = 1.5;
/// The same behind a shopfront.
const SHOP_M: f32 = 2.25;

/// A voxel behind the wall and its glass: a shallow furnished room along every
/// wall with windows, or None in the solid core. `e` is how far it is in from
/// the back of the glass, `d` from the wall's face, `yf` its height over the
/// ground floor, `under` how far it is below the wall top. Rooms take one or
/// two window bays. Voxels too coarse to furnish draw the room's back wall
/// straight behind the glass, so a window keeps its colour and its light at
/// any distance.
#[allow(clippy::too_many_arguments)]
fn room_voxel(b: &Building, yf: f32, under: f32, d: f32, ring: usize, edge: usize, t: f32, len: f32, vs: f32) -> Option<Mat> {
    let e = d - vs * 2.0;
    let s = t - 0.6;
    if len < 2.0 || s < 0.0 || s > len - 1.2 {
        return None;
    }
    let (fl, yin) = floor_of(b, yf);
    let shop = b.style == Style::Shop && fl == 0;
    let depth = if shop { SHOP_M } else { ROOM_M };
    if e >= depth + vs || (vs > 0.3 && e >= vs) {
        return None;
    }
    if !windowed(b, fl, ring, edge, t, len) {
        return None;
    }
    let (w, half, y0, y1, kind) = bays(b, fl, len);
    if kind == 0 {
        return None;
    }
    let s = if b.make.is_some() { s + 0.1 } else { s };
    let k = (s / w) as i32;
    let wall = (edge * 8 + ring * 4096) as i32;
    let off = (hash(wall, fl, b.seed ^ 0x51) < 0.5) as i32;
    let id = (k + off) / 2;
    let roll = |n: u32| hash(wall + 1000 * id, fl, b.seed ^ n.wrapping_mul(0x9e37_79b9));
    // Whether anyone is in after dark, and until when.
    let home = match (b.style, fl) {
        (Style::Shop, 0) => 0.8,
        (Style::Industrial, _) => 0.15,
        (Style::Church, _) => 0.3,
        _ => 0.65,
    };
    let lit = roll(1) < home;
    let hours = roll(2);
    let lamp = b.room.lamps[[0.3, 0.65, 0.9].iter().filter(|&&q| hours >= q).count()];
    let back = if lit { lamp } else { b.room.wall };
    if vs > 0.3 || e >= depth {
        return Some(back);
    }
    // Floor, ceiling, the walls between rooms, and one across each corner,
    // where the next wall's rooms begin.
    let high = match &b.make {
        Some(m) if fl == 0 => m.ground,
        _ if shop => 4.2,
        _ => b.floor,
    };
    if yin < vs {
        return Some(b.room.floor);
    }
    if yin >= high - vs || under < vs {
        return Some(back);
    }
    let x = s - k as f32 * w;
    let first = (k + off) % 2 == 0;
    if (first && x < vs) || (!first && x >= w - vs) || t - d < vs || len - t - d < vs {
        return Some(back);
    }
    let a = x - w * 0.5;
    let r = &b.room;
    let goods = |i: f32, j: f32| r.goods[(hash((i * 4.0).floor() as i32, (j * 4.0).floor() as i32 + wall, b.seed ^ 0x77 ^ id as u32) * 6.0) as usize % 6];
    // Shelves against the back wall, a board every half metre.
    let shelves = |top: f32| {
        (e >= depth - 0.5 && yin < top).then(|| {
            if (yin % 0.5) < vs {
                Some(r.wood)
            } else {
                (hash((a * 4.0).floor() as i32 + 64 * k, (yin * 2.0) as i32, b.seed ^ 0x33) < 0.75).then(|| goods(a + 100.0 * k as f32, yin))
            }
        })
    };
    if shop {
        // A stepped display in the window, and stocked shelves behind.
        if e < 0.75 && a.abs() < half {
            let pile = 0.75 + 0.75 * hash((a * 2.0).floor() as i32, k, b.seed ^ 0x44);
            if yin < 0.75 {
                return Some(r.wood);
            }
            if yin < pile {
                return Some(goods((a * 2.0).floor(), 0.0));
            }
        }
        return Some(shelves(2.75).flatten().unwrap_or(AIR));
    }
    if matches!(b.style, Style::Industrial | Style::Church) {
        return Some(AIR);
    }
    // Curtains, just inside the glass, each window its own way.
    let c = hash(wall + k, fl, b.seed ^ 0x61);
    if e < vs && a.abs() < half + vs && yin >= y0 - vs && yin < y1 + vs {
        let drawn = if c < 0.2 {
            false
        } else if c < 0.6 {
            a.abs() > half - 0.25
        } else if c < 0.78 {
            yin > y1 - 0.5
        } else if c < 0.9 {
            a > half * 0.2
        } else {
            true
        };
        if drawn {
            return Some(r.cloth);
        }
    }
    // A plant or a jug on a sill.
    if c < 0.2 && e < 0.5 && a.abs() < 0.25 && yin >= y0 - vs && yin < y0 + 0.4 {
        return Some(if yin < y0 { r.wood } else { goods(k as f32, 9.0) });
    }
    // A hanging lamp over the middle of the room, high enough to be seen
    // from the street.
    if first && a.abs() < 0.26 && (0.5..1.0).contains(&e) && yin >= high - 0.75 {
        return Some(if yin < high - 0.5 { back } else { r.wood });
    }
    let made = match (roll(3) * 4.0) as i32 {
        // A table.
        0 if (0.25..1.25).contains(&e) && a.abs() < 0.75 => {
            if (0.75..1.0).contains(&yin) || (yin < 0.75 && a.abs() > 0.5) {
                Some(r.wood)
            } else {
                None
            }
        }
        1 if a.abs() < 0.9 => shelves(2.25).flatten(),
        // A bed under the window.
        2 if e >= 0.25 && a.abs() < 1.0 && yin < 0.75 => Some(if yin < 0.5 { r.wood } else { r.cloth }),
        // A dresser, and a picture over it.
        3 if e >= depth - 0.5 && a.abs() < 0.6 && yin < 1.0 => Some(r.wood),
        3 if e >= depth - vs && a.abs() < 0.5 && (1.4..2.1).contains(&yin) => Some(goods(k as f32, 3.0)),
        _ => None,
    };
    Some(made.unwrap_or(AIR))
}

/// Floor index and height within it, `y` metres above the ground floor.
fn floor_of(b: &Building, y: f32) -> (i32, f32) {
    if let Some(m) = &b.make {
        return if y < m.ground { (0, y) } else { (1 + ((y - m.ground) / b.floor) as i32, (y - m.ground) % b.floor) };
    }
    if b.style == Style::Shop {
        if y < 4.2 {
            (0, y)
        } else {
            (1 + ((y - 4.2) / b.floor) as i32, (y - 4.2) % b.floor)
        }
    } else {
        ((y / b.floor) as i32, y % b.floor)
    }
}

/// Ivy over a wall voxel: patches that climb from the ground and thin out with
/// height, a few reaching the eaves.
fn ivy_at(c: &City, b: &Building, p: Vec2, ym: f32) -> bool {
    if b.ivy <= 0.0 || c.ivy_mat == 0 {
        return false;
    }
    let y = ym - b.base;
    let n = super::noise::perlin3(p.x * 0.45, ym * 0.22, p.y * 0.45, b.seed) * 0.5 + 0.5;
    let reach = 3.0 + 14.0 * b.ivy * (super::noise::perlin2(p.x * 0.15, p.y * 0.15, b.seed ^ 7) * 0.5 + 0.5);
    let fine = super::noise::perlin3(p.x * 2.1, ym * 2.1, p.y * 2.1, b.seed ^ 3);
    (0.35 + 0.65 * n) * (1.0 - (y / reach).min(1.2)) + 0.12 * fine > 1.0 - b.ivy
}

/// The material for one voxel of a building column inside its outline, or None
/// to leave it. `d` is the distance in from the nearest wall, `vs` the voxel size.
#[allow(clippy::too_many_arguments)]
fn inside_voxel(c: &City, b: &Building, ym: f32, ground: f32, p: Vec2, d: f32, ring: usize, edge: usize, t: f32, len: f32, vs: f32) -> Option<Mat> {
    let y = ym - b.base;
    if y < 0.0 {
        // A houseboat's hull, or footings down to ground the pad didn't reach.
        if b.afloat && y > -0.8 {
            return Some(b.trim);
        }
        return if ym > ground - 0.3 && y > -6.0 { Some(b.plinth_mat) } else { None };
    }
    if let Some(mk) = &b.make {
        if let Some(m) = made_voxel(c, b, mk, ym, p, d, ring, edge, t, len, vs) {
            return Some(m);
        }
    }
    // Upper floors that stand out over the street carry their wall with them.
    let d = match &b.make {
        Some(mk) if mk.jetty > 0.0 && ring == 0 && edge == b.door_edge && y >= b.plinth + mk.ground => d + mk.jetty,
        _ => d,
    };
    wall_voxel(c, b, ym, ground, p, d, ring, edge, t, len, vs)
}

/// What a typed building's own parts put at a voxel inside its outline: the
/// arch through it, its wide doors, loading doors, dormers, end walls that
/// stand past the roof and a second chimney.
#[allow(clippy::too_many_arguments)]
fn made_voxel(c: &City, b: &Building, mk: &super::dwelling::Make, ym: f32, p: Vec2, d: f32, ring: usize, edge: usize, t: f32, len: f32, vs: f32) -> Option<Mat> {
    let r = &b.rings[0];
    let yf = ym - b.base - b.plinth;
    let (a, e) = (r[b.door_edge], r[(b.door_edge + 1) % r.len()]);
    let flen = a.distance(e);
    let u = (e - a) / flen.max(0.1);
    // Along the front, and how far behind it.
    let tf = (p - a).dot(u);
    let df = (p - a).perp_dot(u).abs();
    if let Some((at, hw, h)) = mk.arch {
        let x = (tf - at * flen).abs();
        if x < hw && yf < h - 0.5 * (x / hw).powi(2) {
            return (yf >= 0.0).then_some(AIR);
        }
    }
    let front = ring == 0 && edge == b.door_edge;
    if let (Some((hw, h)), true) = (mk.wide, front && d < vs * 2.0) {
        let x = (t - b.door_t).abs();
        if x < hw && yf < h {
            // A smithy's stand open all day.
            return Some(if d < vs || mk.hall { AIR } else if x < 0.13 { b.trim } else { b.door_mat });
        }
        if d < vs && x < hw + 0.25 && yf < h + 0.25 {
            return Some(b.trim);
        }
    }
    if mk.hoist && front && d < vs * 2.0 && yf >= mk.ground && ym < b.wall_top - 0.25 {
        let (x, yin) = ((t - len * 0.5).abs(), (yf - mk.ground) % b.floor);
        if x < 0.65 && yin < 2.1 {
            return Some(if d < vs { AIR } else { b.door_mat });
        }
        if d < vs && x < 0.9 && yin < 2.35 {
            return Some(b.trim);
        }
    }
    if mk.hall {
        if let Some(m) = hall_voxel(c, b, mk, yf, ym, p, d, ring, edge, t, len, tf, df, flen, vs) {
            return Some(m);
        }
    }
    if ym < b.wall_top - 0.5 {
        return None;
    }
    if let Some((q, top)) = mk.stack {
        let q = p - q;
        if ym < top && q.dot(b.axis).abs() < 0.45 && q.perp_dot(b.axis).abs() < 0.45 {
            return Some(if ym >= top - 0.25 { c.metal } else { c.chimney });
        }
    }
    let up = ym - b.wall_top;
    if up < 0.0 {
        return None;
    }
    if mk.parapet > 0.0 && ring == 0 && d < 0.35 && b.gable_end(edge) {
        let top = b.roof_line(p, d) + 0.3 + mk.parapet;
        if ym < top {
            return Some(if ym >= top - 0.25 { b.trim } else { b.wall });
        }
    }
    if mk.dormers && up < 2.0 && df >= 0.4 && df < b.half_w {
        let n = ((flen - 1.0) / 3.2).floor().max(1.0);
        let w = (flen - 1.0) / n;
        let x = ((tf - 0.5).rem_euclid(w) - w * 0.5).abs();
        let inside = tf > 0.5 && tf < flen - 0.5;
        // Its own little gable over the window.
        let top = 1.95 - x * 0.7;
        if inside && x < 0.8 && up < top && ym >= b.roof_line(p, d) - 0.5 {
            if up >= top - 0.3 {
                return Some(b.roof_mat);
            }
            if x < 0.45 && (0.4..1.3).contains(&up) && df < 1.15 {
                return Some(if df < 0.4 + vs { c.glass } else if df < 0.9 { AIR } else { b.room.lamps[(b.seed >> 9) as usize % 4] });
            }
            return Some(if df < 0.4 + vs { b.trim } else { b.wall });
        }
    }
    None
}

/// The room inside a building that can be gone into, and the way in. None
/// for its walls and what is above its ceiling. `tf` is metres along its
/// front, `df` metres behind it.
#[allow(clippy::too_many_arguments)]
fn hall_voxel(c: &City, b: &Building, mk: &super::dwelling::Make, yf: f32, ym: f32, p: Vec2, d: f32, ring: usize, edge: usize, t: f32, len: f32, tf: f32, df: f32, flen: f32, vs: f32) -> Option<Mat> {
    let front = ring == 0 && edge == b.door_edge;
    use super::town::massing::Type;
    let ty = mk.ty?;
    if yf < 0.0 {
        return None;
    }
    if d < vs * 2.0 {
        // The door stands open.
        let door = front && mk.wide.is_none() && (t - b.door_t).abs() < 0.65 && yf < 2.25;
        if door {
            return Some(AIR);
        }
        // A bell chamber's windows have no glass.
        if ty == Type::Belfry && ym < b.wall_top {
            let (fl, yin) = floor_of(b, yf);
            if fl as f32 >= belfry_top(b, mk).1 && windowed(b, fl, ring, edge, t, len) && opening(b, fl, yin, t, len) > 0 {
                return Some(AIR);
            }
        }
        return None;
    }
    let r = &b.room;
    let deep = hall_depth(b);
    let lamp = r.hall_lamp;
    if ty == Type::Belfry {
        let (top, _) = belfry_top(b, mk);
        let mid = b.rings[0].iter().copied().sum::<Vec2>() / b.rings[0].len() as f32;
        let q = p - mid;
        let turn = (q.y.atan2(q.x) / std::f32::consts::TAU).rem_euclid(1.0);
        const PITCH: f32 = 3.0;
        if yf < top {
            if q.length() < 0.3 {
                return Some(r.wood);
            }
            // The landing, over the last of the stair's turn.
            let end = (top / PITCH).rem_euclid(1.0);
            if yf >= top - 0.25 && (turn - end).rem_euclid(1.0) < 0.3 {
                return Some(r.floor);
            }
            // Treads: each a quarter metre high, wound round the newel.
            let up = ((yf - turn * PITCH) / PITCH).round() * PITCH + turn * PITCH;
            let tread = (up / 0.25).floor() * 0.25;
            if tread >= 0.0 && tread < top && yf >= tread - 0.25 && yf < tread + 0.01 {
                return Some(b.wall);
            }
            return Some(AIR);
        }
        if ym >= b.wall_top - vs {
            return None;
        }
        // The bell, hung from a beam.
        let h = b.wall_top - vs - ym;
        if q.x.abs() < 0.15 && h < 0.5 {
            return Some(r.wood);
        }
        let bell = if h < 0.9 { 0.3 } else if h < 1.4 { 0.45 } else { 0.6 };
        if (0.5..1.6).contains(&h) && q.length() < bell {
            return Some(c.metal);
        }
        return Some(AIR);
    }
    let high = mk.ground;
    if ty == Type::Church {
        // Open to the rafters; pews either side of an aisle, an altar at
        // the far end.
        if ym >= b.wall_top && ym >= b.roof_line(p, d) - 0.4 {
            return None;
        }
        if yf < vs {
            return Some(r.floor);
        }
        let n = Vec2::new(-b.axis.y, b.axis.x);
        let (lo, hi) = b.rings[0].iter().fold((f32::MAX, f32::MIN), |(l, h), q| (l.min(q.dot(b.axis)), h.max(q.dot(b.axis))));
        let (s, x) = (p.dot(b.axis) - lo, (p.dot(n) - b.ridge).abs());
        let long = hi - lo;
        if s > long - 2.25 && s < long - 1.25 && x < 1.25 && yf < 1.25 {
            return Some(if yf >= 1.0 { r.cloth } else { b.trim });
        }
        // The side door's way in is kept clear of pews.
        let clear = df < 2.0 && (tf - b.door_t).abs() < 1.1;
        if s > 2.0 && s < long - 4.0 && x > 0.8 && x < b.half_w - 1.1 && !clear {
            let k = s.rem_euclid(1.25);
            if (k < 0.5 && (0.5..0.75).contains(&yf)) || (k < 0.25 && yf < 1.25) {
                return Some(r.wood);
            }
        }
        if x < 0.2 && s.rem_euclid(5.0) < 0.4 && (3.75..4.25).contains(&yf) {
            return Some(lamp);
        }
        return Some(AIR);
    }
    if yf >= high {
        return None;
    }
    if yf >= high - vs {
        return Some(r.wood);
    }
    if yf < vs {
        return Some(r.floor);
    }
    // A wall between the room and an arch through the building.
    if mk.arch.is_some_and(|(at, hw, _)| (tf - at * flen).abs() < hw + 0.3) {
        return Some(b.wall);
    }
    // The hearth under the chimney.
    if b.chimney.1 > 0.0 {
        let q = p - b.chimney.0;
        let (x, z) = (q.dot(b.axis).abs(), q.perp_dot(b.axis).abs());
        if x < 0.8 && z < 1.0 {
            let fire = z < 0.5 && yf < 1.25 && x > 0.2;
            return Some(if !fire { c.chimney } else if yf < 0.75 { lamp } else { AIR });
        }
    }
    let goods = |i: f32, j: f32| r.goods[(hash((i * 4.0).floor() as i32, (j * 4.0).floor() as i32, b.seed ^ 0x77) * 6.0) as usize % 6];
    if ty == Type::Smithy {
        // The anvil on its block, in the middle of the floor.
        let (x, z) = ((tf - flen * 0.5).abs(), (df - deep * 0.5).abs());
        if x < 0.25 && z < 0.25 && yf < 0.75 {
            return Some(r.wood);
        }
        if x < 0.5 && z < 0.25 && (0.75..1.0).contains(&yf) {
            return Some(c.metal);
        }
        // A bench along the back with tools over it.
        if df > deep - 1.25 && (tf - flen * 0.5).abs() < flen * 0.5 - 1.6 {
            if (0.75..1.0).contains(&yf) || (yf < 0.75 && tf.rem_euclid(1.5) < 0.25) {
                return Some(r.wood);
            }
            if df > deep - 0.75 && (1.5..2.0).contains(&yf) && tf.rem_euclid(0.75) < 0.25 {
                return Some(c.metal);
            }
        }
        return Some(AIR);
    }
    // The inn: a bar across the back with bottles behind it, and tables
    // with benches between it and the door.
    let bar = deep - 2.4;
    if tf > 1.5 && tf < flen - 1.5 {
        if (bar..bar + 0.5).contains(&df) && tf < flen - 2.75 && yf < 1.25 {
            return Some(if yf >= 1.0 { b.trim } else { r.wood });
        }
        if df > deep - 1.0 && yf < 2.25 {
            return Some(if yf.rem_euclid(0.5) < 0.25 { r.wood } else { goods(tf, yf) });
        }
    }
    let (x, z) = (tf.rem_euclid(2.75) - 1.375, df - 1.0 - (bar - 1.9) * 0.5);
    let whole = tf - x > 1.4 && tf - x < flen - 1.4 && (tf - x - b.door_t).abs() > 1.4;
    if whole && bar > 3.2 {
        if x.abs() < 0.5 && z.abs() < 0.5 && ((0.75..1.0).contains(&yf) || (x.abs() < 0.13 && z.abs() < 0.13 && yf < 0.75)) {
            return Some(r.wood);
        }
        if (0.75..1.1).contains(&x.abs()) && z.abs() < 0.5 && yf < 0.5 {
            return Some(r.wood);
        }
        if x.abs() < 0.2 && z.abs() < 0.2 && yf >= high - 0.75 {
            return Some(lamp);
        }
    }
    Some(AIR)
}

/// The foot of a building's front door.
pub fn door_at(b: &Building) -> Vec2 {
    let r = &b.rings[0];
    let (a, e) = (r[b.door_edge], r[(b.door_edge + 1) % r.len()]);
    a + (e - a).normalize_or_zero() * b.door_t
}

/// Where the light in a building's hall comes from, and how far each reaches:
/// its hearth and lamps. Nothing for a building without one.
pub fn hall_lights(b: &Building) -> Vec<(glam::Vec3, f32)> {
    use super::town::massing::Type;
    let Some(mk) = b.make.as_ref().filter(|m| m.hall) else { return Vec::new() };
    let ring = &b.rings[0];
    let mid = ring.iter().copied().sum::<Vec2>() / ring.len() as f32;
    let floor = b.base + b.plinth;
    let at = |p: Vec2, y: f32| glam::Vec3::new(p.x, floor + y, p.y);
    match mk.ty {
        Some(Type::Church) => {
            let (lo, hi) = ring.iter().fold((f32::MAX, f32::MIN), |(l, h), q| (l.min(q.dot(b.axis)), h.max(q.dot(b.axis))));
            let n = Vec2::new(-b.axis.y, b.axis.x);
            let k = ((hi - lo) / 7.0).round().max(1.0);
            (0..k as i32).map(|i| (at(b.axis * (lo + (hi - lo) * (i as f32 + 0.5) / k) + n * b.ridge, 3.5), 9.0)).collect()
        }
        Some(Type::Belfry) => vec![(at(mid, 2.0), 6.0), (at(mid, belfry_top(b, mk).0 * 0.7), 6.0)],
        _ => {
            let mut v = vec![(at(mid, mk.ground - 0.6), 8.5)];
            if b.chimney.1 > 0.0 {
                v.push((at(b.chimney.0.lerp(mid, 0.25), 0.8), 5.0));
            }
            v
        }
    }
}

/// Metres from a building's front wall to its furthest corner behind it.
fn hall_depth(b: &Building) -> f32 {
    let r = &b.rings[0];
    let (a, e) = (r[b.door_edge], r[(b.door_edge + 1) % r.len()]);
    let u = (e - a).normalize_or_zero();
    r.iter().map(|q| (*q - a).perp_dot(u).abs()).fold(0.0, f32::max)
}

/// How high a bell tower's bell chamber stands over its ground floor; `None`
/// for any other building.
pub fn bell_floor(b: &Building) -> Option<f32> {
    b.make.as_ref().filter(|m| m.ty == Some(super::town::massing::Type::Belfry)).map(|m| belfry_top(b, m).0)
}

/// The height of a bell tower's top floor over its ground, and which it is.
fn belfry_top(b: &Building, mk: &super::dwelling::Make) -> (f32, f32) {
    let floors = ((b.wall_top - b.base - b.plinth - mk.ground) / b.floor).floor().max(1.0);
    (mk.ground + (floors - 1.0) * b.floor, floors)
}

/// The material for one voxel of the walls, roof and rooms of a building,
/// `d` m in from the wall's face.
#[allow(clippy::too_many_arguments)]
fn wall_voxel(c: &City, b: &Building, ym: f32, ground: f32, p: Vec2, d: f32, ring: usize, edge: usize, t: f32, len: f32, vs: f32) -> Option<Mat> {
    let y = ym - b.base;
    let shell = d < vs;
    let behind = d < vs * 2.0;
    // The chimney stands through the roof.
    if b.chimney.1 > 0.0 && ym >= b.wall_top - 0.5 && ym < b.chimney.1 {
        let q = p - b.chimney.0;
        let n = Vec2::new(-b.axis.y, b.axis.x);
        if q.dot(b.axis).abs() < 0.45 && q.dot(n).abs() < 0.45 {
            return Some(if ym >= b.chimney.1 - 0.25 { c.metal } else { c.chimney });
        }
    }
    if ym >= b.wall_top {
        if b.roof == Roof::Flat {
            // A parapet at the edge, plant boxes and vents on top.
            let parapet = d < 0.3 + vs * 0.5;
            if parapet {
                return if ym < b.wall_top + 0.6 { Some(b.trim) } else { None };
            }
            if b.style != Style::House && d > 1.2 {
                let (cx, cz) = ((p.x / 3.0).floor() as i32, (p.y / 3.0).floor() as i32);
                let (fx, fz) = (p.x / 3.0 - cx as f32, p.y / 3.0 - cz as f32);
                if hash(cx, cz, b.seed) < 0.12 && (0.25..0.75).contains(&fx) && (0.3..0.7).contains(&fz) && ym < b.wall_top + 0.75 + 0.5 * hash(cz, cx, b.seed ^ 9) {
                    return Some(c.metal);
                }
            }
            return None;
        }
        let top = b.roof_line(p, d) + 0.3;
        if ym >= top {
            return None;
        }
        if ym >= top - 0.35 {
            return Some(b.roof_mat);
        }
        // Under the roof: the gable ends are wall, with a small attic window.
        if ring == 0 && shell && b.gable_end(edge) && (t - len * 0.5).abs() < 0.45 && ym - b.wall_top > 0.5 && ym - b.wall_top < 1.4 && ym < top - 0.8 {
            return Some(AIR);
        }
        if ring == 0 && behind && !shell && b.gable_end(edge) && (t - len * 0.5).abs() < 0.45 && ym - b.wall_top > 0.5 && ym - b.wall_top < 1.4 && ym < top - 0.8 {
            return Some(c.glass);
        }
        // A dim loft behind it.
        if ring == 0 && !behind && b.gable_end(edge) && (t - len * 0.5).abs() < 0.9 && ym - b.wall_top > 0.2 && ym - b.wall_top < 1.7 {
            let e = d - vs * 2.0;
            let open = vs <= 0.3 && e < 1.0 && (t - len * 0.5).abs() < 0.6 && ym - b.wall_top > 0.5 && ym - b.wall_top < 1.4 && ym < top - 0.8;
            if open {
                return Some(AIR);
            }
            if e < 1.0 + vs {
                return Some(b.room.wall);
            }
        }
        return Some(b.wall);
    }
    if b.roof == Roof::Flat && ym >= b.wall_top - vs {
        return Some(b.roof_mat);
    }
    if !behind {
        let room = if y >= b.plinth && ym > ground + 0.25 {
            room_voxel(b, y - b.plinth, b.wall_top - ym, d, ring, edge, t, len, vs)
        } else {
            None
        };
        return Some(room.unwrap_or(b.wall));
    }
    // The raised ground floor's plinth.
    if y < b.plinth {
        return Some(b.plinth_mat);
    }
    let yf = y - b.plinth;
    let (fl, yin) = floor_of(b, yf);
    // The door: recessed one voxel, a frame of trim round it, and on some
    // houses a glazed upper panel.
    if ring == 0 && edge == b.door_edge && len >= 2.0 && b.make.as_ref().is_none_or(|m| m.door && m.wide.is_none()) {
        let along = (t - b.door_t).abs();
        if along < 0.5 && yf < 2.1 {
            if shell {
                return Some(AIR);
            }
            if b.style == Style::Shop {
                return Some(c.glass);
            }
            if b.door_glass && along < 0.25 && yf > 1.3 && yf < 1.85 {
                return Some(c.glass);
            }
            return Some(b.door_mat);
        }
        if shell && b.style != Style::Shop && along < 0.75 && yf < 2.35 {
            return Some(b.trim);
        }
    }
    let open = if windowed(b, fl, ring, edge, t, len) { opening(b, fl, yin, t, len) } else { 0 };
    if open > 0 && ym > ground + 0.25 {
        return Some(if shell { AIR } else { c.glass });
    }
    if shell {
        // Window frames on houses.
        let framed = b.make.as_ref().map_or(b.style == Style::House, |m| m.frames && b.style != Style::Shop && windowed(b, fl, ring, edge, t, len));
        if framed && ym > ground + 0.25 {
            let near = |dt: f32, dy: f32| opening(b, fl, yin + dy, t + dt, len) > 0;
            if near(0.22, 0.0) || near(-0.22, 0.0) || near(0.0, 0.22) || near(0.0, -0.22) {
                return Some(b.trim);
            }
        }
        // Trim: corners of houses, floor lines of blocks, the shop sign band.
        let corner = t < 0.25 || t > len - 0.25;
        let line = match b.style {
            _ if b.make.as_ref().is_some_and(|m| m.jetty > 0.0 && ring == 0 && edge == b.door_edge) => fl == 1 && yin < 0.25,
            Style::Block | Style::Church if b.make.is_some() => fl > 0 && yin < 0.25 && b.make.as_ref().is_some_and(|m| m.band),
            Style::Block => fl > 0 && yin < 0.25,
            Style::Shop => fl == 0 && yin >= 3.4,
            _ => false,
        };
        if ivy_at(c, b, p, ym) {
            return Some(c.ivy_mat);
        }
        if corner && b.style == Style::House || line {
            return Some(b.trim);
        }
    }
    Some(b.wall)
}

/// How far a window box stands out from the wall, metres.
const BOX_M: f32 = 0.26;

/// A box of flowers under a window of the street front, `y` over the
/// building's base: the box below the sill and the flowers over it, across
/// the foot of the glass.
fn window_box(b: &Building, y: f32, d: f32, ring: usize, edge: usize, t: f32, len: f32) -> Option<Mat> {
    let (wood, bloom) = b.flowers?;
    if ring != 0 || edge != b.door_edge || d >= BOX_M || y < b.plinth || len < 2.0 || t < 0.6 || t > len - 0.6 {
        return None;
    }
    let (fl, yin) = floor_of(b, y - b.plinth);
    let (w, half, y0, _, kind) = bays(b, fl, len);
    if !windowed(b, fl, ring, edge, t, len) || b.make.as_ref().is_some_and(|m| m.jetty > 0.0) {
        return None;
    }
    let from = if b.make.is_some() { 0.5 } else { 0.6 };
    let k = ((t - from) / w) as i32;
    let mid = from + (k as f32 + 0.5) * w;
    if kind != 1 || (t - mid).abs() >= half + 0.1 || yin < y0 - 0.25 || yin >= y0 + 0.25 {
        return None;
    }
    // None across the door or its porch, over the eaves, or at the odd
    // window nobody waters.
    let at_door = fl == 0 && (mid - b.door_t).abs() < half + 0.9f32.max(b.porch.1);
    if at_door || b.base + y + 1.0 > b.wall_top || hash(k, fl, b.seed ^ 0xf10) < 0.2 {
        return None;
    }
    Some(if yin < y0 { wood } else { bloom })
}

/// What is on and by a building's front: where along it, metres, and of what.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Fittings {
    /// The step's stone, where there is one, and the mat on it or before
    /// the door.
    step: Option<Mat>,
    mat: Option<Mat>,
    lantern: Option<(f32, Mat, Mat)>,
    mail: Option<(f32, Mat)>,
    /// The pot, what grows in it, and whether it grows tall.
    pots: Vec<(f32, Mat, Mat, bool)>,
}

/// How far out a door's step stands, metres, and half its width.
const STOOP_M: (f32, f32) = (1.0, 0.9);

/// Whether a building's door is one with a step, a mat and a lantern to it.
fn stoops(m: &super::dwelling::Make) -> bool {
    use super::town::massing::Type;
    let homely = matches!(m.ty, Some(Type::Cottage | Type::RowHouse | Type::Merchant | Type::House));
    homely && m.door && m.arch.is_none() && m.wide.is_none()
}

/// Give the fronts of a town's houses their fittings, by `k`, once their
/// doors are where they will stay.
fn fit_fronts(all: &mut [Building], k: &FrontKit, mat: &mut dyn FnMut(&str) -> Mat) {
    use super::town::massing::Type;
    for b in all.iter_mut().filter(|b| !b.afloat && b.porch.0 == 0.0) {
        let Some(m) = b.make.as_ref().filter(|m| m.door && m.wide.is_none()) else { continue };
        let Some(ty) = m.ty.filter(|t| !matches!(t, Type::Barn | Type::Shed | Type::WallTower | Type::Belfry)) else { continue };
        let len = b.rings[0][b.door_edge].distance(b.rings[0][(b.door_edge + 1) % b.rings[0].len()]);
        if len < 3.0 {
            continue;
        }
        let homely = stoops(m);
        let u = |n: u32| super::noise::unit(super::noise::hash32(b.seed ^ 0xf17 ^ n.wrapping_mul(0x9e37_79b9)));
        // Clear wall at `t` between two heights over the floor.
        let clear = |t: f32, lo: f32, hi: f32| {
            t > 0.3 && t < len - 0.3 && {
                let mut y = lo;
                let mut ok = true;
                while y < hi {
                    ok &= [-0.13, 0.13].iter().all(|o| !windowed(b, 0, 0, b.door_edge, t + o, len) || opening(b, 0, y, t + o, len) == 0);
                    y += 0.12;
                }
                ok
            }
        };
        let mut pick = |l: &[String], n: u32| l.get((u(n) * l.len() as f32) as usize).map(|s| mat(s));
        let mut f = Fittings::default();
        if homely && b.plinth > 0.4 {
            f.step = pick(&k.step_mats, 14);
        }
        if (homely || ty == Type::Inn) && u(1) < k.mats {
            f.mat = pick(&k.mat_mats, 2);
        }
        let side = if u(3) < 0.5 { 1.0 } else { -1.0 };
        let near = |s: f32, lo: f32, hi: f32| [0.95, 1.2, 1.45].iter().map(|o| b.door_t + s * o).find(|&t| clear(t, lo, hi));
        let share = if ty == Type::Inn { 1.0 } else { k.lanterns };
        if u(4) < share {
            let one = |s: &String| std::slice::from_ref(s).to_vec();
            if let (Some(t), Some(glass), Some(iron)) = (near(side, 1.9, 2.4).or(near(-side, 1.9, 2.4)), pick(&one(&k.lantern_mat), 5), pick(&one(&k.bracket), 5)) {
                f.lantern = Some((t, glass, iron));
            }
        }
        if homely && u(6) < k.mail {
            if let (Some(t), Some(m)) = (near(-side, 1.0, 1.45), pick(&k.mail_mats, 7)) {
                f.mail = Some((t, m));
            }
        }
        if u(8) < k.pots && ty != Type::Smithy && ty != Type::Warehouse {
            if let (Some(pot), Some(plant)) = (pick(&k.pot_mats, 9), pick(&k.plants, 10)) {
                // A pair at the door, or one there and a few along the wall.
                let out = if f.step.is_some() { STOOP_M.1 + 0.25 } else { 1.05 };
                let pair = u(11) < 0.5;
                f.pots.push((b.door_t + side * out, pot, plant, pair && u(12) < 0.5));
                if pair {
                    f.pots.push((b.door_t - side * out, pot, plant, u(12) < 0.5));
                } else {
                    for i in 0..(u(13) * 3.0) as u32 {
                        let other = pick(&k.plants, 20 + i).unwrap_or(plant);
                        f.pots.push((b.door_t + side * (out + 0.5 + 0.5 * i as f32), pot, other, u(24 + i) < 0.3));
                    }
                }
                f.pots.retain(|q| q.0 > 0.3 && q.0 < len - 0.3);
            }
        }
        b.reach = b.reach.max(if f.step.is_some() { STOOP_M.0 + 0.1 } else { 0.6 });
        b.fittings = Some(Box::new(f));
    }
}

/// One voxel of a front's fittings, `d` metres out from it and `t` along.
fn fitting_voxel(b: &Building, f: &Fittings, ym: f32, ground: f32, d: f32, t: f32, vs: f32) -> Option<Mat> {
    let yf = ym - b.base - b.plinth;
    let x = (t - b.door_t).abs();
    let over = ym - ground;
    if let Some(stone) = f.step {
        // Down to the street, however far that is, and one step to it.
        let top = if d < STOOP_M.0 - 0.35 { 0.0 } else { -0.25 };
        if x < STOOP_M.1 && d < STOOP_M.0 && yf < top && over > -0.3 {
            return Some(match f.mat {
                Some(m) if vs < 0.3 && yf > -vs && x < 0.5 && d < 0.5 => m,
                _ => stone,
            });
        }
    }
    // The rest is too small for a coarse chunk.
    if vs > 0.3 || d >= 0.55 {
        return None;
    }
    if let (Some(m), None) = (f.mat, f.step) {
        if x < 0.5 && over < 0.0 && over > -vs {
            return Some(m);
        }
    }
    let half = vs * 0.5 + 0.01;
    if let Some((at, glass, iron)) = f.lantern {
        if (t - at).abs() < half && d < 0.26 && (1.9..2.4).contains(&yf) {
            return Some(if yf < 2.15 { glass } else { iron });
        }
    }
    if let Some((at, m)) = f.mail {
        if (t - at).abs() < half && d < 0.26 && (1.0..1.45).contains(&yf) {
            return Some(m);
        }
    }
    if d < 0.3 && over >= 0.0 {
        for &(at, pot, plant, tall) in &f.pots {
            if (t - at).abs() < half && over < if tall { 1.0 } else { 0.5 } {
                return Some(if over < 0.25 { pot } else { plant });
            }
        }
    }
    None
}

/// Where the lantern by a building's door hangs.
pub fn door_lamp(b: &Building) -> Option<glam::Vec3> {
    let (t, ..) = b.fittings.as_ref()?.lantern?;
    let r = &b.rings[0];
    let (a, e) = (r[b.door_edge], r[(b.door_edge + 1) % r.len()]);
    let u = (e - a).normalize_or_zero();
    let mid = r.iter().copied().sum::<Vec2>() / r.len() as f32;
    let n = Vec2::new(-u.y, u.x);
    let n = if (a - mid).dot(n) < 0.0 { -n } else { n };
    let p = a + u * t + n * 0.35;
    Some(glam::Vec3::new(p.x, b.base + b.plinth + 2.0, p.y))
}

/// The material for one voxel just outside the outline (eaves, porch, step),
/// `d` metres out from edge `edge`.
#[allow(clippy::too_many_arguments)]
fn outside_voxel(c: &City, b: &Building, ym: f32, ground: f32, p: Vec2, d: f32, ring: usize, edge: usize, t: f32, len: f32, vs: f32) -> Option<Mat> {
    let y = ym - b.base;
    if let Some(m) = b.fittings.as_ref().filter(|_| ring == 0 && edge == b.door_edge).and_then(|f| fitting_voxel(b, f, ym, ground, d, t, vs)) {
        return Some(m);
    }
    if y < 0.0 {
        return None;
    }
    if let Some(mk) = &b.make {
        // Nothing hangs out over a neighbour that stands against this wall.
        if ring == 0 && mk.blind.get(edge).is_some_and(|&top| y < top + 0.5) {
            return None;
        }
        if ring == 0 && edge == b.door_edge {
            let yf = y - b.plinth;
            if mk.jetty > 0.0 && d < mk.jetty && yf >= mk.ground && ym < b.roof_line(p, -d) - 0.05 {
                return wall_voxel(c, b, ym, b.base - 9.0, p, mk.jetty - d, ring, edge, t, len, vs);
            }
            if mk.hoist && d < 1.25 && (t - len * 0.5).abs() < 0.14 && (b.wall_top + 0.6..b.wall_top + 0.85).contains(&ym) {
                return Some(b.trim);
            }
            if mk.shutter != AIR && d < 0.26 && mk.jetty == 0.0 && y >= b.plinth {
                let (fl, yin) = floor_of(b, yf);
                let (w, half, y0, y1, kind) = bays(b, fl, len);
                let x = ((t - 0.5).rem_euclid(w) - w * 0.5).abs();
                if kind == 1 && t > 0.5 && t < len - 0.5 && yin >= y0 && yin < y1 && ym < b.wall_top && x >= half && x < half + 0.45 && half + 0.4 < w * 0.5 && windowed(b, fl, ring, edge, t, len) {
                    return Some(mk.shutter);
                }
            }
        }
    }
    if let Some(m) = window_box(b, y, d, ring, edge, t, len) {
        return Some(m);
    }
    // Eaves: the roof runs on past the walls.
    if b.roof != Roof::Flat && d < b.eave && ring == 0 {
        let top = b.roof_line(p, -d) + 0.3;
        if ym < top && ym >= top - 0.35 {
            return Some(b.roof_mat);
        }
    }
    if ring != 0 || edge != b.door_edge || b.style != Style::House {
        return None;
    }
    let (depth, half) = b.porch;
    let along = (t - b.door_t).abs();
    let deck = b.plinth.max(0.25);
    if depth > 0.0 && d < depth && along < half {
        if y < deck {
            return Some(c.porch_floor);
        }
        let posts = d > depth - 0.3 && along > half - 0.3;
        if posts && y < deck + 2.45 {
            return Some(b.trim);
        }
        if y >= deck + 2.45 && y < deck + 2.7 {
            return Some(b.roof_mat);
        }
        return None;
    }
    // Steps up to the door (or the porch).
    let out = if depth > 0.0 { d - depth } else { d };
    if along < 0.6 && out >= 0.0 && b.plinth > 0.2 {
        let step = (out / 0.3).floor();
        let h = deck - 0.25 * (step + 1.0);
        if y < h {
            return Some(b.plinth_mat);
        }
    }
    None
}

/// Draw the city items in `list` into a padded chunk whose first voxel's corner
/// is at `o`. `ground(px, pz)` is the terrain height of a padded column.
#[allow(clippy::too_many_arguments)]
pub fn draw(c: &City, list: &[u32], v: &mut [Mat], o: Vec3, vsize: f32, pad: usize, pady: usize, idx: impl Fn(usize, usize, usize) -> usize, ground: impl Fn(usize, usize) -> f32) -> bool {
    let mut any = false;
    // Only items whose height range meets this chunk's; buildings also get the
    // padded rows that range covers (one cell of slack each way).
    let (y0, y1) = (o.y, o.y + pady as f32 * vsize);
    let rows = |lo: f32, hi: f32| {
        let a = ((lo - o.y) / vsize - 1.0).floor().max(0.0) as usize;
        let b = ((hi - o.y) / vsize + 1.0).ceil().clamp(0.0, pady as f32) as usize;
        a..b.max(a)
    };
    let list: Vec<(u32, std::ops::Range<usize>)> = list
        .iter()
        .filter_map(|&id| {
            let k = (id & ID_MASK) as usize;
            let (lo, hi) = match id & !ID_MASK {
                0 => {
                    let b = &c.buildings[k];
                    (b.base - 6.5, (b.wall_top + b.max_rise + 2.0).max(b.chimney.1 + 0.5))
                }
                DECK => {
                    let dk = &c.decks[k];
                    (dk.a.y.min(dk.b.y) - dk.depth(), dk.a.y.max(dk.b.y) + 1.5)
                }
                _ => (f32::MIN, c.piers[k].top + 0.5),
            };
            (lo < y1 && hi > y0).then(|| (id, rows(lo, hi)))
        })
        .collect();
    if list.is_empty() {
        return false;
    }
    for pz in 0..pad {
        let zm = o.z + (pz as f32 + 0.5) * vsize;
        for px in 0..pad {
            let xm = o.x + (px as f32 + 0.5) * vsize;
            let p = Vec2::new(xm, zm);
            let g = ground(px, pz);
            for (id, ys) in &list {
                let id = *id;
                let k = (id & ID_MASK) as usize;
                match id & !ID_MASK {
                    0 => {
                        let b = &c.buildings[k];
                        let r = b.reach;
                        if p.x < b.lo.x - r || p.x > b.hi.x + r || p.y < b.lo.y - r || p.y > b.hi.y + r {
                            continue;
                        }
                        let ins = inside(&b.rings, p);
                        let (d, ring, edge, t, len) = nearest_edge(&b.rings, p);
                        if !ins && d > r {
                            continue;
                        }
                        for py in ys.clone() {
                            let ym = o.y + (py as f32 + 0.5) * vsize;
                            let m = if ins {
                                inside_voxel(c, b, ym, g, p, d, ring, edge, t, len, vsize)
                            } else {
                                outside_voxel(c, b, ym, g, p, d, ring, edge, t, len, vsize)
                            };
                            if let Some(m) = m {
                                let i = idx(px, py, pz);
                                // Outside the walls nothing is carved, only added.
                                if ins || m != AIR {
                                    v[i] = m;
                                    any = true;
                                }
                            }
                        }
                    }
                    DECK => {
                        let dk = &c.decks[k];
                        let (a, b) = (Vec2::new(dk.a.x, dk.a.z), Vec2::new(dk.b.x, dk.b.z));
                        let (top, body) = (if dk.top != AIR { dk.top } else { c.deck_top }, if dk.body != AIR { dk.body } else { c.deck });
                        // A bank end's wings: rail from the ground up to a
                        // rail's height over the end.
                        if dk.rail {
                            for e in 0..2 {
                                if !dk.square[e] {
                                    continue;
                                }
                                let y = if e == 0 { dk.a.y } else { dk.b.y };
                                for s in [-1.0, 1.0] {
                                    let (w0, w1) = dk.wing(e, s);
                                    if seg_dist(w0, w1, p).0 > 0.2 {
                                        continue;
                                    }
                                    for py in 0..pady {
                                        let ym = o.y + (py as f32 + 0.5) * vsize;
                                        if ym >= g.min(y) - 0.5 && ym < y + 1.0 {
                                            v[idx(px, py, pz)] = c.rail;
                                            any = true;
                                        }
                                    }
                                }
                            }
                        }
                        let Some(y) = dk.surface(p, 0.0) else { continue };
                        let (d, t) = seg_dist(a, b, p);
                        // Railings along the sides. A plain deck has them only
                        // between its ends, where the distance is not round an
                        // end point (that would draw a ring); a bridge's run
                        // round its joints too, so the outside of a bend is
                        // closed, but not across another deck's surface (the
                        // inside of the bend, or a deck that meets it).
                        let edge = dk.rail
                            && d > dk.half_w - 0.3
                            && if dk.joined {
                                !list.iter().any(|&(o, _)| {
                                    o != id && o & !ID_MASK == DECK && {
                                        let od = &c.decks[(o & ID_MASK) as usize];
                                        od.joined && od.surface(p, 0.3).is_some_and(|oy| (oy - y).abs() < 1.5)
                                    }
                                })
                            } else {
                                t > 0.0 && t < 1.0
                            };
                        // On the bank it stands on its fill, never on a gap.
                        // A bridge's slab is a crown 0.75 m thick (`BRIDGE_SLAB`).
                        let slab = if dk.joined { BRIDGE_SLAB } else { 1.0 };
                        let floor = if dk.fill { (g - 0.5).min(y - slab) } else { y - slab };
                        for py in 0..pady {
                            let ym = o.y + (py as f32 + 0.5) * vsize;
                            let m = if ym < y && ym >= y - vsize {
                                top
                            } else if ym < y && ym >= floor {
                                body
                            } else if edge && ym >= y && ym < y + 1.0 {
                                c.rail
                            } else {
                                continue;
                            };
                            v[idx(px, py, pz)] = m;
                            any = true;
                        }
                    }
                    _ => {
                        let pr = &c.piers[k];
                        if p.distance(pr.at) > pr.r {
                            continue;
                        }
                        for py in 0..pady {
                            let ym = o.y + (py as f32 + 0.5) * vsize;
                            if ym < pr.top && ym > g - 1.0 {
                                v[idx(px, py, pz)] = c.deck;
                                any = true;
                            }
                        }
                    }
                }
            }
        }
    }
    any
}

// ---- building the city from the file (the `city` chronicle event) ---------------------

fn ring_of(pts: &[[f32; 2]]) -> Vec<Vec2> {
    pts.iter().map(|p| Vec2::new(p[0], p[1])).collect()
}

/// Every cell whose centre is inside the rings.
fn cells_in(f: &Fields, rings: &[Vec<Vec2>], lo: Vec2, hi: Vec2) -> Vec<usize> {
    let n = f.n as i32;
    let mut out = Vec::new();
    for z in ((lo.y / CELL).floor() as i32).max(0)..=((hi.y / CELL).ceil() as i32).min(n - 1) {
        for x in ((lo.x / CELL).floor() as i32).max(0)..=((hi.x / CELL).ceil() as i32).min(n - 1) {
            let i = z as usize * f.n + x as usize;
            if inside(rings, f.centre(i)) {
                out.push(i);
            }
        }
    }
    out
}

fn bounds(rings: &[Vec<Vec2>]) -> (Vec2, Vec2) {
    let mut lo = Vec2::splat(f32::MAX);
    let mut hi = Vec2::splat(f32::MIN);
    for p in rings.iter().flatten() {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    (lo, hi)
}

/// Paint every cell within `r` of the polyline.
fn paint_line(f: &mut Fields, pts: &[[f32; 2]], r: f32, mut g: impl FnMut(&mut Fields, usize)) {
    let n = f.n as i32;
    for w in pts.windows(2) {
        let (a, b) = (Vec2::new(w[0][0], w[0][1]), Vec2::new(w[1][0], w[1][1]));
        let (lo, hi) = (a.min(b) - Vec2::splat(r), a.max(b) + Vec2::splat(r));
        for z in ((lo.y / CELL).floor() as i32).max(0)..=((hi.y / CELL).ceil() as i32).min(n - 1) {
            for x in ((lo.x / CELL).floor() as i32).max(0)..=((hi.x / CELL).ceil() as i32).min(n - 1) {
                let i = z as usize * f.n + x as usize;
                if seg_dist(a, b, f.centre(i)).0 <= r {
                    g(f, i);
                }
            }
        }
    }
}

/// What typed buildings need to know of each other once all stand: which
/// walls have a neighbour against them and how high, a door in the middle of
/// a window bay, and chimneys on the end walls, where a terrace's hearths are.
fn fit_makes(all: &mut [Building]) {
    let mut blind: Vec<Vec<f32>> = Vec::with_capacity(all.len());
    for (k, b) in all.iter().enumerate() {
        let r = &b.rings[0];
        let mut tops = vec![0.0f32; r.len()];
        if b.make.is_some() {
            let near: Vec<&Building> = all.iter().enumerate().filter(|(j, o)| *j != k && o.lo.x < b.hi.x + 2.5 && o.hi.x > b.lo.x - 2.5 && o.lo.y < b.hi.y + 2.5 && o.hi.y > b.lo.y - 2.5).map(|(_, o)| o).collect();
            for (e, top) in tops.iter_mut().enumerate() {
                let (p, q) = (r[e], r[(e + 1) % r.len()]);
                let u = (q - p).normalize_or_zero();
                let n = Vec2::new(-u.y, u.x);
                let mid = (p + q) * 0.5;
                let n = if inside(&b.rings, mid + n * 0.2) { -n } else { n };
                // The second highest of three places along it: a neighbour
                // against most of the wall.
                let mut at = [1.0f32 / 6.0, 0.5, 5.0 / 6.0].map(|s| {
                    [0.5f32, 1.6].iter().flat_map(|&o| near.iter().filter(move |b| inside(&b.rings, p.lerp(q, s) + n * o)).map(|o| o.wall_top - b.base)).fold(0.0f32, f32::max)
                });
                at.sort_by(f32::total_cmp);
                *top = at[1];
            }
        }
        blind.push(tops);
    }
    for (b, blind) in all.iter_mut().zip(blind) {
        let Some(mut m) = b.make.take() else { continue };
        let r = b.rings[0].clone();
        let u = |k: u32| super::noise::unit(super::noise::hash32(b.seed ^ k.wrapping_mul(0x9e37_79b9)));
        if m.wide.is_none() && b.style != Style::Shop {
            let len = r[b.door_edge].distance(r[(b.door_edge + 1) % r.len()]);
            let span = len - 1.0;
            let n = (span / m.win[0].bay.max(1.0)).round().max(1.0);
            let mut k = (u(3) * n).floor();
            if let Some((at, hw, _)) = m.arch {
                // Well clear of the arch.
                k = if at < 0.5 { n - 1.0 } else { 0.0 };
                if ((k + 0.5) * span / n + 0.5 - at * len).abs() < hw + 0.8 {
                    m.arch = None;
                }
            }
            b.door_t = 0.5 + (k + 0.5) * span / n;
        }
        m.blind = blind;
        if m.chimneys > 0 && b.roof != Roof::Flat {
            let top = b.wall_top + b.max_rise + 0.9;
            let ends: Vec<Vec2> = if b.roof == Roof::Gable && r.len() == 4 {
                let c = r.iter().copied().sum::<Vec2>() * 0.25;
                let nrm = Vec2::new(-b.axis.y, b.axis.x);
                // On the ridge, half a metre in from each end wall.
                let mut at: Vec<Vec2> = (0..4).filter(|&e| b.gable_end(e)).map(|e| { let q = (r[e] + r[(e + 1) % 4]) * 0.5; q + b.axis * 0.55 * (c - q).dot(b.axis).signum() }).map(|q| q + nrm * (b.ridge - q.dot(nrm))).collect();
                if u(31) < 0.5 {
                    at.reverse();
                }
                at
            } else {
                vec![r.iter().copied().sum::<Vec2>() / r.len() as f32]
            };
            if let Some(&q) = ends.first() {
                b.chimney = (q, top);
            }
            if m.chimneys > 1 {
                m.stack = ends.get(1).map(|&q| (q, top));
            }
        }
        b.make = Some(m);
    }
}

/// Run the `city` event: streets and areas into the fields, buildings levelled
/// onto pads, decks, piers and street trees kept for later. `mat` resolves a
/// library material name (warning when it is missing).
pub fn build(f: &mut Fields, file: &CityFile, kit: &Kit, cause: u16, seed: u32, mut base_mat: impl FnMut(&str) -> Mat) -> (City, String) {
    let sea = f.sea;
    let mut mat = |name: &str| base_mat(kit.remap.get(name).map_or(name, |s| s.as_str()));
    // Areas: parks and woods become regions for biomes, paved areas get a surface.
    let paved = mat(&kit.road);
    let mut regions = 0;
    for a in &file.areas {
        let rings = vec![ring_of(&a.poly)];
        let (lo, hi) = bounds(&rings);
        let cells = cells_in(f, &rings, lo, hi);
        if a.kind == "paved" {
            for i in cells {
                if f.h[i] > sea {
                    f.surface[i] = paved;
                    f.occupied[i] = true;
                }
            }
            continue;
        }
        let r = f.region_id(&format!("city_{}", a.kind));
        for i in cells {
            f.region[i] = r;
            f.cause[i] = cause;
        }
        regions += 1;
    }
    let mut city = City {
        glass: mat(&kit.glass),
        metal: mat(&kit.metal),
        deck: mat(&kit.deck),
        deck_top: mat(&kit.deck_top),
        pavement: mat(&kit.pavement),
        rail: mat(&kit.rail),
        chimney: mat(&kit.chimney),
        porch_floor: mat(&kit.porch_floor),
        ivy: kit.ivy,
        ivy_mat: kit.ivy_mat.as_deref().or((kit.dress.fronts.ivied > 0.0).then_some(&kit.dress.fronts.ivy_mat)).map_or(0, &mut mat),
        ..City::default()
    };
    // Streets: kept as segments (the generator draws the surface per voxel
    // column); the fields only learn that nothing grows there.
    city.streets = streets_from(&file.streets, &mut mat);
    for s in &file.streets {
        let wide = s.halves.iter().fold(s.width * 0.5, |a, &b| a.max(b)) + s.strip + s.walks.iter().fold(s.walk, |a, &b| a.max(b));
        paint_line(f, &s.pts, wide, |f, i| {
            if f.h[i] > sea {
                f.occupied[i] = true;
                f.cause[i] = cause;
            }
        });
    }
    // Junction pads: their ground is street ground too.
    for pd in &file.pads {
        let pad = pd.map(|name| mat(name));
        let r = pad.reach;
        let n = f.n as i32;
        let (lo, hi) = (pad.at - Vec2::splat(r), pad.at + Vec2::splat(r));
        for z in ((lo.y / CELL).floor() as i32).max(0)..=((hi.y / CELL).ceil() as i32).min(n - 1) {
            for x in ((lo.x / CELL).floor() as i32).max(0)..=((hi.x / CELL).ceil() as i32).min(n - 1) {
                let i = z as usize * f.n + x as usize;
                if f.h[i] > sea && matches!(pad.at(f.centre(i)), Some(Surface::Road(_) | Surface::Walk)) {
                    f.occupied[i] = true;
                    f.cause[i] = cause;
                }
            }
        }
        city.pads.push(pad);
    }
    // Buildings.
    let doors: Vec<Mat> = kit.doors.iter().map(|d| mat(d)).collect();
    let plinths: Vec<Mat> = kit.plinths.iter().map(|d| mat(d)).collect();
    let mut afloat = 0;
    let mut kinds = [0usize; 3];
    for bd in &file.buildings {
        if bd.poly.len() < 3 {
            continue;
        }
        let mut rings = vec![ring_of(&bd.poly)];
        rings.extend(bd.holes.iter().filter(|h| h.len() >= 3).map(|h| ring_of(h)));
        let (lo, hi) = bounds(&rings);
        let mut cells = cells_in(f, &rings, lo, hi);
        if cells.is_empty() {
            cells.push(f.idx((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5));
        }
        let wet = cells.iter().filter(|&&i| f.h[i] < sea).count();
        let on_water = wet * 2 > cells.len();
        let base = if on_water {
            afloat += 1;
            sea + 0.3
        } else {
            // On a slope the floor sits a little above the middle of the ground
            // under it: the downhill side stands on a foundation, the uphill
            // side is cut in a little, and nothing is buried to the eaves.
            let mut hs: Vec<f32> = cells.iter().filter(|&&i| f.h[i] >= sea).map(|&i| f.h[i]).collect();
            if hs.is_empty() {
                sea + 0.3
            } else {
                hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
                hs[(hs.len() as f32 * 0.6) as usize % hs.len()]
            }
        };
        for &i in &cells {
            if !on_water && f.h[i] >= sea {
                f.h[i] = base;
            }
            f.occupied[i] = true;
            f.cause[i] = cause;
        }
        // Keep trees a little off the walls.
        let (blo, bhi) = (lo - Vec2::splat(2.0), hi + Vec2::splat(2.0));
        for i in cells_in(f, &[vec![blo, Vec2::new(bhi.x, blo.y), bhi, Vec2::new(blo.x, bhi.y)]], blo, bhi) {
            if nearest_edge(&rings, f.centre(i)).0 < 2.0 {
                f.occupied[i] = true;
            }
        }
        let style = match bd.style.as_str() {
            "house" => Style::House,
            "shop" => Style::Shop,
            "industrial" => Style::Industrial,
            "church" => Style::Church,
            _ => Style::Block,
        };
        let bseed = super::noise::hash2(bd.id as i32, (bd.id >> 32) as i32, seed);
        let u = |k: u32| super::noise::unit(super::noise::hash32(bseed ^ k.wrapping_mul(0x9e37_79b9)));
        // The ridge runs along the outline's longest wall.
        let outer = &rings[0];
        let mut axis = Vec2::X;
        let mut longest = 0.0;
        for i in 0..outer.len() {
            let e = outer[(i + 1) % outer.len()] - outer[i];
            if e.length() > longest {
                longest = e.length();
                axis = e / e.length();
            }
        }
        if let Some([x, z]) = bd.ridge {
            let v = Vec2::new(x, z);
            if v.length() > 1e-3 {
                axis = v.normalize();
            }
        }
        let nrm = Vec2::new(-axis.y, axis.x);
        let (mut v0, mut v1, mut a0, mut a1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for q in outer {
            v0 = v0.min(q.dot(nrm));
            v1 = v1.max(q.dot(nrm));
            a0 = a0.min(q.dot(axis));
            a1 = a1.max(q.dot(axis));
        }
        let half_w = (v1 - v0) * 0.5;
        let roof = match (bd.roof.as_str(), style) {
            ("gable", _) => Roof::Gable,
            ("hip", _) => Roof::Hip,
            _ => Roof::Flat,
        };
        let house = style == Style::House;
        let mut pitch = match (roof, style) {
            (Roof::Flat, _) => 0.0,
            (_, Style::Church) => 1.1,
            _ => 0.5 + 0.45 * u(1),
        };
        let mut max_rise = (pitch * half_w).min(if roof == Roof::Gable { 5.5 } else { 4.0 });
        // An import that worked the rise out itself: take it, and slope the
        // roof to match so the ridge lands where it was meant to.
        if bd.roof_rise > 0.0 && roof != Roof::Flat {
            max_rise = bd.roof_rise;
            let across = if bd.make.as_ref().is_some_and(|m| m.lean) { half_w * 2.0 } else { half_w };
            pitch = (max_rise / across.max(0.5)).clamp(0.15, if bd.make.is_some() { 2.2 } else { 1.6 });
        }
        let plinth = match &bd.make {
            Some(m) if on_water || !m.door || style == Style::Shop || m.arch.is_some() || m.wide.is_some() || m.hall => 0.0,
            Some(m) if stoops(m) && u(20) < kit.dress.fronts.stoops => 0.5,
            Some(_) => 0.25 * (u(2) * 2.0).floor(),
            None if house && !on_water => 0.25 * (u(2) * 4.0).floor(),
            None => 0.0,
        };
        let wall_top = base + bd.height + plinth;
        // The door's edge, and where along it.
        let door_edge = bd.door.min(outer.len() - 1);
        let de = outer[(door_edge + 1) % outer.len()] - outer[door_edge];
        let dlen = de.length();
        let door_t = if house && dlen > 4.0 { dlen * (0.3 + 0.4 * u(3)) } else { dlen * 0.5 };
        let porch = if house && !on_water && dlen >= 4.0 && u(4) < 0.55 && bd.make.is_none() {
            let half = (1.2 + 1.2 * u(5)).min(door_t - 0.2).min(dlen - door_t - 0.2);
            if half > 0.9 {
                (1.8 + 0.6 * u(6), half)
            } else {
                (0.0, 0.0)
            }
        } else {
            (0.0, 0.0)
        };
        let chimney = if bd.make.is_some() {
            (Vec2::ZERO, 0.0)
        } else if roof != Roof::Flat && house && u(7) < 0.55 {
            let c = axis * ((a0 + a1) * 0.5 + (a1 - a0) * (u(8) - 0.5) * 0.5) + nrm * ((v0 + v1) * 0.5 + half_w * 0.35 * (u(9) - 0.5));
            (c, wall_top + max_rise + 0.9)
        } else {
            (Vec2::ZERO, 0.0)
        };
        let eave: f32 = if roof == Roof::Flat { 0.0 } else { bd.eave.unwrap_or(0.5) };
        let flowers = match &kit.dress.box_mat {
            Some(wood) if matches!(style, Style::House | Style::Block | Style::Shop) && !kit.dress.flowers.is_empty() && u(18) < kit.dress.boxes => {
                let l = &kit.dress.flowers;
                Some((mat(wood), mat(&l[(u(19) * l.len() as f32) as usize % l.len()])))
            }
            _ => None,
        };
        let built_on = bd.make.as_ref().map_or(0.0, |m| if m.hoist { 1.3 } else { m.jetty + 0.4 });
        let reach = eave.max(built_on).max(if flowers.is_some() { BOX_M } else { 0.0 }).max(if porch.0 > 0.0 { porch.0 + 0.1 } else { 0.0 }).max(if plinth > 0.2 { 1.5 } else { 0.0 });
        kinds[match roof {
            Roof::Flat => 0,
            Roof::Hip => 1,
            Roof::Gable => 2,
        }] += 1;
        let make = bd.make.clone().map(|mut m| {
            m.shutter = bd.shutters.as_deref().map_or(AIR, &mut mat);
            m
        });
        let eave = eave + make.as_ref().map_or(0.0, |m| m.jetty);
        city.buildings.push(Building {
            make,
            rings,
            lo,
            hi,
            reach,
            base,
            plinth,
            wall_top,
            floor: bd.floor,
            style,
            roof,
            pitch,
            max_rise,
            axis,
            ridge: (v0 + v1) * 0.5,
            half_w,
            eave,
            wall: mat(&bd.wall),
            trim: mat(&bd.trim),
            roof_mat: mat(&bd.roof_mat),
            door_mat: doors[(u(10) * doors.len() as f32) as usize % doors.len()],
            plinth_mat: plinths[(u(11) * 3.0) as usize % 3],
            door_edge,
            door_t,
            porch,
            chimney,
            door_glass: u(14) < 0.45,
            win_w: 0.9 + 0.5 * u(12),
            bay: 0.85 + 0.3 * u(13),
            seed: bseed,
            afloat: on_water,
            flowers,
            ivy: if bd.make.as_ref().is_some_and(|m| m.ty.is_some()) && style != Style::Shop && u(21) < kit.dress.fronts.ivied { kit.ivy.max(0.4 + 0.25 * u(22)) } else { kit.ivy },
            fittings: None,
            room: {
                let k = &kit.rooms;
                let mut pick = |v: &[String], n: u32| v.get((u(n) * v.len() as f32) as usize).map_or(AIR, |m| mat(m));
                let (floor, wood, cloth) = (pick(&k.floors, 15), pick(&k.wood, 16), pick(&k.cloth, 17));
                // Short lists go round again.
                let mut nth = |v: &[String], i: usize| v.get(i % v.len().max(1)).map_or(AIR, |m| mat(m));
                Room {
                    wall: nth(std::slice::from_ref(&k.wall), 0),
                    lamps: std::array::from_fn(|i| nth(&k.lamps, i)),
                    hall_lamp: nth(std::slice::from_ref(&k.hall_lamp), 0),
                    floor,
                    wood,
                    cloth,
                    goods: std::array::from_fn(|i| nth(&k.goods, i)),
                }
            },
        });
    }
    fit_makes(&mut city.buildings);
    fit_fronts(&mut city.buildings, &kit.dress.fronts, &mut mat);
    for d in &file.decks {
        let top = match &d.top {
            Some(n) => mat(n),
            None => AIR,
        };
        let last = d.pts.len().saturating_sub(2);
        let xz = |p: [f32; 3]| Vec2::new(p[0], p[2]);
        let clip = if d.pts.len() >= 2 {
            let (n, m) = (d.pts.len() - 1, d.pts.len() - 2);
            [
                d.ends[0].then(|| (xz(d.pts[0]), (xz(d.pts[1]) - xz(d.pts[0])).normalize_or_zero())),
                d.ends[1].then(|| (xz(d.pts[n]), (xz(d.pts[m]) - xz(d.pts[n])).normalize_or_zero())),
            ]
        } else {
            [None; 2]
        };
        for (j, w) in d.pts.windows(2).enumerate() {
            let fill = d.fill.get(j).copied().unwrap_or(false);
            city.decks.push(Deck {
                joined: d.bridge,
                square: [j == 0 && d.ends[0], j == last && d.ends[1]],
                clip,
                fill,
                rail: !d.culvert,
                top: if fill || d.culvert || d.paved { top } else { AIR },
                ..Deck::plain(Vec3::from(w[0]), Vec3::from(w[1]), d.width * 0.5 + 0.6)
            });
        }
        // Nothing grows under a deck: crowns would come up through it.
        let flat: Vec<[f32; 2]> = d.pts.iter().map(|p| [p[0], p[2]]).collect();
        paint_line(f, &flat, d.width * 0.5 + 6.0, |f, i| f.occupied[i] = true);
    }
    for p in &file.piers {
        city.piers.push(Pier {
            at: Vec2::new(p[0], p[1]),
            r: p[2],
            top: p[3],
        });
    }
    let tree_name = |n: &String| kit.remap.get(n).cloned().unwrap_or_else(|| n.clone());
    city.trees = file.trees.iter().map(|(x, z, name)| (Vec2::new(*x, *z), tree_name(name))).collect();
    // A theme may plant more: another tree beside some of them, 3-5 m along.
    if kit.tree_boost > 0.0 {
        let base: Vec<(Vec2, String)> = city.trees.clone();
        for (k, (p, name)) in base.iter().enumerate() {
            let u = |j: u32| super::noise::unit(super::noise::hash32(seed ^ (k as u32).wrapping_mul(0x9e37_79b9) ^ j));
            if u(1) < kit.tree_boost {
                let a = u(2) * std::f32::consts::TAU;
                let r = 3.0 + 2.0 * u(3);
                city.trees.push((*p + Vec2::new(a.cos(), a.sin()) * r, name.clone()));
            }
        }
    }
    let msg = format!(
        "{} buildings ({} afloat; roofs {} flat, {} hip, {} gable), {} streets, {} trees, {} deck segments, {} piers, {} areas as regions",
        city.buildings.len(),
        afloat,
        kinds[0],
        kinds[1],
        kinds[2],
        file.streets.len(),
        city.trees.len(),
        city.decks.len(),
        city.piers.len(),
        regions
    );
    (city, msg)
}

#[cfg(test)]
mod kit_tests {
    use super::Kit;
    use crate::library::Library;

    /// A kit that says nothing is the city the importer meant: asphalt,
    /// concrete, tar. Every role has a default, so a two-line kit is legal.
    #[test]
    fn a_kit_that_says_nothing_is_the_plain_city() {
        let k = Kit::default();
        assert_eq!(k.road, "road_asphalt");
        assert_eq!(k.deck_top, "road_asphalt", "a bridge is surfaced like a road");
        assert_eq!(k.doors.len(), 7);
        assert_eq!(k.plinths.len(), 3);
        assert_eq!(k.ivy, 0.0);
        assert!(k.remap.is_empty());
    }

    /// The library's own kits: `modern` is the plain one, and `faerie` starts
    /// from it (`"like"`) and changes the ground underfoot without having to
    /// repeat the doors.
    #[test]
    fn the_library_kits_load_and_inherit() {
        let (lib, errs) = Library::load(&crate::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        let modern = lib.city_kit("modern").expect("a modern city kit");
        assert_eq!(modern.road, "road_asphalt");
        let faerie = lib.city_kit("faerie").expect("a faerie city kit");
        assert_eq!(faerie.road, "fae_cobbles");
        assert_eq!(faerie.doors, modern.doors, "the doors came from modern");
        assert!(faerie.ivy > 0.0 && faerie.ivy_mat.is_some(), "the faerie city grows ivy");
        // Every name a kit reaches must be a material or a plant, or a world
        // using it would draw stone where it meant moss (checked for the
        // whole library by `Library::problems`).
        for n in faerie.names() {
            let known = lib.materials.iter().any(|m| &m.name == n) || lib.plants.iter().any(|p| &p.name == n);
            assert!(known, "faerie kit names {n}, which is neither a material nor a plant");
        }
    }
}

#[cfg(test)]
mod room_tests {
    use super::*;

    const WALL: Mat = 1;
    const GLASS: Mat = 2;

    fn building(style: Style, floors: f32) -> Building {
        let ring = vec![Vec2::ZERO, Vec2::new(12.0, 0.0), Vec2::new(12.0, 10.0), Vec2::new(0.0, 10.0)];
        Building {
            lo: Vec2::ZERO,
            hi: Vec2::new(12.0, 10.0),
            rings: vec![ring],
            reach: 0.5,
            base: 0.0,
            plinth: 0.0,
            wall_top: floors * 3.0 + 1.2,
            floor: 3.0,
            style,
            roof: Roof::Gable,
            pitch: 0.7,
            max_rise: 3.5,
            axis: Vec2::X,
            ridge: 5.0,
            half_w: 5.0,
            eave: 0.5,
            wall: WALL,
            trim: 3,
            roof_mat: 4,
            door_mat: 5,
            plinth_mat: 6,
            door_edge: 0,
            door_t: 6.0,
            porch: (0.0, 0.0),
            chimney: (Vec2::ZERO, 0.0),
            door_glass: false,
            win_w: 1.2,
            bay: 1.0,
            seed: 7,
            afloat: false,
            room: Room { wall: 20, lamps: [21, 22, 23, 24], hall_lamp: 21, floor: 25, wood: 26, cloth: 27, goods: [28; 6] },
            flowers: None,
            ivy: 0.0,
            fittings: None,
            make: None,
        }
    }

    /// No window looks onto the wall's own material: behind every pane is a
    /// room, at full detail and in the coarse levels drawn far off. The panes
    /// used to stand straight on a solid block of siding.
    #[test]
    fn no_window_has_wall_behind_it() {
        let c = City { glass: GLASS, ..City::default() };
        for style in [Style::House, Style::Shop, Style::Block, Style::Industrial, Style::Church] {
            let b = building(style, 3.0);
            for vs in [0.25f32, 0.5, 1.0] {
                let at = |p: Vec2, y: f32| {
                    let (d, ring, edge, t, len) = nearest_edge(&b.rings, p);
                    inside_voxel(&c, &b, y, 0.0, p, d, ring, edge, t, len, vs)
                };
                let mut panes = 0;
                for iy in 0..(16.0 / vs) as i32 {
                    let y = (iy as f32 + 0.5) * vs;
                    // The long wall along z = 0, whose door is not glass here.
                    // The rows of the gable end's loft window are on x = 0.
                    for along in 0..(12.0 / vs) as i32 {
                        let u = (along as f32 + 0.5) * vs;
                        let mut look = |pane: Vec2, behind: Vec2| {
                            // Close to a corner the voxel behind may be the next
                            // wall's own thickness, which is wall as it should be.
                            let clear = inside(&b.rings, behind) && nearest_edge(&b.rings, behind).0 >= 2.0 * vs;
                            if clear && at(pane, y) == Some(GLASS) {
                                let door = b.style == Style::Shop && pane.y < 2.0 * vs && (u - b.door_t).abs() < 0.5 && y < 2.1;
                                if !door {
                                    panes += 1;
                                    assert_ne!(at(behind, y), Some(WALL), "{style:?} at {vs} m: wall behind the pane at {pane}, {y} up");
                                }
                            }
                        };
                        look(Vec2::new(u, 1.5 * vs), Vec2::new(u, 2.5 * vs));
                        look(Vec2::new(1.5 * vs, u), Vec2::new(2.5 * vs, u));
                    }
                }
                assert!(panes > 0 || vs == 1.0, "{style:?} at {vs} m has no panes to check");
            }
        }
    }
}

impl crate::world::chronicle::EventState for City {
    fn finish(self, w: &mut crate::world::fields::World) {
        w.city = self;
    }
}
