//! The environment switches, all in one table.
//!
//! A switch is an environment variable somebody sets for one run: to turn a
//! renderer pass off and time the frame without it, to print a trace, to
//! steer a headless tool. They are read all over the workspace, and before
//! this table there was no list of them and nothing to catch a misspelt
//! name. Now a switch is a row in `knobs!` below and is read through the
//! static the row makes (`knob::VOXEL_TRACE.is_set()`), so a name that is
//! not in the table does not compile, `--knobs` prints every one with its
//! line of help, and each is read from the environment once and kept.
//!
//! The table sits in this crate, which otherwise knows nothing about the
//! game, because every crate reads switches and this is the one crate they
//! all use. A row is a name and a sentence, not a rule of the game.
//!
//! The names keep the prefixes they grew up with (`VOXEL_`, `VG_`, `KART_`
//! and the rest), since scripts and notes use them. A new switch takes
//! `LUR_`.

use std::str::FromStr;
use std::sync::OnceLock;

/// How a switch is meant to be set, for the listing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Set to anything to turn something on.
    Flag,
    /// On unless set to 0.
    Switch,
    /// A number.
    Number,
    /// A name, a path or a list.
    Text,
}

impl Kind {
    fn hint(self) -> &'static str {
        match self {
            Kind::Flag => "=1",
            Kind::Switch => "=0",
            Kind::Number => "=N",
            Kind::Text => "=...",
        }
    }
}

/// One environment switch: its name, what it is for, and its value as it
/// was when first asked for.
pub struct Knob {
    pub name: &'static str,
    pub kind: Kind,
    pub help: &'static str,
    value: OnceLock<Option<String>>,
}

impl Knob {
    pub const fn new(name: &'static str, kind: Kind, help: &'static str) -> Knob {
        Knob { name, kind, help, value: OnceLock::new() }
    }

    /// The value it was given, if it was set at all. A value that is not
    /// text the program can read counts as not set.
    pub fn get(&self) -> Option<&str> {
        self.value.get_or_init(|| std::env::var(self.name).ok()).as_deref()
    }

    /// Set to anything, even nothing.
    pub fn is_set(&self) -> bool {
        self.get().is_some()
    }

    /// Set to exactly `v`.
    pub fn is(&self, v: &str) -> bool {
        self.get() == Some(v)
    }

    /// Set to 0: how a `Switch` is turned off.
    pub fn off(&self) -> bool {
        self.is("0")
    }

    /// Set, and to something other than 0.
    pub fn on(&self) -> bool {
        self.get().is_some_and(|v| v != "0")
    }

    /// The value as a number (or anything else that parses), if it was set
    /// and reads as one.
    pub fn parse<T: FromStr>(&self) -> Option<T> {
        self.get().and_then(|v| v.trim().parse().ok())
    }

    /// The same, or `default` where it was not set or does not read.
    pub fn or<T: FromStr>(&self, default: T) -> T {
        self.parse().unwrap_or(default)
    }
}

