//! The long build: the other kind of piece there is out walking.
//!
//! It is what post-rock does. One progression goes round for the whole
//! piece, the tune goes at half speed over it, and the parts come in one on
//! top of another until it is as loud as it gets, stays there a few bars,
//! and drops away to the strings it began with. Bowed strings and glass
//! first, then a clean guitar, the tune on a bow, a bass, a guitar picked
//! fast on one note, slow drums, and at the top a wall of distorted guitar.
//! All of it goes into a hall seven seconds long that hands back a little
//! of what it hears an octave up.
//!
//! How far up it goes depends on `energy`: a walk only gets the edge of the
//! wall, a glide all of it.

use super::voices::*;
use super::{Score, State, ORDERS, PERIOD};
use crate::dsp::{Biquad, OnePole};
use crate::BLOCK;

/// Bars one runs, before its close.
pub const BARS: u32 = 56;

/// Four chords of two bars. A chord the mode has no fifth for gives way to
/// the one a third under it.
const TURNS: [[i32; 4]; 6] = [[0, 3, 5, 3], [0, 5, 3, 4], [5, 3, 0, 4], [0, 2, 3, 3], [3, 0, 5, 4], [0, 0, 3, 5]];

/// Strings under the bow, or a guitar played with one.
const BOW: Tone = Tone {
    attack: 1.3,
    release: 2.4,
    cut: 1150.0,
    bite: 0.0,
    round: 0.2,
    detune: 0.1,
    vibrato: 0.07,
    breath: 0.22,
    echo: 0.0,
    hall: 0.55,
};
/// The same with the tune.
const BOW_LEAD: Tone = Tone {
    attack: 0.45,
    release: 1.2,
    cut: 1900.0,
    vibrato: 0.16,
    breath: 0.3,
    echo: 0.2,
    hall: 0.6,
    ..BOW
};
/// What goes into the amplifier.
const WALL: Tone = Tone {
    attack: 0.02,
    release: 0.3,
    cut: 2400.0,
    bite: 0.5,
    round: 0.0,
    detune: 0.14,
    vibrato: 0.0,
    breath: 0.0,
    echo: 0.0,
    hall: 0.0,
};

impl Score {
    /// How far up the build it is, 0 to 1.
    pub(super) fn height(&self) -> f32 {
        if matches!(self.state, State::Close(_)) {
            return 0.08;
        }
        let t = (self.bar as f32 + self.step as f32 / 16.0) / self.span.max(1) as f32;
        let top = (0.74 + 0.5 * self.energy.v).min(1.0);
        match t {
            t if t < 0.7 => 0.08 + (top - 0.08) * (t / 0.7).powf(1.15),
            t if t < 0.86 => top,
            _ => 0.12,
        }
    }

    /// The chords for the whole piece.
    pub(super) fn turns(&mut self) {
        let row = TURNS[(self.rng.next() % TURNS.len() as u32) as usize];
        for (i, d) in row.into_iter().enumerate() {
            let d = [d, (d + 5) % 7, (d + 2) % 7].into_iter().find(|&d| self.sound(d)).unwrap_or(0);
            self.chords[i * 2] = d;
            self.chords[i * 2 + 1] = d;
        }
    }

    /// One sixteenth of it, once the chord is known.
    pub(super) fn swell_tick(&mut self) {
        let h = self.height();
        let s = self.step;
        let beat = self.step_secs();
        let bar = beat * 16.0;
        let closing = matches!(self.state, State::Close(_));
        if s == 0 && (self.bar % 2 == 0 || closing) {
            self.chords_on(BOW, 0.4 + 0.25 * h, bar * if closing { 0.95 } else { 1.85 }, h < 0.6);
        }
        if closing {
            if s == 0 && self.state == State::Close(1) {
                for k in 0..4u8 {
                    let p = self.pitch(self.rung(k, 60.0));
                    let n = self.note(p, 0.3, 0.2, 0.09 * k as f32);
                    self.strikes.play(&GLASS, n, self.sr);
                }
            }
            return;
        }
        self.slow_tune(h);
        if h > 0.16 && s % 2 == 0 {
            // A clean guitar, let ring.
            let k = ORDERS[self.theme.order[0]][(s / 2 % 8) as usize];
            let p = self.pitch(self.rung(k, 52.0));
            let late = self.loose(0.01);
            let n = self.note(p, 0.26 + 0.2 * h + if s % 8 == 0 { 0.1 } else { 0.0 }, -0.4, late);
            self.strings.play(n, 4.5, self.sr);
        }
        if h > 0.5 {
            // The other one, picking the tune's note as fast as it can, up
            // out of nothing.
            let p = self.pitch(self.sung + 7);
            let vel = 0.12 + 0.75 * (h - 0.5);
            for half in 0..2 {
                let hit = vel + self.rng.unit() * 0.06;
                let n = self.note(p, hit, 0.5, beat * 0.5 * half as f32);
                self.strings.play(n, 0.6, self.sr);
            }
        }
        let root = self.near(self.chord, 38.0);
        let low = self.pitch(root);
        if h > 0.66 {
            if s % 2 == 0 {
                let n = self.note(low, 0.55 + 0.15 * h, 0.0, 0.0);
                self.chorus.play(BASS, n, beat * 1.7, self.sr);
            }
        } else if h > 0.36 && s == 0 && self.bar % 2 == 0 {
            let n = self.note(low, 0.45, 0.0, 0.0);
            self.chorus.play(DRONE, n, bar * 1.9, self.sr);
        }
        self.slow_drums(h);
        if h > WALL_AT && s == 0 {
            // Root, fifth and octave: thirds turn to mud in an amplifier.
            for (k, d) in [root, root + 4, root + 7, root + 11].into_iter().enumerate() {
                let p = self.pitch(d);
                let n = self.note(p, 0.6, [-0.7, 0.7, -0.4, 0.5][k], 0.0);
                self.wall.play(WALL, n, bar * 0.97, self.sr);
            }
        }
    }

