//! Creatures: behaviour, ages and forms, and the checks on them. The coats
//! they come in are in coat.rs, which plants share.

use super::*;

// The words an entry uses that are declared with the code they belong to.
pub use crate::creatures::age::AgeClass;
pub use crate::creatures::diel::Period;
pub use crate::creatures::sex::Sex;
pub use crate::world::season::Season;

crate::util::named! {
    /// The movement verbs a creature may name (`behaviour.movement`). What
    /// each means to the game is the row of its name in lur_play's
    /// creatures/locomotion.rs `VERBS`, which has one for every verb here.
    pub enum Movement {
        Graze = "graze",
        Hop = "hop",
        Splash = "splash",
        Skulk = "skulk",
        Wade = "wade",
        Circle = "circle",
        Flutter = "flutter",
        Drift = "drift",
        Still = "still",
        Flock = "flock",
        Soar = "soar",
        Glide = "glide",
        Flit = "flit",
        School = "school",
        Breach = "breach",
        Plod = "plod",
        Bask = "bask",
        Haulout = "haulout",
        Undulate = "undulate",
        Paddle = "paddle",
        Cling = "cling",
        Buzz = "buzz",
        Dart = "dart",
        Slither = "slither",
        Climb = "climb",
        Swim = "swim",
        Creep = "creep",
        Scurry = "scurry",
        Patter = "patter",
        Dash = "dash",
        Covey = "covey",
        Hum = "hum",
        Canopy = "canopy",
        Scamper = "scamper",
        Lounge = "lounge",
        Burrow = "burrow",
    }
}

crate::util::named! {
    /// Wingbeat patterns for rigged birds (`behaviour.flight`; lur_play's
    /// anim/flight.rs moves the wings).
    pub enum FlightPattern {
        /// Steady beats (pigeons, ducks).
        Flap = "flap",
        /// A few beats, then a glide (crows, gulls, starlings).
        FlapGlide = "flap_glide",
        /// A burst of beats, then wings folded and a dip (sparrows, finches).
        Bound = "bound",
        /// Wings held in a shallow V, a rare beat (eagles).
        Soar = "soar",
        /// Wings held out flat, a beat or two in half a minute (albatrosses).
        Sail = "sail",
        /// Fast shallow beats (moths, kestrels).
        Hover = "hover",
    }
}

crate::util::named! {
    /// How a school of swimmers lives (`behaviour.habit`; lur_play's
    /// creatures/swim.rs). See `Behaviour::habit` for what each is.
    #[derive(Default)]
    pub enum SwimHabit {
        #[default]
        Open = "open",
        Cloud = "cloud",
        Hover = "hover",
        Patrol = "patrol",
        Rest = "rest",
        Bait = "bait",
        Pulse = "pulse",
        Burrow = "burrow",
        Cruise = "cruise",
    }
}

crate::util::named! {
    /// What a settling creature can land on (`SettleDef::on`).
    pub enum SettleOn {
        Flower = "flower",
        Leaf = "leaf",
        Ground = "ground",
        Puddle = "puddle",
    }
}

