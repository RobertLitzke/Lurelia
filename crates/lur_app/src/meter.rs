//! Says whether a game struggles: less than 40 frames a second for 5 seconds
//! without a break. One slow frame doesn't make a game struggle, however slow
//! it is, so that is reported separately.

pub const LOW_FPS: f32 = 40.0;
pub const LOW_SECS: f32 = 5.0;
/// Frames at the start that aren't counted, while buffers fill, in seconds.
const WARM_UP: f32 = 1.0;

#[derive(Default)]
pub struct Meter {
    /// When each frame ended, in seconds, and when the first began.
    ends: Vec<f32>,
    warm: f32,
    /// Game time that was due and game time that was run, both in seconds.
    due: f32,
    ran: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub fps: f32,
    /// The lowest that a second's average and five seconds' average fell to.
    pub low_1s: f32,
    pub low_5s: f32,
    /// The longest time spent under 40 fps without a break, seconds.
    pub under: f32,
    pub struggles: bool,
    pub p99_ms: f32,
    pub max_ms: f32,
    /// How much of the game's due time it got through; below 1 it ran in
    /// slow motion.
    pub kept_up: f32,
}

impl Meter {
    /// Count a frame: how long it took, the game time that was due in it and
    /// the game time that was run. Says how long has been counted.
    pub fn frame(&mut self, secs: f32, due: f32, ran: f32) -> f32 {
        if self.warm < WARM_UP {
            self.warm += secs;
            return 0.0;
        }
        if self.ends.is_empty() {
            self.ends.push(0.0);
        }
        let at = self.ends[self.ends.len() - 1] + secs;
        self.ends.push(at);
        self.due += due;
        self.ran += ran;
        at
    }

    /// The average frame rate over the last `secs`, as each frame ended, and
    /// when those seconds began. It starts once there have been that many.
    fn rates(&self, secs: f32) -> Vec<(f32, f32, f32)> {
        let e = &self.ends;
        let mut from = 0;
        (1..e.len())
            .filter_map(|i| {
                // The last frame end at least `secs` ago.
                while from + 1 < i && e[i] - e[from + 1] >= secs {
                    from += 1;
                }
                let span = e[i] - e[from];
                (span >= secs).then(|| ((i - from) as f32 / span, e[from], e[i]))
            })
            .collect()
    }

    pub fn read(&self) -> Reading {
        let e = &self.ends;
        let lowest = |secs| self.rates(secs).iter().map(|r| r.0).fold(f32::INFINITY, f32::min);
        let (mut under, mut since) = (0.0f32, None);
        for (fps, from, to) in self.rates(1.0) {
            if fps < LOW_FPS {
                under = under.max(to - *since.get_or_insert(from));
            } else {
                since = None;
            }
        }
        let mut ms: Vec<f32> = e.windows(2).map(|w| (w[1] - w[0]) * 1000.0).collect();
        ms.sort_by(f32::total_cmp);
        let total = e.last().copied().unwrap_or(0.0);
        Reading {
            fps: ms.len() as f32 / total.max(1e-6),
            low_1s: lowest(1.0),
            low_5s: lowest(LOW_SECS),
            under,
            struggles: under >= LOW_SECS,
            p99_ms: ms.get(ms.len() * 99 / 100).copied().unwrap_or(0.0),
            max_ms: ms.last().copied().unwrap_or(0.0),
            kept_up: self.ran / self.due.max(1e-6),
        }
    }
}

impl Reading {
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "fps": self.fps, "low_1s_fps": self.low_1s, "low_5s_fps": self.low_5s,
            "under_40_s": self.under, "struggles": self.struggles,
            "p99_ms": self.p99_ms, "max_ms": self.max_ms, "kept_up": self.kept_up,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs of (seconds, the frame times repeated through them, in ms), after
    /// the warm-up.
    fn read(runs: &[(f32, &[f32])]) -> Reading {
        let mut m = Meter::default();
        while m.warm < WARM_UP {
            m.frame(0.01, 0.0, 0.0);
        }
        for (secs, frames) in runs {
            let mut t = 0.0;
            for ms in frames.iter().cycle() {
                if t >= *secs {
                    break;
                }
                m.frame(ms / 1000.0, ms / 1000.0, ms / 1000.0);
                t += ms / 1000.0;
            }
        }
        m.read()
    }

    #[test]
    fn five_seconds_under_40_is_struggling() {
        assert!(read(&[(8.0, &[26.0])]).struggles);
        assert!(!read(&[(8.0, &[24.5])]).struggles);
        assert!(read(&[(5.0, &[10.0]), (6.0, &[33.0]), (5.0, &[10.0])]).struggles);
        assert!(!read(&[(5.0, &[10.0]), (4.0, &[33.0]), (5.0, &[10.0])]).struggles);
    }

    #[test]
    fn a_break_starts_the_count_again() {
        let r = read(&[(4.0, &[33.0]), (2.0, &[10.0]), (4.0, &[33.0])]);
        assert!(!r.struggles && r.under > 3.0, "{r:?}");
    }

    #[test]
    fn stutters_are_not_struggling() {
        // A step every third frame, slower than 25 ms itself.
        let r = read(&[(10.0, &[10.0, 10.0, 45.0])]);
        assert!(!r.struggles && r.under == 0.0 && r.max_ms > 44.0, "{r:?}");
        // One long freeze.
        let r = read(&[(5.0, &[10.0]), (0.5, &[1500.0]), (5.0, &[10.0])]);
        assert!(!r.struggles && r.low_1s < 2.0, "{r:?}");
    }

    #[test]
    fn slow_motion_shows() {
        let mut m = Meter::default();
        (0..300).for_each(|_| {
            m.frame(0.05, 0.05, 0.02);
        });
        assert!((m.read().kept_up - 0.4).abs() < 1e-3);
    }
}
