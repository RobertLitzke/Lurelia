//! The race's HUD: place, laps and times, the standings, the minimap, the
//! countdown and the results.

use super::arms::{Item, Slot, HULL};
use super::laps::AWAY_SECS;
use super::{Phase, Race, PODIUM_HOLD, WRONG_AFTER};
use crate::juice::{Pops, Slot as Part};
use crate::vehicle::bot::Track;
use crate::vehicle::draw::kart_colour;
use glam::Vec2;
use lur_ui::hud::Hud;

/// Seconds a split stays on the HUD.
const SPLIT_SECS: f32 = 3.0;

/// The circuit drawn small: its centreline in a unit square, north up.
pub(super) struct Map {
    dots: Vec<Vec2>,
    /// Each dot that runs under another stretch of the road (a bridge or a
    /// tunnel where the course crosses itself), left out so the road over
    /// it reads as passing over.
    under: Vec<bool>,
    centre: Vec2,
    span: f32,
}

impl Map {
    /// Dots enough to draw the line solid at any size the HUD uses.
    const DOTS: usize = 480;
    /// How near, in the unit square, a dot must be to where its stretch
    /// runs under another to be left out: the drawn road's width with its
    /// outline, and a little more, so the gap shows either side.
    const GAP: f32 = 0.075;
    /// How near two stretches' dots must be to count as crossing.
    const MEET: f32 = 0.012;
    /// How much higher that stretch must be, metres: less is a crossing
    /// on the level, drawn joined.
    const OVER: f32 = 2.5;

    pub(super) fn new(track: &Track) -> Map {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for p in &track.points {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let centre = (lo + hi) * 0.5;
        let span = (hi - lo).max_element().max(1.0) * 1.08;
        let mut m = Map {
            dots: Vec::new(),
            under: Vec::new(),
            centre,
            span,
        };
        let s_of = |i: usize| track.length * i as f32 / Self::DOTS as f32;
        m.dots = (0..Self::DOTS).map(|i| m.unit(track.at(s_of(i)).0)).collect();
        // Where the line crosses under another stretch: the two centrelines
        // meet (within a few metres) and the other is well above.
        let n = Self::DOTS;
        let crossing: Vec<usize> = (0..n)
            .filter(|&i| {
                let Some(h) = track.height_at(s_of(i)) else { return false };
                (0..n).any(|j| {
                    let round = (s_of(j) - s_of(i)).rem_euclid(track.length);
                    round.min(track.length - round) > 30.0 && m.dots[j].distance(m.dots[i]) < Self::MEET && track.height_at(s_of(j)).is_some_and(|hj| hj - h > Self::OVER)
                })
            })
            .collect();
        // The gap: the stretch either side of each crossing, as far as it
        // is within `GAP` of it.
        m.under = (0..n)
            .map(|k| {
                crossing.iter().any(|&c| {
                    let apart = (k as isize - c as isize).rem_euclid(n as isize) as usize;
                    apart.min(n - apart) < n / 10 && m.dots[k].distance(m.dots[c]) < Self::GAP
                })
            })
            .collect();
        m
    }

    /// A point on the ground (x, z) in the unit square.
    pub(super) fn unit(&self, p: Vec2) -> Vec2 {
        (p - self.centre) / self.span + Vec2::splat(0.5)
    }
}

/// `t` across the middle of a screen `w` wide.
fn centred(hud: &mut Hud, w: f32, y: f32, size: f32, c: [f32; 4], t: &str) {
    let tw = Hud::text_width(t, size);
    hud.label((w * 0.5 - tw * 0.5).floor(), y, size, c, t);
}

impl Race {
    /// On the walk down the grid: the kart on the screen, its name in its
    /// colour and what it drives, and how to skip.
    fn walk_hud(&self, seat: usize, hud: &mut Hud, w: f32, h: f32, s: f32) {
        let centre = |hud: &mut Hud, y: f32, size: f32, c: [f32; 4], t: &str| centred(hud, w, y, size, c, t);
        // At its end the walk settles on each person's own kart.
        let who = if self.walk_who < self.humans { seat } else { self.walk_who };
        let kart = match self.bot_of(who) {
            Some(i) => &self.bots[i].car.spec.title,
            None => &self.spec.title,
        };
        let [r, g, b, _] = kart_colour(who);
        centre(hud, h * 0.70, s * 3.4, [r, g, b, 1.0], self.name(who));
        centre(hud, h * 0.70 + 40.0 * s, s * 1.4, [1.0, 1.0, 1.0, 0.95], &kart.to_uppercase());
        centre(hud, h * 0.93, s, [0.85, 0.9, 0.95, 0.75], "SPACE SKIPS");
        if let Some(c) = &self.cup {
            centre(hud, h * 0.10, s * 1.3, [1.0, 1.0, 1.0, 0.95], &format!("{}  RACE {} OF {}", c.title, c.at + 1, c.len()));
        }
    }

