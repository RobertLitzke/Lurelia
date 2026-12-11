//! What library and world files can say, as plain data: no drawing, no
//! physics and no game rules. `Library` and `World` hold these, so they are
//! in the world layer, and the code that acts on each one is in a layer above
//! (each file says where). The old paths still work, so a rig can be
//! named `anim::RigDef` or `defs::rig::RigDef`.

pub mod fx;
pub mod group;
pub mod kart;
pub mod land;
pub mod lettering;
pub mod recipe;
pub mod rig;

/// sRGB bytes (and optional emissive strength) to the palette's linear form.
/// A fifth value under 1 is the colour's opacity (a glasswing's clear
/// panels): it is kept in the fourth slot as `CLEAR - opacity`, so such a
/// colour cannot also glow (see `clear_of`).
pub fn linear_colour(c: &[f32]) -> [f32; 4] {
    let f = |v: f32| (v / 255.0).clamp(0.0, 1.0).powf(2.2);
    let w = match c.get(4) {
        Some(&a) if a < 1.0 => CLEAR - a.clamp(0.0, 1.0),
        _ => c.get(3).copied().unwrap_or(0.0),
    };
    [f(c[0]), f(c.get(1).copied().unwrap_or(0.0)), f(c.get(2).copied().unwrap_or(0.0)), w]
}

/// A palette entry's fourth value at or under this marks a see-through
/// colour; what is under it is the opacity (scene.wgsl `fs_entity_fade`).
pub const CLEAR: f32 = -100.0;

/// The opacity of a palette entry, if it is see-through.
pub fn clear_of(p: [f32; 4]) -> Option<f32> {
    (p[3] <= CLEAR + 0.5).then(|| (CLEAR - p[3]).clamp(0.0, 1.0))
}
