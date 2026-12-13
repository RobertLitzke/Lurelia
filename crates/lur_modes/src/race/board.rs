//! What a race keeps for its end, and the end itself: the cup's sky by the
//! lap (sky.rs) as the race steps it, each kart's numbers for the results
//! (tally.rs), and the results board, staged as the arena's is
//! (shooter/round.rs): the winner, the rows from last to first with their
//! times counting up, the awards one by one, then the player's own numbers.
//! Tab turns to every kart's numbers. A cup's last race stages its table
//! and podium the same way.

use super::hud::{clock, ordinal};
use super::{sky, Phase, Race, Wheel, RUN_IN};
use crate::juice::{Pops, RaceMoment as Moment, Reveal};
use crate::vehicle::bot::Style;
use crate::vehicle::draw::kart_colour;
use lur_ui::hud::Hud;

/// When the board's parts come in, seconds after everybody playing is
/// home: the headline, then the rows from last place up (each sliding in
/// over `ROW_IN`, its time counting up over `COUNT_S`), the awards a beat
/// after the last row, and the player's own numbers after the awards.
const HEAD_AT: f32 = 0.45;
const ROW_AFTER: f32 = 0.9;
const ROW_GAP: f32 = 0.16;
const ROW_IN: f32 = 0.22;
const COUNT_S: f32 = 0.7;
const AWARD_AFTER: f32 = 0.5;
const AWARD_GAP: f32 = 0.45;
/// The podium's steps, third first, and its trophy line.
const STEP_GAP: f32 = 0.25;
const TROPHY_AT: f32 = 0.9;

/// One kart's line on the board, in finishing order.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Line {
    pub who: usize,
    pub time: Option<f32>,
    pub best: Option<(f32, usize)>,
    /// Places gained from the grid (negative lost).
    pub gained: i32,
    pub hits: u32,
    pub drift: f32,
    pub air: f32,
    pub slams: u32,
}

/// An award, named to a kart.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Award {
    pub title: &'static str,
    pub who: usize,
    pub what: String,
}

/// The awards: the first three of these that anyone earned, each to the
/// best at it, a tie to the kart placed higher.
pub(super) fn awards(lines: &[Line]) -> Vec<Award> {
    // The best by `key` (bigger is better), if it reaches `floor`.
    fn top<T: PartialOrd + Copy>(lines: &[Line], key: impl Fn(&Line) -> Option<T>, floor: T) -> Option<(usize, T)> {
        let mut best: Option<(usize, T)> = None;
        for l in lines {
            if let Some(v) = key(l) {
                if v >= floor && best.is_none_or(|(_, b)| v > b) {
                    best = Some((l.who, v));
                }
            }
        }
        best
    }
    let mut out = Vec::new();
    if let Some((who, t)) = top(lines, |l| l.best.map(|b| -b.0), f32::MIN) {
        out.push(Award {
            title: "FASTEST LAP",
            who,
            what: clock(-t, 2),
        });
    }
    if let Some((who, n)) = top(lines, |l| Some(l.gained), 1) {
        out.push(Award {
            title: "CHARGER",
            who,
            what: format!("UP {n} PLACE{}", if n == 1 { "" } else { "S" }),
        });
    }
    if let Some((who, n)) = top(lines, |l| Some(l.hits), 1) {
        out.push(Award {
            title: "SHARPSHOOTER",
            who,
            what: format!("{n} HIT{}", if n == 1 { "" } else { "S" }),
        });
    }
    if let Some((who, t)) = top(lines, |l| Some(l.drift), 1.0) {
        out.push(Award {
            title: "DRIFT KING",
            who,
            what: format!("{t:.1} S DRIFT"),
        });
    }
    if let Some((who, t)) = top(lines, |l| Some(l.air), 0.6) {
        out.push(Award {
            title: "HIGH FLYER",
            who,
            what: format!("{t:.1} S IN THE AIR"),
        });
    }
    if let Some((who, n)) = top(lines, |l| Some(l.slams), 1) {
        out.push(Award {
            title: "BULLDOZER",
            who,
            what: format!("{n} SLAM{}", if n == 1 { "" } else { "S" }),
        });
    }
    out.truncate(3);
    out
}

/// The board's steps: when, and what the juice layer is told. `n` rows,
/// `mine` the player's place (from 1), and who took each award.
fn timeline(n: usize, mine: usize, award_mine: &[bool]) -> Vec<(f32, Reveal)> {
    let mut out = vec![(HEAD_AT, Reveal::Winner)];
    for k in (0..n).rev() {
        out.push((ROW_AFTER + ROW_GAP * (n - 1 - k) as f32, Reveal::Row { place: k + 1, mine: k + 1 == mine }));
    }
    let after = awards_at(n);
    for (i, m) in award_mine.iter().enumerate() {
        out.push((after + AWARD_GAP * i as f32, Reveal::Award { mine: *m, n: i }));
    }
    out
}