crate::util::named! {
    /// The hours a call is made in (`CallDef::hours`).
    pub enum Hours {
        Day = "day",
        Night = "night",
        Dawn = "dawn",
        Dusk = "dusk",
        /// Dawn and dusk.
        Twilight = "twilight",
    }
}

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct Behaviour {
    /// Movement verb: what kind of animal the engine treats it as.
    pub movement: Movement,
    #[serde(default = "default_walk")]
    pub walk_speed: f32,
    #[serde(default = "default_flee")]
    pub flee_speed: f32,
    /// Distance at which the player (or a predator) is noticed, metres.
    #[serde(default = "default_wary")]
    pub wary: f32,
    /// How readily it bolts from the player once inside `wary`, where 0 is a
    /// manta ray that carries on as if nobody were there, about 0.2 a
    /// crocodile, 1 an ordinary wild animal and 2 a hare. `wary` is the flee
    /// distance; this is the likelihood of running (creatures::startle).
    #[serde(default = "crate::defaults::one")]
    pub flightiness: f32,
    /// A juvenile's flightiness relative to an adult's: below 1 where the
    /// young stand and stare (fawns, bear cubs), above 1 where they are
    /// jumpier than their parents. The aged are always a little warier.
    #[serde(default = "crate::defaults::one")]
    pub juvenile_flightiness: f32,
    /// Creature names (or "player") this one runs from.
    #[serde(default)]
    pub flees_from: Vec<String>,
    /// Creature names this one chases.
    #[serde(default)]
    pub hunts: Vec<String>,
    /// Walkers that hunt: how far it can leap onto its prey, metres
    /// (creatures/pounce.rs). About three of its own lengths for a small
    /// raptor or a fox. 0 (the default) runs its prey down on its feet.
    #[serde(default)]
    pub pounce: f32,
    /// Walkers: crosses rivers too deep to wade by swimming (head up,
    /// carried by the current) instead of turning back at the water.
    #[serde(default)]
    pub swims: bool,
    /// Walkers: picks its way up and across steep rock the way an ibex
    /// does, and makes for it when it wanders or runs. The steepest ground
    /// it will walk, as rise over run: 2 is about 63 degrees, 4 about 76.
    /// 0 (the default) is an ordinary walker, held to a half-metre step.
    #[serde(default)]
    pub climbs: f32,
    /// Flying height above the ground or sea, metres (circle, flutter, flock, soar).
    #[serde(default)]
    pub fly_height: f32,
    /// Cruising speed in the air, metres a second, for circlers and for
    /// walkers that take wing when startled. Unset, the movement's own (6 to
    /// 9 for `circle`, 6.5 for a walker): right for a gull, slow for a
    /// cormorant, which flies low and fast on whirring wings.
    #[serde(default)]
    pub fly_speed: Option<f32>,
    /// Wingbeat pattern for rigged birds (anim/flight.rs): flap, flap_glide,
    /// bound, soar, hover. Defaults from the movement.
    #[serde(default)]
    pub flight: Option<FlightPattern>,
    /// Wingbeats per second; defaults from the wingspan.
    #[serde(default)]
    pub wingbeat: Option<f32>,
    /// Moving as a group: a flock (movement "flock") or a family group of
    /// walkers. See flock.rs.
    #[serde(default)]
    pub group: Option<crate::defs::group::Group>,
    /// `flutter` only: now and then comes down off its circle and rests with
    /// its wings shut (butterflies; creatures/circle.rs). Unset, it never lands.
    #[serde(default)]
    pub settle: Option<SettleDef>,
    /// Seabirds: now and then come down off the circle and float on the sea.
    #[serde(default)]
    pub floats: bool,
    /// Floating seabirds that dive after fish (cormorants, puffins): how
    /// deep they go, metres. They swim a weaving way under for a quarter of
    /// a minute and come up a little further on.
    #[serde(default)]
    pub dive_depth: Option<f32>,
    /// Floating seabirds that come down by plunging (gannets): from the
    /// circle it folds its wings and drops straight into deep water under
    /// it, goes under for a few seconds after fish (as deep as `dive_depth`)
    /// and comes up to float, then climbs back and does it again before
    /// long. Over shallows or land it waits.
    #[serde(default)]
    pub plunge: bool,
    /// Seconds between breaths for a `school` swimmer that has lungs (a
    /// river dolphin, a seal, a sea turtle): it comes up, shows its back and
    /// blows, and goes down again. 0 for a fish.
    #[serde(default)]
    pub breath_s: f32,
    /// A bird that comes down to a carcass lying in the open and eats at it
    /// (`soar`: vultures and condors; `circle`: crows and ravens), until it
    /// is picked clean or something puts it up.
    #[serde(default)]
    pub scavenges: bool,
    /// Radians the body is tipped nose-down while swimming (an `in_water`
    /// block): an animal modelled sitting up on the beach (a walrus propped
    /// on its foreflippers) lies level in the water. 0: as modelled.
    #[serde(default)]
    pub swim_pitch: f32,
    /// How often it leaps clear of the water: for `school`, leaps per fish
    /// per minute; for `breach`, the chance that a dive ends in a breach.
    #[serde(default)]
    pub leap: f32,
    /// Chance, each half-second check while its biome wants one, that a
    /// missing one turns up. Below 1 makes a creature rare (whales). A
    /// biome's entry for it can say otherwise (`CreatureUse`).
    #[serde(default = "crate::defaults::one")]
    pub spawn_chance: f32,
    /// Swimmers (`school`): cruise at the surface with the back and eyes out
    /// of the water instead of under it (crocodiles).
    #[serde(default)]
    pub awash: bool,
    /// Lies on its back at the surface when drifting or asleep, belly and
    /// forepaws out of the water, and rolls over to swim off when startled
    /// (otters). For a `school` swimmer, whenever it is not fleeing; for a
    /// walker that `swims`, while it idles afloat.
    #[serde(default)]
    pub back_float: bool,
    /// Swimmers (`school`): the least water, metres, they keep to and are
    /// found in. Default 2 at sea and 1.2 in rivers; a marsh swimmer 0.6.
    #[serde(default)]
    pub shallows: Option<f32>,
    /// Swimmers (`school`): how it lives (creatures/swim.rs `Habit`): "open"
    /// (the default: a school wandering open water), "cloud" (a tight cloud
    /// over one coral head that drops into it when startled), "hover" (one
    /// or two hanging near a home, pausing, turning to look), "patrol" (long
    /// slow passes, minding nobody), "rest" (lying on the sand, gliding off
    /// when disturbed), "bait" (a bait ball that swirls and parts round the
    /// diver), "pulse" (a jellyfish drifting), "burrow" (garden eels risen
    /// out of the sand, sinking back as the diver comes) or "cruise" (one
    /// huge, slow, fearless animal you can hold on to).
    #[serde(default)]
    pub habit: Option<SwimHabit>,
    /// Swimmers: the band of depth below the surface it keeps to, metres.
    #[serde(default)]
    pub depth: Option<[f32; 2]>,
    /// Swimmers: the band of height over the bed it keeps to, metres (reef
    /// fish keep over the coral); wins over `depth`.
    #[serde(default)]
    pub above_bed: Option<[f32; 2]>,
    /// Flashes of its glowing colours per second (fireflies); 0 glows steady.
    /// Each one keeps its own rhythm and is dark between flashes.
    #[serde(default)]
    pub blink: f32,
    /// Lies down on its side rather than upright, and tips over to get there
    /// (anim/ragdoll.rs). Dogs, cats and seals do; deer and cattle don't.
    #[serde(default)]
    pub sleeps_on_side: bool,
    /// `canopy` and `scamper`: the share of its waking hours spent down on
    /// the ground, foraging round the foot of its tree (0 to 1; 0 comes down
    /// only to drink). Langurs about 0.4, squirrels about 0.6.
    #[serde(default)]
    pub ground: f32,
    /// Walkers: a large animal, seen from twice as far off as the rest --
    /// found, kept and walked out to about 260 m rather than 130, so a herd
    /// can be watched from a ridge (creatures/mod.rs `Species::large`). Left
    /// out, anything 2.5 m tall or more is large.
    #[serde(default)]
    pub large: Option<bool>,
    /// Snakes: holds its ground and warns — coiled, head up, tail buzzing —
    /// while anything presses on it, instead of leaving (a rattlesnake).
    #[serde(default)]
    pub warns: bool,
    /// The part of the day it keeps: "diurnal" (the default), "nocturnal",
    /// "crepuscular" or "any". Outside those hours few of it are abroad and
    /// the ones that are, if they sleep where they stand, are bedded down
    /// (creatures/diel.rs).
    #[serde(default)]
    pub active: Option<Period>,
    /// The share of it still abroad outside its hours, 0 to 1. Unset:
    /// `diel::OFF_HOURS`. 0 means it is only ever seen in its own hours (a
    /// firefly by day), and a higher number suits an animal that keeps loose
    /// hours (a bear).
    #[serde(default)]
    pub off_hours: Option<f32>,
    /// What it minds about the weather (world/weather.rs `Taste`): the share
    /// of it still abroad in a downpour, in falling snow, in the full heat of
    /// the day, and in a gale. Each is 0 (gone) to 1 (doesn't notice it), and
    /// each left out follows from the way it moves -- birds and insects keep
    /// out of rain and wind, walkers mind it less, fish not at all -- so most
    /// entries need none of them. A lizard sets `heat: 1`, a seabird
    /// `wind: 1`, a duck `rain: 1`.
    #[serde(default)]
    pub rain: Option<f32>,
    #[serde(default)]
    pub snow: Option<f32>,
    #[serde(default)]
    pub heat: Option<f32>,
    #[serde(default)]
    pub wind: Option<f32>,
    /// The share of it still about at the depth of winter, 0 to 1
    /// (world/season.rs). Unset, the way it moves decides: most of the
    /// walkers are still out, half the birds, almost none of the insects.
    /// A bear that sleeps through it sets 0; a bird that stays all year
    /// sets 1. Between winter and summer the year walks from this to all
    /// of it, so one number covers migrating and hibernating both.
    #[serde(default)]
    pub winter: Option<f32>,
    /// The rare things it now and then does (creatures/display): a
    /// hummingbird's dive, rams butting heads. Each names a display written
    /// in Rust and says how often and when this species does it.
    #[serde(default)]
    pub displays: Vec<DisplayDef>,
    /// The calls it makes and when (creatures/voice.rs, sound/call.rs).
    /// Never inherited through `like`, which is mostly about shape: a crow
    /// built on a starling doesn't sing.
    #[serde(default)]
    pub voice: Option<VoiceDef>,
}

