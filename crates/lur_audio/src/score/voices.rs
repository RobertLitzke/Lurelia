//! The instruments the score is played on. Each is a pool of voices made
//! when the score is, so starting a note allocates nothing.

use crate::dsp::{pan, Biquad, OnePole, Rng};
use crate::BLOCK;
use std::f32::consts::{PI, TAU};

/// A pitch as MIDI counts them (69 is A at 440 Hz) in Hz.
pub fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

/// Where the instruments play to: the dry mix, and the sends to the echo
/// and the hall.
pub struct Desk {
    pub l: [f32; BLOCK],
    pub r: [f32; BLOCK],
    pub echo: [f32; BLOCK],
    pub hall: [f32; BLOCK],
}

impl Desk {
    pub fn new() -> Desk {
        Desk {
            l: [0.0; BLOCK],
            r: [0.0; BLOCK],
            echo: [0.0; BLOCK],
            hall: [0.0; BLOCK],
        }
    }

    #[inline]
    fn put(&mut self, i: usize, x: f32, g: (f32, f32), echo: f32, hall: f32) {
        self.l[i] += x * g.0;
        self.r[i] += x * g.1;
        self.echo[i] += x * echo;
        self.hall[i] += x * hall;
    }
}

/// How a note is asked for: pitch, how hard (0 to 1), where in the stereo
/// field, and how many blocks to wait before it sounds.
#[derive(Clone, Copy)]
pub struct Note {
    pub midi: f32,
    pub vel: f32,
    pub pan: f32,
    pub wait: u32,
}

/// Take a free voice, or the one that has been sounding longest.
fn pick<V>(pool: &mut [V], age: impl Fn(&V) -> Option<u32>) -> usize {
    let mut best = (0, 0);
    for (i, v) in pool.iter().enumerate() {
        match age(v) {
            None => return i,
            Some(a) if a >= best.1 => best = (i, a),
            _ => {}
        }
    }
    best.0
}

/// What a struck voice is made of: each partial's frequency over the
/// fundamental, its level, and how long it rings against the first.
pub struct Body {
    ratio: [f32; PARTIALS],
    amp: [f32; PARTIALS],
    ring: [f32; PARTIALS],
    /// Seconds the fundamental takes to fall 60 dB at A3.
    secs: f32,
    /// Seconds the attack takes to open.
    soft: f32,
    echo: f32,
    hall: f32,
}

const PARTIALS: usize = 5;

/// A felted piano: nearly harmonic, the top gone quickly.
pub const FELT: Body = Body {
    ratio: [1.0, 2.001, 3.005, 4.012, 5.024],
    amp: [1.0, 0.42, 0.2, 0.09, 0.05],
    ring: [1.0, 0.7, 0.45, 0.3, 0.2],
    secs: 5.0,
    soft: 0.004,
    echo: 0.1,
    hall: 0.35,
};
/// Glass: a bar's partials, thin and long.
pub const GLASS: Body = Body {
    ratio: [1.0, 2.0, 2.756, 5.404, 8.933],
    amp: [1.0, 0.16, 0.14, 0.07, 0.03],
    ring: [1.0, 0.8, 0.4, 0.2, 0.1],
    secs: 6.0,
    soft: 0.006,
    echo: 0.3,
    hall: 0.55,
};
/// A thumb piano: a short warm note with a knock of high partials on it.
pub const KALIMBA: Body = Body {
    ratio: [1.0, 2.0, 5.4, 6.3, 9.8],
    amp: [1.0, 0.12, 0.16, 0.08, 0.04],
    ring: [1.0, 0.6, 0.12, 0.09, 0.05],
    secs: 2.2,
    soft: 0.002,
    echo: 0.22,
    hall: 0.35,
};

/// A struck thing: a few decaying sines. Each partial is a complex number
/// turned and shrunk once a sample, which is its pitch and its decay at once.
#[derive(Clone, Default)]
struct Struck {
    on: bool,
    age: u32,
    wait: u32,
    z: [(f32, f32); PARTIALS],
    turn: [(f32, f32); PARTIALS],
    open: f32,
    opening: f32,
    gain: (f32, f32),
    echo: f32,
    hall: f32,
}

