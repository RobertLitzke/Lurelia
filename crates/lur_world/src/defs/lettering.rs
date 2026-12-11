//! How announcements' words look, as `library/lettering/` gives them.
//! juice/lettering.rs draws them.

use lur_scene::font::Face;
use serde::Deserialize;

/// How the letters arrive. They leave the way they came.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Enter {
    /// Stamped down from large, one after another.
    #[default]
    Slam,
    /// In fast from the left, leaning, and out to the right.
    Sweep,
    /// Dropped from above, bouncing as they land.
    Bounce,
    /// One by one out of order, crooked; they sink away.
    Creep,
    /// Up gently together.
    Rise,
}

/// What the letters do while they are up.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Idle {
    #[default]
    Still,
    /// A wave running along them.
    Wave,
    /// All of them swelling and settling together.
    Pulse,
    /// Each trembling on its own.
    Shake,
}

fn one() -> f32 {
    1.0
}

#[derive(Deserialize, Debug, Clone)]
pub struct StyleDef {
    pub name: String,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    #[serde(default)]
    #[allow(dead_code)] // for an author reading the library
    pub notes: String,
    #[serde(flatten)]
    pub look: Lettering,
}

/// A style. Colours are sRGB, 0 to 255; lengths are shares of the letters'
/// own size.
#[derive(Deserialize, Debug, Clone, Copy)]
pub struct Lettering {
    pub face: Face,
    /// Its colour at the top and at the bottom. A rival's or a side's colour
    /// is used instead where the director gives one.
    pub fill: [[u8; 3]; 2],
    pub outline: [u8; 3],
    #[serde(default = "width")]
    pub width: f32,
    /// The thick shadow's colour, and how far it reaches right and down.
    pub shadow: [u8; 3],
    #[serde(default)]
    pub depth: [f32; 2],
    /// How far the letters lean right for their height.
    #[serde(default)]
    pub slant: f32,
    /// Its size against the recipe's.
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default)]
    pub enter: Enter,
    #[serde(default)]
    pub idle: Idle,
    /// A bright band runs across every this many seconds; 0 for none.
    #[serde(default)]
    pub shine_s: f32,
    /// The letters run through the colours of the rainbow.
    #[serde(default)]
    pub rainbow: bool,
}

fn width() -> f32 {
    0.07
}
