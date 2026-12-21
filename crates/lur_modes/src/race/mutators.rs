//! Race mutators: small changes to a race, any number at once, from the
//! files in `library/mutators/` whose `games` name "race" (the game layer
//! reads them, src/mutators.rs). A race mutator's behaviour is a hook: a
//! small piece of Rust named in the file with its params, which the race
//! calls at fixed points (`Hook`). Its numbers are the params.
//!
//! A new hook is a type with `Hook`, and one line in `build`.
//!
//! The hooks live in the race's `hooks` and are taken out while one runs, so
//! a hook can be handed the whole race (`Race::with_hooks`).

use super::{Phase, Race, Wheel};
use crate::juice::RaceMoment as Moment;
use crate::world::fields::MutatorOn;
use serde::de::DeserializeOwned;

/// One race mutator's behaviour. Every method has a default that does
/// nothing, so a hook writes only what it changes.
pub trait Hook: Send {
    /// The hook's name, as files name it.
    fn name(&self) -> &'static str;
    /// Whether it does anything on this course. One that does not is still
    /// named on the card, with why.
    fn live(&self) -> bool {
        true
    }
    /// A line for the card before the race, after the mutator's title.
    fn card(&self, _r: &Race) -> Option<String> {
        None
    }
    /// Change the grid: `order` is the karts, front first.
    fn grid(&self, _r: &Race, _order: &mut Vec<usize>) {}
    /// A new race is on its grid.
    fn reset(&mut self, _r: &Race) {}
    /// Once a step while racing, after the laps are counted.
    fn step(&mut self, _r: &mut Race, _w: &mut [Wheel], _dt: f32) {}
    /// The share of its gravity a kart feels while all its wheels are off
    /// the ground and it is not on a ribbon.
    fn air_gravity(&self) -> f32 {
        1.0
    }
    /// Whether kart `k` may take what an item box holds.
    fn takes_items(&self, _k: usize) -> bool {
        true
    }
    /// A kart the rivals go after first with what they carry.
    fn wanted(&self) -> Option<usize> {
        None
    }
    /// Whether rival `k` should spend its boost and items now.
    fn hurry(&self, _r: &Race, _k: usize) -> bool {
        false
    }
    /// Lines on person `h`'s HUD under the standings, with their colours.
    fn hud(&self, _r: &Race, _h: usize) -> Vec<(String, [f32; 4])> {
        Vec::new()
    }
    /// Points round the lap marked on the minimap, with their colours.
    fn map_points(&self, _r: &Race) -> Vec<(f32, [f32; 4])> {
        Vec::new()
    }
    /// Karts marked over their heads for everyone: kart, word, colour.
    fn marked(&self, _r: &Race) -> Vec<(usize, &'static str, [f32; 4])> {
        Vec::new()
    }
    /// Whether `what` is happening now, for a headless run to stop on
    /// (`Race::stop_for`).
    fn flag(&self, _r: &Race, _what: &str) -> bool {
        false
    }
}

/// Every hook there is, by the name a file gives it.
pub const NAMES: [&str; 4] = [Elimination::NAME, Bounty::NAME, ReverseGrid::NAME, LowGravity::NAME];

/// The hook `name` with its `params` from the mutator's file, for a race on
/// world `world`.
pub fn build(name: &str, params: &serde_json::Value, world: &str) -> Result<Box<dyn Hook>, String> {
    Ok(match name {
        Elimination::NAME => Box::new(Elimination::new(params_of(name, params)?)),
        Bounty::NAME => Box::new(Bounty::new(params_of(name, params)?)),
        ReverseGrid::NAME => Box::new(ReverseGrid),
        LowGravity::NAME => Box::new(LowGravity::new(params_of(name, params)?, world)),
        _ => return Err(format!("no race mutator hook called {name} (one of {})", NAMES.join(", "))),
    })
}

