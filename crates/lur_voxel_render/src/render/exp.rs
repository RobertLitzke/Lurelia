//! Experiments: renderer switches that can be flipped while the game runs, on
//! the LOOK page's EXPERIMENTS list, to compare a change against what it
//! replaces. Each holds one number (1 on, 0 off for a plain switch). The
//! shaders read them from `Globals::exp` every frame (`exp_on` and `exp_val`
//! in common.wgsl), and Rust reads them with `get` and `on`.
//!
//! `VOXEL_EXP=name,name=0.5,...` sets them at start, which is how headless
//! shots and benches compare one against another; a bare name means 1.
//! notes/DETAIL_AND_SPEED_IDEAS.md says what each one was measured to do.

use std::sync::atomic::{AtomicU32, Ordering};

/// Slots the uniform carries: four vec4s.
pub const SLOTS: usize = 16;

pub struct Def {
    /// The name VOXEL_EXP uses, and the WGSL constant's (EXP_<NAME>).
    pub name: &'static str,
    pub label: &'static str,
    pub default: f32,
    pub lo: f32,
    pub hi: f32,
    pub step: f32,
    pub help: &'static str,
    /// Baked into the chunks' meshes: flipping it builds the land round the
    /// player again, which takes a few seconds to reach the horizon.
    pub remesh: bool,
}

#[allow(dead_code)]
const fn switch(name: &'static str, label: &'static str, help: &'static str) -> Def {
    Def { name, label, default: 0.0, lo: 0.0, hi: 1.0, step: 1.0, help, remesh: false }
}

/// A switch that starts on: a change Rob has judged and kept, still on the
/// LOOK page so it can be turned off to compare against what it replaced.
const fn kept(name: &'static str, label: &'static str, help: &'static str) -> Def {
    Def { name, label, default: 1.0, lo: 0.0, hi: 1.0, step: 1.0, help, remesh: false }
}

#[allow(dead_code)]
const fn mesh_switch(name: &'static str, label: &'static str, help: &'static str) -> Def {
    Def { name, label, default: 0.0, lo: 0.0, hi: 1.0, step: 1.0, help, remesh: true }
}

pub const FAR_COVER_MATCH: usize = 0;
pub const FILL_REACH: usize = 1;
pub const COVER_BLEND: usize = 2;
pub const SURFACE_ONE: usize = 3;
pub const SNOW_HIDES_POOL: usize = 4;
pub const SPRITE_SNOW: usize = 5;
pub const SPRITE_LAMPS: usize = 6;
pub const SPRITE_SKY: usize = 7;
pub const COAT_FROST: usize = 8;
pub const SNOW_LINGERS: usize = 9;
pub const WET_HOLDS: usize = 10;

