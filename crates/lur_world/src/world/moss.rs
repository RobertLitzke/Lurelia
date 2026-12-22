//! Moss: one rule for how much grows at a place and where on a host it
//! takes.
//!
//! Every host reads it: old stone on placed structures (gen/structures.rs),
//! ruin faces (overgrow.rs), a tower's walls (gen/column.rs), crust plants on
//! trunks and rock (flora.rs `place_crusts`), and the moss painted over a
//! material's faces (scene.wgsl `moss_over`, through `uniform`).
//!
//! How much: `amount`, the ruin climate's moss there (world/ruin.rs), which
//! folds in the biome's or habitat's `ruin` block or the climate wet and
//! warmth, and the world's `moss` key. A share written in data takes it
//! through `scale`.
//!
//! Where: `lean`, added to the host's own noise: shade by facing, an
//! overhang above, nearness to the host's foot. Moss lies where the noise
//! plus the lean passes 1 - share (`takes`).

use super::fields::World;
use glam::Vec2;

/// How far the shade by facing moves moss round a host when
/// `LUR_MOSS_ASPECT` is unset: half this either way between the sunniest
/// and the shadiest face.
pub const ASPECT: f32 = 0.3;

/// The shade-by-facing strength: `LUR_MOSS_ASPECT` if set (0 turns it
/// off), else `ASPECT`.
pub fn aspect() -> f32 {
    lur_base::knob::LUR_MOSS_ASPECT.or(ASPECT)
}

/// How much moss the place at world point (x, z) grows, about 1 in an
/// ordinary temperate place: the ruin climate's `moss` there.
pub fn amount(w: &World, x: f32, z: f32) -> f32 {
    super::ruin::ruin_climate(w, x, z).moss
}

/// What a share written in data (a tower's `moss_share`, a crust's
/// `density`, a material's painted `share`) is multiplied by where the place
/// grows `amount`: 1 at 1, moving half as far as the amount does, so the
/// data keeps its meaning and the climate still tells.
pub fn scale(amount: f32) -> f32 {
    (0.5 + 0.5 * amount).clamp(0.0, 2.0)
}

/// How much more readily moss takes on a face looking along `dir` (x, z)
/// than on the world's average face: up to half of `aspect()` on the
/// shadiest side, as much less on the sunniest, 0 for no direction.
pub fn facing(w: &World, dir: Vec2) -> f32 {
    let k = aspect();
    if k == 0.0 || dir.length_squared() < 1e-6 {
        return 0.0;
    }
    k * (super::site::sun_by_facing(w).shade(dir) - 0.5)
}

/// How shaded a face looking along `dir` is over the year, 0 (the sunniest
/// facing) to 1 (the shadiest), whatever `aspect()` is: for crusts, which
/// always kept to the shade.
pub fn shade(w: &World, dir: Vec2) -> f32 {
    super::site::sun_by_facing(w).shade(dir)
}

/// Where on a host a voxel or a patch sits, for `lean`.
#[derive(Clone, Copy, Default)]
pub struct Spot {
    /// The way its open side looks (x, z); zero for none or straight up.
    pub open: Vec2,
    /// An overhang above it.
    pub under: bool,
    /// How near the host's foot, 0 (its top) to 1 (its foot).
    pub low: f32,
}

/// The lean toward moss at `s`, in the units of a 0..1 noise: shade by
/// facing, +0.2 under an overhang, and from -0.175 at the top to +0.175 at
/// the foot. The facing and the height add nothing on average, so a host's
/// share stays about the share of it covered.
pub fn lean(w: &World, s: Spot) -> f32 {
    facing(w, s.open) + if s.under { 0.2 } else { 0.0 } + 0.35 * (s.low.clamp(0.0, 1.0) - 0.5)
}

/// Whether a voxel or patch with noise `n` (0 to 1) is moss, on a host
/// whose share is `share`, leaning `lean` toward it.
pub fn takes(n: f32, share: f32, lean: f32) -> bool {
    share > 0.0 && n + lean > 1.0 - share
}

/// `scale` for the moss painted over a material: the same from half an
/// ordinary place's moss up, running out to nothing in a world with none, so
/// a bark shared with a desert is bare there.
pub fn painted(amount: f32) -> f32 {
    scale(amount) * (amount * 2.0).clamp(0.0, 1.0)
}

/// The painted moss's uniform (scene.wgsl `g.moss`): xy the shadiest
/// facing (x, z), z `aspect()`, w `painted` of the world's own moss.
pub fn uniform(w: &World) -> [f32; 4] {
    let a = crate::sunpath::facing_angle(super::site::sun_by_facing(w).shadiest());
    [a.cos(), a.sin(), aspect(), painted(w.def.moss)]
}