/// Where and how a `flutter` creature comes down to rest (`Behaviour::settle`).
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettleDef {
    /// What it lands on, any of `SettleOn`: "flower" (a plant that affords
    /// `nectar` or has a `flower` material, or meadow wildflowers), "leaf"
    /// (the top of a shrub or tree), "ground" (bare or grassy ground) and
    /// "puddle" (wet sand or mud at the water's edge).
    #[serde(default = "settle_on")]
    pub on: Vec<SettleOn>,
    /// Seconds on the wing between rests, least and most.
    #[serde(default = "settle_fly")]
    pub fly: [f32; 2],
    /// Seconds at rest, least and most.
    #[serde(default = "settle_rest")]
    pub rest: [f32; 2],
    /// Slow opens of the wings a minute while it rests; 0 keeps them shut.
    #[serde(default = "settle_opens")]
    pub opens: f32,
    /// Keeps to shade: lands only under trees, never on the tops of them.
    #[serde(default)]
    pub shade: bool,
    /// Rests through the hours it does not keep (`active`) instead of
    /// leaving, and flies only in its own (an owl butterfly by day).
    #[serde(default)]
    pub sleeps: bool,
}

fn settle_on() -> Vec<SettleOn> {
    vec![SettleOn::Flower, SettleOn::Leaf]
}
fn settle_fly() -> [f32; 2] {
    [8.0, 25.0]
}
fn settle_rest() -> [f32; 2] {
    [6.0, 30.0]
}
fn settle_opens() -> f32 {
    2.0
}

