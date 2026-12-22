//! The facts the world keeps about itself, and who reads them.
//!
//! A fact is a number or a map that something works out and other things
//! read: the ground water in the site fields, the frost the weather has
//! left, which side of a wall the sun reaches least. Each has a row here:
//! its name, its range, where it is kept, how often it changes, the file
//! that owns it (works it out or keeps it), and the files that read it.
//! `SiteChan` and `LiveChan` declare their channels the same way, with help
//! text for the eco map; this extends that to every fact an effect or an
//! animal reads.
//!
//! The rows are checked against the source (src/layers.rs
//! `every_fact_read_is_declared`): a file that uses a fact's tokens and is
//! not its owner or one of its readers fails the test, which prints the
//! whole graph. So adding a reader means adding it here, and the table stays
//! the list of what depends on what. `--facts` prints it.
//!
//! The test reads text, as the layer test does: it sees a token, not a
//! value passed along. A channel read through a variable (`chan`) is not
//! seen; the readers listed are the ones that name it.

/// Where a fact is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// One value (or a few) for the whole world.
    World,
    /// A grid over the ground.
    Ground,
    /// One value for each compass facing and the sky, for the world.
    PerFacing,
    /// One value for each material.
    PerMaterial,
}

/// How often a fact changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rate {
    /// When the world is built, then fixed.
    Build,
    /// When the season turns (once a game day).
    Season,
    /// With the game clock, stepped every frame or so.
    Step,
}

pub struct Fact {
    pub name: &'static str,
    pub about: &'static str,
    /// What the numbers run over.
    pub range: &'static str,
    pub home: Home,
    pub rate: Rate,
    /// The file that works it out or keeps it, as src/layers.rs names
    /// files: `lur_world/world/site.rs`, `game.rs`, and for shaders
    /// `lur_voxel_render/shaders/scene.wgsl`.
    pub owner: &'static str,
    /// The files that read it.
    pub readers: &'static [&'static str],
    /// The text that marks a read: any of these, as Rust or WGSL tokens.
    pub tokens: &'static [&'static str],
}

macro_rules! facts {
    ($($name:literal: $about:literal, $range:literal, $home:ident, $rate:ident, $owner:literal, [$($r:literal),* $(,)?], [$($t:literal),* $(,)?];)*) => {
        /// Every fact, in the table's order.
        pub const FACTS: &[Fact] = &[$(Fact {
            name: $name,
            about: $about,
            range: $range,
            home: Home::$home,
            rate: Rate::$rate,
            owner: $owner,
            readers: &[$($r),*],
            tokens: &[$($t),*],
        }),*];
    };
}