    /// On the grid: the mutators on, each with what it does here, and the
    /// grid's order where REVERSE GRID set it.
    fn mutator_card(&self, seat: usize, hud: &mut Hud, w: f32, h: f32, s: f32) {
        if self.titles.is_empty() {
            return;
        }
        let gold = [1.0, 0.8, 0.2, 1.0];
        let lines: Vec<String> = if self.titles.len() == self.hooks.len() {
            self.titles
                .iter()
                .zip(&self.hooks)
                .map(|(t, hk)| match hk.card(self) {
                    Some(c) => format!("{}: {c}", t.to_uppercase()),
                    None => t.to_uppercase(),
                })
                .collect()
        } else {
            vec![self.titles.join(", ").to_uppercase()]
        };
        // Low on the left, clear of the controls line and the rocket meter.
        let (x0, mut y) = (24.0 * s, h * 0.45);
        let wide = lines.iter().map(|l| Hud::text_width(l, s * 1.2)).fold(Hud::text_width("MUTATORS", s * 1.6), f32::max);
        let rows = lines.len() as f32 + if self.reverse_grid() { 2.0 } else { 0.0 };
        hud.rect(x0 - 8.0 * s, y - 8.0 * s, wide + 16.0 * s, 26.0 * s + rows * 15.0 * s + 6.0 * s, [0.0, 0.0, 0.0, 0.45]);
        hud.label(x0, y, s * 1.6, gold, "MUTATORS");
        y += 24.0 * s;
        for l in &lines {
            hud.label(x0, y, s * 1.2, [1.0, 1.0, 1.0, 0.95], l);
            y += 15.0 * s;
        }
        if self.reverse_grid() {
            y += 6.0 * s;
            hud.label(x0, y, s * 1.0, [0.85, 0.9, 0.95, 0.9], "GRID, FRONT FIRST");
            y += 13.0 * s;
            let mut x = x0;
            for (i, &k) in self.grid.iter().enumerate() {
                let t = format!("{} {}", i + 1, self.name(k));
                let ink = if k == seat { gold } else { kart_colour(k) };
                hud.label(x, y, s * 1.1, ink, &t);
                x += Hud::text_width(&t, s * 1.1) + 9.0 * s;
            }
        }
        let _ = w;
    }

    /// Whether REVERSE GRID is on.
    pub(super) fn reverse_grid(&self) -> bool {
        self.hooks.iter().any(|hk| hk.name() == super::mutators::ReverseGrid::NAME)
    }

    /// The rocket start's window under the countdown, `t` seconds before GO:
    /// a bar of the last three seconds, red while the throttle is too early,
    /// amber for a clean start and green for the rocket, a mark at now, and
    /// once the throttle is down, what it will give.
    fn rocket_meter(&self, seat: usize, hud: &mut Hud, t: f32, w: f32, h: f32, s: f32) {
        if t > 3.0 {
            return;
        }
        let seg = 70.0 * s;
        let (x0, y, bar) = ((w - 3.0 * seg) * 0.5, h * 0.16 + 64.0 * s, 8.0 * s);
        let zone = |left: f32| {
            if left > 2.0 {
                0
            } else if left > 1.0 {
                1
            } else {
                2
            }
        };
        let inks = [[1.0, 0.25, 0.2], [1.0, 0.7, 0.2], [0.3, 1.0, 0.45]];
        for (k, ink) in inks.iter().enumerate() {
            let lit = if zone(t) == k { 0.75 } else { 0.28 };
            hud.rect(x0 + k as f32 * seg + 1.0 * s, y, seg - 2.0 * s, bar, [ink[0], ink[1], ink[2], lit]);
        }
        let x_at = |left: f32| x0 + (3.0 - left.clamp(0.0, 3.0)) / 3.0 * 3.0 * seg;
        if let Some(from) = self.pilots[seat].gas_from {
            let [r, g, b] = inks[zone(from)];
            let (a, z) = (x_at(from), x_at(t));
            hud.rect(a, y - 2.0 * s, (z - a).max(2.0 * s), bar + 4.0 * s, [r, g, b, 1.0]);
            let said = ["TOO EARLY", "CLEAN START", "ROCKET START"][zone(from)];
            hud.text(x0 + 3.0 * seg + 10.0 * s, y - 3.0 * s, s * 1.2, [r, g, b, 1.0], said);
        }
        hud.rect(x_at(t) - 1.5 * s, y - 5.0 * s, 3.0 * s, bar + 10.0 * s, [1.0, 1.0, 1.0, 0.95]);
    }

