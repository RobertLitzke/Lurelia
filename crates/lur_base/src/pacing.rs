//! The step the world moves by each windowed frame.
//!
//! With vsync on, the display shows one frame every refresh, but the loop does
//! not reach the swapchain at even intervals: it runs a few frames ahead in
//! a few milliseconds, then waits 30-50 ms for a buffer to come free. Each
//! frame is still on screen for one refresh, so moving the world by the
//! loop's own interval moves it 7, 7, then 45 ms between pictures that are
//! shown 16.7 ms apart, and the motion judders even at a steady 60 fps.
//!
//! Under vsync the step is the average of the last few intervals, snapped to
//! the refresh interval when it is close to a whole number of them. What the
//! steps fall behind or run ahead of the clock is kept as `debt` and paid back
//! slowly once it passes two refreshes, so the world keeps time with the
//! clock without the bunching showing.

/// Intervals averaged: twelve, so a pattern that repeats every 2, 3 or 4
/// frames averages out exactly.
const WINDOW: usize = 12;
/// The longest step: one long stall (a world loading, the window coming back)
/// must not throw the simulation forward in a single step.
pub const MAX_STEP: f32 = 0.1;
/// How near a whole number of refreshes the average has to be to snap to it.
const SNAP: f32 = 0.25;
/// Debt within this many refreshes is left alone: the bunching itself swings
/// it by about that much and evens out over a few frames.
const DEADBAND: f32 = 2.0;
/// Seconds to pay back debt past the deadband.
const PAYBACK: f32 = 0.5;

#[derive(Default)]
pub struct Pacer {
    recent: [f32; WINDOW],
    n: usize,
    next: usize,
    /// Seconds the clock is ahead of the steps handed out (negative: behind).
    debt: f32,
    /// The display's refresh interval in seconds, if the monitor reports one.
    pub refresh: Option<f32>,
    /// `VOXEL_PACING=0`: hand out the raw interval, for comparisons.
    pub off: bool,
    /// Seconds of work in the last frame, the wait for the display left out.
    pub work: f32,
}

/// Under vsync, the time kept clear before the refresh when sizing the
/// accept budget: the GPU has the uploads to take in as well.
const ACCEPT_MARGIN: f32 = 0.003;
/// The accept budget's bounds under vsync, seconds.
const ACCEPT_VSYNC: (f32, f32) = (0.001, 0.008);
/// Without vsync the budget is this share of the rest of the frame's work,
/// within these bounds.
const ACCEPT_SHARE: f32 = 0.25;
const ACCEPT_FREE: (f32, f32) = (0.0005, 0.003);

/// How long a frame may spend taking finished chunks from the workers
/// (`Streamer::update`), from the last frame: `work` seconds of work, of
/// which `accept` went on accepting. Under vsync (`refresh` is the interval)
/// it is what the rest of the work leaves of the refresh, so a 6 ms frame at
/// 60 Hz takes chunks for up to 8 ms and a frame already late takes 1 ms.
/// Without vsync nothing is spare, and it is a quarter of the rest of the
/// work: under 1 ms at 300 fps, where a fixed 3 ms doubled the frame.
pub fn accept_budget(work: f32, accept: f32, refresh: Option<f32>) -> std::time::Duration {
    let other = (work - accept).max(0.0);
    let s = match refresh {
        Some(r) => (r - other - ACCEPT_MARGIN).clamp(ACCEPT_VSYNC.0, ACCEPT_VSYNC.1),
        None => (other * ACCEPT_SHARE).clamp(ACCEPT_FREE.0, ACCEPT_FREE.1),
    };
    std::time::Duration::from_secs_f32(s)
}

impl Pacer {
    pub fn new(refresh: Option<f32>, off: bool) -> Self {
        Self { refresh, off, ..Default::default() }
    }

    /// This frame's accept budget (`accept_budget`); `accept_ms` is what the
    /// streamer spent accepting last frame. `LUR_ACCEPT_MS` fixes it.
    pub fn accept_budget(&self, accept_ms: f32, vsync: bool) -> std::time::Duration {
        if let Some(ms) = crate::knob::LUR_ACCEPT_MS.parse::<f32>() {
            return std::time::Duration::from_secs_f32(ms.clamp(0.0, 100.0) / 1000.0);
        }
        accept_budget(self.work, accept_ms / 1000.0, vsync.then(|| self.refresh.filter(|&r| r > 0.0).unwrap_or(1.0 / 60.0)))
    }

    /// Forget the recent intervals: after a stall or a change of present mode.
    pub fn reset(&mut self) {
        self.n = 0;
        self.next = 0;
        self.debt = 0.0;
    }

