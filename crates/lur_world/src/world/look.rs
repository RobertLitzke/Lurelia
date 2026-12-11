//! The visual styles, and the sky and light each has. Library looks
//! (`library/looks/`) are read into these, and the renderer draws with them.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// The visual style: textures, palette, lighting and grade change together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Softly detailed textures (render/texsets.rs) and a clear, neutral
    /// daylight. The fallback style.
    Classic,
    /// Near-flat colour, broad colour fields across the land, soft shadows, a
    /// warm fog ramp and a split-tone grade. The default on
    /// load since 2026-11-08; saves from before then call it "calm".
    #[default]
    #[serde(alias = "calm")]
    Saturated,
}

impl Style {
    /// Every style, in the order the renderer keeps them.
    pub const ALL: [Style; 2] = [Style::Classic, Style::Saturated];

    pub fn next(self) -> Self {
        match self {
            Style::Classic => Style::Saturated,
            Style::Saturated => Style::Classic,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Style::Classic => "classic",
            Style::Saturated => "saturated",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "classic" => Some(Style::Classic),
            "saturated" | "calm" => Some(Style::Saturated),
            _ => None,
        }
    }
}

/// Sky, ground bounce, sun colour and fog for one style. The game loads them
/// from library/looks (set_look); `builtin` is the fallback.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub ground: [f32; 3],
    /// Sky fill for shadowed and indirect light; kept apart from the sky colours
    /// so the sky can be tuned without changing the ground.
    pub ambient: [f32; 3],
    pub sun_tint: Vec3,
    pub sun_gain: f32,
    pub fog_density: f32,
}

impl Look {
    /// `t` of the way from this look to `o` (0 is this one), each colour
    /// and number straight across: a seam between two atlas tiles.
    pub fn lerp(&self, o: &Look, t: f32) -> Look {
        let mix3 = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
        Look {
            zenith: mix3(self.zenith, o.zenith),
            horizon: mix3(self.horizon, o.horizon),
            ground: mix3(self.ground, o.ground),
            ambient: mix3(self.ambient, o.ambient),
            sun_tint: self.sun_tint.lerp(o.sun_tint, t),
            sun_gain: self.sun_gain + (o.sun_gain - self.sun_gain) * t,
            fog_density: self.fog_density + (o.fog_density - self.fog_density) * t,
        }
    }
}

pub fn look(style: Style) -> Look {
    match style {
        Style::Classic => Look {
            zenith: [0.18, 0.37, 0.71],
            horizon: [0.66, 0.74, 0.84],
            ground: [0.23, 0.20, 0.15],
            ambient: [0.42, 0.555, 0.775],
            sun_tint: Vec3::ONE,
            sun_gain: 1.0,
            fog_density: 1.0 / 950.0,
        },
        Style::Saturated => Look {
            zenith: [0.13, 0.38, 0.78],
            horizon: [0.66, 0.78, 0.88],
            ground: [0.30, 0.22, 0.12],
            // A deep, slightly teal fill, not lifted blue-grey.
            ambient: [0.47, 0.61, 0.62],
            sun_tint: Vec3::new(1.0, 0.88, 0.66),
            sun_gain: 1.08,
            // A little more distance haze than first tuned.
            fog_density: 1.0 / 1050.0,
        },
    }
}

/// The look a style falls back on when no look file is read (the LOOK page
/// and the tests start from these).
#[allow(dead_code)] // the LOOK page tests start from these
pub fn builtin_look(style: Style) -> Look {
    look(style)
}