    /// Person `seat`'s whole HUD (`Activity::hud`).
    pub(super) fn draw_hud(&self, seat: usize, hud: &mut Hud, pops: &Pops, w: f32, h: f32, s: f32) {
        let p = &self.pilots[seat];
        let me = &p.laps;
        let white = [1.0, 1.0, 1.0, 0.95];
        let dim = [0.85, 0.9, 0.95, 0.85];
        let warm = [1.0, 0.82, 0.35, 1.0];
        let centre = |hud: &mut Hud, y: f32, size: f32, c: [f32; 4], t: &str| {
            let tw = Hud::text_width(t, size);
            hud.label((w * 0.5 - tw * 0.5).floor(), y, size, c, t);
        };
        let n = self.karts();
        let edge = w - 24.0;
        if self.podium.is_some() {
            self.draw_podium(seat, hud, pops, w, h, s);
            return;
        }
        // Place, top right: the ordinal large, out of how many beside it on
        // the same baseline; in a trial, where there is no place, its name.
        let (big, small) = (s * 3.2, s * 1.4);
        if self.trial() {
            let t = "TIME TRIAL";
            hud.label((edge - Hud::text_width(t, small * 1.4)).floor(), 20.0 + 6.4 * (big - small), small * 1.4, warm, t);
        } else {
            let of = format!("/{n}");
            let place = ordinal(self.position(seat));
            let ow = Hud::text_width(&of, small);
            hud.label((edge - ow).floor(), 20.0 + 6.4 * (big - small), small, dim, &of);
            // A new place grows and slides in, its right edge where it was.
            let pop = pops.at(Part::Place);
            let size = big * pop.scale;
            let y = 20.0 - 3.2 * (size - big) + pop.slide * s;
            // Its medal's colour, or a rival's as it changes.
            let medal = match self.position(seat) {
                1 => [1.0, 0.82, 0.2],
                2 => [0.75, 0.85, 0.95],
                3 => [0.95, 0.6, 0.3],
                _ => [0.45, 0.75, 1.0],
            };
            let [r, g, b, _] = pop.over([medal[0], medal[1], medal[2], 1.0]);
            pops.words(hud, (edge - ow - pops.width(&place, size) - 9.0 * s).floor(), y, size, Some([r, g, b]), white, &place);
        }
        let right = |hud: &mut Hud, y: f32, size: f32, c: [f32; 4], t: &str| {
            let tw = Hud::text_width(t, size);
            hud.label((edge - tw).floor(), y, size, c, t);
        };
        // The lap and the standings give way to the results board, which
        // has them all.
        let board = matches!(self.phase, Phase::Done(_)) && !self.trial();
        if !board {
            // The lap, the race clock, and the last and best laps.
            let lap = me.lap(self.track.length, self.laps);
            let mut y = 20.0 + 34.0 * s;
            if lap == self.laps && self.laps > 1 && me.finish.is_none() {
                right(hud, y, s * 1.4, warm, "FINAL LAP");
            } else {
                right(hud, y, s * 1.4, white, &format!("LAP {lap}/{}", self.laps));
            }
            y += 16.0 * s;
            // Under a cup's sky by the lap, the next lap's weather once a third
            // of this one is left, where it will change.
            if let (Some(plan), None) = (&self.sky, me.finish) {
                let into = me.progress - (lap - 1) as f32 * self.track.length;
                let (now, next) = (plan.lap(lap), plan.lap(lap + 1));
                if let (Some(a), Some(b), true) = (now, next, lap < self.laps && into > self.track.length * 2.0 / 3.0) {
                    if a.kind != b.kind {
                        right(hud, y, s * 1.1, [0.7, 0.85, 1.0, 0.95], &format!("NEXT LAP {}", b.kind.name().to_uppercase()));
                        y += 12.0 * s;
                    }
                }
            }
            right(hud, y, s * 1.3, white, &clock(me.finish.unwrap_or(self.clock), 1));
            y += 15.0 * s;
            if let (Some(last), Some(best)) = (p.times.last(), self.best_lap(seat)) {
                let bright = [0.92, 0.95, 1.0, 0.92];
                right(hud, y, s * 1.1, bright, &format!("LAST {}", clock(*last, 1)));
                y += 12.0 * s;
                right(hud, y, s * 1.1, bright, &format!("BEST {}", clock(best, 1)));
                y += 12.0 * s;
            }
            // A trial: the lap the ghost drives.
            if let Some(g) = self.trial_ghost() {
                right(hud, y, s * 1.1, [0.75, 0.95, 1.0, 0.92], &format!("GHOST {}", clock(g.lap, 2)));
                y += 12.0 * s;
            }
            // The last split or lap against the best, for a few seconds: green
            // quicker, red slower.
            if let Some((d, at)) = p.split {
                if self.clock - at < SPLIT_SECS {
                    let (ink, sign) = if d <= 0.0 { ([0.45, 1.0, 0.5, 1.0], "-") } else { ([1.0, 0.42, 0.36, 1.0], "+") };
                    right(hud, y, s * 1.3, ink, &format!("{sign}{:.2}", d.abs()));
                    y += 15.0 * s;
                }
            }
            if !self.trial() {
                self.standings_panel(seat, hud, edge, y + 6.0 * s, s, white, warm);
                // The mutators' own lines under it: the next elimination,
                // who carries the bounty.
                let mut y = y + 6.0 * s + 13.0 * s * self.karts() as f32 + 10.0 * s;
                if matches!(self.phase, Phase::Racing) {
                    // Large on a dark bar each, to read over a bright sky.
                    let size = s * 1.6;
                    for hk in &self.hooks {
                        for (text, ink) in hk.hud(self, seat) {
                            let tw = Hud::text_width(&text, size);
                            hud.rect(edge - tw - 6.0 * s, y - 3.0 * s, tw + 9.0 * s, 17.0 * s, [0.0, 0.0, 0.0, 0.45]);
                            right(hud, y, size, ink, &text);
                            y += 20.0 * s;
                        }
                    }
                }
            }
        }
        // Out of an ELIMINATION race, watching the leader.
        if p.watching {
            let red = [1.0, 0.3, 0.25, 1.0];
            let place = self.standings().iter().position(|r| r.0 == seat).map_or(0, |i| i + 1);
            centre(hud, h * 0.22, s * 3.4, red, "YOU ARE OUT");
            centre(hud, h * 0.22 + 44.0 * s, s * 2.0, warm, &ordinal(place));
            centre(hud, h - 40.0 * s, s * 1.2, white, "WATCHING THE LEADER   ENTER FOR THE RESULTS");
        }
        self.minimap(seat, hud, w, h, s);
        let red = [1.0, 0.36, 0.26, 1.0];
        if p.wrong > WRONG_AFTER && me.finish.is_none() {
            if self.clock.fract() < 0.65 {
                centre(hud, h * 0.38, s * 3.0, red, "WRONG WAY");
            }
            // Which way to turn round, the shorter way.
            let turn = if (p.wrong_turn < 0.0) != self.mirror { "<<  TURN LEFT" } else { "TURN RIGHT  >>" };
            centre(hud, h * 0.38 + 34.0 * s, s * 1.4, white, turn);
        }
        // Off the road: a word once the kart is 2 m past the road's edge
        // (a wheel over the kerb is no news), and far out of bounds the
        // countdown to being put back on the track.
        if let (Some(pl), None) = (me.place, me.finish) {
            let half = self.track.width_at(pl.s) * 0.5;
            if me.away > 0.0 {
                let left = (AWAY_SECS - me.away).ceil().max(1.0) as u32;
                centre(hud, h * 0.52, s * 2.0, red, &format!("RETURN TO TRACK  {left}"));
            } else if pl.off.abs() > half + 2.0 && !matches!(self.phase, Phase::Grid(_)) {
                centre(hud, h * 0.58, s * 1.3, warm, "OFF TRACK");
            }
        }
        // Home, the player drives no more: only the results.
        let home = me.finish.is_some();
        if !home {
            // A trial has no items to carry.
            if !self.trial() && self.walk.is_none() {
                self.slot_panel(seat, hud, h, s, white, dim);
            }
            // Speed, bottom centre, and the polish under the player when
            // there is any.
            if self.walk.is_none() {
                centre(hud, h - 34.0 * s, s * 1.6, white, &format!("{:.0} KM/H", p.speed.abs() * 3.6));
            }
        }
        // Karts behind, along the bottom (behind.rs): only while racing.
        self.draw_behind(seat, hud, w, h, s);
        if p.my_polish > 1.0005 && !home {
            centre(hud, h - 20.0 * s, s * 0.9, [0.8, 0.85, 0.95, 0.85], &format!("POLISH +{:.1}%", (p.my_polish - 1.0) * 100.0));
        }
        let pips = match p.tier {
            0 if p.boosting => "BOOST".to_string(),
            0 => String::new(),
            t => format!("DRIFT {}", "*".repeat(t as usize)),
        };
        if !home && !pips.is_empty() {
            let pop = pops.at(Part::Drift);
            let size = s * 1.2 * pop.scale;
            // A drift's in the colour of its smoke, a boost's in amber.
            let ink = match p.tier {
                0 => [1.0, 0.65, 0.2, 1.0],
                t => {
                    let [r, g, b] = crate::vehicle::draw::drift_colour(0, t).map(|c| c as f32 / 255.0);
                    [r, g, b, 1.0]
                }
            };
            let [r, g, b, _] = pop.over(ink);
            pops.words(hud, (w - pops.width(&pips, size)) * 0.5, h - 50.0 * s, size, Some([r, g, b]), pop.over(warm), &pips);
        } else if !home && self.drafting(seat) {
            centre(hud, h - 50.0 * s, s * 1.2, [0.7, 0.9, 1.0, 0.95], "SLIPSTREAM");
        }
        match self.phase {
            Phase::Grid(_) if self.walk.is_some() => {
                self.walk_hud(seat, hud, w, h, s);
                self.mutator_card(seat, hud, w, h, s);
            }
            Phase::Grid(t) => {
                self.mutator_card(seat, hud, w, h, s);
                self.rocket_meter(seat, hud, t, w, h, s);
                let left = t.ceil() as u32;
                let say = if left > 3 { "READY".to_string() } else { left.to_string() };
                // Above where the gantry's lights stand from the grid.
                let pop = pops.at(Part::Count);
                // The count is the rocket start's cue: red and amber while
                // the throttle is too early, the rocket meter's colours, then
                // "1" green, bigger and throbbing, the moment to put it down.
                let go = if left == 1 { 1.3 + 0.08 * (std::f32::consts::TAU * 3.0 * (1.0 - t)).cos() } else { 1.0 };
                let size = s * 4.0 * pop.scale * go;
                let count = match left {
                    3 => [1.0, 0.25, 0.2],
                    2 => [1.0, 0.7, 0.2],
                    1 => [0.3, 1.0, 0.45],
                    _ => [0.6, 0.85, 1.0],
                };
                pops.words(hud, (w - pops.width(&say, size)) * 0.5, h * 0.16 - 3.2 * (size - s * 4.0), size, Some(count), pop.over(warm), &say);
                if self.trial() {
                    centre(hud, h * 0.16 + 44.0 * s, s, dim, "W DRIVE  A D STEER  SPACE HOP, HOLD TO DRIFT  SHIFT BOOSTS  BACKSPACE STARTS OVER");
                    let ghost = match (self.trial_ghost(), self.trial_follows()) {
                        (Some(g), _) => format!("GHOST LAP {}", clock(g.lap, 2)),
                        (None, true) => "NO GHOST YET: YOUR BEST LAP BECOMES ONE".to_string(),
                        (None, false) => "NO GHOST".to_string(),
                    };
                    centre(hud, h * 0.16 - 22.0 * s, s * 1.3, white, &format!("TIME TRIAL  {ghost}"));
                } else {
                    centre(
                        hud,
                        h * 0.16 + 44.0 * s,
                        s,
                        dim,
                        "W DRIVE  A D STEER  SPACE HOP, HOLD TO DRIFT  LEFT MOUSE USES THE ITEM, RIGHT THROWS IT AHEAD  SHIFT BOOSTS",
                    );
                }
                if let Some(c) = &self.cup {
                    centre(hud, h * 0.16 - 22.0 * s, s * 1.3, white, &format!("{}  RACE {} OF {}", c.title, c.at + 1, c.len()));
                }
            }
            Phase::Racing => {}
            Phase::Done(_) if self.trial() => self.trial_results(seat, hud, w, h, s, white, dim, warm),
            Phase::Done(since) => self.draw_board(seat, hud, pops, w, h, s, since),
        }
    }