pub struct Strikes {
    v: Vec<Struck>,
}

impl Strikes {
    pub fn new() -> Strikes {
        Strikes { v: vec![Struck::default(); 24] }
    }

    pub fn play(&mut self, b: &Body, n: Note, sr: f32) {
        let i = pick(&mut self.v, |v| v.on.then_some(v.age));
        let f = hz(n.midi);
        let mut v = Struck {
            on: true,
            wait: n.wait,
            opening: 1.0 - (-1.0 / (b.soft * sr)).exp(),
            gain: pan(n.pan),
            echo: b.echo,
            hall: b.hall,
            ..Struck::default()
        };
        // High notes ring shorter, as on any string or bar.
        let secs = b.secs * (220.0 / f).powf(0.55).clamp(0.25, 1.8);
        for k in 0..PARTIALS {
            let fk = f * b.ratio[k];
            if fk > sr * 0.42 {
                continue;
            }
            // Struck softly, the upper partials are weaker still.
            let a = b.amp[k] * n.vel * (0.35 + 0.65 * n.vel).powi(k as i32);
            let shrink = 10f32.powf(-3.0 / (secs * b.ring[k] * sr));
            let w = TAU * fk / sr;
            v.z[k] = (a, 0.0);
            v.turn[k] = (w.cos() * shrink, w.sin() * shrink);
        }
        self.v[i] = v;
    }

    pub fn run(&mut self, d: &mut Desk) -> bool {
        let mut any = false;
        for v in self.v.iter_mut().filter(|v| v.on) {
            any = true;
            if v.wait > 0 {
                v.wait -= 1;
                continue;
            }
            v.age += 1;
            for i in 0..BLOCK {
                let mut x = 0.0;
                for (z, t) in v.z.iter_mut().zip(&v.turn) {
                    *z = (z.0 * t.0 - z.1 * t.1, z.0 * t.1 + z.1 * t.0);
                    x += z.1;
                }
                v.open += (1.0 - v.open) * v.opening;
                d.put(i, x * v.open, v.gain, v.echo, v.hall);
            }
            v.on = v.z.iter().any(|z| z.0.abs() + z.1.abs() > 1e-4);
        }
        any
    }
}

/// A plucked string (Karplus and Strong): a burst of noise going round a
/// delay line as long as the note's period, losing its top each time round.
/// An allpass makes up the part of a sample the line cannot, so it is in
/// tune.
struct Wire {
    on: bool,
    age: u32,
    wait: u32,
    /// Blocks it has been all but silent.
    still: u32,
    line: Vec<f32>,
    len: usize,
    at: usize,
    was: f32,
    ap: f32,
    ap_x: f32,
    ap_y: f32,
    keep: f32,
    dull: f32,
    loud: f32,
    gain: (f32, f32),
}

pub struct Strings {
    v: Vec<Wire>,
    rng: Rng,
}

impl Strings {
    pub fn new(sr: f32) -> Strings {
        let cap = (sr / 30.0) as usize + 4;
        let one = || Wire {
            on: false,
            age: 0,
            wait: 0,
            still: 0,
            line: vec![0.0; cap],
            len: 1,
            at: 0,
            was: 0.0,
            ap: 0.0,
            ap_x: 0.0,
            ap_y: 0.0,
            keep: 0.0,
            dull: 0.5,
            loud: 0.0,
            gain: (0.0, 0.0),
        };
        Strings {
            v: (0..26).map(|_| one()).collect(),
            rng: Rng::new(41),
        }
    }

