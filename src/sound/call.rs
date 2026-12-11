//! Animal calls, on their own bus (Wildlife).
//!
//! A call is a `Pattern`: up to `SYLS` syllables, each with its own start
//! time, length, pitch contour and source, so they can follow one another
//! (a crow's caws), overlap (an elk's whistle over its own growl, which is
//! the two voices a bugle really has) or run on with the pitch unbroken
//! (`tie`: a howl's rise into its fall). The four sources are what animal
//! voices are made of:
//!
//! - `Tone`: a whistle, near a pure sine with a little of its second and
//!   third harmonics. Birdsong, owls, a coyote's howl, the top of a bugle.
//! - `Voiced`: a pulse train (a band-limited saw, darkened) through three
//!   formant filters that glide: the source-filter model of a mammal's
//!   larynx and vocal tract. Moos, whinnies, trumpets. Each period wavers
//!   a little in length and loudness (jitter and shimmer), which is most of
//!   what keeps it from sounding like a machine.
//! - `Rough`: voiced, with every other period weaker and longer (a
//!   subharmonic, the vocal folds out of step) and a puff of noise on each
//!   pulse. Roars, growls, caws.
//! - `Hiss`: noise through the formants. Snorts, blows, hisses.
//!
//! A call's numbers come from its kind (`Cry`), the caller's size (bigger
//! is lower and a little slower) and a seed: the same seed is the same
//! call, so one bird keeps its own song and its neighbour sings another.
//! Nothing here allocates once the pool is made.

use super::dsp::{pan, Biquad, OnePole, Rng};
use crate::noises::cry::{Cry, Pattern, Src, Syl, SYLS};
use std::f32::consts::{PI, TAU};

/// Excess loss over distance on top of spreading, dB per metre: ground,
/// grass and air together, about 5 dB a kilometre.
pub const EXCESS_DB_M: f32 = 0.005;

/// The lowpass the air puts on a call `d` metres off. High frequencies die
/// first: a songbird's top is gone at a hundred metres, a howl's body
/// carries a kilometre.
pub fn air_cut(d: f32) -> f32 {
    (24_000.0 / (1.0 + d / 30.0)).max(500.0)
}

/// Where one syllable's sound has got to.
#[derive(Clone)]
struct SylState {
    begun: bool,
    /// Phase through the current period, 0 to 1.
    p: f32,
    /// This period's length against the pitch (jitter), and loudness
    /// (shimmer); and whether it is an odd period, for the rough voice.
    per: f32,
    shim: f32,
    odd: bool,
    tilt: OnePole,
    f: [Biquad; 3],
    /// Bandpassed breath round the pitch, for a tone.
    nb: Biquad,
    rng: Rng,
}

impl SylState {
    fn new(seed: u32) -> SylState {
        SylState {
            begun: false,
            p: 0.0,
            per: 1.0,
            shim: 1.0,
            odd: false,
            tilt: OnePole::default(),
            f: Default::default(),
            nb: Biquad::default(),
            rng: Rng::new(seed),
        }
    }
}

/// The pitch through a syllable, `u` 0 to 1, eased on a log scale.
fn contour(s: &Syl, u: f32) -> f32 {
    let ease = |x: f32| 0.5 - 0.5 * (PI * x.clamp(0.0, 1.0)).cos();
    let (a, b, x) = if u < s.mid {
        (s.hz[0], s.hz[1], u / s.mid.max(1e-3))
    } else {
        (s.hz[1], s.hz[2], (u - s.mid) / (1.0 - s.mid).max(1e-3))
    };
    let (la, lb) = (a.max(1.0).ln(), b.max(1.0).ln());
    (la + (lb - la) * ease(x)).exp()
}

/// A band-limited saw's correction at a discontinuity (polyBLEP).
#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        2.0 * x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + 2.0 * x + 1.0
    } else {
        0.0
    }
}

/// A call under way.
struct Voice {
    cry: Cry,
    pat: Pattern,
    st: [SylState; SYLS],
    t: f32,
    wait: usize,
    gain: f32,
    gain_to: f32,
    lr: (f32, f32),
    air: [OnePole; 2],
    pitch: f32,
    key: u32,
    seed: u32,
}