/// Declares the switches: a static for each and `ALL`, the list of them.
/// A row is `/// help` lines, the kind and the name.
macro_rules! knobs {
    ($( $(#[doc = $help:literal])+ $kind:ident $name:ident; )*) => {
        $(
            $(#[doc = $help])+
            pub static $name: Knob = Knob::new(stringify!($name), Kind::$kind, concat!($($help),+));
        )*
        /// Every switch, in the table's order.
        pub static ALL: &[&Knob] = &[$(&$name),*];
    };
}

knobs! {
    // The renderer: passes and shader parts that can be turned off to see
    // or time the frame without them.
    /// Turn occlusion culling off, to see what it saves.
    Switch VOXEL_OCCLUSION;
    /// Turn off throwing whole columns out before their chunks are walked.
    Switch VOXEL_COLUMN_CULL;
    /// Turn off the screen-space reflections in standing water.
    Switch VOXEL_SSR;
    /// Turn the foliage sprites off.
    Switch VOXEL_FOLIAGE;
    /// Draw every sprite at every distance instead of each within its range.
    Switch VOXEL_SPRITE_RANGES;
    /// Turn the particle effects off.
    Switch VOXEL_FX;
    /// Turn off the baked skyline map's shadow on the distance.
    Switch VOXEL_HORIZON;
    /// Turn off the sky occlusion the skyline map gives the distance.
    Switch VOXEL_SKY_OCCLUSION;
    /// Turn off the shadow the clouds throw on the land.
    Switch VOXEL_CLOUD_SHADOW;
    /// Let the sun reach through rock into caves and buried rooms again.
    Switch VOXEL_SUNK_SHADOW;
    /// Leave the haze and mist out of the terrain shader, to time them.
    Switch VOXEL_TERRAIN_FOG;
    /// Leave the land's normal under stepped ground out of the terrain shader.
    Switch VOXEL_LAND_NORMAL;
    /// Leave the texture read out of the terrain shader.
    Switch VOXEL_TERRAIN_TEXTURE;
    /// Leave the per-voxel jitter and leaf turns out of the terrain shader.
    Switch VOXEL_TERRAIN_JITTER;
    /// Draw the terrain's pixels one flat colour, to tell their cost from the corners'.
    Flag VOXEL_FLAT_TERRAIN;
    /// Leave the broad colour fields (value noise) out of the terrain shader, to time them.
    Switch LUR_TERRAIN_NOISE;
    /// Work the sky's colour behind the haze out for every pixel, not read from the baked sky map.
    Switch LUR_SKY_LOOKUP;
    /// Turn off the light blur of the distance in the post pass.
    Switch LUR_SOFTEN_DISTANCE;
    /// Read one shadow map, not two, for an outer cascade whose two maps hold the same still things.
    Switch LUR_SHADOW_STILL;
    /// Set to rg11b10 to draw the scene in the 32-bit float format, to time it (no water reflections).
    Text LUR_SCENE_FORMAT;
    /// Turn off the grass understory in the terrain shader.
    Switch VOXEL_UNDERSTORY;
    /// Turn off the clumps of sun and shade on distant canopies.
    Switch VOXEL_DAPPLE;
    /// Turn off the tint on tree crowns.
    Switch VOXEL_CROWN_TINT;
    /// Set how a sprite card's growing-in is spread over its fade (default 0.4; 1 is a straight ramp).
    Number VOXEL_GROW_CURVE;
    /// How far moss moves round a host to the side the sun reaches least (world/moss.rs; default 0.3, 0 turns it off).
    Number LUR_MOSS_ASPECT;
    /// Turf river and lake banks this much (0 to 1) whatever the world's `bank_turf` says, to try it on a world (gen/column.rs `bank_map`).
    Number LUR_BANK_TURF;
    /// Let walkers read the live grid: noise and scent where a prey animal stands make it warier, a hungry hunter follows the smell of carrion, a browser keeps clear of a kill, and a bolting animal with a flee call is heard by any species.
    Flag LUR_LIVE_SENSES;
    /// Start displays on their own conditions (every member awake and fed, a free slot) anywhere within 150 m of the player, watched or not, with a small lean toward what the player is looking at; and let a cast with `from: related` take in kindred species.
    Flag LUR_DISPLAY_ANYWHERE;
    /// Set to legacy to bring back the old fixed shadow depth bias.
    Text VOXEL_SHADOW_BIAS;
    /// Set renderer experiments at start, as name,name=0.5 (a bare name means 1).
    Text VOXEL_EXP;
    /// Choose colour grade variants by token; legacy turns the grade off.
    Text VOXEL_GRADE;
    /// Write the material texture sheet to this PNG as it is built.
    Text VOXEL_TEX_SHEET;
    /// Turn wgpu's check of indirect draws back on in a release build.
    Flag WGPU_VALIDATION_INDIRECT_CALL;

    // Frame timing and presenting.
    /// Time each part of the frame on the GPU and print the averages.
    Flag VOXEL_GPU_PROFILE;
    /// Read the GPU's pipeline statistics for the terrain and sprites.
    Flag VOXEL_GPU_STATS;
    /// Count what is drawn by kind and distance.
    Flag VOXEL_DRAW_KINDS;
    /// Print how long the renderer, its sprite textures and the horizon map took to make.
    Flag VOXEL_TIMING;
    /// Print each hitch with the parts of the frame it was made of.
    Flag VOXEL_TRACE;
    /// Hand out the raw frame interval instead of the paced one.
    Switch VOXEL_PACING;
    /// Set how many frames the swap chain may hold.
    Number VOXEL_FRAME_LATENCY;
    /// Set to mailbox to try that present mode before immediate.
    Text VOXEL_PRESENT;
    /// Turn off the cache of compiled pipelines kept on disk (Vulkan).
    Switch VOXEL_PIPELINE_CACHE;
    /// Hold the frame rate to N a second while vsync is off, over the setting (0 for no cap).
    Number VOXEL_FPS_CAP;
    /// (headless) with --screenshot, save each of the last N frames too, as FILE_00.png on, to look for flicker.
    Number LUR_FILM;
    /// Panic N seconds into play, to see the game recover to the title (main.rs `recover_from_panic`).
    Number LUR_PANIC_AFTER;
    /// Keep every thread on the process heap, to measure what the split heaps save.
    Flag LURELIA_ONE_HEAP;

    // Meshing.
    /// Turn leaf blocks off.
    Switch VOXEL_LEAF_BLOCKS;
    /// Turn off merging sloped ground tops that lie in one plane.
    Switch VOXEL_PLANE_MERGE;
    /// Turn off leaving out bark faces buried two voxels deep in leaves.
    Switch VOXEL_DEEP_LEAF_CULL;
    /// Leave out the fill tufts and long grass, to measure what they cost.
    Switch VOXEL_GRASS_FILL;
    /// Leave out the litter scattered on the ground.
    Switch VOXEL_LITTER;
    /// Leave out the far grass patches.
    Switch VOXEL_GRASS_PATCHES;
    /// Turn off the bevelling of stems.
    Switch VOXEL_TUBES;
    /// Turn off the grain copies of materials.
    Switch VOXEL_GRAIN;

    // Streaming, the world cache and saves.
    /// Set how many seconds a chunk takes to fade in over the one it replaces (0 swaps in one frame).
    Number VOXEL_CROSSFADE;
    /// Set the megabytes of quads one frame's chunk accepts may upload (16).
    Number LUR_ACCEPT_MB;
    /// Fix the milliseconds a windowed frame may spend accepting chunks (it was 3).
    Number LUR_ACCEPT_MS;
    /// Give feet and wheels the voxel heights instead of the exact ground.
    Flag VG_ROUND_GROUND;
    /// Give feet and wheels the voxel heights of decks instead of the exact ones.
    Flag VG_ROUND_DECKS;
    /// Build every world afresh and leave the world cache alone.
    Flag VG_NO_CACHE;
    /// Set the most the world cache may hold, GB (default 16; 0 for no cap).
    Number VOXEL_CACHE_CAP_GB;
    /// Set the finest level of detail drawn from far copies of trees (default 2).
    Number LUR_FAR_LOD;
    /// Draw coarse levels from the whole trees instead of far copies.
    Switch LUR_FAR_TREES;
    /// Turn far crowns on; a number under 1 sets how much a clump of leaves grows.
    Number LUR_FAR_CROWNS;

    // Building a world.
    /// Set how many threads a world build spreads its per-cell stages over.
    Number VOXEL_BUILD_THREADS;
    /// Turn off the feathering of biome edges.
    Switch VOXEL_FRINGE;
    /// Leave gravity out of structure decay, to see decay alone.
    Switch VOXEL_GRAVITY;
    /// Set to v1 or v2 to choose how plants are placed, whatever the world says.
    Text VG_PLANTS;
    /// Keep each biome's plants inside it instead of sharing the ground near borders.
    Switch VG_BORDER;
    /// Set the share of ground the world's common plants fill, over the world's own setting.
    Number VG_FILL;
    /// Leave stand structure out of the woods.
    Switch VG_STANDS;
    /// Stop ground cover following the site.
    Switch VG_LUSH;
    /// Set the overgrowth of every ruin, from 0 to 1.
    Number VG_OVERGROWTH;
    /// Print what overgrowth each ruin got and why.
    Flag VG_OVERGROWTH_LOG;
    /// Print each platform of a canopy town as it is laid.
    Flag VG_CANOPY_DEBUG;
    /// Write each town's plan as a PNG into this folder.
    Text VG_TOWN_SKETCH;
    /// Grow every town with this generator (the town event's `plan`), whatever its world says.
    Number VG_TOWN_PLAN;
    /// Settle the water once, after every event, with settlement built on the guessed water (as before 2026-12-12).
    Flag VG_SETTLE_LATE;
    /// Print a close-up height grid round x,z (and an optional step) with --gazetteer.
    Text VG_PROBE;

    // Sky, weather and the clock.
    /// Hold tonight's share of aurora, from 0 to 1.
    Number VG_AURORA;
    /// Hold a lightning strike at x,z (and an optional flash) for a headless shot.
    Text VG_BOLT;
    /// Set the damp of the ground as wet,pools,frost_shade,frost_sun,fog.
    Text VG_DAMP;
    /// Bank the view by this many degrees.
    Number VG_ROLL;

    // Animals.
    /// Set the share of animals that are juveniles, from 0 to 1.
    Number VG_JUVENILE_SHARE;
    /// Set the share of animals that are aged, from 0 to 1.
    Number VG_AGED_SHARE;
    /// Set the share of animals that lie dead as skeletons, from 0 to 1.
    Number VG_DEAD_SHARE;
    /// Spawn the named creatures round the player, as a comma-separated list.
    Text VG_SPAWN;
    /// Set how far from the centre spawned creatures are set down, metres.
    Number VG_SPAWN_DIST;
    /// Ring spawned creatures round x,z instead of the player.
    Text VG_SPAWN_AT;
    /// Let spawned walkers be set down in water, to test swimming.
    Flag VG_SPAWN_WET;
    /// Print what coat each group was dressed in.
    Flag VG_COATS;
    /// Set the most animals drawn at once.
    Number VG_HERD_CAP;
    /// Set how far off herds are seen, as seen,large in metres.
    Text VG_HERD_REACH;
    /// Print every herd's and pack's decisions.
    Flag VG_ROAM_LOG;
    /// Draw every big carcass this much eaten, 0 to 1, and print how each lies.
    Number VG_EATEN;
    /// Lay one kill site 20 m east of the player a few seconds in.
    Flag VG_KILL_SITE;
    /// Set how close a hunter has to get to take its prey, and print each kill.
    Number VG_CATCH_M;
    /// Print how many walkers stand in each other once a second; still measures without pushing them apart.
    Text VG_CROWD;
    /// Print where each settling bird comes down and goes up; 2 also says when it found nowhere.
    Flag VG_SETTLE;
    /// Print a surf bird's reading of the beach now and then; track prints one bird's every step.
    Text VG_RUNNER;
    /// Print where each hummingbird dart ends.
    Flag VG_HUM;
    /// Print where each monkey is and what it is doing.
    Flag VG_CANOPY;
    /// Set the seconds between a monkey's log lines (default 10).
    Number VG_CANOPY_EVERY;
    /// Make squirrels chase each other every few seconds.
    Flag VG_CANOPY_CHASE;
    /// Stand a threat at x,z for the canopy animals to flee from.
    Text VG_CANOPY_SCARE;
    /// Make the named kind of display start whenever it can.
    Text VG_DISPLAY;
    /// Set the dial that scales how often animals display.
    Number VG_DISPLAY_RATE;
    /// Log the starts, phases and ends of displays.
    Flag VG_DISPLAY_LOG;
    /// Pen only the named creatures in the zoo, as a comma-separated list.
    Text VG_ZOO;
    /// Print where each zoo pen is, to aim a headless camera.
    Flag VG_ZOO_LOG;
    /// Leave the towns empty, to time a frame without their people.
    Flag VG_NO_FOLK;
    /// Print where a town's people and animals are and what they are doing,
    /// every ten seconds.
    Flag VG_FOLK_LOG;
    /// Lay a short trail of each kind of footprint ahead of the player.
    Flag VG_MARKS;
    /// Scale the jolt of the view at a big animal's footfall (0 turns it off).
    Number VG_THUMP;
    /// Print what the far-wind effects tried and let go.
    Flag VG_FX_TRACE;
    /// Print how long the creature levels of detail took to bake.
    Flag LOD_TIMES;
    /// Print each avatar's bones in the test of the fighters' rigs.
    Flag VG_RIG_DUMP;

    // Vehicles and races.
    /// Set to off for a race with no item boxes, all for every item, or an item's name for that one alone.
    Text KART_ARMS;
    /// Name a file of bot brains to race against each other.
    Text KART_BRAINS;
    /// Name a file of race rules to tune from.
    Text KART_RULES;
    /// Name a JSON file of numbers laid over vehicles by name.
    Text KART_SPECS;
    /// Give each kart its vehicle, the player's first, as a comma-separated list.
    Text KART_SEATS;
    /// Give each kart its driver, the player's first, as a comma-separated list.
    Text KART_DRIVERS;
    /// Put every driver in build N, for a look at one in a kart.
    Number RACE_BUILD;
    /// Draw every kart battered to stage 1, 2 or 3.
    Number KART_WEAR;
    /// Set to on or off to choose whether a race starts with the walk down the grid.
    Text KART_WALK;
    /// Print kart K's driving every tenth of a second, as K[,K..][@FROM-TO].
    Text KART_TRACE;

    // Vehicle tests, which take their settings by bare names.
    /// Name the vehicle a vehicle test drives.
    Text TUNE;
    /// Name the world a test loads.
    Text WORLD;
    /// Name the spot a mesh test looks at, as x,z.
    Text AT;
    /// Set how many laps the kart lab drives.
    Number LAPS;
    /// Set the speed a trace test starts at, km/h.
    Number KMH;
    /// Set how many seconds the ramp trace runs.
    Number SECS;
    /// Turn slopes on in the ramp trace.
    Flag SLOPES;
    /// Name one case of the tilt trace to print in full.
    Text V;
    /// Print each run of the trunk test, or in the kart lab the first kart between FROM-TO.
    Text TRACE;
    /// Name one case of a vehicle test to print.
    Text KTRACE;
    /// Print where karts stopped answering the wheel and where they were reset in the kart lab.
    Flag UNSTEER;
    /// Print where the first few karts left the ground in the kart lab.
    Flag WHERE;
    /// Scale the bumps on the back of the lap test's circuit (0 for a smooth one).
    Number BUMPS;
    /// Write the lap test's track and the path driven to this file.
    Text DUMP;
    /// Set the vehicle tournament's seed.
    Number SEED;
    /// Set how many rounds the vehicle tournament runs.
    Number ROUNDS;

    // The shooter, its bots and their tournaments.
    /// Play the opening shot in a headless match too.
    Flag VG_INTRO;
    /// Leave the opening shot out of every match.
    Flag VG_NO_INTRO;
    /// Name the condition a zombie round is played in.
    Text VG_ZOMBIE_CONDITION;
    /// Walk the player down the zombie round's route.
    Flag VG_ZOMBIE_WALK;
    /// Stand the player at each leg's goal of a zombie round after ten seconds.
    Flag VG_ZOMBIE_JUMP;
    /// Set the length of the zombie round's holdout, seconds.
    Number VG_ZOMBIE_FINALE_S;
    /// Print every flag event with where it happened against the two stands.
    Flag CTF_LOG;
    /// Play the plan with these bot switches turned against how they ship, against the shipping plan (none for the twin check).
    Text CTF_AB;
    /// Start the flag tournament's seeds at N.
    Number CTF_SEED0;
    /// Leave the standing player in a bot tournament instead of benching them.
    Flag VOXEL_TOURNEY_PLAYER;
    /// Switch the named parts of the bot brain off for every league entrant, as a comma-separated list.
    Text LEAGUE_WITHOUT;
    /// Limit LEAGUE_WITHOUT to the one entrant named.
    Text LEAGUE_WITHOUT_FOR;
    /// Play the old rule, where ammunition for a gun not carried is refused.
    Switch LEAGUE_STASH;
    /// Print each death a fighter caused itself.
    Flag LEAGUE_SELF;
    /// Print how much a bot likes each of its guns.
    Flag LEAGUE_LIKES;
    /// Print how each league bot was armed when it died.
    Flag LEAGUE_ARM;
    /// Print what a hurt league bot is doing while it has nobody in sight.
    Flag LEAGUE_HURT;
    /// Print what every league bot is doing four times a second.
    Flag LEAGUE_TRACE;
    /// Print each step a league bot holds no key.
    Flag LEAGUE_IDLE;
    /// Print the first league bot's keys and speed when it backs up with nobody in sight.
    Flag LEAGUE_DIAG;
    /// Print the gap between the first league bot's changes of strafe side.
    Flag LEAGUE_GAP;
    /// Print each quick change of strafe side the first league bot makes.
    Flag LEAGUE_FLIP;
    /// Print each stretch a league bot spent going nowhere.
    Flag LEAGUE_LOST;
    /// With LEAGUE_LOST, print the map's nodes too.
    Flag LEAGUE_NODES;
    /// Print how the league's bots used each jump pad.
    Flag LEAGUE_PADS;

    // Tools: maps, the editor page, exports and checks.
    /// Print each moment a game reports to the juice layer.
    Flag VG_JUICE_LOG;
    /// Set the width of the map image, pixels (default 1024).
    Number VG_MAP_PX;
    /// Set the metres a pixel of the atlas map image (default 4).
    Number VG_MAP_M;
    /// Set the pixels a metre of the seam map image (default 0.5).
    Number VG_MAP_PX_PER_M;
    /// Hash the voxels and meshes the generation bench makes.
    Flag GEN_HASH;
    /// Print the layer test's table of broken references, ready to paste.
    Flag LAYERS_PRINT;
    /// Print how the catalog framed each subject.
    Flag VG_CATALOG_DEBUG;
    /// Let the sprite export replace existing PNGs with the drawn ones.
    Flag SPRITES_OVERWRITE;
    /// Write the sprite export into this folder instead of the library's.
    Text SPRITES_OUT;
    /// Write each material's name, sprite rule and shape to this file.
    Text SPRITES_GUESS;
    /// Write the texture options export into this folder.
    Text TEXOPTS_OUT;
    /// Run the stride test for this one animal.
    Text STRIDE_ONLY;
    /// Print each jumping joint and slipping foot in the stride test.
    Flag STRIDE_TRACE;
    /// Print each walker that misses its goal in the course test.
    Flag COURSE_DEBUG;
    /// Rewrite the library's schema files instead of checking them.
    Flag WRITE_SCHEMA;
    /// Write every material as the game sees it to this file.
    Text DUMP_MATERIALS;

    // Sound.
    /// Name the folder the sound tests write their WAV files into.
    Text LURELIA_FX_WAVS;
    /// Give the creek bake its water, as gain,flow;gain,flow.
    Text LURELIA_CREEK;
    /// Name the world whose water the sound probe samples.
    Text LURELIA_WATER_PROBE;
}

/// Every switch with its help, one to a line, and which are set now: what
/// `--knobs` prints.
pub fn listing() -> String {
    let mut rows: Vec<&&Knob> = ALL.iter().collect();
    rows.sort_by_key(|k| k.name);
    let wide = rows.iter().map(|k| k.name.len() + k.kind.hint().len()).max().unwrap_or(0);
    let mut out = String::new();
    for k in rows {
        let name = format!("{}{}", k.name, k.kind.hint());
        let set = k.get().map(|v| format!("  [set: {v}]")).unwrap_or_default();
        out.push_str(&format!("{name:wide$}  {}{set}\n", k.help.trim()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_switch_is_listed_once_with_help() {
        let mut names: Vec<&str> = ALL.iter().map(|k| k.name).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "a switch is in the table twice");
        for k in ALL {
            assert!(!k.help.trim().is_empty(), "{} has no help", k.name);
            assert!(listing().contains(k.name));
        }
    }

    #[test]
    fn a_switch_nobody_set_reads_as_unset() {
        static NEVER: Knob = Knob::new("LUR_TEST_KNOB_NOBODY_SETS", Kind::Number, "For this test.");
        assert!(!NEVER.is_set() && !NEVER.on() && !NEVER.off());
        assert_eq!(NEVER.parse::<f32>(), None);
        assert_eq!(NEVER.or(3u32), 3);
    }
}