/// What a species sounds like: a list of calls, each with what sets it off.
#[derive(Deserialize, Clone, Debug, Default, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoiceDef {
    /// How big its voice is against each cry as made, 1 by default: bigger
    /// is lower and slower. A juvenile's is smaller again.
    #[serde(default)]
    pub size: Option<f32>,
    pub calls: Vec<CallDef>,
}

/// One call a species makes.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CallDef {
    /// Which cry: one of noises::cry::CRIES by name ("howl", "song").
    pub cry: String,
    /// What sets it off: "idle" (now and then while it goes about its day),
    /// "flee" (as it bolts), "chase" (as it starts after prey), "takeoff"
    /// (a perched bird flying up), "warn" (a snake that `warns` holding its
    /// ground, again as each call ends), or "display:KIND" (as one of its
    /// displays starts, with `at: "jaw"` each time the display opens its
    /// jaw, or with `at: "cue"` at each sound moment it marks).
    pub on: String,
    /// With a display: "start" (the default), "jaw" or "cue".
    #[serde(default)]
    pub at: Option<String>,
    /// "idle": seconds between calls for one individual, [low, high].
    /// Left out, [60, 240].
    #[serde(default)]
    pub every_s: Option<[f32; 2]>,
    /// The hours it calls in: "day", "night", "dawn", "dusk" or "twilight"
    /// (dawn and dusk). Left out, any hour it is awake.
    #[serde(default)]
    pub hours: Option<Hours>,
    /// Seasons it calls in; empty is all year.
    #[serde(default)]
    pub season: Vec<Season>,
    /// Only one sex calls: "male" or "female".
    #[serde(default)]
    pub sex: Option<Sex>,
    /// Only one age calls: "juvenile", "adult" or "aged".
    #[serde(default)]
    pub age: Option<AgeClass>,
    /// dB over the cry's own level: a marquee call that carries.
    #[serde(default)]
    pub boost: f32,
    /// The chance each other of its species near it answers (0 to 1), a
    /// second or few later: a pack's howl, a rookery's caws.
    #[serde(default)]
    pub chorus: f32,
    /// How far an answer may come from, metres; 300 by default.
    #[serde(default)]
    pub chorus_m: Option<f32>,
    /// Its own size against the voice's.
    #[serde(default)]
    pub size: Option<f32>,
    /// Calls in the rain too. Left out, a downpour quiets it.
    #[serde(default)]
    pub rain: bool,
    /// The chance it calls when set off (events) or when its time comes
    /// (idle), 1 by default.
    #[serde(default)]
    pub chance: Option<f32>,
}

