//! Sound that any game can use: the output device, and the filters, noises
//! and reverb that voices are made from (`dsp`).
//!
//! A game writes a `Synth`, which is its whole mix: what it plays, how loud,
//! and how it is told. `Device` runs one on the device's own thread and hands
//! it the game's latest `Cue` and any new `Shot`s. `Player` runs the same
//! synth without a device, for tests and for writing files.

mod device;
pub mod dsp;
pub mod score;

pub use device::Device;

/// Samples a block. A synth works out everything that is not a sample
/// (glides, filter coefficients, event rates) once a block.
pub const BLOCK: usize = 64;

/// A game's mix. The calls that run on the device's thread (`set`, `start`
/// and `block`) must not allocate, lock or wait.
pub trait Synth: Send + 'static {
    /// The moment: everything that lasts from frame to frame.
    type Cue: Copy + Default + Send + 'static;
    /// One sound to start.
    type Shot: Copy + Send + 'static;

    fn new(rate: f32) -> Self;
    fn set(&mut self, cue: Self::Cue);
    fn start(&mut self, shot: Self::Shot);
    /// Fill a block. What is in `l` and `r` beforehand is left over, not zero.
    fn block(&mut self, l: &mut [f32; BLOCK], r: &mut [f32; BLOCK]);
}

/// A synth and the block of it being handed out.
pub struct Player<S: Synth> {
    pub synth: S,
    l: [f32; BLOCK],
    r: [f32; BLOCK],
    /// Samples of the current block already handed out.
    at: usize,
}

impl<S: Synth> Player<S> {
    pub fn new(rate: f32) -> Self {
        Self { synth: S::new(rate), l: [0.0; BLOCK], r: [0.0; BLOCK], at: BLOCK }
    }

    pub fn set(&mut self, cue: S::Cue) {
        self.synth.set(cue);
    }

    pub fn start(&mut self, shot: S::Shot) {
        self.synth.start(shot);
    }

    /// Fill interleaved output with `channels` a frame: left and right in
    /// the first two, nothing in any others, both mixed for a mono device.
    pub fn fill(&mut self, out: &mut [f32], channels: usize) {
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            if self.at >= BLOCK {
                self.synth.block(&mut self.l, &mut self.r);
                self.at = 0;
            }
            let (l, r) = (self.l[self.at], self.r[self.at]);
            self.at += 1;
            if ch == 1 {
                frame[0] = (l + r) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = r;
                for s in frame.iter_mut().skip(2) {
                    *s = 0.0;
                }
            }
        }
    }
}

/// A soft ceiling: untouched below half scale, eased toward full scale above
/// it, so a pile-up never clips into the speakers.
#[inline]
pub fn limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.5 {
        x
    } else {
        x.signum() * (0.5 + 0.5 * ((a - 0.5) * 2.0).tanh())
    }
}

/// Where a sound sits in the stereo field for a listener facing `f`:
/// (pan centre, width). `dir` is the way to it in x and z, shorter than 1
/// where it comes from more than one side, and `spread` is how wide it is.
/// Turning to face a river brings it to the middle; one all round stays so.
pub fn place(dir: [f32; 2], spread: f32, f: [f32; 2]) -> (f32, f32) {
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    let flen = (f[0] * f[0] + f[1] * f[1]).sqrt().max(1e-4);
    if len < 0.05 {
        return (0.0, 1.0);
    }
    // Right of the facing, in x and z: forward x up.
    let right = [-f[1] / flen, f[0] / flen];
    let side = (dir[0] * right[0] + dir[1] * right[1]) / len;
    let spread = (spread + (1.0 - len.min(1.0))).clamp(0.0, 1.0);
    (side * (1.0 - spread), spread)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A synth of its own, which knows nothing of any game: a tone as loud
    /// as its cue says, and a click for each shot.
    struct Tone {
        rate: f32,
        phase: f32,
        level: f32,
        click: f32,
    }

    impl Synth for Tone {
        type Cue = f32;
        type Shot = f32;
        fn new(rate: f32) -> Self {
            Tone { rate, phase: 0.0, level: 0.0, click: 0.0 }
        }
        fn set(&mut self, level: f32) {
            self.level = level;
        }
        fn start(&mut self, loud: f32) {
            self.click = loud;
        }
        fn block(&mut self, l: &mut [f32; BLOCK], r: &mut [f32; BLOCK]) {
            for i in 0..BLOCK {
                self.phase = (self.phase + 440.0 / self.rate).fract();
                let x = (self.phase * std::f32::consts::TAU).sin() * self.level + std::mem::take(&mut self.click);
                (l[i], r[i]) = (limit(x), limit(x));
            }
        }
    }

    #[test]
    fn a_synth_plays_what_it_is_told() {
        let mut p = Player::<Tone>::new(48_000.0);
        let mut out = [1.0f32; 480];
        p.fill(&mut out, 2);
        assert!(out.iter().all(|s| *s == 0.0));
        p.set(0.25);
        let mut out = [0.0f32; 4800];
        p.fill(&mut out, 2);
        let peak = out.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        assert!((peak - 0.25).abs() < 0.01, "{peak}");
        p.set(0.0);
        p.start(0.4);
        let mut out = [0.0f32; 480];
        p.fill(&mut out, 2);
        assert_eq!(out.iter().filter(|s| **s == 0.4).count(), 2);
    }

    /// The odd sizes a device asks for join up with no gap or repeat.
    #[test]
    fn any_buffer_size_gives_the_same_sound() {
        let run = |sizes: &[usize]| {
            let mut p = Player::<Tone>::new(48_000.0);
            p.set(0.3);
            let mut all = Vec::new();
            for n in sizes.iter().cycle() {
                let mut out = vec![0.0; n * 2];
                p.fill(&mut out, 2);
                all.extend(out);
                if all.len() > 4000 {
                    break;
                }
            }
            all.truncate(4000);
            all
        };
        assert_eq!(run(&[441]), run(&[7, 64, 1, 100]));
    }

    #[test]
    fn facing_a_sound_brings_it_to_the_middle() {
        let north = [0.0, -1.0];
        assert!(place(north, 0.0, north).0.abs() < 1e-5);
        assert!((place([1.0, 0.0], 0.0, north).0 - 1.0).abs() < 1e-5);
        assert_eq!(place([0.0, 0.0], 0.0, north), (0.0, 1.0));
    }
}