/// When the first award comes, and when the player's own numbers do.
fn awards_at(n: usize) -> f32 {
    ROW_AFTER + ROW_GAP * n.saturating_sub(1) as f32 + COUNT_S + AWARD_AFTER
}

fn panel_at(n: usize, awards: usize) -> f32 {
    awards_at(n) + AWARD_GAP * awards as f32
}

/// `t` eased in, 0 to 1.
/// Where the rows and the panels start: under the headline and its line.
fn board_top(h: f32, s: f32) -> f32 {
    (h * 0.05 + 64.0 * s).max(h * 0.22)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

impl Race {
    /// The cup's sky this step: the switch when the median kart crosses the
    /// line, told to everyone, and every kart's grip as the sky has it.
    pub(super) fn sky_step(&mut self, w: &mut [Wheel]) {
        if self.sky.is_none() {
            return;
        }
        let karts: Vec<(f32, bool)> = (0..self.karts())
            .map(|k| {
                let l = self.laps_of(k);
                (l.progress, l.finish.is_some())
            })
            .collect();
        let (length, clock, laps) = (self.track.length, self.clock, self.laps);
        let Some(plan) = self.sky.as_mut() else { return };
        let switch = plan.step(&karts, length, clock);
        let grip = plan.grip(clock);
        if let Some(s) = switch {
            let median = sky::median_running(&karts).unwrap_or(0.0) / length;
            self.sky_log.push(format!(
                "SKY lap {} {} -> {} at {:.1} s, median kart {:.2} laps round: {}",
                s.lap,
                s.from.name(),
                s.to.name(),
                clock,
                median,
                s.text
            ));
            // Dark: the new lap's hour is after dusk or before dawn.
            let dark = s.hour.is_some_and(|h| !(5.5..19.0).contains(&h));
            self.shared.push(Moment::Sky {
                text: s.text,
                kind: s.to.name(),
                dark,
                last: s.lap == laps,
            });
        }
        if (grip - self.grip_now).abs() > 1e-5 {
            self.regrip(w, grip);
        }
    }

    /// Every kart's tyres, and what every driver trusts of them, to `grip`
    /// of the dry: the same share as `Race::new` and `driver_style` take
    /// for a race's weather, moved by what changed since the last step.
    fn regrip(&mut self, w: &mut [Wheel], grip: f32) {
        let r = grip / self.grip_now.max(0.01);
        self.grip_now = grip;
        let trust = |st: &mut Style| {
            st.corner_g *= r;
            st.brake_g *= r;
        };
        for b in &mut self.bots {
            b.car.spec.grip *= r;
            trust(&mut b.driver.style);
        }
        for (wh, p) in w.iter_mut().zip(&mut self.pilots) {
            if let Some(c) = wh.ride.car_mut() {
                c.spec.grip *= r;
            }
            for d in [&mut p.autopilot, &mut p.cruise].into_iter().flatten() {
                trust(&mut d.style);
            }
        }
    }

    /// Each kart's numbers for the results, this step.
    pub(super) fn stats_step(&mut self, w: &[Wheel], dt: f32) {
        self.tally.resize(self.karts(), Default::default());
        let length = self.track.length;
        for (place, (k, progress, fin)) in self.standings().into_iter().enumerate() {
            // Its speed, whether it is drifting, and whether it is in the
            // air: none for a rival carried round out of sight.
            let car = match self.bot_of(k) {
                Some(i) => Some(&self.bots[i].car).filter(|_| !self.bots[i].ghost),
                None => w.get(k).and_then(|wh| wh.ride.car()),
            };
            let felt = car.map(|c| (c.v_fwd(), c.drift.is_some(), c.grounded == 0 && !c.riding()));
            let damage = self.harm.get(k).map_or(0.0, |h| h.damage);
            let home = fin.is_some_and(|t| t < self.clock);
            let t = &mut self.tally[k];
            if t.grid == 0 {
                t.grid = place + 1;
            }
            if home {
                continue;
            }
            if place == 0 {
                t.lead_s += dt;
            }
            t.hull_lost += (damage - t.hull_was).max(0.0);
            t.hull_was = damage;
            if let Some((v, drifting, air)) = felt {
                t.top_speed = t.top_speed.max(v);
                t.drift_now = if drifting { t.drift_now + dt } else { 0.0 };
                t.long_drift = t.long_drift.max(t.drift_now);
                t.air_now = if air { t.air_now + dt } else { 0.0 };
                t.big_air = t.big_air.max(t.air_now);
            }
            let done = ((progress / length).floor().max(0.0) as u32).min(self.laps);
            if done > t.laps_done {
                t.lap_times.push(self.clock - t.lap_from);
                t.lap_from = self.clock;
                t.laps_done = done;
            }
        }
    }

    /// The board's lines, in finishing order.
    pub(super) fn board_lines(&self) -> Vec<Line> {
        self.standings()
            .iter()
            .enumerate()
            .map(|(k, &(who, _, fin))| {
                let t = self.tally.get(who);
                Line {
                    who,
                    time: fin,
                    best: t.and_then(|t| t.best_lap()),
                    gained: t.filter(|t| t.grid > 0).map_or(0, |t| t.grid as i32 - (k as i32 + 1)),
                    hits: t.map_or(0, |t| t.hits_landed()),
                    drift: t.map_or(0.0, |t| t.long_drift),
                    air: t.map_or(0.0, |t| t.big_air),
                    slams: t.map_or(0, |t| t.slams_given),
                }
            })
            .collect()
    }

    /// Seconds into the board, or past its end when it isn't staged.
    fn board_t(&self, since: f32, pops: &Pops) -> f32 {
        if self.staged.get().is_none() {
            self.staged.set(Some(pops.reveal));
        }
        if !pops.reveal || self.board_skip {
            f32::MAX
        } else {
            since
        }
    }

    /// Whether the board is still coming in.
    pub(super) fn board_revealing(&self) -> bool {
        match self.phase {
            Phase::Done(since) if self.trial.is_none() && !self.board_skip && self.staged.get() != Some(false) => {
                let lines = self.board_lines();
                since < panel_at(lines.len(), awards(&lines).len())
            }
            _ => false,
        }
    }

    /// The lap of the sky's last switch and seconds since it began, under a
    /// cup's plan (headless shots, `--sky-at`).
    pub fn sky_since(&self) -> Option<(u32, f32)> {
        self.sky.as_ref()?.since(self.clock)
    }

    /// Seconds since everybody playing came home, once they have.
    pub fn results_for(&self) -> Option<f32> {
        match self.phase {
            Phase::Done(t) => Some(t),
            _ => None,
        }
    }

    /// Seconds since a cup race was scored (everybody home), once it is.
    pub fn scored_for(&self) -> Option<f32> {
        Some(self.results_for()? - self.scored_at?)
    }

    /// Show the results' second page at once, the reveal skipped (headless
    /// shots, `--board-page`).
    pub fn show_page(&mut self, page: u8) {
        self.board_page = page.min(self.board_pages() - 1);
        if page > 0 {
            self.board_skip = true;
        }
    }

    /// A cup scored on this course and not over: the cup on its next
    /// course, for a headless run to load (`--race-cup`).
    pub fn cup_next(&self) -> Option<crate::cup::Cup> {
        self.cup.as_ref().filter(|c| c.scored() && !c.done()).map(|c| c.next())
    }

    /// The cup's table as it stands, a line a kart, for headless runs.
    pub fn cup_lines(&self) -> Vec<String> {
        let Some(c) = self.cup.as_ref().filter(|c| c.scored()) else { return Vec::new() };
        let head = format!("CUP {} after race {} of {}{}", c.title, c.at + 1, c.len(), if self.mirror { " MIRROR" } else { "" });
        std::iter::once(head)
            .chain(c.table().iter().enumerate().map(|(k, (who, pts))| format!("CUP {} {} {pts}", k + 1, self.name(*who))))
            .collect()
    }

    /// Each kart's laps with the sky each was raced under, for headless
    /// runs of a cup with a plan.
    pub fn lap_lines(&self) -> Vec<String> {
        let Some(plan) = &self.sky else { return Vec::new() };
        self.standings()
            .iter()
            .map(|(who, _, _)| {
                let laps: Vec<String> = self.tally.get(*who).map_or(Vec::new(), |t| {
                    t.lap_times
                        .iter()
                        .enumerate()
                        .map(|(i, x)| format!("{} {}", plan.lap(i as u32 + 1).map_or("?", |l| l.kind.name()), clock(*x, 2)))
                        .collect()
                });
                format!("LAPS {} {}", self.name(*who), laps.join(", "))
            })
            .collect()
    }

    /// The keys on the results: Space, the item buttons or Tab skip the
    /// board's reveal to its end; once it is in, Tab turns the page.
    pub(super) fn board_keys(&mut self, skip: bool, tab: bool) {
        if !matches!(self.phase, Phase::Done(_)) || self.trial.is_some() {
            return;
        }
        if self.board_revealing() {
            if skip || tab {
                self.board_skip = true;
            }
        } else if tab {
            self.board_page = (self.board_page + 1) % self.board_pages();
        }
    }

    /// The juice layer told of each step of the board as it comes, and of
    /// the podium's steps.
    pub(super) fn board_step(&mut self, since: f32) {
        if self.trial.is_some() || self.staged.get() == Some(false) {
            return;
        }
        let lines = self.board_lines();
        let given = awards(&lines);
        let mine = lines.iter().position(|l| l.who == 0).map_or(0, |p| p + 1);
        let steps = timeline(lines.len(), mine, &given.iter().map(|a| a.who == 0).collect::<Vec<_>>());
        while self.board_told < steps.len() && (self.board_skip || steps[self.board_told].0 <= since) {
            // A skipped board says nothing of what it skipped.
            if !self.board_skip {
                self.shared.push(Moment::Board(steps[self.board_told].1.clone()));
            }
            self.board_told += 1;
        }
        let Some(t) = self.podium else { return };
        let table = self.cup.as_ref().map(|c| c.table()).unwrap_or_default();
        let podium: Vec<(f32, Reveal)> = (0..table.len().min(3))
            .rev()
            .map(|p| (STEP_GAP * (2 - p) as f32, Reveal::Row { place: p + 1, mine: table[p].0 == 0 }))
            .chain(std::iter::once((TROPHY_AT, Reveal::Award { mine: true, n: 2 })))
            .collect();
        while self.podium_told < podium.len() && podium[self.podium_told].0 <= t {
            self.shared.push(Moment::Board(podium[self.podium_told].1.clone()));
            self.podium_told += 1;
        }
    }

    /// The results board for `seat`, `since` seconds after everybody
    /// playing came home.
    #[allow(clippy::too_many_arguments)]
    /// Whether this is a cup's last race.
    pub fn cup_last(&self) -> bool {
        self.cup.as_ref().is_some_and(|c| c.last())
    }

    /// The board's pages: the results, every kart's numbers and, in a cup,
    /// the player's own race.
    fn board_pages(&self) -> u8 {
        if self.cup.is_some() {
            3
        } else {
            2
        }
    }

    pub(super) fn draw_board(&self, seat: usize, hud: &mut Hud, pops: &Pops, w: f32, h: f32, s: f32, since: f32) {
        let t = self.board_t(since, pops);
        let lines = self.board_lines();
        let given = awards(&lines);
        let n = lines.len();
        let white = [1.0, 1.0, 1.0, 0.95];
        let dim = [0.85, 0.9, 0.95, 0.85];
        let warm = [1.0, 0.82, 0.35, 1.0];
        hud.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, 0.35 * ease(t / 0.4)]);
        let centre = |hud: &mut Hud, y: f32, size: f32, c: [f32; 4], text: &str| {
            let tw = Hud::text_width(text, size);
            hud.label((w * 0.5 - tw * 0.5).floor(), y, size, c, text);
        };
        // The headline: who won, in their colour, or once they are home
        // the player's place.
        if t >= HEAD_AT {
            if let Some(first) = lines.first().filter(|l| l.time.is_some()) {
                let [r, g, b, _] = kart_colour(first.who);
                let head = if first.who == seat && self.humans == 1 {
                    "YOU WIN".to_string()
                } else {
                    format!("{} WINS", self.name(first.who))
                };
                let size = s * 3.4;
                let ink = Some([r, g, b]);
                let hw = pops.headline_width_in(&head, size, ink);
                pops.headline(hud, ((w - hw) * 0.5).floor(), h * 0.05, size, ink, [r, g, b, 1.0], t - HEAD_AT, &head);
            }
            let mut sub = Vec::new();
            if let Some(c) = &self.cup {
                sub.push(format!("{}  RACE {} OF {}", c.title, c.at + 1, c.len()));
            }
            if let Some(p) = lines.iter().position(|l| l.who == seat) {
                sub.push(format!("YOU FINISHED {}", ordinal(p + 1)));
            }
            if self.mirror {
                sub.push("MIRROR".into());
            }
            if !self.titles.is_empty() {
                sub.push(self.titles.join(", ").to_uppercase());
            }
            centre(hud, h * 0.05 + 40.0 * s, s * 1.3, warm, &sub.join("   "));
        }
        if self.board_page == 1 && t == f32::MAX {
            self.board_numbers(seat, hud, w, h, s, &lines);
        } else if self.board_page == 2 && t == f32::MAX {
            // A cup's third page: the player's own race, where the table
            // stands on the first.
            self.board_mine(seat, hud, w * 0.5 - 115.0 * s, board_top(h, s), s, 1.0);
        } else {
            self.board_rows(seat, hud, pops, w, h, s, t, &lines);
            // The awards, rising in one by one under the rows.
            // Three across under the rows, no wider than they are.
            let gap = 8.0 * s;
            let card_w = ((w * 0.45 - gap * 2.0) / 3.0).min(118.0 * s);
            let y = (board_top(h, s) + 16.0 * s * n as f32 + 16.0 * s).max(h * 0.62);
            let x0 = w * 0.05;
            for (i, a) in given.iter().enumerate() {
                let at = awards_at(n) + AWARD_GAP * i as f32;
                if t < at {
                    continue;
                }
                let e = ease((t - at) / ROW_IN);
                let x = x0 + i as f32 * (card_w + gap);
                let yy = y + (1.0 - e) * 18.0 * s;
                let [r, g, b, _] = kart_colour(a.who);
                hud.rect(x, yy, card_w, 46.0 * s, [0.05, 0.04, 0.08, 0.8 * e]);
                hud.rect(x, yy, card_w, 3.0 * s, [r, g, b, e]);
                hud.label(x + 6.0 * s, yy + 7.0 * s, s * 1.15, [1.0, 0.82, 0.35, e], a.title);
                let ink = if a.who == seat { [1.0, 0.82, 0.35, e] } else { [r, g, b, e] };
                hud.label(x + 6.0 * s, yy + 20.0 * s, s * 1.2, ink, self.name(a.who));
                hud.label(x + 6.0 * s, yy + 33.0 * s, s * 0.95, [0.85, 0.9, 0.95, 0.85 * e], &a.what);
            }
            let right = w * 0.55;
            let mut y = board_top(h, s);
            if self.cup.is_some() {
                y = self.board_cup(seat, hud, pops, right, y, s, since);
            }
            // In a cup the table takes the room; the player's numbers are
            // a page of their own.
            if self.cup.is_none() && t >= panel_at(n, given.len()) {
                self.board_mine(seat, hud, right, y + 10.0 * s, s, ease((t - panel_at(n, given.len())) / ROW_IN));
            }
        }
        // What Enter does, there from the first moment.
        let enter = match &self.cup {
            None => "ENTER TO RACE AGAIN".to_string(),
            Some(c) if c.last() => "ENTER FOR THE PODIUM".to_string(),
            Some(c) => format!("ENTER FOR RACE {}: {}", c.at + 2, c.stops.get(c.at + 1).map_or(String::new(), |s| s.title.to_uppercase())),
        };
        let keys = if t == f32::MAX {
            match (self.board_page, self.board_pages()) {
                (1, 3) => "TAB YOUR RACE   ESC QUITS",
                (1, _) | (2, _) => "TAB RESULTS   ESC QUITS",
                _ => "TAB EVERY KART'S NUMBERS   ESC QUITS",
            }
        } else {
            "SPACE SKIPS   ESC QUITS"
        };
        centre(hud, h - 40.0 * s, s * 1.2, white, &enter);
        centre(hud, h - 24.0 * s, s, dim, keys);
    }

    /// The rows, from last place up, each sliding in with its time
    /// counting up.
    #[allow(clippy::too_many_arguments)]
    fn board_rows(&self, seat: usize, hud: &mut Hud, pops: &Pops, w: f32, h: f32, s: f32, t: f32, lines: &[Line]) {
        let n = lines.len();
        let (x0, y0, line) = (w * 0.05, board_top(h, s), 16.0 * s);
        let pw = w * 0.45;
        hud.rect(x0 - 6.0 * s, y0 - 18.0 * s, pw, line * n as f32 + 24.0 * s, [0.0, 0.0, 0.0, 0.45]);
        let dim = [0.8, 0.85, 0.9, 0.8];
        let cols = [0.0, 0.12, 0.38, 0.61, 0.86].map(|f| x0 + f * pw);
        for (c, head) in cols.iter().zip(["", "", "TIME", "BEST LAP", "+/-"]) {
            hud.label(*c, y0 - 14.0 * s, s * 0.9, dim, head);
        }
        for (k, l) in lines.iter().enumerate() {
            let at = ROW_AFTER + ROW_GAP * (n - 1 - k) as f32;
            if t < at {
                continue;
            }
            let e = ease((t - at) / ROW_IN);
            let slide = (1.0 - e) * -40.0 * s;
            let y = y0 + k as f32 * line;
            let [r, g, b, _] = kart_colour(l.who);
            let mine = l.who == seat;
            if mine {
                hud.rect(x0 - 6.0 * s, y - 2.0 * s, pw, line, [1.0, 0.82, 0.35, 0.18 * e]);
            }
            let medal = match k {
                0 => [1.0, 0.82, 0.2],
                1 => [0.75, 0.85, 0.95],
                2 => [0.95, 0.6, 0.3],
                _ => [0.9, 0.9, 0.9],
            };
            let ink = |c: [f32; 3]| [c[0], c[1], c[2], e];
            pops.words(hud, cols[0] + slide, y, s * 1.3, Some(medal), ink(medal), &ordinal(k + 1));
            hud.rect(cols[1] + slide, y + 2.0 * s, 6.0 * s, 8.0 * s, [r, g, b, e]);
            let who_ink = if mine { [1.0, 0.82, 0.35, e] } else { [1.0, 1.0, 1.0, e] };
            hud.label(cols[1] + 10.0 * s + slide, y, s * 1.25, who_ink, self.name(l.who));
            // The time counting up to what it was.
            let out = self.gone.iter().find(|g| g.k == l.who);
            let time = match l.time {
                // Out of an ELIMINATION race: where it went.
                Some(_) if out.is_some() => format!("OUT LAP {}", out.map_or(0, |g| g.lap)),
                Some(tm) => clock(tm * ((t - at) / COUNT_S).clamp(0.0, 1.0), 2),
                None if matches!(self.phase, Phase::Done(d) if d > RUN_IN) => "DNF".into(),
                None => "RACING".into(),
            };
            let time_ink = if out.is_some() { [1.0, 0.4, 0.35, e] } else { [1.0, 1.0, 1.0, e] };
            hud.label(cols[2] + slide, y, s * 1.25, time_ink, &time);
            if let Some((b, lap)) = l.best {
                hud.label(cols[3] + slide, y, s * 1.1, [0.85, 0.9, 0.95, e], &format!("{}  L{lap}", clock(b, 2)));
            }
            let (gtxt, gink) = match l.gained {
                g if g > 0 => (format!("+{g}"), [0.45, 1.0, 0.5, e]),
                g if g < 0 => (format!("{g}"), [1.0, 0.45, 0.4, e]),
                _ => ("=".to_string(), [0.8, 0.8, 0.8, e]),
            };
            hud.label(cols[4] + slide, y, s * 1.15, gink, &gtxt);
        }
    }

    /// A cup's table beside the rows, its new points counting up; the y
    /// under it.
    #[allow(clippy::too_many_arguments)]
    fn board_cup(&self, seat: usize, hud: &mut Hud, pops: &Pops, x0: f32, y0: f32, s: f32, since: f32) -> f32 {
        let Some(c) = &self.cup else { return y0 };
        let line = 15.0 * s;
        let table = c.table();
        let pw = 210.0 * s;
        let n = table.len().max(1);
        hud.rect(x0 - 6.0 * s, y0 - 18.0 * s, pw, line * n as f32 + 24.0 * s, [0.0, 0.0, 0.0, 0.45]);
        let mut title = if c.done() { "FINAL TABLE".to_string() } else { format!("CUP TABLE AFTER RACE {}", c.at + 1) };
        if !self.titles.is_empty() {
            title = format!("{title}  WITH {}", self.titles.join(", ").to_uppercase());
        }
        hud.label(x0, y0 - 15.0 * s, s * 1.0, [1.0, 0.82, 0.35, 1.0], &title);
        if !c.scored() {
            hud.label(x0, y0 + 2.0 * s, s * 1.1, [0.85, 0.9, 0.95, 0.85], "POINTS WHEN ALL ARE HOME");
            return y0 + line * n as f32 + 8.0 * s;
        }
        // Rows in from the bottom of the table as the race is scored, then
        // the points counted up.
        let scored = self.scored_at.unwrap_or(since);
        let into = if pops.reveal && !self.board_skip { since - scored } else { f32::MAX };
        for (k, (who, pts)) in table.iter().enumerate() {
            let at = ROW_GAP * (table.len() - 1 - k) as f32;
            if into < at {
                continue;
            }
            let e = ease((into - at) / ROW_IN);
            let counted = ((into - at - ROW_IN) / COUNT_S).clamp(0.0, 1.0);
            let had = self.cup_was.as_ref().and_then(|c| c.points.get(*who)).copied().unwrap_or(0).min(*pts);
            let shown = had + ((pts - had) as f32 * counted).round() as u32;
            let y = y0 + k as f32 * line;
            let [r, g, b, _] = kart_colour(*who);
            let slide = (1.0 - e) * 30.0 * s;
            hud.rect(x0 + slide, y + 2.0 * s, 6.0 * s, 8.0 * s, [r, g, b, e]);
            let ink = if *who == seat { [1.0, 0.82, 0.35, e] } else { [1.0, 1.0, 1.0, e] };
            hud.label(x0 + 10.0 * s + slide, y, s * 1.2, ink, &format!("{}  {}", ordinal(k + 1), self.name(*who)));
            let p = format!("{shown} PTS");
            let gain = pts - had;
            hud.label(x0 + pw - 70.0 * s + slide, y, s * 1.2, ink, &p);
            if gain > 0 && counted < 1.0 {
                hud.label(x0 + pw - 24.0 * s + slide, y, s * 0.9, [0.45, 1.0, 0.5, e], &format!("+{gain}"));
            }
        }
        y0 + line * n as f32 + 8.0 * s
    }

    /// The player's own numbers, fading in by `e`.
    fn board_mine(&self, seat: usize, hud: &mut Hud, x0: f32, y0: f32, s: f32, e: f32) {
        let Some(t) = self.tally.get(seat) else { return };
        let gained = self.board_lines().iter().find(|l| l.who == seat).map_or(0, |l| l.gained);
        let rows = mine_lines(t, gained, self.sky.as_ref(), self.laps);
        let line = 12.5 * s;
        let pw = 230.0 * s;
        hud.rect(x0 - 6.0 * s, y0 - 4.0 * s, pw, line * (rows.len() as f32 + 1.4), [0.0, 0.0, 0.0, 0.45 * e]);
        hud.label(x0, y0, s * 1.1, [1.0, 0.82, 0.35, e], "YOUR RACE");
        for (i, (k, v)) in rows.iter().enumerate() {
            let y = y0 + (i as f32 + 1.3) * line;
            hud.label(x0, y, s * 1.0, [0.85, 0.9, 0.95, 0.9 * e], k);
            hud.label(x0 + 100.0 * s, y, s * 1.0, [1.0, 1.0, 1.0, e], v);
        }
    }

    /// The second page: every kart's numbers.
    fn board_numbers(&self, seat: usize, hud: &mut Hud, w: f32, h: f32, s: f32, lines: &[Line]) {
        let heads = [
            "", "", "TIME", "BEST", "TOP KM/H", "DRIFT S", "AIR S", "SLAMS", "ITEMS", "HITS", "+/-", "LEAD S", "HULL", "WRECKS", "OFF S",
        ];
        let x0 = w * 0.03;
        let span = w * 0.94;
        let col = |i: usize| x0 + span * [0.0, 0.04, 0.15, 0.25, 0.35, 0.43, 0.5, 0.57, 0.64, 0.7, 0.77, 0.82, 0.88, 0.93, 0.99][i] * 0.96;
        let (y0, line) = (board_top(h, s), 15.0 * s);
        hud.rect(x0 - 6.0 * s, y0 - 20.0 * s, span + 12.0 * s, line * lines.len() as f32 + 28.0 * s, [0.0, 0.0, 0.0, 0.55]);
        for (i, hd) in heads.iter().enumerate() {
            hud.label(col(i), y0 - 15.0 * s, s * 0.85, [0.85, 0.9, 0.95, 0.85], hd);
        }
        for (k, l) in lines.iter().enumerate() {
            let y = y0 + k as f32 * line;
            let t = self.tally.get(l.who).cloned().unwrap_or_default();
            let ink = if l.who == seat { [1.0, 0.82, 0.35, 1.0] } else { [1.0, 1.0, 1.0, 0.95] };
            let cells = [
                ordinal(k + 1),
                self.name(l.who).to_string(),
                l.time.map_or("-".into(), |x| clock(x, 1)),
                l.best.map_or("-".into(), |b| clock(b.0, 1)),
                format!("{:.0}", t.top_speed * 3.6),
                format!("{:.1}", t.long_drift),
                format!("{:.1}", t.big_air),
                format!("{}/{}", t.slams_given, t.slams_taken),
                t.items_used().to_string(),
                format!("{}/{}", t.hits_landed(), t.taken),
                format!("{:+}", l.gained),
                format!("{:.0}", t.lead_s),
                format!("{:.0}", t.hull_lost),
                format!("{}/{}", t.wrecks, t.wrecked),
                format!("{:.0}", t.off_s),
            ];
            let [r, g, b, _] = kart_colour(l.who);
            hud.rect(col(1) - 9.0 * s, y + 2.0 * s, 6.0 * s, 8.0 * s, [r, g, b, 1.0]);
            for (i, c) in cells.iter().enumerate() {
                hud.label(col(i), y, s * 1.0, ink, c);
            }
        }
        let note = "SLAMS AND HITS GIVEN/TAKEN   WRECKS DONE/SUFFERED   HULL LOST IN POINTS";
        let tw = Hud::text_width(note, s * 0.9);
        hud.label(((w - tw) * 0.5).floor(), y0 + line * lines.len() as f32 + 14.0 * s, s * 0.9, [0.85, 0.9, 0.95, 0.8], note);
    }
}