facts! {
    // The site fields (site.rs), worked out when the world is built.
    "ground_water": "Water in the ground: the water table, flow from upslope, hollows, the land's moisture", "0 dry to 1 waterlogged", Ground, Build, "lur_world/world/site.rs",
        ["lur_world/library/habitat.rs", "game/eco.rs"], ["SiteChan::Wet"];
    "soil": "Soil: acid and poor to base-rich", "0 to 1", Ground, Build, "lur_world/world/site.rs",
        ["lur_world/library/habitat.rs", "game/eco.rs"], ["SiteChan::Soil"];
    "sun_on_ground": "Warmth of the ground by slope and aspect, at the equinox", "0 to 1, 0.5 flat", Ground, Build, "lur_world/world/site.rs",
        ["game/eco.rs"], ["SiteChan::Sun"];
    "exposure": "High ground, or ground facing into the wind", "0 to 1", Ground, Build, "lur_world/world/site.rs",
        ["game/eco.rs"], ["SiteChan::Exposure"];
    "cold": "Height, north faces, frost hollows, far from the sea", "0 to 1", Ground, Build, "lur_world/world/site.rs",
        ["game/eco.rs"], ["SiteChan::Cold"];
    "rock": "Steep, cliff, or thin ground over rock", "0 to 1", Ground, Build, "lur_world/world/site.rs",
        ["lur_world/library/habitat.rs", "game/eco.rs"], ["SiteChan::Rock"];
    "disturbed": "Recent burn, cinders and lava, paths, roads, buildings", "0 to 1", Ground, Build, "lur_world/world/site.rs",
        ["lur_world/library/habitat.rs", "game/eco.rs"], ["SiteChan::Disturbed"];
    "land_shade": "How much of the day's sun and sky the land round a place cuts off", "0 open to 1 shut in", Ground, Build, "lur_world/world/site.rs",
        ["lur_world/library/habitat.rs", "lur_world/world/flora.rs", "lur_world/world/gen/grids.rs", "main.rs", "game/eco.rs"], ["SiteChan::Shade", "land_shade", "shade_grid"];
    "climate_wet": "How wet a place is to weather in: habitat, the land's moisture, the world's rain", "0 to 1", Ground, Build, "lur_world/world/wet.rs",
        ["lur_world/world/ruin.rs", "game/eco.rs"], ["climate_wet", "climate_wet_of"];
    "ruin_climate": "How ruins weather at a place: crumble, moss, overgrowth", "0 to 1 each", Ground, Build, "lur_world/world/ruin.rs",
        ["lur_world/world/gen/decay.rs", "lur_world/world/gen/structures.rs", "lur_world/world/overgrow.rs", "lur_world/world/fields/def.rs", "lur_world/world/moss.rs", "game/eco.rs"], ["ruin_climate", "placed_climate"];

    // The sun, for the world.
    "sun_by_facing": "Hours of sun on each compass facing and the sky, for each season", "hours, weighted by how squarely it strikes", PerFacing, Build, "lur_base/sunpath.rs",
        ["lur_world/world/site.rs", "lur_world/world/flora.rs", "lur_world/world/moss.rs"], ["SunByFacing", "sun_by_facing"];
    "moss": "How much moss a place grows and where on a host it takes: shade by facing, overhangs, the foot", "amount about 1 in an ordinary place; lean about -0.15 to 0.7", PerFacing, Build, "lur_world/world/moss.rs",
        ["lur_world/world/gen/structures.rs", "lur_world/world/gen/column.rs", "lur_world/world/overgrow.rs", "lur_world/world/flora.rs", "main.rs", "tools/inspect.rs", "lur_voxel_render/render/mod.rs", "lur_voxel_render/shaders/scene.wgsl"], ["moss::", "g.moss", "set_moss"];

    // Materials.
    "holds": "How long a material holds the wet after rain", "0 sheds to 3.9, 1 ordinary", PerMaterial, Build, "lur_world/world/matlib.rs",
        ["lur_voxel_render/render/mod.rs", "lur_voxel_render/shaders/common.wgsl", "lur_voxel_render/shaders/scene.wgsl"], ["matlib::holds", "mat_holds"];

    // What the weather and the year leave, live.
    "surface_wet": "What the weather has left: wet, standing water, frost in shade and sun, fog in the hollows (Damp)", "0 to 1 each", World, Step, "lur_world/world/damp.rs",
        ["game.rs", "sound/bed.rs", "lur_voxel_render/shaders/scene.wgsl", "lur_voxel_render/shaders/foliage.wgsl"], ["Damp", "damp.wet", "damp.uniform", "damp.mist", "damp.soft", "g.damp"];
    "lying_snow": "Snow lying on the ground", "0 to 1.5", World, Step, "lur_world/world/season.rs",
        ["game.rs", "sound/bed.rs", "sound/mood.rs"], ["lying()"];
    "snow_cover": "Snow on upward faces as the shaders draw it: the frame's, a tile's, lingering in the land's shade", "0 to 1", Ground, Step, "lur_voxel_render/shaders/scene.wgsl",
        ["lur_voxel_render/shaders/foliage.wgsl", "game.rs", "lur_voxel_render/render/mod.rs", "lur_world/world/fields/def.rs"], ["snow_cover"];
    "season_phase": "The season as it stands: green, straw, melt, declination, the weather's bias", "per field", World, Season, "lur_world/world/season.rs",
        ["game.rs"], ["year.phase"];
    "sky": "The weather now: sun, cloud, rain, snow, wind, fog, heat", "0 to 1 each, wind 0 to 2.5", World, Step, "lur_world/world/weather.rs",
        ["game.rs"], ["weather.sky"];
    "tide": "The sea's height through the day and the line it leaves wet", "metres", World, Step, "lur_world/world/tide.rs",
        ["game.rs", "main.rs", "lur_play/platforms.rs", "lur_voxel_render/render/mod.rs", "lur_voxel_render/shaders/common.wgsl", "lur_voxel_render/shaders/scene.wgsl"], ["set_tide", "tide_wet"];
}

impl Fact {
    pub fn home_name(&self) -> &'static str {
        match self.home {
            Home::World => "world",
            Home::Ground => "ground grid",
            Home::PerFacing => "per facing",
            Home::PerMaterial => "per material",
        }
    }

    pub fn rate_name(&self) -> &'static str {
        match self.rate {
            Rate::Build => "build",
            Rate::Season => "season",
            Rate::Step => "step",
        }
    }
}

/// The fact called `name`.
pub fn find(name: &str) -> Option<&'static Fact> {
    FACTS.iter().find(|f| f.name == name)
}

/// The table and its graph, for `--facts`: one block a fact.
pub fn listing() -> String {
    let mut s = String::new();
    for f in FACTS {
        s.push_str(&format!("{}: {}\n  range {}; kept {}; changes at {}\n  owner {}\n", f.name, f.about, f.range, f.home_name(), f.rate_name(), f.owner));
        for r in f.readers {
            s.push_str(&format!("  -> {r}\n"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_every_fact_has_a_token() {
        for (i, f) in FACTS.iter().enumerate() {
            assert!(!f.tokens.is_empty(), "{}", f.name);
            assert!(FACTS[..i].iter().all(|g| g.name != f.name), "{} twice", f.name);
        }
    }
}