/// One display a species does (creatures/display). Everything but `kind` is
/// optional; the display's own code has a default for each.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DisplayDef {
    /// Which display: one of creatures::display::KINDS. A name and not an
    /// enum, because a display this build does not know is skipped and the
    /// creature kept, where a word an enum does not have throws out the
    /// whole creature.
    pub kind: String,
    /// Times an hour one individual starts it, before the global dial
    /// (`VG_DISPLAY_RATE`) and only while the player could see it.
    #[serde(default)]
    pub rate: Option<f32>,
    /// Seasons it happens in ("spring", "summer", "autumn", "winter");
    /// empty is all year.
    #[serde(default)]
    pub season: Vec<Season>,
    /// Who takes part. Left out, the display's own default.
    #[serde(default)]
    pub cast: Option<CastDef>,
    /// How much the player still unsettles the cast while it runs, as a
    /// multiplier on flightiness: 0 for bison mid-shove that don't care who
    /// is watching, 1 for the usual nerves.
    #[serde(default)]
    pub holds: Option<f32>,
    /// Started by the player coming near (within the display's `near`
    /// param) instead of at `rate`: a skunk's handstand. Left out, the
    /// display's own default (`threat` is, the rest aren't).
    #[serde(default)]
    pub on_approach: Option<bool>,
    /// Numbers that tune this display for this species; each display lists
    /// the ones it reads. A number, or [low, high] for a random pick. A few
    /// take a word instead (`call`'s `posture`, `threat`'s `style`).
    #[serde(default)]
    pub params: std::collections::BTreeMap<String, serde_json::Value>,
    /// What it carries in its bill or mouth while the display says so: a
    /// collectible's name (`acorn`) or a creature's (`lizard`), drawn there
    /// small. Its model is built in every world this creature is in, unless
    /// the display's `local` param is 1 (`food_local`).
    #[serde(default)]
    pub food: Option<String>,
}

impl DisplayDef {
    /// Whether it starts only where its `food` is to be had (the `local`
    /// param, which `fish` takes): where a biome within 40 m lists it among
    /// its creatures or collectibles, so a bear fishes on a salmon run and
    /// nowhere else. A param and not a key of its own, since a build that
    /// doesn't know a key here throws out the whole creature.
    pub fn food_local(&self) -> bool {
        self.params.get("local").and_then(|v| v.as_f64()).is_some_and(|v| v > 0.0)
    }
}

