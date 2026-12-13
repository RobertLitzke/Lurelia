//! A world's `shooter` block: the match settings, pickups, bots, spawn points
//! and the navigation graph a map can supply.

use super::*;

/// What a world hands the shooter: the loadout, how much health, and what
/// happens when you die. The guns themselves are `library/weapons/`.
#[derive(Deserialize, Clone, Debug)]
pub struct ShooterDef {
    /// The most bots the launch screen offers for a match here; left out,
    /// `launch::DEFAULT_MAX_BOTS`. A big map says so: Starfall holds 15.
    /// Worth keeping within the spawn points, or bots share them.
    #[serde(default)]
    pub max_bots: Option<usize>,
    /// Library weapon names, in any order; each takes its own digit. Each
    /// stands for its role (`WeaponDef::role`), which the match's weapon kit
    /// fills (weapon_kit.rs).
    pub weapons: Vec<String>,
    /// The weapon kit this map is played with unless the game or the launch
    /// screen names another (`library/weapon_kits/`). Left out, the arena kit.
    #[serde(default)]
    pub kit: Option<String>,
    /// The material a weapon that throws spoil lays down (`FireDef::spoil_r`,
    /// the bore's right button). Left out, it is the world's first bedrock
    /// (`rock`): what a bore shows you when it has gone deep enough.
    #[serde(default)]
    pub spoil: Option<String>,
    #[serde(default = "default_health")]
    pub health: f32,
    /// The most health a fighter can have: health pads heal past `health`
    /// up to here, and a respawn hands back `health`. Left out, it is 200
    /// (`brain::HEALTH_MAX`).
    #[serde(default)]
    pub health_max: Option<f32>,
    /// Armour at spawn; it soaks up two thirds of what lands until it is gone.
    #[serde(default)]
    pub armour: f32,
    /// The most armour a fighter can wear, for a world whose floor has
    /// armour on it: a pad can take one up to here, and a respawn hands
    /// back `armour` rather than this. Left out, it is `armour`, so a world
    /// that issues armour and has no pads is unchanged.
    #[serde(default)]
    pub armour_max: Option<f32>,
    #[serde(default = "default_respawn")]
    pub respawn_s: f32,
    /// Where bodies come back, taken in turn. The world's own spawn point
    /// when the list is empty.
    #[serde(default)]
    pub spawns: Vec<SpawnPoint>,
    /// Hand out every weapon, full, at every spawn: what an arena does until
    /// there are pickups to stand on.
    #[serde(default)]
    pub give_all: bool,
    /// Ammunition pads hand rounds over for a gun you are not carrying, kept
    /// until you find the gun (and lost at a death), as older arena
    /// shooters do. On unless a world says `false`; off, a pad for a gun you have
    /// not got stays standing.
    #[serde(default = "default_true")]
    pub ammo_without_gun: bool,
    /// Kills that end the match; 0 plays on forever (shooter/round.rs).
    #[serde(default)]
    pub target_score: u32,
    /// Who else is in the match (brain/).
    #[serde(default)]
    pub bots: Vec<BotDef>,
    /// Where bots may walk. Baked, because a graph worked out at run time is
    /// a graph nothing can check (brain/nav.rs).
    #[serde(default)]
    pub nav: NavDef,
    /// What is lying about to be picked up (shooter/pickup.rs).
    #[serde(default)]
    pub pickups: Vec<PickupDef>,
    /// A body that falls below this world height (m) dies: the edge of a
    /// map that floats in space (world.json `space`). None, the default,
    /// leaves falling to the floor.
    #[serde(default)]
    pub void_m: Option<f32>,
    /// How much of a teammate's damage lands, 0 to 1. Pushes always land, so
    /// a teammate's rocket still lifts you. Only read when there are teams.
    #[serde(default)]
    pub friendly_fire: f32,
    /// A game's changes to the guns (`crate::tune`): set from the game file,
    /// never by a map.
    #[serde(default)]
    pub weapon_tune: std::collections::BTreeMap<String, serde_json::Value>,
    /// A game's pace by terrain class (`crate::tune`); empty, the ground is
    /// all one.
    #[serde(default)]
    pub terrain_pace: std::collections::BTreeMap<String, f32>,
    /// The player's side in a team match, set by the launch screen; None is
    /// the smaller side (shooter/teams.rs).
    #[serde(default)]
    pub player_team: Option<u8>,
    /// Play the bots and spawns as two sides even without a `ctf` block:
    /// team deathmatch. Set by the launch screen.
    #[serde(default)]
    pub teams: bool,
    /// Capture the flag (shooter/flag.rs). Present, the match is two
    /// teams and the flags decide it.
    #[serde(default)]
    pub ctf: Option<CtfDef>,
    /// The mutators this match is played with (`library/mutators/`), as the
    /// game layer resolved them: their titles for the words on screen, and
    /// the hooks the shooter builds (shooter/mutators.rs). Never in a file.
    #[serde(skip)]
    pub mutators: Vec<MutatorOn>,
    /// A share of the map's own gravity to play at (a mutator's `gravity`);
    /// None plays at the map's. Never in a file.
    #[serde(skip)]
    pub gravity: Option<f32>,
    /// Seconds the run asked a match with a clock to last, where the rules
    /// have no clock of their own to set (the relic); 0 leaves it to them.
    /// Never in a file.
    #[serde(skip)]
    pub time_s: f32,
}