impl Voice {
    /// Add one block of the call, mono, into `buf`.
    fn render(&mut self, buf: &mut [f32], sr: f32) {
        let n = buf.len();
        let dt = 1.0 / sr;
        let t0 = self.t;
        let t1 = t0 + n as f32 * dt;
        let pitch = self.pitch;
        for i in 0..self.pat.n {
            let s = self.pat.syl[i];
            if s.at + s.dur <= t0 || s.at >= t1 {
                continue;
            }
            let (before, rest) = self.st.split_at_mut(i);
            let st = &mut rest[0];
            if !st.begun {
                st.begun = true;
                if s.tie && i > 0 {
                    let seed = st.rng.next();
                    *st = before[i - 1].clone();
                    st.rng = Rng::new(seed);
                }
            }
            // Filters once a block, at its middle.
            let um = (((t0 + t1) * 0.5 - s.at) / s.dur).clamp(0.0, 1.0);
            let f0 = contour(&s, um) * pitch;
            let formed = s.fgain.iter().any(|g| *g > 0.0);
            if formed {
                for j in 0..3 {
                    let c = s.form[j] + (s.form_end[j] - s.form[j]) * um;
                    st.f[j].bandpass(c * pitch.sqrt(), s.fq, sr);
                }
            }
            st.nb.bandpass(f0, 4.0, sr);
            st.tilt.set((f0 * (1.5 + 8.0 * s.bright)).min(sr * 0.45), sr);
            for (j, out) in buf.iter_mut().enumerate() {
                let ts = t0 + j as f32 * dt - s.at;
                if ts < 0.0 || ts >= s.dur {
                    continue;
                }
                let u = ts / s.dur;
                let mut f = contour(&s, u) * pitch;
                if s.vib[1] > 0.0 {
                    f *= 1.0 + s.vib[1] * (TAU * s.vib[0] * ts).sin();
                }
                let mut am = 1.0;
                if s.trem[1] > 0.0 {
                    let q = (s.trem[0] * ts).fract();
                    am = 1.0 - s.trem[1] + s.trem[1] * (PI * q).sin().powf(s.trem[2]);
                    f *= 1.0 - s.chirp * q;
                }
                let mut env = 1.0;
                if s.attack > 0.0 && ts < s.attack {
                    env = (0.5 * PI * ts / s.attack).sin().powi(2);
                }
                let left = s.dur - ts;
                if s.release > 0.0 && left < s.release {
                    env *= (0.5 * PI * left / s.release).sin().powi(2);
                }
                let x = match s.src {
                    Src::Tone => {
                        st.p = (st.p + f * dt).fract();
                        let ph = TAU * st.p;
                        let h = s.bright;
                        let tone = (ph.sin() + h * (0.5 * (2.0 * ph).sin() + 0.25 * (3.0 * ph).sin())) / (1.0 + 0.75 * h);
                        tone + s.breath * 3.0 * st.nb.run(st.rng.bi())
                    }
                    Src::Voiced | Src::Rough => {
                        let rough = if s.src == Src::Rough { s.rough } else { 0.0 };
                        let step = (f * dt * st.per).min(0.5);
                        st.p += step;
                        if st.p >= 1.0 {
                            st.p -= 1.0;
                            st.odd = !st.odd;
                            let long = if st.odd { 1.0 } else { 1.0 - 0.12 * rough };
                            st.per = (1.0 + s.jitter * st.rng.bi()) * long;
                            st.shim = 1.0 + 3.0 * s.jitter * st.rng.bi();
                        }
                        let saw = 2.0 * st.p - 1.0 - blep(st.p, step);
                        let weak = if st.odd { 1.0 - 0.6 * rough } else { 1.0 };
                        let mut x = saw * st.shim * weak;
                        x = st.tilt.lp(x);
                        x += rough * 0.8 * st.rng.bi() * (1.0 - st.p).powi(4);
                        x + s.breath * 0.5 * st.rng.bi()
                    }
                    Src::Hiss => st.rng.bi(),
                };
                let y = if formed { (0..3).map(|k| s.fgain[k] * st.f[k].run(x)).sum::<f32>() } else { x };
                *out += y * env * am * s.amp;
            }
        }
        self.t = t1;
    }

    fn done(&self) -> bool {
        self.t > self.pat.len + 0.05
    }
}

/// The pool of calls under way.
pub struct Calls {
    voices: Vec<Voice>,
}

/// Calls at once, at most; the quietest goes to make room.
pub const VOICES: usize = 16;

impl Default for Calls {
    fn default() -> Self {
        Calls::new()
    }
}

impl Calls {
    pub fn new() -> Calls {
        Calls { voices: Vec::with_capacity(VOICES) }
    }

