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

/// The compass facings `SunByFacing` counts, in order: north, north-east,
/// east, and on round to north-west. North is -z (the noon sun of a northern
/// world stands over +z), east +x (where it rises).
pub const COMPASS: usize = 8;
/// `SunByFacing`'s rows: the eight compass facings of an upright face, then
/// open ground facing the sky.
pub const FACINGS: usize = COMPASS + 1;
/// The row for ground facing straight up.
pub const UP: usize = COMPASS;

/// The angle (radians, from +x toward +z) an upright face at compass facing
/// `i` looks along. North is exactly -pi/2, as moss's old fixed side was.
pub fn facing_angle(i: usize) -> f32 {
    -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::FRAC_PI_4
}

/// The way an upright face at compass facing `i` looks, in (x, z).
pub fn facing_dir(i: usize) -> glam::Vec2 {
    glam::Vec2::from_angle(facing_angle(i))
}

/// The seasons `SunByFacing` keeps, in the calendar's order.
pub const SEASONS: usize = 4;
/// The declination of each, as the season's phase has it at its height
/// (lur_world season.rs `Season::phase`): the game's sun swings 14 degrees
/// either side of the equinox.
pub const SEASON_DECLINATION: [f32; SEASONS] = [4.0, 14.0, -4.0, -14.0];

/// How much direct sun each facing gets in a day, for each season: the one
/// fact moss, crusts, frost and lingering snow read for which side of a thing
/// is the shaded one (notes/INTERACTIONS_PLAN.md phase 2). Each number is
/// hours of sun weighted by how squarely it strikes: an hour of sun straight
/// onto the face counts 1, an hour at 60 degrees off counts a half. The
/// land's own shade (a ridge to the south) is not in it: that is per place
/// (site.rs `land_shade`, render/horizon.rs), and this is per world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunByFacing {
    pub seasons: [[f32; FACINGS]; SEASONS],
}

impl SunByFacing {
    /// Worked out for a world's sun path at its latitude; the path's own
    /// declination is ignored, since every season is kept.
    pub fn of(path: &SunPath) -> SunByFacing {
        let mut seasons = [[0.0; FACINGS]; SEASONS];
        const STEP: f32 = 0.25;
        for (s, row) in seasons.iter_mut().enumerate() {
            let p = SunPath { declination: SEASON_DECLINATION[s], ..*path };
            let normals: [Vec3; FACINGS] = std::array::from_fn(|i| if i == UP { Vec3::Y } else { let d = facing_dir(i); Vec3::new(d.x, 0.0, d.y) });
            let mut hour = STEP * 0.5;
            while hour < 24.0 {
                let d = p.dir(hour);
                if d.y > 0.0 {
                    for (v, n) in row.iter_mut().zip(&normals) {
                        *v += n.dot(d).max(0.0) * STEP;
                    }
                }
                hour += STEP;
            }
        }
        SunByFacing { seasons }
    }

    /// The year's mean for each facing.
    pub fn year(&self) -> [f32; FACINGS] {
        std::array::from_fn(|i| self.seasons.iter().map(|r| r[i]).sum::<f32>() / SEASONS as f32)
    }

    /// The compass facing with the least sun over the year: north in every
    /// northern world, south in a southern one. Ties go to the first, so a
    /// world on the equator keeps north.
    pub fn shadiest(&self) -> usize {
        let y = self.year();
        (0..COMPASS).fold(0, |best, i| if y[i] < y[best] - 1e-4 { i } else { best })
    }

    /// How shaded an upright face looking along `dir` (x, z) is over the
    /// year, 0 (the sunniest facing) to 1 (the shadiest), between the two
    /// facings either side of it. 0.5 for a zero `dir`.
    pub fn shade(&self, dir: glam::Vec2) -> f32 {
        if dir.length_squared() < 1e-8 {
            return 0.5;
        }
        let y = self.year();
        let (lo, hi) = y[..COMPASS].iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        if hi - lo < 1e-4 {
            return 0.5;
        }
        let a = (dir.y.atan2(dir.x) - facing_angle(0)).rem_euclid(std::f32::consts::TAU) / std::f32::consts::FRAC_PI_4;
        let i = a.floor() as usize % COMPASS;
        let t = a - a.floor();
        let sun = y[i] + (y[(i + 1) % COMPASS] - y[i]) * t;
        (hi - sun) / (hi - lo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn north_is_shadiest_in_the_north_and_south_in_the_south() {
        let north = SunByFacing::of(&SunPath { latitude: 42.0, ..SunPath::DEFAULT });
        assert_eq!(north.shadiest(), 0);
        assert_eq!(facing_angle(north.shadiest()), -std::f32::consts::FRAC_PI_2);
        let south = SunByFacing::of(&SunPath { latitude: -35.0, ..SunPath::DEFAULT });
        assert_eq!(south.shadiest(), 4);
    }

    #[test]
    fn summer_sun_outlasts_winter_and_south_faces_get_most() {
        let s = SunByFacing::of(&SunPath { latitude: 50.0, ..SunPath::DEFAULT });
        assert!(s.seasons[1][UP] > s.seasons[3][UP] * 1.5, "{:?}", s.seasons);
        let y = s.year();
        assert!(y[4] > y[2] && y[2] > y[0], "{y:?}");
        // East and west mirror each other.
        assert!((y[2] - y[6]).abs() < 0.05, "{y:?}");
        assert!((s.shade(facing_dir(0)) - 1.0).abs() < 1e-4);
        assert!(s.shade(facing_dir(4)) < 1e-4);
        let ne = s.shade(glam::Vec2::new(1.0, -1.0));
        assert!(ne > 0.4 && ne < 1.0, "{ne}");
    }
}