/// A hook's params: its own fields, each with a default.
fn params_of<T: DeserializeOwned + Default>(name: &str, v: &serde_json::Value) -> Result<T, String> {
    if v.is_null() {
        return Ok(T::default());
    }
    serde_json::from_value(v.clone()).map_err(|e| format!("race mutator hook {name}: {e}"))
}

/// The hooks of the mutators `on`, for a race on `world`. One that will not
/// build is said and left out.
pub fn hooks_of(on: &[MutatorOn], world: &str) -> Vec<Box<dyn Hook>> {
    let mut out = Vec::new();
    for m in on {
        for (name, params) in &m.hooks {
            match build(name, params, world) {
                Ok(h) => out.push(h),
                Err(e) => eprintln!("mutator {}: {e}", m.name),
            }
        }
    }
    out
}

const RED: [f32; 4] = [1.0, 0.3, 0.25, 1.0];
const GOLD: [f32; 4] = [1.0, 0.8, 0.2, 1.0];
const SKY: [f32; 4] = [0.6, 0.85, 1.0, 1.0];

// ---- ELIMINATION ----

#[derive(serde::Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct ElimParams {
    /// Metres before a point at which the kart in last place is warned,
    /// each a step louder.
    pub warn_m: Vec<f32>,
    /// How near a sector line or the start line a point must fall, as a
    /// share of the lap, to be moved onto it.
    pub snap: f32,
}

impl Default for ElimParams {
    fn default() -> ElimParams {
        ElimParams { warn_m: vec![250.0, 120.0, 50.0], snap: 0.12 }
    }
}

/// ELIMINATION: at each point the last kart still running is out, until two
/// race the final lap.
pub struct Elimination {
    p: ElimParams,
    /// The points, in race metres from the start line, and the next one.
    points: Vec<f32>,
    next: usize,
    /// For each person, how many of the warnings for the next point they
    /// have been given.
    warned: Vec<usize>,
}

impl Elimination {
    pub const NAME: &'static str = "elimination";

    fn new(p: ElimParams) -> Elimination {
        Elimination { p, points: Vec::new(), next: 0, warned: Vec::new() }
    }

    /// The next point, if any are left.
    fn next_point(&self) -> Option<f32> {
        self.points.get(self.next).copied()
    }

    /// The running karts, by progress, furthest first.
    fn running(r: &Race) -> Vec<(usize, f32)> {
        let mut v: Vec<(usize, f32)> = (0..r.karts()).filter(|&k| r.laps_of(k).finish.is_none()).map(|k| (k, r.laps_of(k).progress)).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    }

    /// Metres the second-last running kart has to the next point: when it
    /// crosses, the last is out.
    fn to_go(&self, r: &Race) -> Option<(usize, f32)> {
        let p = self.next_point()?;
        let run = Self::running(r);
        if run.len() <= 2 {
            return None;
        }
        let last = run[run.len() - 1].0;
        Some((last, p - run[run.len() - 2].1))
    }
}

/// Where the eliminations fall for `karts` karts over `laps` laps of a lap
/// `length` long, in race metres: `karts - 2` of them, spread evenly over
/// the race before the final lap. With a lap or more each, on the start line
/// of laps spread evenly; with more than one a lap, evenly round the lap,
/// moved onto a sector line (`marks`, metres round) or the start line where
/// one is within `snap` of a lap. A race of one lap spreads them over most
/// of it.
pub fn schedule(karts: usize, laps: u32, length: f32, marks: &[f32], snap: f32) -> Vec<f32> {
    let n = karts.saturating_sub(2);
    if n == 0 || length <= 0.0 {
        return Vec::new();
    }
    let before = laps.saturating_sub(1) as usize;
    if before >= n {
        // On the start line: laps spread evenly, the last before the final.
        return (1..=n).map(|i| ((i * before + n - 1) / n).max(i) as f32 * length).collect();
    }
    let span = if before == 0 { length * 0.85 } else { before as f32 * length };
    let mut lines: Vec<f32> = vec![0.0];
    lines.extend(marks.iter().copied().filter(|m| *m > 0.0 && *m < length));
    let mut out: Vec<f32> = Vec::new();
    for i in 1..=n {
        let p = span * i as f32 / n as f32;
        let lap = (p / length).floor();
        let near = lines
            .iter()
            .flat_map(|&m| [(lap * length + m), ((lap + 1.0) * length + m)])
            .filter(|&q| (q - p).abs() < snap * length && q > out.last().copied().unwrap_or(0.0) + 1.0 && q <= span + 0.5)
            .min_by(|a, b| (a - p).abs().total_cmp(&(b - p).abs()));
        out.push(near.unwrap_or(p));
    }
    // Snapping never puts two on one line nor out of order.
    for i in 1..out.len() {
        if out[i] <= out[i - 1] {
            out[i] = out[i - 1] + 1.0;
        }
    }
    out
}