    /// `secs` is how long the string rings: short for a muted one.
    pub fn play(&mut self, n: Note, secs: f32, sr: f32) {
        let i = pick(&mut self.v, |v| v.on.then_some(v.age));
        let v = &mut self.v[i];
        let f = hz(n.midi);
        let period = sr / f;
        v.dull = 0.32 - 0.2 * n.vel;
        // The loop is the line, the filter (`dull` samples of delay at low
        // pitches) and the allpass, which is left between 0.3 and 1.3.
        let whole = (period - v.dull - 0.3).floor().clamp(2.0, (v.line.len() - 1) as f32);
        let part = period - v.dull - whole;
        v.ap = (1.0 - part) / (1.0 + part);
        v.len = whole as usize;
        v.keep = 10f32.powf(-3.0 / (secs * (220.0 / f).powf(0.4).clamp(0.4, 1.6) * f));
        // A soft pluck is a duller burst, and picking an eighth of the way
        // along the string takes out every eighth harmonic.
        let mut lp = OnePole::default();
        lp.set(900.0 + 6500.0 * n.vel * n.vel, sr);
        let mut mean = 0.0;
        for k in 0..v.len {
            v.line[k] = lp.lp(self.rng.bi());
            mean += v.line[k];
        }
        mean /= v.len as f32;
        let nib = (v.len / 8).max(1);
        let mut power = 0.0;
        for k in (0..v.len).rev() {
            let back = if k >= nib { v.line[k - nib] } else { 0.0 };
            v.line[k] -= mean + 0.7 * back;
            power += v.line[k] * v.line[k];
        }
        v.loud = n.vel * 0.5 / (power / v.len as f32).sqrt().max(1e-3);
        (v.on, v.age, v.wait, v.still, v.at) = (true, 0, n.wait, 0, 0);
        (v.was, v.ap_x, v.ap_y) = (0.0, 0.0, 0.0);
        v.gain = pan(n.pan);
    }

    pub fn run(&mut self, d: &mut Desk) -> bool {
        let mut any = false;
        for v in self.v.iter_mut().filter(|v| v.on) {
            any = true;
            if v.wait > 0 {
                v.wait -= 1;
                continue;
            }
            v.age += 1;
            let mut top = 0.0f32;
            for i in 0..BLOCK {
                let x = v.line[v.at];
                let low = (x + (v.was - x) * v.dull) * v.keep;
                v.was = x;
                let y = v.ap * (low - v.ap_y) + v.ap_x;
                v.ap_x = low;
                v.ap_y = y;
                v.line[v.at] = y;
                v.at += 1;
                if v.at >= v.len {
                    v.at = 0;
                }
                let out = x * v.loud;
                top = top.max(out.abs());
                d.put(i, out, v.gain, 0.2, 0.28);
            }
            // Quiet for longer than any period: a low note has gaps between
            // its peaks that are not its end.
            v.still = if top < 2e-4 { v.still + 1 } else { 0 };
            v.on = v.still < 24;
        }
        any
    }
}

/// The character of a held voice.
#[derive(Clone, Copy)]
pub struct Tone {
    /// Seconds to come in and to die away.
    pub attack: f32,
    pub release: f32,
    /// The lowpass, Hz, and how far the note's start opens it past that.
    pub cut: f32,
    pub bite: f32,
    /// 0 a sawtooth, 1 a triangle.
    pub round: f32,
    pub detune: f32,
    pub vibrato: f32,
    /// Breath in it: noise round the pitch.
    pub breath: f32,
    pub echo: f32,
    pub hall: f32,
}

/// Strings, a section of them, or a synth: two oscillators a hair apart.
pub const PAD: Tone = Tone {
    attack: 1.6,
    release: 2.2,
    cut: 700.0,
    bite: 0.0,
    round: 0.35,
    detune: 0.09,
    vibrato: 0.0,
    breath: 0.0,
    echo: 0.0,
    hall: 0.5,
};
pub const FLUTE: Tone = Tone {
    attack: 0.09,
    release: 0.22,
    cut: 2200.0,
    bite: 0.0,
    round: 1.0,
    detune: 0.02,
    vibrato: 0.16,
    breath: 0.5,
    echo: 0.22,
    hall: 0.5,
};
pub const LEAD: Tone = Tone {
    attack: 0.012,
    release: 0.16,
    cut: 1700.0,
    bite: 1.6,
    round: 0.15,
    detune: 0.12,
    vibrato: 0.1,
    breath: 0.0,
    echo: 0.3,
    hall: 0.25,
};
pub const BASS: Tone = Tone {
    attack: 0.008,
    release: 0.09,
    cut: 260.0,
    bite: 2.2,
    round: 0.45,
    detune: 0.0,
    vibrato: 0.0,
    breath: 0.0,
    echo: 0.0,
    hall: 0.03,
};
/// The bass under a quiet place: it swells rather than starts.
pub const DRONE: Tone = Tone {
    attack: 0.9,
    release: 1.8,
    cut: 240.0,
    bite: 0.0,
    round: 0.7,
    detune: 0.0,
    vibrato: 0.0,
    breath: 0.0,
    echo: 0.0,
    hall: 0.15,
};