/// Who a display needs. The first member is the one that starts it; the rest
/// are found near it.
#[derive(Deserialize, Clone, Debug, Default, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CastDef {
    /// "solo", "same" (any of its own species near it), "family" (members
    /// of its own family group only, creatures/herd.rs) or "related" (any
    /// species that shares its `like` line, so a rufous hummingbird drives
    /// off an Anna's; only with LUR_DISPLAY_ANYWHERE, else as "same").
    #[serde(default)]
    pub from: Option<String>,
    /// How many take part, all told: [least, most].
    #[serde(default)]
    pub count: Option<[u32; 2]>,
    /// How far from the first member the others may be, metres.
    #[serde(default)]
    pub range: Option<f32>,
    /// What each member must be, in order: the first is the one that starts
    /// it. Members past the end of the list take the last entry.
    #[serde(default)]
    pub members: Vec<MemberDef>,
}

/// What one member of a display's cast must be.
#[derive(Deserialize, Clone, Debug, Default, PartialEq, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MemberDef {
    /// "juvenile", "adult" or "aged"; left out, any living one.
    #[serde(default)]
    pub age: Option<AgeClass>,
    /// "female" or "male"; left out, either.
    #[serde(default)]
    pub sex: Option<Sex>,
}

impl Behaviour {
    /// The part of the day this creature keeps (creatures/diel.rs):
    /// diurnal where its entry names none.
    pub fn period(&self) -> Period {
        self.active.unwrap_or_default()
    }

    /// The share of it abroad outside its hours.
    pub fn off_hours(&self) -> f32 {
        self.off_hours.unwrap_or(crate::creatures::diel::OFF_HOURS)
    }
}

/// The entries whose models an individual is drawn with, by sex and age,
/// where it looks different from the entry's own model: a hind without
/// antlers, a lioness, a spotted fawn (creatures::Species::model_for). Each
/// names a creature entry, of which only the model is used: the individual
/// keeps its own species, behaviour and voice. A juvenile takes `juvenile` if
/// there is one, else its sex's form; a form left out is the entry's own
/// model.
#[derive(Deserialize, Clone, Debug, Default, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Forms {
    #[serde(default)]
    pub female: Option<String>,
    #[serde(default)]
    pub male: Option<String>,
    #[serde(default)]
    pub juvenile: Option<String>,
}

impl Forms {
    pub fn each(&self) -> impl Iterator<Item = (&'static str, &String)> {
        [("female", &self.female), ("male", &self.male), ("juvenile", &self.juvenile)].into_iter().filter_map(|(k, f)| f.as_ref().map(|f| (k, f)))
    }
}

/// Which ages of a creature turn up, and what they look like. Every field is
/// optional: left out, it follows from the creature's `height`
/// (creatures::age::Stages::resolve), so most entries need no block at all.
#[derive(Deserialize, Clone, Debug, Default, schemars::JsonSchema)]
pub struct Ages {
    /// Body scale of a juvenile. 0 means this creature has no juvenile stage
    /// (starlings, insects, fish): every one spawns full-grown.
    #[serde(default)]
    pub juvenile: Option<f32>,
    /// Whether old individuals turn up, greyer and slower.
    #[serde(default)]
    pub aged: Option<bool>,
    /// "full": it leaves a skeleton when it dies. "none": nothing remains,
    /// because the bones are too small to read (sparrows, lizards, frogs).
    #[serde(default)]
    pub bones: Option<String>,
}