/// Of the karts still running (kart, race metres), the one out at point
/// `p`: the last, once all the others have passed it. None while two or
/// more are still short of it, or with two or fewer running.
pub fn who_goes(running: &[(usize, f32)], p: f32) -> Option<usize> {
    if running.len() <= 2 {
        return None;
    }
    let short = running.iter().filter(|(_, at)| *at < p).count();
    if short > 1 {
        return None;
    }
    running.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|&(k, _)| k)
}

impl Hook for Elimination {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn card(&self, r: &Race) -> Option<String> {
        let n = r.karts().saturating_sub(2);
        Some(format!("{n} OUT BEFORE THE FINAL LAP"))
    }

    fn reset(&mut self, r: &Race) {
        let marks = if r.checkpoints.is_empty() { r.split_at.clone() } else { r.checkpoints.clone() };
        self.points = schedule(r.karts(), r.laps, r.track.length, &marks, self.p.snap);
        self.next = 0;
        self.warned = vec![0; r.humans];
    }

    fn step(&mut self, r: &mut Race, w: &mut [Wheel], _dt: f32) {
        if !matches!(r.phase, Phase::Racing) {
            return;
        }
        while let Some(p) = self.next_point() {
            let run = Self::running(r);
            let Some(k) = who_goes(&run, p) else { break };
            // Anyone warned for this point who is not the one going was
            // saved.
            for h in 0..r.humans {
                if h != k && self.warned.get(h).is_some_and(|n| *n > 0) && r.pilots[h].laps.finish.is_none() {
                    r.pilots[h].moments.push(Moment::Saved);
                }
            }
            self.warned.iter_mut().for_each(|n| *n = 0);
            r.eliminate(w, k);
            // Out on the lap the point ends or falls in, even when the last
            // two crossed it in one step.
            if let Some(g) = r.gone.last_mut() {
                g.lap = (((p - 0.5) / r.track.length).floor().max(0.0) as u32 + 1).min(r.laps);
            }
            self.next += 1;
            if run.len() == 3 {
                let two: Vec<usize> = run.iter().map(|x| x.0).filter(|&j| j != k).collect();
                for h in 0..r.humans {
                    let other = if two[0] == h { two[1] } else { two[0] };
                    let mine = two.contains(&h);
                    let m = Moment::FinalTwo { rival: r.rival(other), mine };
                    r.pilots[h].moments.push(m);
                }
            }
        }
        // The kart in last place near the point: a warning to it, each
        // step louder.
        if let Some((last, left)) = self.to_go(r) {
            if last < r.humans {
                let told = self.warned.get(last).copied().unwrap_or(0);
                if let Some(&at) = self.p.warn_m.get(told) {
                    if left <= at {
                        r.pilots[last].moments.push(Moment::Danger { step: told as u32, metres: left.max(0.0).round() as u32 });
                        if let Some(n) = self.warned.get_mut(last) {
                            *n += 1;
                        }
                    }
                }
            }
            // Out of last place again before the point: warned afresh next
            // time it falls back.
            for h in 0..r.humans {
                if h != last && self.warned.get(h).is_some_and(|n| *n > 0) && left > self.p.warn_m.first().copied().unwrap_or(0.0) {
                    self.warned[h] = 0;
                }
            }
        }
    }