#[derive(Clone)]
struct Held {
    on: bool,
    age: u32,
    wait: u32,
    t: Tone,
    midi: f32,
    vel: f32,
    /// Blocks until it is let go of.
    left: u32,
    phase: [f32; 2],
    env: f32,
    bite: f32,
    lp: [[OnePole; 2]; 2],
    air: Biquad,
    rng: Rng,
    vib: f32,
    pan: f32,
}

pub struct Section {
    v: Vec<Held>,
}

/// A sawtooth with its step smoothed over the two samples it falls across,
/// so it does not alias.
#[inline]
fn saw(p: f32, dp: f32) -> f32 {
    let mut x = 2.0 * p - 1.0;
    if p < dp {
        let t = p / dp;
        x -= t + t - t * t - 1.0;
    } else if p > 1.0 - dp {
        let t = (p - 1.0) / dp;
        x -= t * t + t + t + 1.0;
    }
    x
}

impl Section {
    pub fn new(voices: usize) -> Section {
        let one = |i: usize| Held {
            on: false,
            age: 0,
            wait: 0,
            t: PAD,
            midi: 60.0,
            vel: 0.0,
            left: 0,
            phase: [0.0, 0.37],
            env: 0.0,
            bite: 0.0,
            lp: Default::default(),
            air: Biquad::default(),
            rng: Rng::new(70 + i as u32),
            vib: 0.0,
            pan: 0.0,
        };
        Section { v: (0..voices).map(one).collect() }
    }

    /// Hold a note for `secs`.
    pub fn play(&mut self, t: Tone, n: Note, secs: f32, sr: f32) {
        let i = pick(&mut self.v, |v| v.on.then_some(v.age));
        let v = &mut self.v[i];
        // A voice taken while it sounds starts from the level it was at.
        let env = if v.on { v.env } else { 0.0 };
        if !v.on {
            v.lp = Default::default();
        }
        (v.on, v.age, v.wait, v.t, v.midi, v.vel, v.env, v.bite) = (true, 0, n.wait, t, n.midi, n.vel, env, 1.0);
        v.left = (secs * sr / BLOCK as f32) as u32;
        v.pan = n.pan;
    }

    /// Let go of every note.
    pub fn release(&mut self) {
        for v in &mut self.v {
            v.left = 0;
        }
    }

