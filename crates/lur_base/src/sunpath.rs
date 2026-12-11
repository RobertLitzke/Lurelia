//! Where the sun is: its daily circle for a latitude and a time of year.

use glam::Vec3;

/// The sun's daily circle in this world's sky, and how its light is allowed
/// to fall. This is only the maths: the path in force is kept by the clock
/// (world/clock.rs), which a world sets when it loads and the season moves.
///
/// The default latitude, 42, puts the summer sun 62 degrees up at noon, the
/// height the game was tuned under; winter's sun stands 28 degrees lower.
/// However high the sun is, the clock (world/clock.rs) runs on the
/// `REFERENCE` day and maps it through `solar`, so a short winter day and a
/// long summer one take the same real minutes of sunrise, day, sunset and
/// night: only the sun's height and the hour on the clock change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunPath {
    /// Degrees north. The celestial pole stands this high over the north.
    pub latitude: f32,
    /// The sun's declination, degrees: 0 at the equinox, +14 in summer and
    /// -14 in winter here (the real sky swings 23; the game keeps it gentler).
    pub declination: f32,
    /// Lighting and shadows never use a sun lower than this (degrees). The
    /// sky, the sun's disk and the colour of the light follow the true sun;
    /// only the direction the land is lit from is lifted, so a low winter sun
    /// lights the snow and casts shadows of a sensible length instead of
    /// raking the land and smearing every tree a hundred metres long.
    pub lift_deg: f32,
    /// How much wider than usual the shadow filter spreads (1 = as built).
    pub shadow_soft: f32,
    /// How far the hour's light is turned cold, 0 to 1 (`chill`): a pale sun,
    /// blue shade, a blue-pastel sky and no golden grade, for a world where a
    /// low sun means winter rather than a summer evening.
    pub cold: f32,
}

/// The longest and shortest half-days `solar` allows, in hours, so the
/// clock never stops at a pole (a world far enough north would otherwise
/// have no day at all in winter).
const HALF_DAY_RANGE: (f32, f32) = (1.0, 11.0);

impl SunPath {
    /// A summer sun at the default latitude.
    pub const DEFAULT: SunPath = SunPath {
        latitude: 42.0,
        declination: 14.0,
        lift_deg: 3.44,
        shadow_soft: 1.0,
        cold: 0.0,
    };
    /// The day the clock's rates were fitted to (world/clock.rs): the equinox
    /// at latitude 28, up at 6 due east, 62 degrees at noon, down at 18.
    pub const REFERENCE: SunPath = SunPath {
        latitude: 28.0,
        declination: 0.0,
        lift_deg: 3.44,
        shadow_soft: 1.0,
        cold: 0.0,
    };

    /// Direction toward the sun at `hour` on this path.
    pub fn dir(&self, hour: f32) -> Vec3 {
        let (sl, cl) = self.latitude.to_radians().sin_cos();
        let (sd, cd) = self.declination.to_radians().sin_cos();
        let (sh, ch) = ((hour - 12.0) / 12.0 * std::f32::consts::PI).sin_cos();
        // The highest point of the equator (south, up), the pole, and east.
        let south = Vec3::new(0.0, cl, sl);
        let pole = Vec3::new(0.0, sl, -cl);
        (cd * (ch * south - sh * Vec3::X) + sd * pole).normalize()
    }

    /// The axis the sun turns about through the day: the line to the
    /// celestial pole, square to every `dir` at no declination and at a fixed
    /// angle to it at any other. Shadow maps use it as their up direction.
    pub fn axis(&self) -> Vec3 {
        let (sl, cl) = self.latitude.to_radians().sin_cos();
        Vec3::new(0.0, -sl, cl)
    }

    /// The sun's height at noon, degrees.
    pub fn noon_deg(&self) -> f32 {
        90.0 - self.latitude + self.declination
    }

    /// The hour in the evening (or, with `evening` false, the morning) the
    /// sun stands `elev` degrees high, if it ever does.
    pub fn hour_at(&self, elev: f32, evening: bool) -> Option<f32> {
        let (sl, cl) = self.latitude.to_radians().sin_cos();
        let (sd, cd) = self.declination.to_radians().sin_cos();
        let c = (elev.to_radians().sin() - sl * sd) / (cl * cd);
        if !(-1.0..=1.0).contains(&c) {
            return None;
        }
        let h = c.acos() / std::f32::consts::PI * 12.0;
        Some(if evening { 12.0 + h } else { 12.0 - h })
    }

    /// Hours from noon to sunset (the sun's centre on the horizon), kept
    /// inside `HALF_DAY_RANGE`.
    pub fn half_day(&self) -> f32 {
        let (tl, td) = (self.latitude.to_radians().tan(), self.declination.to_radians().tan());
        let h = (-tl * td).clamp(-1.0, 1.0).acos() / std::f32::consts::PI * 12.0;
        h.clamp(HALF_DAY_RANGE.0, HALF_DAY_RANGE.1)
    }

    /// The hour on this path that plays the part `hour` plays on the
    /// reference day: sunrise maps to sunrise, noon to noon, sunset to
    /// sunset, and the night is stretched or squeezed between. The clock,
    /// the N key's presets and the launch screen's hours all go through it,
    /// so SUNSET is a sunset everywhere.
    pub fn solar(&self, hour: f32) -> f32 {
        let hd = self.half_day();
        let x = hour.rem_euclid(24.0) - 12.0;
        let d = x.abs();
        let m = if d <= 6.0 { d * hd / 6.0 } else { hd + (d - 6.0) * (12.0 - hd) / 6.0 };
        (12.0 + m * x.signum()).rem_euclid(24.0)
    }

    /// The inverse of `solar`: the reference hour that plays the part of
    /// `hour` here, and how many of this path's hours one reference hour is
    /// at that moment.
    pub fn unsolar(&self, hour: f32) -> (f32, f32) {
        let hd = self.half_day();
        let x = hour.rem_euclid(24.0) - 12.0;
        let d = x.abs();
        let (r, slope) = if d <= hd {
            (d * 6.0 / hd, hd / 6.0)
        } else {
            (6.0 + (d - hd) * 6.0 / (12.0 - hd), (12.0 - hd) / 6.0)
        };
        ((12.0 + r * x.signum()).rem_euclid(24.0), slope)
    }
}
