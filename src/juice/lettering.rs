//! How the announcements' words are drawn: a face for each game, with a
//! gradient, an outline and a thick shadow, and letters that come in, idle
//! and go one by one. A style is a library entry under `library/lettering/`,
//! and a recipe names the one its words wear (`SayDef::style`).
//!
//! With juice off none of this is used: needed lines are plain text.

use crate::render::font::Face;
use crate::render::hud::{Fancy, Hud, Letter, Type};
use serde::Deserialize;
use std::f32::consts::TAU;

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
    #[serde(default = "Lettering::width")]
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

/// The widest outline the font atlas has room for, as a share of the size.
const WIDEST: f32 = 0.1;
/// Seconds a letter takes to arrive, the gap between one and the next, and
/// the longest the gaps may add up to, so a long line is not slow to read.
const IN_S: f32 = 0.2;
const GAP_S: f32 = 0.025;
const GAPS_S: f32 = 0.3;
/// The shadow is drawn as this many copies, darkest furthest back.
const STEPS: usize = 4;

fn linear(c: [u8; 3]) -> [f32; 3] {
    let [r, g, b, _] = crate::render::font::hex((c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32, 1.0);
    [r, g, b]
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// A bright colour `h` of the way round the rainbow.
fn hue(h: f32) -> [f32; 3] {
    std::array::from_fn(|i| {
        let k = (h + i as f32 / 3.0).rem_euclid(1.0);
        ((k * TAU).cos() * 0.5 + 0.5).powf(1.4)
    })
}

/// Past its end and back: 0 to 1, over by about a tenth on the way.
fn overshoot(u: f32) -> f32 {
    let v = u - 1.0;
    1.0 + 2.7 * v * v * v + 1.7 * v * v
}

/// A number from 0 to 1 for letter `i`.
fn chance(i: usize, k: u32) -> f32 {
    (crate::world::noise::hash32((i as u32).wrapping_mul(97).wrapping_add(k)) >> 8) as f32 / (1u32 << 24) as f32
}

/// When a line is being drawn: seconds since it went up, seconds until it is
/// gone, how long it takes to go, and how lively its letters may be, 0 to 1.
#[derive(Clone, Copy)]
pub struct When {
    pub age: f32,
    pub left: f32,
    pub out_s: f32,
    pub motion: f32,
}

impl When {
    /// Words that are not coming or going.
    pub const STILL: When = When { age: 100.0, left: 100.0, out_s: 1.0, motion: 0.0 };
}

impl Lettering {
    fn width() -> f32 {
        0.07
    }

    /// The type for words of `size` in the HUD's text units: the same height
    /// of capital whatever the face.
    fn set(&self, size: f32) -> Type {
        let cap = Type::new(Face::Caps, 8.2 * size, 0.0).cap();
        let t = Type::new(self.face, 1.0, 0.0);
        Type::new(self.face, cap * self.scale / t.cap().max(0.1), 0.03)
    }

    pub fn measure(&self, size: f32, text: &str) -> f32 {
        Hud::measure(self.set(size), text)
    }

    /// How far its capitals reach above their feet, outline included, and
    /// how far the outline and shadow reach below them, in pixels.
    pub fn reach(&self, size: f32) -> (f32, f32) {
        let t = self.set(size);
        let width = self.width.clamp(0.0, WIDEST) * t.size;
        (t.cap() + width, width + self.depth[1].max(0.0) * t.size)
    }

    /// `text` with its left at `x` and its capitals' feet at `baseline`, in
    /// `ink` where there is one, faded by `alpha`.
    #[allow(clippy::too_many_arguments)] // a line of text is where, how big and what
    pub fn draw(&self, hud: &mut Hud, x: f32, baseline: f32, size: f32, ink: Option<[f32; 3]>, alpha: f32, when: When, text: &str) {
        let t = self.set(size);
        let (top, bottom) = match ink {
            // Colours are given as the HUD takes them, which draws them
            // pale: deepened here, with the top lit.
            Some(c) => {
                let deep = c.map(|v| v.max(0.0).powf(1.8));
                (mix(deep, [1.0; 3], 0.5), deep)
            }
            None => (linear(self.fill[0]), linear(self.fill[1])),
        };
        let n = text.chars().count().max(1);
        let pose = |i: usize| self.pose(i, n, t.size, when);
        let fancy = |grow: f32| Fancy { t, slant: self.slant, grow };
        let width = self.width.clamp(0.0, WIDEST) * t.size;
        let outline = linear(self.outline);
        let solid = |c: [f32; 3], a: f32| ([c[0], c[1], c[2], a], [c[0], c[1], c[2], a]);

        // Furthest back first: the shadow's copies, the outlines, then the
        // letters, so no letter's outline lies over the one before it.
        let reach = [self.depth[0] * t.size, self.depth[1] * t.size];
        if reach != [0.0; 2] {
            let shadow = linear(self.shadow);
            for k in (1..=STEPS).rev() {
                let u = k as f32 / STEPS as f32;
                let c = mix(shadow, [0.0; 3], 0.45 * u);
                hud.fancy(fancy(width), x, baseline, text, |i| {
                    let p = pose(i);
                    let (a, b) = solid(c, alpha * p.alpha);
                    Letter { dx: p.dx + reach[0] * u, dy: p.dy + reach[1] * u, top: a, bottom: b, ..p }
                });
            }
        }
        if width > 0.0 {
            hud.fancy(fancy(width), x, baseline, text, |i| {
                let p = pose(i);
                let (a, b) = solid(outline, alpha * p.alpha);
                Letter { top: a, bottom: b, ..p }
            });
        }
        hud.fancy(fancy(0.0), x, baseline, text, |i| {
            let p = pose(i);
            let (mut hi, mut lo) = (top, bottom);
            if self.rainbow {
                lo = hue(i as f32 * 0.07 - when.age.min(99.0) * 0.35);
                hi = mix(lo, [1.0; 3], 0.55);
            }
            if self.shine_s > 0.0 && when.motion > 0.0 {
                // Across the line in under half its time, then a rest.
                let band = (when.age / self.shine_s).fract() * 2.6 * 1.3 - 0.15;
                let off = (i as f32 + 0.5) / n as f32 - band;
                let lit = (-off * off * 90.0).exp() * 0.85 * when.motion;
                hi = mix(hi, [1.0; 3], lit);
                lo = mix(lo, [1.0; 3], lit);
            }
            let a = alpha * p.alpha;
            Letter { top: [hi[0], hi[1], hi[2], a], bottom: [lo[0], lo[1], lo[2], a], ..p }
        });
    }

    /// Letter `i` of `n`, `em` pixels to the em: where it is, how large and
    /// how turned. `motion` 0 leaves it in its place.
    fn pose(&self, i: usize, n: usize, em: f32, when: When) -> Letter {
        let m = when.motion;
        let gap = GAP_S.min(GAPS_S / n as f32);
        // Out of order for the creeping ones.
        let turn = if self.enter == Enter::Creep { chance(i, 1) * n as f32 } else { i as f32 };
        let u = ((when.age - turn * gap) / IN_S).clamp(0.0, 1.0);
        let gone = (1.0 - when.left / when.out_s.max(1e-3)).clamp(0.0, 1.0);
        let gone = gone * gone;
        let mut p = Letter { alpha: (u * 2.5).min(1.0) * (1.0 - gone), ..Letter::default() };
        let away = (1.0 - overshoot(u)) * m;
        match self.enter {
            Enter::Slam => {
                p.scale = 1.0 + 1.3 * away + 0.35 * gone * m;
                p.angle = 0.12 * away * if i.is_multiple_of(2) { 1.0 } else { -1.0 };
            }
            Enter::Sweep => {
                p.dx = (-5.0 * away + 7.0 * gone * m) * em;
                p.angle = 0.2 * away;
            }
            Enter::Bounce => {
                p.dy = (-1.6 * away - 0.8 * gone * m) * em;
                p.scale = 1.0 - 0.3 * away;
                p.angle = (chance(i, 2) - 0.5) * 0.9 * away;
            }
            Enter::Creep => {
                p.dy = (0.35 * (1.0 - u) + 0.7 * gone * (0.5 + chance(i, 3))) * m * em;
                p.angle = ((chance(i, 4) - 0.5) * 0.16 + (chance(i, 5) - 0.5) * 0.8 * (1.0 - u)) * m;
                p.scale = 1.0 + (chance(i, 6) - 0.5) * 0.16 * m;
            }
            Enter::Rise => {
                p.dy = (0.5 * (1.0 - u) - 0.3 * gone) * m * em;
            }
        }
        let t = when.age;
        match self.idle {
            Idle::Still => {}
            Idle::Wave => p.dy += (t * 6.0 - i as f32 * 0.55).sin() * 0.07 * em * m,
            Idle::Pulse => p.scale *= 1.0 + 0.05 * (t * 7.0).sin() * m,
            Idle::Shake => {
                let ph = chance(i, 7) * TAU;
                p.dx += (t * 31.0 + ph).sin() * 0.018 * em * m;
                p.dy += (t * 37.0 + ph * 1.7).sin() * 0.022 * em * m;
            }
        }
        p.scale = p.scale.max(0.05);
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(enter: Enter, idle: Idle) -> Lettering {
        Lettering {
            face: Face::Race,
            fill: [[255, 240, 90], [255, 90, 20]],
            outline: [20, 10, 50],
            width: 0.07,
            shadow: [220, 30, 110],
            depth: [0.05, 0.08],
            slant: 0.1,
            scale: 1.0,
            enter,
            idle,
            shine_s: 1.5,
            rainbow: false,
        }
    }

    const ALL: [Enter; 5] = [Enter::Slam, Enter::Sweep, Enter::Bounce, Enter::Creep, Enter::Rise];

    /// However they come in, the letters are up, in place and solid within
    /// half a second, even in a long line, and none is left at the end.
    #[test]
    fn letters_arrive_quickly_and_all_leave() {
        for enter in ALL {
            let l = style(enter, Idle::Still);
            for n in [2, 30] {
                for i in 0..n {
                    let at = |age, left| l.pose(i, n, 40.0, When { age, left, out_s: 0.3, motion: 1.0 });
                    let p = at(0.55, 2.0);
                    assert!(p.alpha > 0.99 && p.dx.abs() < 1.0 && p.dy.abs() < 1.0 && (p.scale - 1.0).abs() < 0.1, "{enter:?} letter {i} of {n}: {p:?}");
                    assert!(at(3.0, 0.0).alpha < 0.01, "{enter:?} left letter {i} up");
                }
            }
        }
    }

    /// With no motion a line only fades in and out.
    #[test]
    fn no_motion_is_no_motion() {
        for enter in ALL {
            for idle in [Idle::Wave, Idle::Pulse, Idle::Shake] {
                let l = style(enter, idle);
                for age in [0.05, 0.2, 1.3] {
                    let p = l.pose(1, 5, 40.0, When { age, left: 0.1, out_s: 0.3, motion: 0.0 });
                    assert_eq!((p.dx, p.dy, p.scale, p.angle), (0.0, 0.0, 1.0, 0.0), "{enter:?} {idle:?}");
                }
            }
        }
    }

    /// Every face stands as tall, so a style can be swapped for another.
    #[test]
    fn faces_stand_as_tall_as_each_other() {
        let caps: Vec<f32> = [Face::Caps, Face::Race, Face::Arena, Face::Horror]
            .map(|face| Lettering { face, ..style(Enter::Slam, Idle::Still) }.set(3.0).cap())
            .to_vec();
        assert!(caps.iter().all(|c| (c - caps[0]).abs() < 0.01), "{caps:?}");
    }
}