pub const DEFS: &[Def] = &[
    mesh_switch(
        "far_cover_match",
        "FAR COVER MATCH",
        "The meadows' patches of tall and short grass were laid out in each detail level's own voxels, so every coarser ring had them twice the size, and the far cover changed height in a ring at each swap. This lays them out the same at every level. Flipping it rebuilds the land round you. Fly over a meadow and watch the 128 m edge.",
    ),
    Def {
        name: "fill_reach",
        label: "FILL REACH",
        default: 1.0,
        lo: 0.4,
        hi: 1.0,
        step: 0.1,
        help: "How far the fill tufts reach, as a share of their usual 27-42 m fade. They are the extra tufts that thicken a meadow close up, and over half of what the grass costs on foot. Walk through long grass.",
        remesh: false,
    },
    switch(
        "cover_blend",
        "COVER BLEND",
        "The far grass cover gets four times sparser and twice as big at each level swap (128 m, then 224 m at view 256). With this on, over the last quarter before each swap three cards in four shrink away and the fourth grows to the next level's size, so nothing changes at the swap itself. Best with FAR COVER MATCH. Fly the wingsuit over grassland.",
    ),
    // The surface step (common.wgsl surface_colour), notes/INTERACTIONS_PLAN.md
    // phase 1: each change it makes to the picture, on its own switch.
    kept(
        "surface_one",
        "ONE WET LOOK",
        "Wet grass cards and leaves darken by the same rule as wet ground (the plant share of it), and frost on grass cards and in coats takes the ground's rime colour, so the three stop disagreeing. Stand in a meadow after rain, and on a frosty morning.",
    ),
    kept(
        "snow_hides_pool",
        "SNOW HIDES PUDDLES",
        "Lying snow covers standing water and the soaked rim round it, where before a puddle still showed and reflected the sky through the snow. Find level ground in winter after a wet spell.",
    ),
    kept(
        "sprite_snow",
        "SNOW ON GRASS",
        "Grass, flowers and leaf cards take the lying snow the ground under them has: tips first, litter covered. Before, green tufts stood out of white ground. Walk a meadow in winter.",
    ),
    kept(
        "sprite_lamps",
        "LAMPS ON GRASS",
        "Lamps light the grass and leaf cards near them, as they light the ground. Before, the tufts under a street lamp stayed dark against lit ground. Walk through a town at night.",
    ),
    kept(
        "sprite_sky",
        "SKY ON GRASS",
        "Grass and leaf cards in a deep valley or under a cliff take less of the sky's light, as the ground they stand on does. Before, they glowed against the darker ground. Look along a gully floor.",
    ),
    kept(
        "coat_frost",
        "FROST IN COATS",
        "On a frosty morning, animals' backs carry the rime the ground has, more of it in the shade, gone once the sun is on them. Before, only worlds with frost_coats set showed any. Find a herd at dawn after a clear night.",
    ),
    // The sun fact (sunpath.rs SunByFacing, site.rs land_shade), phase 2.
    kept(
        "snow_lingers",
        "SNOW LINGERS IN SHADE",
        "Lying snow stays longer and thicker on ground the sun reaches least (the site's land shade: north slopes, the foot of a cliff, a deep valley), so a thaw leaves white on the shaded side first. Before, snow lay the same on every slope. Look across a valley in winter or early spring.",
    ),
    // One wet vocabulary (world/damp.rs, materials' `holds`), phase 3.
    kept(
        "wet_holds",
        "WET HOLDS",
        "After rain, ground dries at its own pace: moss and peat (a material's holds) stay dark for hours, shaded ground and closed-in hollows dry slower than open sunlit slopes, and glass and metal dry first. Before, everything dried at once. Watch a mossy ruin and an open path the hour after a shower.",
    ),
];

static VALS: [AtomicU32; SLOTS] = [const { AtomicU32::new(0) }; SLOTS];
static INIT: std::sync::Once = std::sync::Once::new();

fn init() {
    INIT.call_once(|| {
        for (i, d) in DEFS.iter().enumerate() {
            VALS[i].store(d.default.to_bits(), Ordering::Relaxed);
        }
        let env = lur_base::knob::VOXEL_EXP.get().unwrap_or_default();
        for t in env.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let (name, v) = match t.split_once('=') {
                Some((n, v)) => (n.trim(), v.trim().parse().unwrap_or(1.0)),
                None => (t, 1.0),
            };
            match DEFS.iter().position(|d| d.name.eq_ignore_ascii_case(name)) {
                Some(i) => VALS[i].store(f32::to_bits(v), Ordering::Relaxed),
                None => eprintln!("VOXEL_EXP: no experiment called {name}"),
            }
        }
    });
}

pub fn get(i: usize) -> f32 {
    init();
    f32::from_bits(VALS[i].load(Ordering::Relaxed))
}

pub fn on(i: usize) -> bool {
    get(i) > 0.5
}

/// Set slot `i`, kept to its range. Returns true when it changed.
pub fn set(i: usize, v: f32) -> bool {
    init();
    let Some(d) = DEFS.get(i) else {
        return false;
    };
    let v = v.clamp(d.lo, d.hi);
    VALS[i].swap(v.to_bits(), Ordering::Relaxed) != v.to_bits()
}

/// The values as the shaders read them.
pub fn uniform() -> [[f32; 4]; SLOTS / 4] {
    let mut u = [[0.0; 4]; SLOTS / 4];
    for i in 0..DEFS.len().min(SLOTS) {
        u[i / 4][i % 4] = get(i);
    }
    u
}

/// The values that differ from their defaults, as VOXEL_EXP would set them,
/// for the stats file.
pub fn summary() -> String {
    DEFS.iter().enumerate().filter(|(i, d)| get(*i) != d.default).map(|(i, d)| format!("{}={}", d.name, get(i))).collect::<Vec<_>>().join(",")
}

/// WGSL constants naming each slot.
pub fn wgsl() -> String {
    DEFS.iter().enumerate().map(|(i, d)| format!("const EXP_{}: u32 = {i}u;", d.name.to_ascii_uppercase())).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_the_uniform() {
        assert!(DEFS.len() <= SLOTS);
        for d in DEFS {
            assert!(d.lo <= d.default && d.default <= d.hi, "{}", d.name);
        }
    }
}
