//! How a species groups up. creatures/flock.rs moves the group.

use serde::Deserialize;

/// How a species groups up, from its library behaviour.
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct Group {
    /// Smallest and largest group spawned.
    #[serde(default = "one_one")]
    pub size: [u32; 2],
    /// Distance kept between neighbours, metres.
    #[serde(default = "spacing")]
    pub spacing: f32,
    /// How far a member sees its neighbours, metres.
    #[serde(default = "range")]
    pub range: f32,
    #[serde(default = "unit_w")]
    pub separation: f32,
    #[serde(default = "unit_w")]
    pub alignment: f32,
    #[serde(default = "unit_w")]
    pub cohesion: f32,
}

fn one_one() -> [u32; 2] {
    [1, 1]
}
fn spacing() -> f32 {
    1.5
}
fn range() -> f32 {
    8.0
}
fn unit_w() -> f32 {
    1.0
}

impl Default for Group {
    fn default() -> Self {
        Group {
            size: one_one(),
            spacing: spacing(),
            range: range(),
            separation: 1.0,
            alignment: 1.0,
            cohesion: 1.0,
        }
    }
}
