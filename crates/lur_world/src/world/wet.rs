//! Wet, by its three names (notes/INTERACTIONS_PLAN.md phase 3).
//!
//! - Ground water, at build: where water lies in the land, from the land's
//!   own moisture (`Fields::moist`: rivers, deltas, springs), the water
//!   table, what flows in from upslope and the hollows. `SiteChan::Wet` in
//!   site.rs; plant placement reads it against each plant's `wet`.
//! - Climate wet, at build: how wet a place is to weather in, `climate_wet`
//!   below: half the habitat's nominal `wet`, half the ground water's
//!   moisture, scaled down in a dry world. Ruins read it (ruin.rs) for
//!   crumble, moss and overgrowth, and overgrowth (overgrow.rs) through them.
//! - Surface wet, live: what the weather has left on the ground now, one
//!   state for the world (`Damp` in damp.rs), which the shaders spread over
//!   the land by each material's `holds`, shade and shelter (scene.wgsl
//!   `surface_wet`) and the sound bed reads for dripping leaves.
//!
//! Other things are called wet that are none of these, and should not grow
//! into a fourth: a habitat's and a plant's `wet` are inputs and
//! preferences; the tide line and the surf's soak (scene.wgsl `tide_wet`,
//! `swash`) are the sea's, not the weather's; a sprite rooted in water is in
//! water.

use super::fields::World;

/// The world's share of rain in its weather, 0 (desert) to 1 (ruin.rs `rainy`).
pub use super::ruin::rainy;

/// Climate wet from its parts: half the habitat's nominal `wet`, half the
/// land's own moisture there, all scaled down in a dry world so a desert
/// town is dry whatever its habitat says, while a river bank there keeps
/// some of its water.
pub fn climate_wet_of(habitat_wet: f32, moist: f32, rainy: f32) -> f32 {
    (0.5 * habitat_wet + 0.5 * moist.clamp(0.0, 1.0)) * (0.25 + 0.75 * rainy)
}

/// Climate wet at world point (x, z), metres, for biome `bi`'s habitat.
pub fn climate_wet(w: &World, x: f32, z: f32, bi: Option<usize>) -> f32 {
    let f = &w.f;
    let inside = x >= 0.0 && z >= 0.0 && x < f.size && z < f.size;
    let h = bi.and_then(|bi| w.lib.habitat_of(bi));
    let moist = if inside { f.moist.get(f.idx(x, z)).copied().unwrap_or(0.5) } else { 0.5 };
    climate_wet_of(h.and_then(|h| h.wet).unwrap_or(0.5), moist, rainy(w))
}