    /// The step for a frame that came `raw` seconds after the last one.
    /// `vsync` is whether the swapchain waits for the display (FIFO); without
    /// it frames are shown as they finish and the raw interval is the step.
    pub fn step(&mut self, raw: f32, vsync: bool) -> f32 {
        if self.off || !vsync || raw >= MAX_STEP {
            self.reset();
            return raw.min(MAX_STEP);
        }
        self.recent[self.next] = raw;
        self.next = (self.next + 1) % WINDOW;
        self.n = (self.n + 1).min(WINDOW);
        let avg = self.recent[..self.n].iter().sum::<f32>() / self.n as f32;
        let mut dt = avg;
        if let Some(r) = self.refresh.filter(|&r| r > 0.0) {
            let k = (avg / r).round().max(1.0);
            if (avg / r - k).abs() < SNAP {
                dt = k * r;
            }
            self.debt += raw - dt;
            let excess = self.debt.abs() - DEADBAND * r;
            if excess > 0.0 {
                let pay = self.debt.signum() * excess * (dt / PAYBACK).min(1.0);
                dt += pay;
                self.debt -= pay;
            }
        } else {
            self.debt += raw - dt;
            let pay = self.debt * (dt / PAYBACK).min(1.0);
            dt += pay;
            self.debt -= pay;
        }
        dt.clamp(0.0, MAX_STEP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f32 = 1.0 / 60.0;

    /// The loop's pattern under vsync on the machine where this was found:
    /// two quick frames then a long wait, averaging one refresh.
    fn bunched(i: usize) -> f32 {
        [0.007, 0.007, 3.0 * R - 0.014][i % 3]
    }

    #[test]
    fn accept_budget_follows_the_spare_time() {
        let ms = |work: f32, accept: f32, refresh: Option<f32>| accept_budget(work / 1000.0, accept / 1000.0, refresh).as_secs_f32() * 1000.0;
        // 60 Hz, a 6 ms frame: the cap. The same frame with 3 ms of it
        // spent accepting has more spare, not less.
        assert!((ms(6.0, 0.0, Some(R)) - 7.67).abs() < 0.05);
        assert!((ms(9.0, 3.0, Some(R)) - 7.67).abs() < 0.05);
        assert!((ms(3.0, 0.0, Some(R)) - 8.0).abs() < 0.01);
        // A frame that is already late still takes a little.
        assert!((ms(20.0, 0.0, Some(R)) - 1.0).abs() < 0.01);
        // No vsync: a share of the work, never the old fixed 3 ms at 300 fps.
        assert!((ms(3.3, 0.0, None) - 0.825).abs() < 0.01);
        assert!((ms(40.0, 0.0, None) - 3.0).abs() < 0.01);
        assert!((ms(0.5, 0.0, None) - 0.5).abs() < 0.01);
    }

    #[test]
    fn bunched_frames_get_even_steps() {
        let mut p = Pacer { refresh: Some(R), ..Default::default() };
        let steps: Vec<f32> = (0..600).map(|i| p.step(bunched(i), true)).collect();
        for &s in &steps[WINDOW..] {
            assert!((s - R).abs() < 0.0005, "step {s} is not one refresh");
        }
    }

    /// Lag behind the clock after each frame, summed in f64 so the sums
    /// themselves don't drift.
    fn lags(p: &mut Pacer, raws: impl Iterator<Item = f32>) -> Vec<f64> {
        let (mut clock, mut sim) = (0.0f64, 0.0f64);
        raws.map(|raw| {
            clock += raw as f64;
            sim += p.step(raw, true) as f64;
            clock - sim
        })
        .collect()
    }

    #[test]
    fn keeps_time_with_the_clock() {
        // A monitor that says 60 Hz and runs at 59.94, plus the bunching.
        let mut p = Pacer::new(Some(R), false);
        let real = 1.0 / 59.94;
        let lag = lags(&mut p, (0..36_000).map(|i| bunched(i) * real / R));
        let worst = lag.iter().fold(0.0f64, |a, &l| a.max(l.abs()));
        assert!(worst < 0.1, "ten minutes drifted up to {worst} s");
    }

    #[test]
    fn a_dropped_frame_is_caught_up() {
        // Every 20th frame misses a refresh. The steps settle a few refreshes
        // behind the clock and stay there rather than falling further back.
        let mut p = Pacer::new(Some(R), false);
        let lag = lags(&mut p, (0..1200).map(|i| if i % 20 == 19 { 2.0 * R } else { R }));
        assert!(lag[1199] < 0.1, "fell behind by {} s", lag[1199]);
        assert!((lag[1199] - lag[599]).abs() < R as f64, "still falling behind: {} then {}", lag[599], lag[1199]);
    }

    #[test]
    fn without_vsync_the_step_is_the_interval() {
        let mut p = Pacer { refresh: Some(R), ..Default::default() };
        for raw in [0.003, 0.009, 0.004] {
            assert_eq!(p.step(raw, false), raw);
        }
        assert_eq!(p.step(0.4, true), MAX_STEP);
    }

    #[test]
    fn unknown_refresh_still_smooths() {
        let mut p = Pacer::default();
        let steps: Vec<f32> = (0..300).map(|i| p.step(bunched(i), true)).collect();
        let worst = steps[60..].iter().map(|s| (s - R).abs()).fold(0.0, f32::max);
        assert!(worst < 0.004, "unsnapped steps swing by {worst}");
    }
}