    fn hurry(&self, r: &Race, k: usize) -> bool {
        self.to_go(r).is_some_and(|(last, left)| last == k && left < 300.0)
    }

    fn flag(&self, r: &Race, what: &str) -> bool {
        match what {
            "danger" => self.to_go(r).is_some_and(|(last, left)| last == 0 && (95.0..117.0).contains(&left)),
            "final-two" => !self.points.is_empty() && self.next >= self.points.len() && r.gone.last().is_some_and(|g| r.clock - g.at > 1.0),
            _ => false,
        }
    }

    fn hud(&self, r: &Race, h: usize) -> Vec<(String, [f32; 4])> {
        let mut out = Vec::new();
        if r.pilots[h].laps.finish.is_some() {
            return out;
        }
        match self.to_go(r) {
            Some((last, left)) => {
                let who = if last == h { "YOU".to_string() } else { r.name(last).to_string() };
                let ink = if last == h { RED } else { [1.0, 0.6, 0.3, 1.0] };
                // The time at the race's pace so far for the kart ahead
                // of last, which decides it by reaching the point.
                let run = Self::running(r);
                let pace = run.get(run.len().saturating_sub(2)).map_or(0.0, |x| x.1 / r.clock.max(1.0));
                let secs = if pace > 1.0 { format!("  {:.0} S", left.max(0.0) / pace) } else { String::new() };
                out.push((format!("OUT IN {:.0} M{secs}", left.max(0.0)), ink));
                out.push((format!("LAST: {who}"), ink));
            }
            None if self.points.is_empty() || self.next >= self.points.len() => out.push(("FINAL TWO".to_string(), GOLD)),
            None => {}
        }
        out
    }

    fn map_points(&self, r: &Race) -> Vec<(f32, [f32; 4])> {
        self.next_point().map(|p| vec![(p.rem_euclid(r.track.length), RED)]).unwrap_or_default()
    }

    fn marked(&self, r: &Race) -> Vec<(usize, &'static str, [f32; 4])> {
        self.to_go(r).map(|(last, _)| vec![(last, "LAST", RED)]).unwrap_or_default()
    }
}

// ---- BOUNTY ON THE LEADER ----

#[derive(serde::Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct BountyParams {
    /// Seconds into the race before anyone carries the bounty.
    pub after_s: f32,
    /// Seconds a kart must lead without a break to take the bounty.
    pub hold_s: f32,
    /// What a hit on the bounty pays: seconds of boost, and its kick as a
    /// multiple of a full drift's.
    pub boost_s: f32,
    pub kick: f32,
    /// Seconds before the same kart is paid again.
    pub again_s: f32,
}

impl Default for BountyParams {
    fn default() -> BountyParams {
        BountyParams { after_s: 10.0, hold_s: 3.0, boost_s: 1.5, kick: 1.2, again_s: 2.0 }
    }
}

/// BOUNTY ON THE LEADER: the kart that has led a while is marked, takes
/// nothing from the boxes, and any hit on it pays whoever landed it a boost.
pub struct Bounty {
    pub p: BountyParams,
    /// Who carries it.
    pub holder: Option<usize>,
    /// Who leads now and for how long.
    leader: Option<usize>,
    led: f32,
    /// When each kart was last paid.
    paid: Vec<f32>,
    /// How many times each kart was paid, and the times it changed hands.
    pub pays: Vec<u32>,
    pub swaps: u32,
}

impl Bounty {
    pub const NAME: &'static str = "bounty";

    pub fn new(p: BountyParams) -> Bounty {
        Bounty { p, holder: None, leader: None, led: 0.0, paid: Vec::new(), pays: Vec::new(), swaps: 0 }
    }

