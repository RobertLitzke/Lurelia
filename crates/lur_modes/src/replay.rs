//! A recording of the last few seconds of a game, kept as a ring of samples
//! a fixed time apart, and read back at any time inside it.
//!
//! It holds whatever a game hands it (`S`): the arena keeps every fighter's
//! pose and what was in the air (`shooter::tape`), and a kart race could
//! keep its karts the same way. It knows nothing about what the samples are
//! or what they are for; the kill camera is one reader of the arena's.

/// Samples a second.
pub const RATE: f32 = 30.0;
/// Seconds kept.
pub const KEEP_S: f32 = 6.0;

/// The last `KEEP_S` seconds of samples, oldest first.
pub struct Ring<S> {
    /// Each sample with the game time it was taken at.
    samples: std::collections::VecDeque<(f32, S)>,
    /// The most kept, and the least gap between two, seconds.
    most: usize,
    gap: f32,
}

impl<S> Default for Ring<S> {
    fn default() -> Self {
        Ring::new(RATE, KEEP_S)
    }
}

impl<S> Ring<S> {
    /// `rate` samples a second for the last `keep_s` seconds.
    pub fn new(rate: f32, keep_s: f32) -> Ring<S> {
        let most = (rate * keep_s).ceil().max(2.0) as usize;
        Ring { samples: std::collections::VecDeque::with_capacity(most), most, gap: 1.0 / rate }
    }

    /// Whether a sample taken at `t` would be kept: the first, or one a
    /// gap after the last. A game asks before it gathers one.
    pub fn due(&self, t: f32) -> bool {
        self.samples.back().is_none_or(|(last, _)| t - last >= self.gap - 1e-4 || t < *last)
    }

    /// Keep `s`, taken at `t`, if it is due; the oldest goes once the ring
    /// is full. A time before the last one starts the recording over (a new
    /// match).
    pub fn push(&mut self, t: f32, s: S) {
        if self.samples.back().is_some_and(|(last, _)| t < *last) {
            self.samples.clear();
        }
        if self.due(t) {
            self.put(t, s);
        }
    }

    /// Keep `s`, taken at `t`, whether it is due or not: a moment worth
    /// having exactly (a kill), however soon after the last sample.
    pub fn put(&mut self, t: f32, s: S) {
        match self.samples.back().map(|l| l.0) {
            Some(last) if t < last => self.samples.clear(),
            Some(last) if t == last => {
                self.samples.pop_back();
            }
            _ => {}
        }
        if self.samples.len() >= self.most {
            self.samples.pop_front();
        }
        self.samples.push_back((t, s));
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// The first and last times held, once anything is.
    pub fn span(&self) -> Option<(f32, f32)> {
        Some((self.samples.front()?.0, self.samples.back()?.0))
    }

    /// What was recorded at `t`: the samples either side of it and how far
    /// from the first to the second it falls, 0 to 1. Held at the ends
    /// outside the span.
    pub fn at(&self, t: f32) -> Option<(&S, &S, f32)> {
        let (first, last) = self.span()?;
        if t <= first {
            let s = &self.samples.front()?.1;
            return Some((s, s, 0.0));
        }
        if t >= last {
            let s = &self.samples.back()?.1;
            return Some((s, s, 0.0));
        }
        // The first sample after t; the samples are in time order.
        let i = self.samples.partition_point(|(st, _)| *st <= t);
        let (ta, a) = &self.samples[i - 1];
        let (tb, b) = &self.samples[i];
        Some((a, b, ((t - ta) / (tb - ta).max(1e-6)).clamp(0.0, 1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sample comes in every thirtieth of a second however often it is
    /// offered, and only the last six seconds stay.
    #[test]
    fn the_ring_keeps_the_last_seconds_at_its_rate() {
        let mut r: Ring<u32> = Ring::default();
        let dt = 1.0 / 60.0;
        for i in 0..(60 * 10) {
            r.push(i as f32 * dt, i);
        }
        assert_eq!(r.len(), (RATE * KEEP_S) as usize);
        let (a, b) = r.span().unwrap();
        assert!((b - a - (KEEP_S - 1.0 / RATE)).abs() < 0.02, "span {a}..{b}");
        assert!(b > 9.9, "the newest went missing: {b}");
    }

    /// Between two samples the reading is the pair and the share; outside
    /// the span it is held at the end.
    #[test]
    fn a_time_reads_the_samples_round_it() {
        let mut r: Ring<u32> = Ring::new(10.0, 1.0);
        for i in 0..5 {
            r.push(i as f32 * 0.1, i * 10);
        }
        let (a, b, k) = r.at(0.25).unwrap();
        assert_eq!((*a, *b), (20, 30));
        assert!((k - 0.5).abs() < 1e-3, "{k}");
        let (a, b, k) = r.at(-3.0).unwrap();
        assert_eq!((*a, *b, k), (0, 0, 0.0));
        let (a, _, _) = r.at(9.0).unwrap();
        assert_eq!(*a, 40);
        assert!(Ring::<u32>::default().at(0.0).is_none());
    }

    /// A clock that goes back is a new game: the old recording goes.
    #[test]
    fn a_clock_going_back_starts_over() {
        let mut r: Ring<u32> = Ring::new(10.0, 1.0);
        for i in 0..5 {
            r.push(1.0 + i as f32 * 0.1, i);
        }
        r.push(0.0, 99);
        assert_eq!(r.len(), 1);
        assert_eq!(r.span(), Some((0.0, 0.0)));
    }
}
