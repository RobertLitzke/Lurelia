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

// For the next on/off experiment: no entry uses one today.
#[allow(dead_code)]
const fn switch(name: &'static str, label: &'static str, help: &'static str) -> Def {
    Def { name, label, default: 0.0, lo: 0.0, hi: 1.0, step: 1.0, help, remesh: false }
}

#[allow(dead_code)]
const fn mesh_switch(name: &'static str, label: &'static str, help: &'static str) -> Def {
    Def { name, label, default: 0.0, lo: 0.0, hi: 1.0, step: 1.0, help, remesh: true }
}

pub const FAR_COVER_MATCH: usize = 0;
pub const FILL_REACH: usize = 1;
pub const COVER_BLEND: usize = 2;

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