    /// The leader this step (None once the leader is home), at `clock`
    /// seconds into the race: whether the bounty changed hands.
    pub fn watch(&mut self, leader: Option<usize>, clock: f32, dt: f32) -> bool {
        if leader != self.leader {
            self.leader = leader;
            self.led = 0.0;
        } else {
            self.led += dt;
        }
        let was = self.holder;
        match leader {
            None => self.holder = None,
            Some(l) if clock >= self.p.after_s && self.led >= self.p.hold_s && self.holder != Some(l) => self.holder = Some(l),
            _ => {}
        }
        if self.holder != was && self.holder.is_some() {
            self.swaps += 1;
        }
        self.holder != was
    }

    /// A hit by kart `by` on kart `who` at `clock`: whether it pays `by`.
    pub fn pays(&mut self, by: usize, who: usize, clock: f32) -> bool {
        if self.holder != Some(who) || by == who {
            return false;
        }
        if self.paid.len() <= by {
            self.paid.resize(by + 1, f32::MIN);
            self.pays.resize(by + 1, 0);
        }
        if clock - self.paid[by] < self.p.again_s {
            return false;
        }
        self.paid[by] = clock;
        self.pays[by] += 1;
        true
    }
}

impl Hook for Bounty {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn card(&self, _r: &Race) -> Option<String> {
        Some("HIT THE LEADER FOR A BOOST".to_string())
    }

    fn reset(&mut self, _r: &Race) {
        *self = Bounty::new(self.p.clone());
    }

    fn step(&mut self, r: &mut Race, w: &mut [Wheel], dt: f32) {
        if !matches!(r.phase, Phase::Racing) {
            r.hits.clear();
            return;
        }
        let leader = r.standings().first().filter(|s| s.2.is_none()).map(|s| s.0);
        if self.watch(leader, r.clock, dt) {
            if let Some(k) = self.holder {
                for h in 0..r.humans {
                    let m = Moment::BountyOn { rival: r.rival(k), mine: h == k };
                    r.pilots[h].moments.push(m);
                }
            }
        }
        for (by, who) in std::mem::take(&mut r.hits) {
            // A kart out takes no bounty, whatever hit the leader.
            if by >= r.karts() || r.is_gone(by) || !self.pays(by, who, r.clock) {
                continue;
            }
            if let Some(car) = super::fight::kart(&mut r.bots, w, by) {
                super::boost_kick_by(car, self.p.boost_s, self.p.kick);
            }
            if let Some(t) = r.tally.get_mut(by) {
                t.bounties += 1;
            }
            for h in 0..r.humans {
                if h == by || h == who {
                    let m = Moment::BountyPaid { rival: r.rival(if h == by { who } else { by }), mine: h == by };
                    r.pilots[h].moments.push(m);
                }
            }
        }
    }

    fn takes_items(&self, k: usize) -> bool {
        self.holder != Some(k)
    }

    fn wanted(&self) -> Option<usize> {
        self.holder
    }

    fn hud(&self, r: &Race, h: usize) -> Vec<(String, [f32; 4])> {
        match self.holder {
            Some(k) if k == h => vec![("BOUNTY ON YOU".to_string(), GOLD), ("NO ITEMS".to_string(), RED)],
            Some(k) => vec![(format!("BOUNTY: {}", r.name(k)), GOLD)],
            None => Vec::new(),
        }
    }

    fn marked(&self, _r: &Race) -> Vec<(usize, &'static str, [f32; 4])> {
        self.holder.map(|k| vec![(k, "BOUNTY", GOLD)]).unwrap_or_default()
    }
}

// ---- REVERSE GRID ----

/// REVERSE GRID: in a cup, each race after the first starts in the reverse
/// of the table, the leader at the back.
pub struct ReverseGrid;

impl ReverseGrid {
    pub const NAME: &'static str = "reverse_grid";
}