/// The player's numbers as the board lists them: each lap's time (beside
/// its sky under a cup's plan), then the rest.
pub(super) fn mine_lines(t: &super::tally::Tally, gained: i32, sky: Option<&sky::SkyPlan>, laps: u32) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let best = t.best_lap();
    for (i, lap) in t.lap_times.iter().enumerate().take(laps as usize) {
        let star = if best.is_some_and(|b| b.1 == i + 1) { "  BEST" } else { "" };
        let weather = sky.and_then(|p| p.lap(i as u32 + 1)).map_or(String::new(), |l| format!("  {}", l.kind.name().to_uppercase()));
        out.push((format!("LAP {}", i + 1), format!("{}{weather}{star}", clock(*lap, 2))));
    }
    let air = if t.big_air > 0.05 { format!("{:.1} S", t.big_air) } else { "-".into() };
    out.extend([
        ("TOP SPEED".to_string(), format!("{:.0} KM/H", t.top_speed * 3.6)),
        ("LONGEST DRIFT".into(), format!("{:.1} S", t.long_drift)),
        ("BIGGEST AIR".into(), air),
        ("SLAMS".into(), format!("{} GIVEN, {} TAKEN", t.slams_given, t.slams_taken)),
        ("ITEMS USED".into(), t.items_used().to_string()),
        ("HITS".into(), format!("{} LANDED, {} TAKEN", t.hits_landed(), t.taken)),
        ("PLACES".into(), format!("{gained:+} FROM THE GRID")),
        ("IN THE LEAD".into(), format!("{:.1} S", t.lead_s)),
        ("HULL LOST".into(), format!("{:.0}, WRECKED {}", t.hull_lost, t.wrecked)),
        ("OFF THE ROAD".into(), format!("{:.1} S", t.off_s)),
    ]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(who: usize, best: f32, gained: i32, hits: u32, drift: f32, air: f32, slams: u32) -> Line {
        Line {
            who,
            time: Some(100.0 + who as f32),
            best: Some((best, 2)),
            gained,
            hits,
            drift,
            air,
            slams,
        }
    }

    /// The first three awards anyone earned, each to the best at it, a tie
    /// to the kart placed higher.
    #[test]
    fn awards_go_to_the_best_at_each() {
        let lines = [line(3, 31.0, 0, 2, 0.5, 0.2, 0), line(1, 30.5, 4, 2, 2.0, 0.9, 1), line(0, 30.5, 1, 0, 0.0, 0.0, 3)];
        let a = awards(&lines);
        assert_eq!(a.len(), 3);
        assert_eq!((a[0].title, a[0].who), ("FASTEST LAP", 1));
        assert_eq!((a[1].title, a[1].who, a[1].what.as_str()), ("CHARGER", 1, "UP 4 PLACES"));
        assert_eq!((a[2].title, a[2].who), ("SHARPSHOOTER", 3));
        // Nobody gained or hit anything: the later awards step up.
        let quiet = [line(0, 31.0, 0, 0, 1.4, 0.0, 0), line(1, 32.0, -1, 0, 0.0, 0.7, 2)];
        let titles: Vec<_> = awards(&quiet).iter().map(|a| a.title).collect();
        assert_eq!(titles, vec!["FASTEST LAP", "DRIFT KING", "HIGH FLYER"]);
        assert!(awards(&[]).is_empty());
    }

    /// The board comes in headline first, the rows from last place up,
    /// then the awards, and the player's own numbers after them.
    #[test]
    fn the_board_comes_in_from_last_place() {
        let steps = timeline(4, 2, &[false, true]);
        assert_eq!(steps[0].1, Reveal::Winner);
        let places: Vec<usize> = steps.iter().filter_map(|s| if let Reveal::Row { place, .. } = s.1 { Some(place) } else { None }).collect();
        assert_eq!(places, vec![4, 3, 2, 1]);
        assert!(steps.iter().any(|s| s.1 == Reveal::Row { place: 2, mine: true }));
        assert_eq!(steps.last().unwrap().1, Reveal::Award { mine: true, n: 1 });
        assert!(steps.windows(2).all(|p| p[0].0 <= p[1].0));
        assert!(panel_at(4, 2) > steps.last().unwrap().0);
    }

    /// The player's numbers list each lap with its sky under a plan.
    #[test]
    fn my_laps_show_their_sky() {
        let mut t = super::super::tally::Tally::default();
        t.lap_times = vec![61.0, 58.5, 64.0];
        let c: sky::CoursePlan = serde_json::from_str(r#"{"world": "w", "laps": [{"weather": "sun"}, {"weather": "rain"}, {"weather": "thunder"}]}"#).unwrap();
        let plan = sky::SkyPlan::new(&c, 3).unwrap();
        let rows = mine_lines(&t, 0, Some(&plan), 3);
        assert_eq!(rows[1].0, "LAP 2");
        assert!(rows[1].1.contains("RAIN") && rows[1].1.contains("BEST"));
        assert!(rows[2].1.contains("THUNDER"));
        assert!(!mine_lines(&t, 0, None, 3)[0].1.contains("SUN"));
    }
}