    /// Start a call, or, when the same caller's same call (`key` and
    /// `seed`) is already sounding, move it: a call is posted again each
    /// frame from where its caller now is.
    pub fn start(&mut self, s: &super::fx::Shot, cry: Cry, size: f32, seed: u32, sr: f32) {
        let lr = pan(s.pan);
        if s.key != 0 {
            if let Some(v) = self.voices.iter_mut().find(|v| v.key == s.key && v.seed == seed && v.cry == cry) {
                v.gain_to = s.gain;
                v.lr = lr;
                for a in &mut v.air {
                    a.set(s.cut, sr);
                }
                return;
            }
        }
        if self.voices.len() >= VOICES {
            let (i, _) = self.voices.iter().enumerate().min_by(|a, b| a.1.gain.total_cmp(&b.1.gain)).unwrap();
            self.voices.swap_remove(i);
        }
        let mut air = [OnePole::default(), OnePole::default()];
        for a in &mut air {
            a.set(s.cut, sr);
        }
        self.voices.push(Voice {
            cry,
            pat: cry.pattern(size, seed),
            st: std::array::from_fn(|k| SylState::new(seed.wrapping_add(k as u32 * 7919))),
            t: 0.0,
            wait: (s.delay * sr) as usize,
            gain: s.gain,
            gain_to: s.gain,
            lr,
            air,
            pitch: s.pitch,
            key: s.key,
            seed,
        });
    }

    /// Run every call for one block, adding into `l`, `r` and the reverb
    /// send `send`.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], send: &mut [f32], sr: f32) {
        let n = l.len();
        let mut buf = [0.0f32; super::BLOCK];
        self.voices.retain_mut(|v| {
            let mut first = 0;
            if v.wait >= n {
                v.wait -= n;
                return true;
            } else if v.wait > 0 {
                first = v.wait;
                v.wait = 0;
            }
            let b = &mut buf[..n - first];
            b.fill(0.0);
            v.render(b, sr);
            let g0 = v.gain;
            v.gain += (v.gain_to - v.gain) * 0.2;
            let span = b.len().max(1) as f32;
            for (i, x) in b.iter().enumerate() {
                let g = g0 + (v.gain - g0) * (i as f32 / span);
                let y = x * g;
                let o = first + i;
                l[o] += v.air[0].lp(y * v.lr.0);
                r[o] += v.air[1].lp(y * v.lr.1);
                send[o] += y;
            }
            !v.done()
        });
    }
}

/// Render one call dry, mono, at gain 1: for tests and the call bake.
pub fn render_dry(cry: Cry, size: f32, seed: u32, sr: f32) -> Vec<f32> {
    let pat = cry.pattern(size, seed);
    let mut v = Voice {
        cry,
        pat,
        st: std::array::from_fn(|k| SylState::new(seed.wrapping_add(k as u32 * 7919))),
        t: 0.0,
        wait: 0,
        gain: 1.0,
        gain_to: 1.0,
        lr: (1.0, 1.0),
        air: Default::default(),
        pitch: 1.0,
        key: 0,
        seed,
    };
    let total = ((pat.len + 0.1) * sr) as usize;
    let mut out = vec![0.0f32; total.div_ceil(super::BLOCK) * super::BLOCK];
    for chunk in out.chunks_mut(super::BLOCK) {
        v.render(chunk, sr);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noises::cry::{gain_of, CRIES};

    fn peak(x: &[f32]) -> f32 {
        20.0 * x.iter().fold(0.0f32, |a, v| a.max(v.abs())).max(1e-9).log10()
    }

    #[test]
    fn every_cry_peaks_alike() {
        let mut bad = Vec::new();
        for c in CRIES {
            for seed in [1, 2, 3] {
                let x = render_dry(c, 1.0, seed, 48_000.0);
                let p = peak(&x);
                println!("{:8} seed {seed}  peak {p:6.1} dB  {:.1} s", c.name(), x.len() as f32 / 48_000.0);
                if !(-12.0..=0.0).contains(&p) {
                    bad.push(format!("{} {seed}: {p:.1}", c.name()));
                }
            }
        }
        assert!(bad.is_empty(), "out of range: {bad:?}");
    }

    #[test]
    fn same_seed_same_call() {
        let a = render_dry(Cry::Song, 1.0, 9, 48_000.0);
        let b = render_dry(Cry::Song, 1.0, 9, 48_000.0);
        let c = render_dry(Cry::Song, 1.0, 10, 48_000.0);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn bigger_is_lower() {
        let small = Cry::Moo.pattern(0.7, 4);
        let big = Cry::Moo.pattern(1.5, 4);
        assert!(big.syl[0].hz[0] < small.syl[0].hz[0]);
        assert!(big.len > small.len);
    }

    #[test]
    fn a_distant_call_is_duller_and_quieter() {
        assert!(air_cut(500.0) < air_cut(20.0));
        assert!(gain_of(Cry::Roar.spl(), 0.0) > gain_of(Cry::Song.spl(), 0.0));
    }
}