    /// A trial's end: each lap against the ghost, the run against the best
    /// run, and Enter to go again.
    #[allow(clippy::too_many_arguments)]
    fn trial_results(&self, seat: usize, hud: &mut Hud, w: f32, h: f32, s: f32, white: [f32; 4], dim: [f32; 4], warm: [f32; 4]) {
        let at = |hud: &mut Hud, x: f32, y: f32, size: f32, c: [f32; 4], t: &str| {
            let tw = Hud::text_width(t, size);
            hud.label((x - tw * 0.5).floor(), y, size, c, t);
        };
        let mid = w * 0.5;
        let y0 = h * 0.26;
        let p = &self.pilots[seat];
        let me = &p.laps;
        let n = p.times.len();
        let (bw, bh) = (220.0 * s, (90.0 + 14.0 * n as f32) * s);
        hud.rect((mid - bw * 0.5).floor(), y0 - 8.0 * s, bw, bh, [0.0, 0.0, 0.0, 0.5]);
        at(hud, mid, y0, s * 1.8, white, "TIME TRIAL");
        let best = self.best_lap(seat);
        let ghost = self.trial_best();
        for (k, t) in p.times.iter().enumerate() {
            let ink = if Some(*t) == best { warm } else { white };
            at(hud, mid, y0 + (22.0 + 14.0 * k as f32) * s, s * 1.2, ink, &format!("LAP {}  {}", k + 1, clock(*t, 2)));
        }
        let mut y = y0 + (26.0 + 14.0 * n as f32) * s;
        if let Some(run) = me.finish {
            at(hud, mid, y, s * 1.2, white, &format!("TOTAL  {}", clock(run, 2)));
            y += 14.0 * s;
        }
        let green = [0.45, 1.0, 0.5, 1.0];
        if let Some(g) = ghost {
            let new = best.is_some_and(|b| (b - g.lap).abs() < 1e-4);
            let (ink, words) = if new {
                (green, format!("NEW BEST LAP  {}", clock(g.lap, 2)))
            } else {
                (dim, format!("BEST LAP  {}", clock(g.lap, 2)))
            };
            at(hud, mid, y, s * 1.1, ink, &words);
            y += 12.0 * s;
            if let Some(t) = g.total {
                let new = me.finish.is_some_and(|r| (r - t).abs() < 1e-4);
                at(
                    hud,
                    mid,
                    y,
                    s * 1.1,
                    if new { green } else { dim },
                    &format!("{}BEST TRIAL  {}", if new { "NEW " } else { "" }, clock(t, 2)),
                );
            }
        }
        at(hud, mid, y0 + bh + 2.0 * s, s, dim, "ENTER TO GO AGAIN");
    }