    /// `open` is a multiple on every lowpass.
    pub fn run(&mut self, d: &mut Desk, open: f32, sr: f32) -> bool {
        let br = sr / BLOCK as f32;
        let mut any = false;
        for v in self.v.iter_mut().filter(|v| v.on) {
            any = true;
            if v.wait > 0 {
                v.wait -= 1;
                continue;
            }
            v.age += 1;
            let t = v.t;
            let was = v.env;
            if v.left > 0 {
                v.left -= 1;
                v.env += (1.0 - v.env) * (1.0 - (-2.5 / (t.attack * br)).exp());
            } else {
                v.env *= (-2.5 / (t.release * br)).exp();
                if v.env < 2e-4 {
                    v.on = false;
                }
            }
            v.bite *= (-1.0 / (0.09 * br)).exp();
            v.vib = (v.vib + 5.1 / br).fract();
            // The vibrato comes in once the note has been held a while.
            let late = (v.age as f32 / br / 0.5 - 0.4).clamp(0.0, 1.0);
            let bend = (v.vib * TAU).sin() * t.vibrato * late;
            let cut = (t.cut * open * (0.6 + 0.6 * v.vel) * (1.0 + t.bite * v.bite) * (hz(v.midi) / 220.0).powf(0.35)).clamp(60.0, sr * 0.4);
            let f = [hz(v.midi + bend - t.detune * 0.5), hz(v.midi + bend + t.detune * 0.5)];
            let dp = [f[0] / sr, f[1] / sr];
            for ch in &mut v.lp {
                ch[0].set(cut, sr);
                ch[1].set(cut * 1.6, sr);
            }
            if t.breath > 0.0 {
                v.air.bandpass(f[0] * 2.0, 1.2, sr);
            }
            let g = pan(v.pan);
            let step = (v.env - was) / BLOCK as f32;
            for i in 0..BLOCK {
                let e = (was + step * i as f32) * v.vel;
                let mut o = [0.0f32; 2];
                for c in 0..2 {
                    v.phase[c] += dp[c];
                    if v.phase[c] >= 1.0 {
                        v.phase[c] -= 1.0;
                    }
                    let p = v.phase[c];
                    let tri = 4.0 * (p - 0.5).abs() - 1.0;
                    let x = saw(p, dp[c]) * (1.0 - t.round) * 0.7 + tri * t.round;
                    let x = v.lp[c][0].lp(x);
                    o[c] = v.lp[c][1].lp(x);
                }
                if t.breath > 0.0 {
                    let a = v.air.run(v.rng.bi()) * t.breath;
                    o[0] += a;
                    o[1] += a;
                }
                // The two oscillators stand a little apart, and one is the
                // louder: two equal ones a hair apart cancel altogether
                // once a beat, and the note goes on and off.
                let mid = o[0] * 0.7 + o[1] * 0.25;
                let side = (o[0] - o[1]) * 0.3;
                d.l[i] += (mid + side) * e * g.0;
                d.r[i] += (mid - side) * e * g.1;
                d.echo[i] += mid * e * t.echo;
                d.hall[i] += mid * e * t.hall;
            }
        }
        any
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Kick,
    Tom,
    Snare,
    Shaker,
    /// A wash: a crash hit hard, a ride hit softly.
    Cymbal,
    /// A low heart: two of these are a beat.
    Heart,
}

#[derive(Clone)]
struct Skin {
    on: bool,
    age: u32,
    hit: Hit,
    vel: f32,
    phase: f32,
    t: f32,
    f: Biquad,
}

/// The drums: a falling sine for a skin, filtered noise for the rest.
pub struct Drums {
    v: Vec<Skin>,
    rng: Rng,
}

impl Drums {
    pub fn new() -> Drums {
        let one = Skin {
            on: false,
            age: 0,
            hit: Hit::Kick,
            vel: 0.0,
            phase: 0.0,
            t: 0.0,
            f: Biquad::default(),
        };
        Drums { v: vec![one; 10], rng: Rng::new(97) }
    }

    pub fn play(&mut self, hit: Hit, vel: f32, sr: f32) {
        let i = pick(&mut self.v, |v| v.on.then_some(v.age));
        let mut f = Biquad::default();
        match hit {
            Hit::Snare => f.bandpass(1900.0, 0.6, sr),
            Hit::Shaker => f.highpass(6200.0, 0.7, sr),
            Hit::Cymbal => f.highpass(4300.0, 0.6, sr),
            _ => f.lowpass(1400.0, 0.7, sr),
        }
        self.v[i] = Skin {
            on: true,
            age: 0,
            hit,
            vel,
            phase: 0.0,
            t: 0.0,
            f,
        };
    }