    /// The place's tune at half speed, so a figure is two bars long. Glass
    /// has it while it is quiet, then the bow, then both.
    fn slow_tune(&mut self, h: f32) {
        let within = self.bar % PERIOD;
        let at = within % 2 * 16 + self.step;
        if at == 0 {
            let mut d = self.on_chord(self.tune);
            while self.pitch(d) < 62 {
                d += 7;
            }
            while self.pitch(d) > 77 {
                d -= 7;
            }
            self.tune = d;
            self.sung = d;
        }
        let f = if within / 2 == 2 { self.theme.b } else { self.theme.a };
        let (d, long) = if within >= 6 {
            // It ends on one note, held.
            if at != 0 {
                return;
            }
            (self.tune, 28.0)
        } else {
            let Some(k) = f.at[..f.n].iter().position(|&a| a as u32 * 2 == at) else { return };
            let mut d = self.tune + f.up[k] as i32;
            if at % 16 == 0 {
                d = self.on_chord(d);
            }
            (d, if k + 1 < f.n { f.at[k + 1] as f32 * 2.0 } else { 32.0 } - at as f32)
        };
        self.sung = d;
        // The second time round is left to the guitar while it is quiet.
        let quiet = h < 0.32;
        if quiet && self.bar / PERIOD % 2 == 1 {
            return;
        }
        let p = self.pitch(d);
        if quiet || h > 0.6 {
            let n = self.note(p + 12, 0.34 + 0.2 * h, 0.3, 0.01);
            self.strikes.play(&GLASS, n, self.sr);
        }
        if !quiet {
            let n = self.note(p, 0.5 + 0.3 * h, 0.1, 0.0);
            self.chorus.play(BOW_LEAD, n, self.step_secs() * long * 0.95, self.sr);
        }
    }

    /// Half time: the snare once a bar.
    fn slow_drums(&mut self, h: f32) {
        if h < 0.54 {
            return;
        }
        let (s, sr) = (self.step, self.sr);
        let g = ((h - 0.54) / 0.3).clamp(0.3, 1.0);
        let roll = self.bar % PERIOD == PERIOD - 1 && s >= 8;
        if s == 0 || s == 10 || (h > 0.75 && s == 6) {
            self.drums.play(Hit::Kick, 0.85 * g, sr);
        }
        if s == 8 && !roll {
            self.drums.play(Hit::Snare, 0.75 * g, sr);
        }
        if roll {
            self.drums.play(Hit::Tom, (0.3 + 0.07 * (s - 8) as f32) * g, sr);
        }
        if s % 4 == 0 {
            self.drums.play(Hit::Cymbal, 0.12 * g, sr);
        }
        if s == 0 && self.bar % 4 == 0 && h > 0.64 {
            self.drums.play(Hit::Cymbal, 0.6 * g, sr);
        }
    }
}

/// How far up the wall comes in.
const WALL_AT: f32 = 0.7;

/// How loud the amplifier is `h` of the way up.
pub fn wall_level(h: f32) -> f32 {
    ((h - WALL_AT) / 0.28).clamp(0.0, 1.0)
}

/// An amplifier turned up, and its cabinet: everything clipped, then the
/// fizz and the boom taken off.
pub struct Amp {
    pre: [Biquad; 2],
    cab: [[Biquad; 2]; 2],
}

impl Amp {
    pub fn new(sr: f32) -> Amp {
        let mut a = Amp {
            pre: Default::default(),
            cab: Default::default(),
        };
        for c in 0..2 {
            a.pre[c].highpass(110.0, 0.7, sr);
            a.cab[c][0].lowpass(3400.0, 0.8, sr);
            a.cab[c][1].lowpass(4600.0, 0.7, sr);
        }
        a
    }

    #[inline]
    pub fn run(&mut self, c: usize, x: f32) -> f32 {
        let x = self.pre[c].run(x) * 7.0;
        // Lopsided, as a valve is, which puts the even harmonics in.
        let y = (x + 0.25).tanh() - 0.244_918_66;
        let y = self.cab[c][0].run(y);
        self.cab[c][1].run(y)
    }
}