/// The grid for a cup's table (entrant, points; most points first, ties
/// already broken by the table): last in the table at the front. Karts the
/// table does not know (none scored yet) keep their places, in front.
pub fn reversed(order: &[usize], table: &[(usize, u32)]) -> Vec<usize> {
    let mut known: Vec<usize> = table.iter().rev().map(|t| t.0).filter(|k| order.contains(k)).collect();
    let mut out: Vec<usize> = order.iter().copied().filter(|k| !known.contains(k)).collect();
    out.append(&mut known);
    out
}

impl Hook for ReverseGrid {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn live(&self) -> bool {
        true
    }

    fn card(&self, r: &Race) -> Option<String> {
        match &r.cup {
            Some(c) if !c.results.is_empty() => Some("THE CUP LEADER STARTS LAST".to_string()),
            Some(_) => Some("FROM THE SECOND RACE".to_string()),
            None => Some("ONLY IN A CUP".to_string()),
        }
    }

    fn grid(&self, r: &Race, order: &mut Vec<usize>) {
        if let Some(c) = r.cup.as_ref().filter(|c| !c.results.is_empty()) {
            *order = reversed(order, &c.table());
        }
    }
}

// ---- LOW GRAVITY ----

#[derive(serde::Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct GravityParams {
    /// The share of gravity a kart in the air feels.
    pub air: f32,
    /// Courses it is raced on (world names); empty, all.
    pub courses: Vec<String>,
    /// Seconds in the air that make a flight worth a callout.
    pub float_s: f32,
}

impl Default for GravityParams {
    fn default() -> GravityParams {
        GravityParams { air: 0.6, courses: Vec::new(), float_s: 1.6 }
    }
}

/// LOW GRAVITY: a kart with every wheel off the ground falls at `air` of
/// its gravity, on the courses that allow it. On the ground, and on a
/// ribbon, nothing changes, so grip and braking are as they always are.
pub struct LowGravity {
    p: GravityParams,
    here: bool,
    /// Seconds each person has been in the air.
    air_t: Vec<f32>,
}

impl LowGravity {
    pub const NAME: &'static str = "kart_low_gravity";

    fn new(p: GravityParams, world: &str) -> LowGravity {
        let here = p.courses.is_empty() || p.courses.iter().any(|c| c == world);
        LowGravity { p, here, air_t: Vec::new() }
    }
}

/// The gravity factor for a kart, from the course's own (`course`) and the
/// share in the air (`air`): the share applies only with every wheel up and
/// off any ribbon. Where the course already lightens a kart (Kitehold's
/// glide at 0.3) the lighter of the two holds; they do not multiply, or a
/// glide built for 0.3 would carry a kart past its landing.
pub fn air_factor(course: f32, air: f32, grounded: usize, riding: bool) -> f32 {
    if grounded == 0 && !riding {
        course.min(air)
    } else {
        course
    }
}

impl Hook for LowGravity {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn live(&self) -> bool {
        self.here
    }

    fn card(&self, _r: &Race) -> Option<String> {
        Some(if self.here { "BIG AIR OFF EVERY LIP".to_string() } else { "NOT ON THIS COURSE".to_string() })
    }

    fn air_gravity(&self) -> f32 {
        if self.here {
            self.p.air
        } else {
            1.0
        }
    }

    fn step(&mut self, r: &mut Race, w: &mut [Wheel], dt: f32) {
        if !self.here {
            return;
        }
        self.air_t.resize(w.len(), 0.0);
        for (h, wh) in w.iter().enumerate() {
            let Some(car) = wh.ride.car() else { continue };
            if car.grounded == 0 && !car.riding() {
                self.air_t[h] += dt;
            } else {
                if self.air_t[h] >= self.p.float_s && r.pilots[h].laps.finish.is_none() {
                    r.pilots[h].moments.push(Moment::Float { secs: self.air_t[h] });
                }
                self.air_t[h] = 0.0;
            }
        }
    }