    pub fn run(&mut self, d: &mut Desk, sr: f32) -> bool {
        let mut any = false;
        let dt = 1.0 / sr;
        for v in self.v.iter_mut().filter(|v| v.on) {
            any = true;
            v.age += 1;
            // Pitch from, to, seconds to fall; level of the skin and its
            // decay; level of the noise and its decay; hall; pan.
            let (hi, lo, fall, body, ring, hiss, spit, hall, side) = match v.hit {
                Hit::Kick => (150.0, 48.0, 0.035, 1.0, 0.11, 0.12, 0.006, 0.04, 0.0),
                Hit::Tom => (190.0, 88.0, 0.06, 0.8, 0.14, 0.1, 0.01, 0.25, -0.25),
                Hit::Snare => (240.0, 180.0, 0.03, 0.35, 0.05, 0.9, 0.06, 0.2, 0.08),
                Hit::Shaker => (0.0, 0.0, 1.0, 0.0, 0.01, 0.55, 0.022, 0.08, 0.35),
                Hit::Cymbal => (0.0, 0.0, 1.0, 0.0, 0.01, 0.4, 0.55, 0.3, -0.3),
                Hit::Heart => (74.0, 41.0, 0.05, 0.9, 0.13, 0.0, 0.01, 0.2, 0.0),
            };
            let g = pan(side);
            for i in 0..BLOCK {
                v.t += dt;
                let mut x = 0.0;
                if body > 0.0 {
                    v.phase += (lo + (hi - lo) * (-v.t / fall).exp()) * dt;
                    // A millisecond of rise, so it thumps rather than clicks.
                    x += (v.phase * TAU).sin() * body * (-v.t / ring).exp() * (v.t * 900.0).min(1.0);
                }
                if hiss > 0.0 {
                    x += v.f.run(self.rng.bi()) * hiss * (-v.t / spit).exp() * (v.t * 500.0).min(1.0);
                }
                d.put(i, x * v.vel, g, 0.0, hall);
            }
            v.on = v.t < 7.0 * f32::max(if body > 0.0 { ring } else { 0.0 }, spit);
        }
        any
    }
}

/// An echo that crosses from side to side, darker each time.
pub struct Echo {
    line: [Vec<f32>; 2],
    at: usize,
    len: f32,
    lp: [OnePole; 2],
}

impl Echo {
    pub fn new(sr: f32) -> Echo {
        let cap = (sr * 1.6) as usize;
        Echo {
            line: [vec![0.0; cap], vec![0.0; cap]],
            at: 0,
            len: 0.5 * sr,
            lp: Default::default(),
        }
    }

    /// The time between repeats, seconds. It slides there, like tape.
    pub fn run(&mut self, x: &[f32; BLOCK], secs: f32, l: &mut [f32; BLOCK], r: &mut [f32; BLOCK], sr: f32) {
        let cap = self.line[0].len();
        let to = (secs * sr).clamp(64.0, cap as f32 - 2.0);
        for lp in &mut self.lp {
            lp.set(2100.0, sr);
        }
        for i in 0..BLOCK {
            self.len += (to - self.len) * 2e-5;
            let back = self.at as f32 + cap as f32 - self.len;
            let k = back as usize;
            let f = back - k as f32;
            let read = |v: &Vec<f32>| v[k % cap] + (v[(k + 1) % cap] - v[k % cap]) * f;
            let (a, b) = (self.lp[0].lp(read(&self.line[0])), self.lp[1].lp(read(&self.line[1])));
            self.line[0][self.at] = x[i] + b * 0.42;
            self.line[1][self.at] = a * 0.9;
            self.at = (self.at + 1) % cap;
            l[i] += a;
            r[i] += b;
        }
    }
}

/// Two allpasses, which break a sharp sound up before the hall so that its
/// four lines are not heard one by one.
pub struct Smear {
    line: [Vec<f32>; 2],
    at: [usize; 2],
}

impl Smear {
    pub fn new(sr: f32) -> Smear {
        let v = |s: f32| vec![0.0; (sr * s) as usize + 1];
        Smear {
            line: [v(0.0047), v(0.0123)],
            at: [0, 0],
        }
    }

    #[inline]
    pub fn run(&mut self, mut x: f32) -> f32 {
        for (line, at) in self.line.iter_mut().zip(&mut self.at) {
            let was = line[*at];
            let v = x + was * 0.6;
            line[*at] = v;
            *at = (*at + 1) % line.len();
            x = was - v * 0.6;
        }
        x
    }
}

/// A half sine from 0 to 1 and back.
pub fn arch(t: f32) -> f32 {
    (t.clamp(0.0, 1.0) * PI).sin()
}
