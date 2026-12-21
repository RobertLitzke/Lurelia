//! What a gun throws out besides its rounds: a travelling tracer on every
//! few rounds of a fast gun, and its spent casings. Both are looks only and
//! are kept here as code constants by gun name, so no gun's file gains a key
//! (an older build reads `library/weapons/` live).
//!
//! The match calls `Combat::spent` after each round it fires, for the
//! player and for every bot alike, so a tracer and a casing are seen by
//! everybody. Nothing here touches a hit.

use glam::Vec3;

/// Guns whose primary fire shows a tracer travelling down the real shot
/// line, and on which round: the minigun's every fourth. The machine gun
/// (the realistic kit's heavy) would suit one too; it is not asked for.
pub const TRACERS: &[(&str, u32)] = &[("minigun", 4)];

/// Guns that throw casings, and the particle each throws (`library/fx/`):
/// brass from every gun that fires a cartridge, a red hull from the
/// shotgun. The arena's shell guns, beams and blasters throw none.
pub const BRASS: &[(&str, &str)] = &[
    ("minigun", "casing"),
    ("sidearm", "casing"),
    ("sniper_rifle", "casing"),
    ("pistol", "casing"),
    ("assault_rifle", "casing"),
    ("machine_gun", "casing"),
    ("bolt_rifle", "casing"),
    ("anti_materiel_rifle", "casing"),
    ("shotgun", "casing_shell"),
];

/// A tracer's look: how fast it travels, m/s, how long its bright core and
/// its fainter tail are, metres, their widths, and its colour.
pub const STREAK_SPEED: f32 = 280.0;
pub const STREAK_CORE_M: f32 = 3.0;
pub const STREAK_TAIL_M: f32 = 7.0;
pub const STREAK_W: [f32; 2] = [0.12, 0.05];
pub const STREAK_INK: [f32; 3] = [1.0, 0.55, 0.12];
/// Tracers in the air at once; past it the oldest goes.
pub const STREAKS: usize = 32;

/// Where a casing leaves the gun, against the muzzle: back toward the
/// breech along the aim, and out to the right; and how it is thrown.
const EJECT_BACK_M: f32 = 0.32;
const EJECT_RIGHT_M: f32 = 0.05;

/// One tracer in flight along a shot's line.
#[derive(Clone, Copy, Debug)]
pub struct Streak {
    pub a: Vec3,
    pub b: Vec3,
    /// Metres its head has gone from `a`.
    pub went: f32,
}

impl Streak {
    /// Whether it is still to be seen: its tail has not reached the end.
    pub fn live(&self) -> bool {
        self.went - STREAK_TAIL_M < (self.b - self.a).length()
    }

    /// Its core and tail as segments, each clipped to the line, from the
    /// head back.
    pub fn parts(&self) -> [(Vec3, Vec3); 2] {
        let v = self.b - self.a;
        let len = v.length().max(1e-3);
        let d = v / len;
        let at = |m: f32| self.a + d * m.clamp(0.0, len);
        [(at(self.went), at(self.went - STREAK_CORE_M)), (at(self.went - STREAK_CORE_M), at(self.went - STREAK_TAIL_M))]
    }
}

/// The tracer rule: round `n` (from 1) of a gun that shows one every
/// `every`.
pub fn tracer_due(gun: &str, n: u32) -> bool {
    TRACERS.iter().any(|&(g, every)| g == gun && every > 0 && n.is_multiple_of(every))
}

/// The casing a gun throws, if any.
pub fn casing_of(gun: &str) -> Option<&'static str> {
    BRASS.iter().find(|(g, _)| *g == gun).map(|(_, c)| *c)
}

/// Where a casing leaves a gun fired from `muzzle` along `aim`, and which
/// way it is thrown: up and out to the right, a little back.
pub fn eject(muzzle: Vec3, aim: Vec3) -> (Vec3, Vec3) {
    let aim = aim.normalize_or(Vec3::NEG_Z);
    let right = aim.cross(Vec3::Y).normalize_or(Vec3::X);
    let at = muzzle - aim * EJECT_BACK_M + right * EJECT_RIGHT_M;
    (at, (right * 1.0 + Vec3::Y * 0.9 - aim * 0.25).normalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fourth_minigun_round_is_a_tracer_and_nothing_else_has_one() {
        let due: Vec<u32> = (1..=12).filter(|&n| tracer_due("minigun", n)).collect();
        assert_eq!(due, vec![4, 8, 12]);
        assert!(!(1..=12).any(|n| tracer_due("sidearm", n)));
        assert_eq!(casing_of("minigun"), Some("casing"));
        assert_eq!(casing_of("shotgun"), Some("casing_shell"));
        assert_eq!(casing_of("rocket_launcher"), None);
    }

    #[test]
    fn a_tracer_runs_the_line_and_goes() {
        let mut s = Streak { a: Vec3::ZERO, b: Vec3::new(0.0, 0.0, -40.0), went: 0.0 };
        let mut steps = 0;
        while s.live() {
            s.went += STREAK_SPEED / 60.0;
            steps += 1;
            for (p, q) in s.parts() {
                assert!(p.z <= 0.0 && p.z >= -40.0 && q.z <= 0.0 && q.z >= -40.0, "off the shot's line");
            }
        }
        // 47 m at 280 m/s: under a fifth of a second.
        assert!((8..=12).contains(&steps), "{steps}");
        let (at, dir) = eject(Vec3::ZERO, Vec3::NEG_Z);
        assert!(at.z > 0.0 && dir.x > 0.3 && dir.y > 0.3, "{at} {dir}");
    }
}
