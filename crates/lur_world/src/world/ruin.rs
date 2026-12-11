//! How the climate where a structure stands treats it as a ruin: how fast it
//! crumbles, how much moss it grows, how much plant life takes it.
//!
//! Resolved for a point: the biome there's `ruin` block; else, in a world
//! that sets `ruin_climate`, its habitat's `ruin` block, else one worked out
//! from the habitat's `wet`, the land's moisture there and how rainy and
//! warm the world is (`derived`). Otherwise crumble 1, moss 1, overgrowth
//! 0, which is how every structure weathered before these blocks. The
//! world's `weathering`, `moss` and `overgrowth` keys then multiply the
//! three. A structure's own `weathering` multiplies on top of that, in
//! `gen::structure_wear`.

use super::fields::{Placed, World};
use super::gen::VPM;
use crate::library::RuinDef;

/// How ruins weather at a point (`ruin_climate`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuinClimate {
    /// Multiplier on the age a structure's decay sees (world `weathering`
    /// folded in).
    pub crumble: f32,
    /// Multiplier on the moss old stone grows (world `moss` folded in).
    pub moss: f32,
    /// How much plant life takes ruins, 0 to 1 (world/overgrow.rs; world
    /// `overgrowth` folded in).
    pub overgrowth: f32,
}

const PLAIN: RuinDef = RuinDef { crumble: 1.0, moss: 1.0, overgrowth: 0.0 };

/// How warm the world is, 0 (polar) to 1 (tropical): from its latitude (42
/// if unset) and the share of hot days in its `weather` block.
pub fn warmth(w: &World) -> f32 {
    let lat = w.def.sun.as_ref().and_then(|s| s.latitude).unwrap_or(42.0).abs();
    let by_lat = ((55.0 - lat) / 45.0).clamp(0.0, 1.0);
    let total: f32 = w.def.weather.values().sum();
    let hot = if total > 0.0 { w.def.weather.get("heat").copied().unwrap_or(0.0) / total } else { 0.0 };
    (by_lat + hot).clamp(0.0, 1.0)
}

/// How rainy the world is, 0 (desert) to 1: the share of rain, a little of
/// storm (a dry country's storms are mostly wind and lightning) and half of
/// fog in its `weather` block, where about 0.2 is a wet country.
pub fn rainy(w: &World) -> f32 {
    let wx = &w.def.weather;
    let total: f32 = wx.values().sum();
    if total <= 0.0 {
        return 1.0;
    }
    let get = |k: &str| wx.get(k).copied().unwrap_or(0.0);
    let wet = (get("rain") + 0.3 * get("storm") + 0.5 * get("fog")) / total;
    ((wet - 0.03) / 0.17).clamp(0.0, 1.0)
}

/// Ground water for a ruin at a cell: half the habitat's nominal `wet`,
/// half the land's own moisture there (rivers, deltas, springs), all
/// scaled down in a dry world so a desert town is dry whatever its
/// habitat says, while a river bank there keeps some of its water.
pub fn ground_wet(habitat_wet: f32, moist: f32, rainy: f32) -> f32 {
    (0.5 * habitat_wet + 0.5 * moist.clamp(0.0, 1.0)) * (0.25 + 0.75 * rainy)
}

/// A `ruin` block worked out from ground water (`wet`, 0 to 1) and warmth:
/// dry ground keeps stone and grows little moss; cold wet ground crumbles
/// it (frost) and grows moss; hot wet ground keeps it standing under moss
/// and plants.
pub fn derived(wet: f32, warm: f32) -> RuinDef {
    let (wet, warm) = (wet.clamp(0.0, 1.0), warm.clamp(0.0, 1.0));
    RuinDef {
        crumble: 0.35 + 0.65 * wet * (1.0 - 0.7 * warm),
        moss: wet * (1.2 + 0.8 * warm),
        // Nothing takes a dry ruin: a desert keeps its walls bare whatever
        // the habitat. From wet 0.25 it climbs to full by 0.7 in the tropics.
        overgrowth: (1.3 * warm * ((wet - 0.25) / 0.45).clamp(0.0, 1.0)).clamp(0.0, 1.0),
    }
}

/// How ruins weather at world point (x, z), metres.
pub fn ruin_climate(w: &World, x: f32, z: f32) -> RuinClimate {
    let f = &w.f;
    let inside = x >= 0.0 && z >= 0.0 && x < f.size && z < f.size;
    let bi = if inside { f.biome.get(f.idx(x, z)).map(|&b| b as usize) } else { None };
    let biome = bi.and_then(|bi| w.lib.biomes.get(bi));
    let r = match biome.and_then(|b| b.ruin) {
        Some(r) => r,
        None if w.def.ruin_climate => {
            let h = bi.and_then(|bi| w.lib.habitat_of(bi));
            match h.and_then(|h| h.ruin) {
                Some(r) => r,
                None => {
                    let moist = if inside { f.moist.get(f.idx(x, z)).copied().unwrap_or(0.5) } else { 0.5 };
                    let wet = ground_wet(h.and_then(|h| h.wet).unwrap_or(0.5), moist, rainy(w));
                    derived(wet, warmth(w))
                }
            }
        }
        None => PLAIN,
    };
    RuinClimate {
        crumble: r.crumble * w.def.weathering,
        moss: r.moss * w.def.moss,
        overgrowth: (r.overgrowth * w.def.overgrowth).clamp(0.0, 1.0),
    }
}

/// `ruin_climate` at the middle of placed structure `p`'s footprint.
pub fn placed_climate(w: &World, p: &Placed) -> RuinClimate {
    let (x0, z0, x1, z1) = p.footprint(&w.shapes);
    ruin_climate(w, (x0 + x1) as f32 * 0.5 / VPM, (z0 + z1) as f32 * 0.5 / VPM)
}