/// One mutator a match is played with, as the shooter needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MutatorOn {
    pub name: String,
    pub title: String,
    /// Each hook it asks for (shooter/mutators.rs `build`), by name, with
    /// its params.
    pub hooks: Vec<(String, serde_json::Value)>,
}

/// Capture the flag: where each team's flag stands and how a match is won.
#[derive(Deserialize, Clone, Debug)]
pub struct CtfDef {
    /// One per team, team 0 first.
    pub flags: Vec<FlagDef>,
    /// Captures that win the match.
    #[serde(default = "default_captures")]
    pub captures: u32,
    /// Seconds a match lasts; 0 plays to the capture count.
    #[serde(default)]
    pub time_s: f32,
    /// Seconds a dropped flag lies before it goes home on its own.
    #[serde(default = "default_flag_return")]
    pub return_s: f32,
    /// A capture needs your own flag at home.
    #[serde(default = "default_true")]
    pub need_home: bool,
    /// What share of their pace a fighter carrying a flag keeps, 1 for all
    /// of it: under 1 gives the defence time to catch a carrier who got
    /// away clean.
    #[serde(default = "crate::defaults::one")]
    pub carrier_pace: f32,
}

/// Where a flag stands: its stand, like a pad, with the floor found under `up`.
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct FlagDef {
    pub team: u8,
    pub at: [f32; 2],
    #[serde(default)]
    pub up: Option<f32>,
}

fn default_captures() -> u32 {
    3
}

fn default_flag_return() -> f32 {
    25.0
}

/// One thing standing on the floor waiting to be walked over.
#[derive(Deserialize, Clone, Debug)]
pub struct PickupDef {
    /// `health`, `armour`, `ammo` or `weapon`.
    pub kind: String,
    /// Metres, `[x, z]`, with the floor found under `up` the way a spawn is.
    pub at: [f32; 2],
    #[serde(default)]
    pub up: Option<f32>,
    /// How much: health or armour points, or rounds for an `ammo` pad. The
    /// kind's own default when left out.
    #[serde(default)]
    pub amount: Option<f32>,
    /// Which library weapon, for `ammo` and `weapon`.
    #[serde(default)]
    pub weapon: Option<String>,
    /// Seconds before it comes back. The kind's own default when left out --
    /// health soon, the rocket launcher slowly, which is most of what makes
    /// an arena a map rather than a room.
    #[serde(default)]
    pub respawn_s: Option<f32>,
    /// The gun the map named here, when a weapon kit put another gun of the
    /// same role in its place. The platform keeps that gun's colour, so a spot
    /// reads the same whichever kit is in play. Never in a file.
    #[serde(skip)]
    pub pad_of: Option<String>,
}

