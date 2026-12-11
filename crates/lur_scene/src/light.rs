//! What a scene is lit by. A game works these out from whatever it has, such
//! as its own clock, weather and seasons.

use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Sun {
    /// Toward the sun.
    pub dir: Vec3,
    pub color: Vec3,
    pub intensity: f32,
}

/// The sky, the light it fills shadows with, and the fog. Colours are linear.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub zenith: Vec3,
    pub horizon: Vec3,
    /// Light from above and from below that reaches every surface.
    pub ambient: Vec3,
    pub ground: Vec3,
    /// Fog per metre from the camera's focus. 0 for none.
    pub fog: f32,
    /// With haze, the fog is aerial perspective instead: measured from the
    /// camera through air that thins away over this many metres above
    /// height 0, the colour of the sky behind it and golden toward the sun.
    /// A view down onto the land stays clear and the distance fades. 0 for
    /// plain fog.
    pub haze: f32,
    /// How much of the sky is cloud, 0 to 1. Their shadows cross the ground.
    pub clouds: f32,
    /// A multiply on the finished picture, before tone mapping.
    pub exposure: f32,
    /// How much the bright parts of the picture glow into what is round
    /// them. 0 for none.
    pub bloom: f32,
    /// How much of the painterly finish the tone map gives: more contrast
    /// and colour, cool shadows, warm lights, dark corners. 0 for none.
    pub grade: f32,
}

impl Default for Sun {
    fn default() -> Self {
        Self { dir: Vec3::new(0.5, 0.75, 0.3).normalize(), color: Vec3::new(1.0, 0.93, 0.82), intensity: 3.0 }
    }
}

impl Default for Air {
    fn default() -> Self {
        Self {
            zenith: Vec3::new(0.16, 0.34, 0.7),
            horizon: Vec3::new(0.62, 0.76, 0.9),
            ambient: Vec3::new(0.42, 0.5, 0.62),
            ground: Vec3::new(0.2, 0.18, 0.14),
            fog: 0.0,
            haze: 0.0,
            clouds: 0.0,
            exposure: 1.0,
            bloom: 0.0,
            grade: 0.0,
        }
    }
}