pub(super) fn default_grid() -> [i32; 3] {
    [32, 32, 32]
}
pub(super) fn default_walk() -> f32 {
    1.2
}
pub(super) fn default_flee() -> f32 {
    6.0
}
pub(super) fn default_wary() -> f32 {
    8.0
}

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct CreatureDef {
    pub name: String,
    /// The realms it belongs to (`library/realms/`): which world its kind
    /// comes from. `real` where it names none. Read by animal fill later
    /// (habitats plan H6).
    #[serde(default)]
    #[allow(dead_code)] // read by --validate; animal fill later
    pub realms: Vec<String>,
    #[serde(default = "default_version")]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    /// Model voxel edge, metres (the model grid is `grid` voxels, 32 on a
    /// side unless it says otherwise).
    pub voxel: f32,
    /// The model grid's size in voxels along x, y and z: 32 to 96 each. A
    /// grid bigger than 32^3 is for the big animals (a sauropod, a
    /// tyrannosaur) and needs a rig, since each part is meshed in a 32^3
    /// window of its own (anim/slice.rs); `--validate` says which part is too
    /// big for one.
    #[serde(default = "default_grid")]
    pub grid: [i32; 3],
    pub half_w: f32,
    pub height: f32,
    /// Colour name -> sRGB, with optional emissive strength as a fourth value.
    pub colors: HashMap<String, Vec<f32>>,
    /// Drawn in its voxels at every distance, in smooth and voxel creature
    /// modes alike, never baked into a smooth surface: for a body of crisp
    /// boxes (a robot) that the smoothing turns soft and puffy.
    #[serde(default)]
    pub blocky: bool,
    pub ops: Vec<Op>,
    pub behaviour: Behaviour,
    /// How it moves once it is in the water, for a species that crosses
    /// between the two: an alligator on the bank and awash among the knees, a
    /// seal hauled out and at sea. The engine builds a second form of the
    /// species from this (`worldmodels::creatures`), so one entry and one name
    /// covers both and a biome lists it once. Merged key by key over
    /// `behaviour`, so it need only give what differs.
    #[serde(default)]
    pub in_water: Option<Behaviour>,
    /// Bones for animation (ANIMATION.md); ops tagged `part` name the bone.
    #[serde(default)]
    pub rig: Option<crate::defs::rig::RigDef>,
    /// The creature this one is a subspecies or morph of (inherit.rs);
    /// already merged in.
    #[serde(default)]
    pub like: Option<String>,
    /// Above 0: a rare morph of its parent. Where the parent spawns, this
    /// fraction of individuals are this creature instead. `rarity` makes a
    /// rare *species*, which may differ in any way including its shape (the
    /// unicorn's horn); `morphs` below are coats of one species.
    #[serde(default)]
    pub rarity: f32,
    /// The coats this species comes in (see `MorphDef`): the pale hare, the
    /// white humpback, the albino fox. Never inherited through `like`, since a
    /// morph's colours are absolute and a child is a different animal.
    #[serde(default)]
    pub morphs: Vec<MorphDef>,
    /// How much individuals differ (variety.rs).
    #[serde(default)]
    pub vary: crate::variety::Vary,
    /// Which ages turn up (creatures/age.rs); defaults from `height`.
    #[serde(default)]
    pub ages: Ages,
    /// Other entries' models for one sex or for the young (`Forms`). Never
    /// inherited through `like`: an elk's hind is an elk, not a deer.
    #[serde(default)]
    pub forms: Forms,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py and people
    pub notes: String,
}

/// Every colour an op names must be in the entry's palette, or the op is
/// silently skipped when the model is built.
pub fn op_colours(ops: &[Op], colors: &HashMap<String, Vec<f32>>, what: &str, out: &mut Vec<String>) {
    for op in ops {
        let names: Vec<&String> = match op {
            Op::Box { mat, .. }
            | Op::Walls { mat, .. }
            | Op::Gable { mat, .. }
            | Op::Ellipsoid { mat, .. }
            | Op::Cylinder { mat, .. }
            | Op::Log { mat, .. }
            | Op::Disc { mat, .. }
            | Op::Dish { mat, .. }
            | Op::Segment { mat, .. }
            | Op::Set { mat, .. } => vec![mat],
            Op::RecolourBelow { from, to, .. } | Op::Recolour { from, to, .. } => vec![from, to],
            Op::Repeat { ops, .. } => {
                op_colours(ops, colors, what, out);
                vec![]
            }
        };
        for n in names {
            if !colors.contains_key(n) && n != "air" {
                let msg = format!("{what}: op colour {n} is not in its colors");
                if !out.contains(&msg) {
                    out.push(msg);
                }
            }
        }
    }
}