impl PickupDef {
    /// The slab the shooter stamps under this pad: the kind's own colour for
    /// health and armour, the gun's for a weapon and for its ammunition.
    /// Named here rather than in the rules so `worldload::reach` can give
    /// every pad's material an id in a world that has them.
    pub fn pad_material(&self) -> Option<String> {
        match self.kind.as_str() {
            "health" => Some("pickup_pad_health".into()),
            "armour" | "armor" => Some("pickup_pad_armour".into()),
            "ammo" | "weapon" => self.pad_of.as_ref().or(self.weapon.as_ref()).map(|w| format!("weapon_pad_{w}")),
            _ => None,
        }
    }
}

/// One bot in the match.
#[derive(Deserialize, Clone, Debug)]
pub struct BotDef {
    pub name: String,
    /// A row of `brain::person::LEVELS`, easiest first.
    #[serde(default = "default_skill")]
    pub skill: String,
    /// Its shell's colour when whole, sRGB bytes; health takes it to red.
    #[serde(default)]
    pub colour: Option<[u8; 3]>,
    /// Character on top of the difficulty: toward pressing the attack, and
    /// toward holding its aim. Both -1..1.
    #[serde(default)]
    pub bold: f32,
    #[serde(default)]
    pub steady: f32,
    /// Switches to turn off and on (`brain::switch`). Both empty is the
    /// shipping bot, which is what a world wants; the benches use them to
    /// run the same bot with and without one thing.
    #[serde(default)]
    pub without: Vec<String>,
    #[serde(default)]
    pub with: Vec<String>,
    /// Numbers to set on its decision layer (`brain::duel::Tuning`), by
    /// name. Empty is the shipping bot; the league uses it to field five
    /// differently tuned bots at one difficulty.
    #[serde(default)]
    pub tune: std::collections::BTreeMap<String, f32>,
    /// Its side in a team match, 0 or 1. None in a team match is dealt out
    /// to even the sides.
    #[serde(default)]
    pub team: Option<u8>,
}

/// A bot navigation graph: places, and what it takes to get between them.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct NavDef {
    #[serde(default)]
    pub nodes: Vec<NavNode>,
    #[serde(default)]
    pub links: Vec<NavLink>,
}

/// One place worth standing.
#[derive(Deserialize, Clone, Debug)]
pub struct NavNode {
    /// Metres, `[x, z]`.
    pub at: [f32; 2],
    /// Metres above the floor the world's own spawn point stands on. A world
    /// does not know what height its building ended up at, but it does know
    /// a walkway is four metres over the floor.
    #[serde(default)]
    pub up: f32,
    /// How enclosed it is, 0 open floor and 1 a corner to hide in.
    #[serde(default)]
    pub cover: f32,
    /// A name a brain can ask for ("rocket", "gantry").
    #[serde(default)]
    pub poi: Option<String>,
}

/// One way between two nodes. Walks and jumps go both ways; a drop goes down
/// only.
#[derive(Deserialize, Clone, Debug)]
pub struct NavLink {
    pub a: u16,
    pub b: u16,
    /// "walk", "jump" or "drop"; "walk" when left out.
    #[serde(default)]
    pub reach: String,
    /// What it costs, when the distance between the nodes is the wrong
    /// answer (a ladder, a long drop). The distance when left out.
    #[serde(default)]
    pub cost: f32,
    /// The platform this link rides (platforms.rs) or the portal it
    /// steps into (portals.rs), by name. A link that waits for a lift
    /// has to know which lift it is waiting for. Nothing reads them yet:
    /// routing treats every lift and portal link alike.
    #[serde(default)]
    #[allow(dead_code)]
    pub platform: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    pub portal: Option<String>,
}

/// One place a body comes back at.
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct SpawnPoint {
    /// Metres, `[x, z]`. The floor is found under `ceiling`.
    pub at: [f32; 2],
    /// The compass bearing the player faces.
    #[serde(default)]
    pub bearing: f32,
    /// Height (m) to look for the floor below, for a spawn under a roof: the
    /// highest floor in the world at that spot when left out.
    #[serde(default)]
    pub ceiling: Option<f32>,
    /// The side that comes back here in a team match; None is either side.
    #[serde(default)]
    pub team: Option<u8>,
}

fn default_health() -> f32 {
    100.0
}

fn default_respawn() -> f32 {
    4.0
}

fn default_skill() -> String {
    "average".to_string()
}
