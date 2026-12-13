//! Serde defaults shared by many entries and events: `#[serde(default =
//! "crate::defaults::one")]`. A default that only one type uses stays beside
//! that type, named for what it means.

pub fn one() -> f32 {
    1.0
}

pub fn one_u() -> u32 {
    1
}

pub fn half() -> f32 {
    0.5
}

pub fn two() -> f32 {
    2.0
}

pub fn four() -> f32 {
    4.0
}

pub fn yes() -> bool {
    true
}

/// How far a path's line wanders sideways between its points, metres
/// (`chronicle::geom::densify`), for the events that cut along one.
pub fn meander() -> f32 {
    6.0
}