    /// A finished cup: the top three on their steps, where the player came,
    /// and Enter back to the cups.
    fn draw_podium(&self, seat: usize, hud: &mut Hud, pops: &Pops, w: f32, h: f32, s: f32) {
        let Some(c) = &self.cup else { return };
        let white = [1.0, 1.0, 1.0, 0.95];
        let dim = [0.85, 0.9, 0.95, 0.85];
        let at = |hud: &mut Hud, x: f32, y: f32, size: f32, c: [f32; 4], t: &str| {
            let tw = Hud::text_width(t, size);
            hud.label((x - tw * 0.5).floor(), y, size, c, t);
        };
        hud.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, 0.35]);
        let mid = w * 0.5;
        at(hud, mid, h * 0.14, s * 2.6, [1.0, 0.82, 0.35, 1.0], &c.title);
        let mut under: Vec<String> = Vec::new();
        if self.mirror {
            under.push("MIRROR".into());
        }
        if !self.titles.is_empty() {
            under.push(self.titles.join(", ").to_uppercase());
        }
        if !under.is_empty() {
            at(hud, mid, h * 0.14 + 30.0 * s, s * 1.2, dim, &under.join("   "));
        }
        // The steps: second on the left, first in the middle, third on the
        // right, each kart's colour on its front.
        let table = c.table();
        let step_w = 70.0 * s;
        let base = h * 0.7;
        let since = self.podium.unwrap_or(0.0);
        for (place, (x, tall)) in [(0usize, (mid, 90.0)), (1, (mid - step_w - 4.0 * s, 62.0)), (2, (mid + step_w + 4.0 * s, 44.0))] {
            let Some(&(who, pts)) = table.get(place) else { continue };
            // Third up first, then second, then first.
            if pops.reveal && since < 0.25 * (2 - place) as f32 {
                continue;
            }
            let top = base - tall * s;
            hud.rect((x - step_w * 0.5).floor(), top, step_w, tall * s, [0.08, 0.06, 0.1, 0.85]);
            hud.rect((x - step_w * 0.5).floor(), top, step_w, 4.0 * s, kart_colour(who));
            at(hud, x, top + 12.0 * s, s * 2.2, white, &(place + 1).to_string());
            let name_ink = if who == seat { [1.0, 0.82, 0.35, 1.0] } else { white };
            at(hud, x, top - 26.0 * s, s * 1.4, name_ink, self.name(who));
            at(hud, x, top - 12.0 * s, s * 1.0, dim, &format!("{pts} PTS"));
        }
        let (place, pts) = c.standing_of(seat);
        let (ink, words) = match place {
            1 => ([1.0, 0.82, 0.2, 1.0], "GOLD TROPHY".to_string()),
            2 => ([0.75, 0.85, 0.95, 1.0], "SILVER TROPHY".to_string()),
            3 => ([0.95, 0.6, 0.3, 1.0], "BRONZE TROPHY".to_string()),
            _ => (dim, format!("{} PLACE, NO TROPHY THIS TIME", ordinal(place))),
        };
        at(hud, mid, base + 14.0 * s, s * 2.0, ink, &words);
        at(hud, mid, base + 36.0 * s, s * 1.1, dim, &format!("{pts} POINTS OVER {} RACES", c.len()));
        if since >= PODIUM_HOLD {
            at(hud, mid, base + 54.0 * s, s, dim, "ENTER FOR THE CUPS");
        }
    }

    /// What the player carries, bottom left: the item in its colour and the
    /// uses left, and the shield or
    /// overdrive while either is on. With `KART_ARMS=all`, how to pick.
    fn slot_panel(&self, seat: usize, hud: &mut Hud, h: f32, s: f32, white: [f32; 4], dim: [f32; 4]) {
        let (x0, y0) = (24.0, h - 62.0 * s);
        // With nothing carried the button ram dashes: ready, or the seconds
        // until it is.
        let cd = self.harm.get(seat).map_or(0.0, |h| h.dash_cd);
        let perk = self.perk(seat);
        let (label, colour, left) = match self.slots.get(seat).copied().unwrap_or(Slot::Empty) {
            Slot::Empty if !perk.rams() => ("EMPTY".to_string(), [0.6, 0.6, 0.6, 0.6], None),
            Slot::Empty if cd > 0.0 => (format!("RAM DASH {}", cd.ceil() as u32), [0.6, 0.6, 0.6, 0.6], None),
            Slot::Empty => ("RAM DASH".to_string(), [0.95, 0.95, 0.95, 0.9], None),
            Slot::Have(i, n) => (i.name().to_string(), i.colour(), (i.uses(&self.arms.rules) > 1).then_some(n)),
        };
        let hh = 30.0 * s;
        let w = (96.0 * s).max(Hud::text_width(&label, s * 1.5) + 46.0 * s);
        hud.rect(x0, y0, w, hh, [0.0, 0.0, 0.0, 0.35]);
        hud.rect(x0, y0, 5.0 * s, hh, colour);
        hud.label(x0 + 10.0 * s, y0 + 6.0 * s, s * 1.5, white, &label);
        if let Some(n) = left {
            let t = format!("x{n}");
            hud.label(x0 + w - Hud::text_width(&t, s * 1.2) - 6.0 * s, y0 + 8.0 * s, s * 1.2, dim, &t);
        }
        // A driver with two slots: the second item beside the first,
        // smaller, next up.
        if perk.slots > 1 {
            let (t, c) = match self.spare.get(seat).copied().unwrap_or(Slot::Empty) {
                Slot::Have(i, _) => (i.name().to_string(), i.colour()),
                Slot::Empty => ("2ND".to_string(), [0.6, 0.6, 0.6, 0.6]),
            };
            let (sx, sh) = (x0 + w + 4.0 * s, 20.0 * s);
            let sw = Hud::text_width(&t, s * 1.0) + 16.0 * s;
            hud.rect(sx, y0 + hh - sh, sw, sh, [0.0, 0.0, 0.0, 0.35]);
            hud.rect(sx, y0 + hh - sh, 3.0 * s, sh, c);
            hud.label(sx + 8.0 * s, y0 + hh - sh + 5.0 * s, s * 1.0, if c[3] < 0.7 { dim } else { white }, &t);
        }
        let h0 = self.harm.get(seat).copied().unwrap_or_default();
        // The hull, under the slot: four segments, a quarter of it each,
        // green to amber to red as it goes, blinking while it is hit, and
        // what is left as a number.
        let dy = y0 + hh + 4.0 * s;
        let dh = 6.0 * s;
        let left = h0.hull() / HULL;
        let ink = match h0.wear() {
            0 => [0.45, 0.95, 0.5, 0.95],
            1 => [0.85, 0.95, 0.35, 0.95],
            2 => [1.0, 0.7, 0.2, 0.95],
            _ => [1.0, 0.3, 0.22, 0.95],
        };
        let ink = if h0.flashing() { [1.0, 1.0, 1.0, 1.0] } else { ink };
        let gap = 2.0 * s;
        let seg = (w - 3.0 * gap) / 4.0;
        for i in 0..4 {
            let x = x0 + i as f32 * (seg + gap);
            hud.rect(x, dy, seg, dh, [0.0, 0.0, 0.0, 0.35]);
            let fill = (left * 4.0 - i as f32).clamp(0.0, 1.0);
            if fill > 0.0 {
                hud.rect(x, dy, seg * fill, dh, ink);
            }
        }
        let text = if h0.wreck > 0.0 { "WRECKED".to_string() } else { format!("HULL {:.0}", h0.hull().ceil()) };
        hud.label(x0, dy + dh + 2.0 * s, s * 0.9, if h0.wear() >= 3 { ink } else { dim }, &text);
        // With nothing carried and the hull dented, the right button mends.
        if self.slots.get(seat) == Some(&Slot::Empty) && h0.damage > 0.0 && h0.wreck <= 0.0 {
            let t = if cd > 0.0 {
                format!("MEND {}", cd.ceil() as u32)
            } else {
                let button = if perk.rams() { "RIGHT" } else { "FIRE" };
                format!("{button}: MEND +{:.0}", self.arms.rules.mend * perk.mend)
            };
            let mend = if cd > 0.0 { [0.6, 0.6, 0.6, 0.6] } else { Item::Repair.colour() };
            hud.label(x0, dy + dh + 13.0 * s, s * 0.9, mend, &t);
        }
        let mut y = y0 - 14.0 * s;
        if h0.shield > 0.0 {
            hud.label(x0, y, s * 1.1, Item::Shield.colour(), &format!("SHIELD {:.0}", h0.shield.ceil()));
            y -= 12.0 * s;
        }
        if h0.over > 0.0 {
            hud.label(x0, y, s * 1.1, Item::Overdrive.colour(), &format!("OVERDRIVE {:.0}", h0.over.ceil()));
        }
        if self.arms.all {
            hud.label(x0, dy + dh + 13.0 * s, s * 0.9, dim, "1-5 PICK  LEFT MOUSE FIRES");
        }
    }

    /// The running order, under the lap times at the right edge: each car's
    /// place, colour and name, and how far it is behind the one in front,
    /// in seconds at the last checkpoint both passed (a finisher shows its
    /// time).
    fn standings_panel(&self, seat: usize, hud: &mut Hud, edge: f32, y0: f32, s: f32, white: [f32; 4], warm: [f32; 4]) {
        let rows = self.standings();
        let (size, line) = (s * 1.1, 13.0 * s);
        let pw = 96.0 * s;
        let x0 = edge - pw;
        hud.rect(x0 - 6.0 * s, y0 - 4.0 * s, pw + 6.0 * s, line * rows.len() as f32 + 6.0 * s, [0.0, 0.0, 0.0, 0.3]);
        for (k, &(who, _, fin)) in rows.iter().enumerate() {
            let y = y0 + k as f32 * line;
            let out = self.is_gone(who);
            let ink = if who == seat { warm } else if out { [1.0, 0.4, 0.35, 0.8] } else { white };
            let chip = 6.0 * s;
            hud.rect(x0, y + 1.0 * s, chip, chip, kart_colour(who));
            hud.label(x0 + chip + 4.0 * s, y, size, ink, &format!("{} {}", k + 1, self.name(who)));
            let gap = match (fin, k) {
                (Some(_), _) if out => "OUT".to_string(),
                (Some(t), _) => clock(t, 1),
                (None, 0) => String::new(),
                (None, _) => self.check_gap(rows[k - 1].0, who).map_or(String::new(), |g| format!("+{:.1}", g.max(0.0))),
            };
            if !gap.is_empty() {
                let gw = Hud::text_width(&gap, size);
                hud.label((edge - gw).floor(), y, size, ink, &gap);
            }
        }
    }

    /// The circuit small in the bottom right corner, north up, with every
    /// car on it in its colour and the seat's own drawn largest, on top.
    fn minimap(&self, seat: usize, hud: &mut Hud, w: f32, h: f32, s: f32) {
        let m = (96.0 * s).min(h * 0.3).floor();
        let (x0, y0) = (w - m - 24.0, h - m - 24.0);
        // Mirrored, the map turns over with the world on the screen.
        let at = |u: Vec2| {
            let x = if self.mirror { 1.0 - u.x } else { u.x };
            (x0 + x * m, y0 + u.y * m)
        };
        let dot = |hud: &mut Hud, (x, y): (f32, f32), d: f32, c: [f32; 4]| hud.rect((x - d * 0.5).floor(), (y - d * 0.5).floor(), d, d, c);
        let road = (2.5 * s).max(3.0);
        // The road, with a gap in it where it runs under itself.
        let shown = || self.map.dots.iter().zip(&self.map.under).filter(|(_, u)| !**u).map(|(d, _)| *d);
        for u in shown() {
            dot(hud, at(u), road + 2.0 * s, [0.0, 0.0, 0.0, 0.55]);
        }
        for u in shown() {
            dot(hud, at(u), road, [0.93, 0.93, 0.9, 0.9]);
        }
        // Boost pads, orange along the road.
        for &(from, side, len) in &self.track.pads {
            let mut d = 0.0;
            while d <= len {
                let (q, dir) = self.track.at(from + d);
                let q = q + Vec2::new(-dir.y, dir.x) * side;
                dot(hud, at(self.map.unit(q)), road * 0.8, [1.0, 0.5, 0.08, 1.0]);
                d += 2.0;
            }
        }
        // The checkpoints, as dark ticks on the line.
        let every = self.check_every;
        let mut c = every;
        while c < self.track.length - every * 0.5 {
            let (q, _) = self.track.at(c);
            // Not in a crossing's gap.
            let k = ((c / self.track.length * Map::DOTS as f32) as usize).min(Map::DOTS - 1);
            if !self.map.under[k] {
                dot(hud, at(self.map.unit(q)), road + 1.0 * s, [0.2, 0.2, 0.25, 0.9]);
            }
            c += every;
        }
        // Each row of pickups, as a bar across the road.
        let mut rows: Vec<f32> = self.box_at.iter().map(|b| b.0).collect();
        rows.sort_by(f32::total_cmp);
        rows.dedup_by(|a, b| (*a - *b).abs() < 8.0);
        for &r in &rows {
            let (q, dir) = self.track.at(r);
            let across = Vec2::new(-dir.y, dir.x);
            // A little wider than the road, so it shows past the outline.
            let half = self.track.width_at(r) * 0.5 + 4.0;
            let mut o = -half;
            while o <= half {
                dot(hud, at(self.map.unit(q + across * o)), road * 0.9, [0.35, 0.85, 1.0, 1.0]);
                o += 1.0;
            }
        }
        // The start line, as a little chequer.
        let (sx, sy) = at(self.map.dots[0]);
        let q = (1.6 * s).max(2.0);
        for (i, j) in [(0.0f32, 0.0f32), (1.0, 1.0)] {
            hud.rect((sx - q + i * q).floor(), (sy - q + j * q).floor(), q, q, [0.05, 0.05, 0.05, 1.0]);
        }
        // The mutators' points round the lap (the next elimination), as a
        // thick bar across the road in their colour.
        for hk in &self.hooks {
            for (r, ink) in hk.map_points(self) {
                let (q, dir) = self.track.at(r);
                let across = Vec2::new(-dir.y, dir.x);
                let half = self.track.width_at(r) * 0.5 + 10.0;
                let mut o = -half;
                while o <= half {
                    dot(hud, at(self.map.unit(q + across * o)), road * 1.6, ink);
                    o += 1.0;
                }
            }
        }
        for (i, b) in self.bots.iter().enumerate().rev() {
            if self.is_gone(self.bot_k(i)) {
                continue;
            }
            let p = at(self.map.unit(Vec2::new(b.car.pos().x, b.car.pos().z)));
            dot(hud, p, 5.5 * s, [0.0, 0.0, 0.0, 0.8]);
            dot(hud, p, 4.0 * s, kart_colour(self.bot_k(i)));
        }
        // The other people as the rivals are, then this seat's own.
        for (h, pl) in self.pilots.iter().enumerate().filter(|(h, _)| *h != seat) {
            let p = at(self.map.unit(pl.my_pos));
            dot(hud, p, 5.5 * s, [0.0, 0.0, 0.0, 0.8]);
            dot(hud, p, 4.0 * s, kart_colour(h));
        }
        let p = at(self.map.unit(self.pilots[seat].my_pos));
        dot(hud, p, 7.5 * s, [1.0, 1.0, 1.0, 0.95]);
        dot(hud, p, 5.5 * s, kart_colour(seat));
    }
}

pub(super) fn ordinal(n: usize) -> String {
    let tail = match n {
        1 => "ST",
        2 => "ND",
        3 => "RD",
        _ => "TH",
    };
    format!("{n}{tail}")
}

/// Seconds as minutes:seconds, the seconds to `places` decimal places:
/// "1:23.4" on the race's HUD, "1:02.35" on a course card.
pub fn clock(t: f32, places: usize) -> String {
    format!("{}:{:0w$.p$}", (t / 60.0).floor() as u32, t % 60.0, w = places + 3, p = places)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_reads_minutes_and_tenths() {
        assert_eq!(clock(83.45, 1), "1:23.4");
        assert_eq!(clock(62.35, 2), "1:02.35");
        assert_eq!(ordinal(2), "2ND");
    }
}