    fn hud(&self, _r: &Race, _h: usize) -> Vec<(String, [f32; 4])> {
        if self.here {
            vec![("LOW GRAVITY".to_string(), SKY)]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hook_builds_and_a_bad_name_is_refused() {
        for n in NAMES {
            let h = build(n, &serde_json::Value::Null, "peregrine").unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(h.name(), n);
            assert!(build(n, &serde_json::json!({}), "peregrine").is_ok());
        }
        assert!(build("moon_boots", &serde_json::Value::Null, "peregrine").is_err());
        assert!(build(Bounty::NAME, &serde_json::json!({"boost": 1.0}), "peregrine").is_err());
    }

    /// For every field and lap count: one point per kart to go, in order,
    /// all before the final lap (or, in a one-lap race, before its end).
    #[test]
    fn the_schedule_leaves_two_for_the_final_lap() {
        let len = 1000.0;
        for karts in 2..=8usize {
            for laps in 1..=6u32 {
                for marks in [vec![], vec![330.0, 660.0], vec![250.0, 500.0, 750.0]] {
                    let p = schedule(karts, laps, len, &marks, 0.12);
                    assert_eq!(p.len(), karts.saturating_sub(2), "{karts} karts {laps} laps");
                    assert!(p.windows(2).all(|w| w[1] > w[0]), "{p:?}");
                    let end = if laps > 1 { (laps - 1) as f32 * len } else { len };
                    assert!(p.iter().all(|&x| x > 0.0 && x <= end + 0.5), "{karts} karts {laps} laps: {p:?}");
                }
            }
        }
        // One a lap when the laps allow: on the start line.
        assert_eq!(schedule(5, 4, len, &[], 0.12), vec![1000.0, 2000.0, 3000.0]);
        // Fewer karts than laps: on start lines spread out.
        assert!(schedule(4, 6, len, &[], 0.12).iter().all(|p| (p / len).fract() == 0.0));
        // More than one a lap: onto the sector lines where near.
        let p = schedule(8, 3, len, &[333.0, 667.0], 0.12);
        assert!(p.contains(&333.0) && p.contains(&1000.0), "{p:?}");
    }

    /// Run a field through its points: each point takes one kart, never
    /// one already out, and two are left. A wrecked kart sitting still is
    /// the one that goes.
    #[test]
    fn karts_go_one_at_a_time_and_two_are_left() {
        for karts in 3..=8usize {
            let laps = 3;
            let points = schedule(karts, laps, 1000.0, &[], 0.12);
            let mut at: Vec<f32> = (0..karts).map(|k| -6.0 * (k as f32 + 1.0)).collect();
            let mut out: Vec<usize> = Vec::new();
            let mut next = 0;
            // Kart 1 is wrecked and stops for a while at 200 m.
            for step in 0..4000 {
                for k in 0..karts {
                    if out.contains(&k) {
                        continue;
                    }
                    let stopped = k == 1 && at[k] > 200.0 && step < 900;
                    if !stopped {
                        at[k] += 1.0 + 0.01 * k as f32;
                    }
                }
                while let Some(&p) = points.get(next) {
                    let running: Vec<(usize, f32)> = (0..karts).filter(|k| !out.contains(k)).map(|k| (k, at[k])).collect();
                    let Some(k) = who_goes(&running, p) else { break };
                    assert!(!out.contains(&k));
                    out.push(k);
                    next += 1;
                }
            }
            assert_eq!(out.len(), karts - 2, "{karts}: {out:?}");
            if karts > 2 {
                assert_eq!(out[0], 1, "the wrecked kart goes first");
            }
        }
        assert_eq!(who_goes(&[(0, 10.0), (1, 5.0)], 1.0), None, "two always race on");
        assert_eq!(who_goes(&[(0, 10.0), (1, 5.0), (2, 3.0)], 6.0), None, "two still short");
        assert_eq!(who_goes(&[(0, 10.0), (1, 7.0), (2, 3.0)], 6.0), Some(2));
    }

    /// The bounty goes only to a lead held `hold_s`, never in the first
    /// `after_s`, and does not flicker as the lead swaps back and forth.
    #[test]
    fn the_bounty_waits_for_a_held_lead() {
        let mut b = Bounty::new(BountyParams::default());
        let dt = 0.1;
        let mut t = 0.0;
        while t < 9.9 {
            b.watch(Some(2), t, dt);
            t += dt;
        }
        assert_eq!(b.holder, None, "nobody in the first ten seconds");
        while t < 10.2 {
            b.watch(Some(2), t, dt);
            t += dt;
        }
        assert_eq!(b.holder, Some(2));
        // The lead swaps every second: the bounty stays put.
        for i in 0..40 {
            b.watch(Some(if (i / 10) % 2 == 0 { 3 } else { 2 }), t, dt);
            t += dt;
        }
        assert_eq!(b.holder, Some(2));
        for _ in 0..35 {
            b.watch(Some(3), t, dt);
            t += dt;
        }
        assert_eq!(b.holder, Some(3));
        assert_eq!(b.swaps, 2);
        assert!(!b.takes_items(3) && b.takes_items(2));
        // The leader home: nobody carries it.
        b.watch(None, t, dt);
        assert_eq!(b.holder, None);
    }

    #[test]
    fn a_hit_on_the_bounty_pays_once_a_while() {
        let mut b = Bounty::new(BountyParams::default());
        b.holder = Some(1);
        assert!(!b.pays(2, 3, 20.0), "not the holder");
        assert!(!b.pays(1, 1, 20.0), "not off itself");
        assert!(b.pays(2, 1, 20.0));
        assert!(!b.pays(2, 1, 21.0), "too soon again");
        assert!(b.pays(4, 1, 21.0), "another kart is paid");
        assert!(b.pays(2, 1, 22.5));
        assert_eq!(b.pays[2], 2);
    }

    /// The reversed grid: the table's last at the front, its leader at the
    /// back; a tie as the table broke it.
    #[test]
    fn the_grid_is_the_table_reversed() {
        // Points: 0 has 20, 3 has 15, 1 and 2 tied on 10 (2 placed better
        // last race, so ahead in the table), 4 on 0.
        let mut c = crate::cup::Cup::of("t", "T", vec![]);
        c.points = vec![20, 10, 10, 15, 0];
        c.results = vec![vec![0, 3, 2, 1, 4]];
        let table = c.table();
        assert_eq!(table.iter().map(|t| t.0).collect::<Vec<_>>(), vec![0, 3, 2, 1, 4]);
        let grid = reversed(&[1, 2, 3, 4, 0], &table);
        assert_eq!(grid, vec![4, 1, 2, 3, 0]);
        // A kart the table has not met keeps the front.
        assert_eq!(reversed(&[5, 1, 0], &[(0, 9), (1, 3)]), vec![5, 1, 0]);
    }

    #[test]
    fn low_gravity_is_only_in_the_air_off_ribbons() {
        assert_eq!(air_factor(1.0, 0.6, 0, false), 0.6);
        assert_eq!(air_factor(1.0, 0.6, 2, false), 1.0, "a wheel down: none");
        assert_eq!(air_factor(1.0, 0.6, 0, true), 1.0, "on a ribbon: none");
        assert_eq!(air_factor(0.3, 0.6, 0, false), 0.3, "in the course's own glide: the glide's");
        assert_eq!(air_factor(1.5, 0.6, 0, false), 0.6, "under the course's heavier air: ours");
        assert_eq!(air_factor(0.3, 0.6, 1, false), 0.3, "a wheel down in the glide: the glide's");
        let barred = LowGravity::new(GravityParams { courses: vec!["peregrine".into()], ..Default::default() }, "hemlow");
        assert!(!barred.live() && barred.air_gravity() == 1.0);
        let here = LowGravity::new(GravityParams { courses: vec!["peregrine".into()], ..Default::default() }, "peregrine");
        assert!(here.live() && here.air_gravity() < 1.0);
    }
}