/// Raises what it hears an octave: two heads reading a short loop at twice
/// the speed it is written, each faded out while it jumps back.
struct Octave {
    line: Vec<f32>,
    at: usize,
    gap: f32,
}

impl Octave {
    fn new(sr: f32) -> Octave {
        Octave {
            line: vec![0.0; (sr * 0.09) as usize],
            at: 0,
            gap: 0.0,
        }
    }

    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let n = self.line.len();
        self.line[self.at] = x;
        // The delay shrinks a sample a sample, which is double speed.
        self.gap -= 1.0;
        if self.gap < 0.0 {
            self.gap += n as f32;
        }
        let mut out = 0.0;
        for half in [0.0, 0.5] {
            let g = (self.gap + half * n as f32) % n as f32;
            let w = (std::f32::consts::PI * g / n as f32).sin();
            out += self.line[(self.at + n - g as usize) % n] * w * w;
        }
        self.at = (self.at + 1) % n;
        out
    }
}

const LINES: usize = 8;
/// Lengths of the hall's lines, seconds, with nothing in common.
const LONG: [f32; LINES] = [0.0531, 0.0617, 0.0713, 0.0797, 0.0893, 0.1013, 0.1129, 0.1277];
/// Seconds it takes to die away by 60 dB.
const TAIL: f32 = 7.0;

/// A hall much bigger than `dsp::Room`: eight lines through a Hadamard
/// matrix, two of them wandering so it does not ring on one note, and the
/// octave above fed back in.
pub struct Vast {
    lines: [Vec<f32>; LINES],
    len: [f32; LINES],
    keep: [f32; LINES],
    damp: [OnePole; LINES],
    smear: [Smear; 2],
    low: Biquad,
    up: Octave,
    sheen: OnePole,
    back: f32,
    at: usize,
    sway: f32,
    sr: f32,
}

impl Vast {
    pub fn new(sr: f32) -> Vast {
        let cap = (LONG[LINES - 1] * sr) as usize + 64;
        let mut v = Vast {
            lines: std::array::from_fn(|_| vec![0.0; cap]),
            len: LONG.map(|s| s * sr),
            keep: LONG.map(|s| 10f32.powf(-3.0 * s / TAIL)),
            damp: Default::default(),
            smear: [Smear::new(sr), Smear::new(sr * 1.7)],
            low: Biquad::default(),
            up: Octave::new(sr),
            sheen: OnePole::default(),
            back: 0.0,
            at: 0,
            sway: 0.0,
            sr,
        };
        for (k, d) in v.damp.iter_mut().enumerate() {
            d.set(5200.0 - 250.0 * k as f32, sr);
        }
        v.low.highpass(130.0, 0.7, sr);
        v.sheen.set(4200.0, sr);
        v
    }

    pub fn run(&mut self, x: &[f32; BLOCK], l: &mut [f32; BLOCK], r: &mut [f32; BLOCK]) {
        let cap = self.lines[0].len();
        self.sway = (self.sway + 0.31 * BLOCK as f32 / self.sr).fract();
        let sway = (self.sway * std::f32::consts::TAU).sin_cos();
        // Eased across the block, or the lines' lengths step.
        for i in 0..BLOCK {
            let mut o = [0.0f32; LINES];
            for k in 0..LINES {
                let want = LONG[k] * self.sr + [sway.0, 0.0, 0.0, sway.1, 0.0, 0.0, 0.0, 0.0][k] * 14.0;
                self.len[k] += (want - self.len[k]) * 0.002;
                let pos = self.at as f32 + cap as f32 - self.len[k];
                let j = pos as usize;
                let f = pos - j as f32;
                let (a, b) = (self.lines[k][j % cap], self.lines[k][(j + 1) % cap]);
                o[k] = self.damp[k].lp((a + (b - a) * f) * self.keep[k]);
            }
            l[i] = (o[0] - o[2] + o[4] - o[6]) * 0.5;
            r[i] = (o[1] - o[3] + o[5] - o[7]) * 0.5;
            // Hadamard, in three passes of sums and differences.
            let mut h = o;
            for gap in [1, 2, 4] {
                for k in 0..LINES {
                    if k & gap == 0 {
                        (h[k], h[k + gap]) = (h[k] + h[k + gap], h[k] - h[k + gap]);
                    }
                }
            }
            let y = self.low.run(x[i] + self.back * SHEEN);
            let y = self.smear[0].run(y);
            let y = self.smear[1].run(y);
            for k in 0..LINES {
                self.lines[k][self.at] = h[k] * 0.353_553_4 + y * 0.35;
            }
            self.back = self.sheen.lp(self.up.run((l[i] + r[i]) * 0.5));
            self.at = (self.at + 1) % cap;
        }
    }
}

/// How much of the octave goes back in.
const SHEEN: f32 = 0.3;
