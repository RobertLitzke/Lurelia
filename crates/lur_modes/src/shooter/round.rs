//! The match: how many kills win it, when it is over, the final scoreboard,
//! and playing again.
//!
//! The rules in `mod.rs` run a fight that never ends — bodies come back and
//! the score climbs. This is the one thing on top of that: a target score, and
//! what happens when somebody reaches it. It knows nothing about fighters,
//! guns or bots; it is handed the scores and answers three questions. The
//! world sets the target in its `"shooter"` block (`target_score`, 0 to play
//! on forever) and the launch screen overrides it (src/launch.rs).
//!
//! A different kind of match is another answer to the same three questions
//! and belongs here beside this one, not in the rules. Two of them are here:
//! team deathmatch, where a side's kills between them count, and capture the
//! flag, where captures do, either one optionally against a clock. Neither
//! knows what a flag is; the rules hand over the totals.

use super::rivals::Head;
use super::sheet::{self, Extra, Kinds};
use crate::brain::Score;
use crate::juice::Reveal;
use crate::modes::Actions;
use lur_ui::hud::Hud;
use lur_ui::readouts::{Corner, Side};
use std::cell::Cell;

/// The least time the scoreboard is up before it will take a key, so the
/// click or shot that ended the match cannot start the next one.
const SETTLE_S: f32 = 0.9;
/// The final board comes in a step at a time with announcements on: the
/// winner's name, then the rows from last place up, then the player's own
/// panel counting up, the awards one by one, and the head-to-head lines.
/// When the first row comes in, the gap between rows, and how long a row
/// takes to slide in, seconds.
const ROW_AFTER: f32 = 0.9;
const ROW_GAP: f32 = 0.16;
const ROW_IN: f32 = 0.22;
/// How long the player's panel takes to count up.
const COUNT_S: f32 = 0.7;
/// The gap between head-to-head lines, after the awards.
const HEAD_AFTER: f32 = 0.45;
const HEAD_GAP: f32 = 0.35;

/// What the rules do when a match restarts. Applied by `mod.rs`, because
/// reviving a body needs the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reset {
    /// Put every score back to nothing.
    pub scores: bool,
}

/// What wins a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Somebody's own kills reach the target: the deathmatch.
    Kills,
    /// A side's kills between them reach it: team deathmatch.
    TeamKills,
    /// A side's captures reach it: capture the flag.
    Captures,
    /// Whoever has the most relic points when the clock runs out, or the
    /// side with the most between them (relic.rs). Kills only break a tie
    /// the relic's holder does not.
    Relic,
    /// GUN LADDER (ladder.rs): the first to finish the ladder wins; if the
    /// clock runs out first, the highest rung, then the most kills.
    Ladder,
}

/// The two sides' names and colours, for the board and the HUD. Side 0 is
/// the cold cyan that `avatar::TEAM_COLOURS` keeps first on purpose, and
/// side 1 the magenta third in that list, which is as far from it as the
/// list goes without touching the health lamp's amber.
pub const TEAM_NAMES: [&str; 2] = ["CYAN", "MAGENTA"];
pub const TEAM_INK: [[f32; 4]; 2] = [[0.55, 0.86, 0.95, 1.0], [0.92, 0.45, 0.93, 1.0]];

/// The final board: the rows, each with its side, and the sides' totals when
/// it was a team match.
#[derive(Clone, Debug)]
struct Board {
    rows: Vec<(String, Score, Option<u8>)>,
    totals: Option<[u32; 2]>,
    /// The side that won, or None for a draw, in a team match.
    side: Option<u8>,
    /// What the match is remembered for (`awards`).
    awards: Vec<Award>,
    /// The row the player's own fighter (the first in fighter order) placed
    /// in, so its row and its awards are told apart without going by name.
    me: Option<usize>,
    /// Each row's fighter, in fighter order (0 the player).
    fighters: Vec<usize>,
    /// What the arena adds to each row once the board is up (`set_extras`),
    /// and the player's head-to-head with each bot (`set_heads`).
    extras: Vec<Extra>,
    heads: Vec<Head>,
}

/// One of the awards under the final board: what for, who, and by how much.
#[derive(Clone, Debug, PartialEq)]
pub struct Award {
    pub title: &'static str,
    pub name: String,
    pub figure: String,
    /// The row of the board it was read from that earned it.
    pub row: usize,
}

/// The most awards the board shows.
const AWARDS: usize = 5;
/// Rounds fired before a fighter's aim is worth an award.
const AIM_SHOTS: u32 = 20;
/// When the awards start coming in after the last row, and the gap between
/// them, seconds.
const AWARD_AFTER: f32 = 0.5;
const AWARD_GAP: f32 = 0.45;

/// The fighter ahead on `value`, the first on the board where two are level,
/// where anybody has more than `least`.
fn best(rows: &[(String, Score, Option<u8>)], least: f32, value: impl Fn(&Score) -> f32) -> Option<(usize, f32)> {
    let mut top: Option<(usize, f32)> = None;
    for (i, (_, s, _)) in rows.iter().enumerate() {
        let v = value(s);
        if v > least && top.is_none_or(|(_, t)| v > t) {
            top = Some((i, v));
        }
    }
    top
}

/// What a match is remembered for, from its final board: the most damage,
/// the best aim over enough rounds, the longest run, the most head shots,
/// and in capture the flag the most captures and returns. A team match also
/// names its most valuable player, by kills and flag work together.
pub fn awards(rows: &[(String, Score, Option<u8>)], teams: bool, flags: bool) -> Vec<Award> {
    let mut out = Vec::new();
    let mut add = |title: &'static str, top: Option<(usize, f32)>, figure: &dyn Fn(f32) -> String| {
        if let Some((row, v)) = top {
            out.push(Award {
                title,
                name: rows[row].0.clone(),
                figure: figure(v),
                row,
            });
        }
    };
    if teams {
        let worth = |s: &Score| (s.kills + 3 * s.caps + 2 * s.returns + s.grabs) as f32;
        add("MOST VALUABLE", best(rows, 0.0, worth), &|v| format!("{v:.0} POINTS"));
    }
    // Only where somebody held the relic at all.
    add("RELIC KEEPER", best(rows, 0.0, |s| s.relic as f32), &|v| format!("{v:.0} RELIC"));
    add("MOST DAMAGE", best(rows, 0.0, |s| s.dealt), &|v| format!("{v:.0}"));
    add("BEST AIM", best(rows, 0.0, |s| if s.shots >= AIM_SHOTS { s.hits as f32 / s.shots as f32 } else { 0.0 }), &|v| {
        format!("{:.0}% HIT", (v * 100.0).min(100.0))
    });
    add("LONGEST RUN", best(rows, 2.0, |s| s.best_run as f32), &|v| format!("{v:.0} KILLS"));
    add("HEAD HUNTER", best(rows, 1.0, |s| s.heads as f32), &|v| format!("{v:.0} HEAD SHOTS"));
    if flags {
        add("FLAG RUNNER", best(rows, 0.0, |s| s.caps as f32), &|v| format!("{v:.0} CAPTURED"));
        add("DEFENDER", best(rows, 0.0, |s| s.returns as f32), &|v| format!("{v:.0} RETURNED"));
    }
    out.truncate(AWARDS);
    out
}

/// The match as it stands.
pub struct Round {
    /// Kills or captures that win it; 0 plays on forever.
    target: u32,
    goal: Goal,
    /// Seconds a match lasts, 0 for no limit, and seconds played of it.
    time_s: f32,
    clock: f32,
    /// The board as it was when the match ended. None while it is still
    /// being fought.
    over: Option<Board>,
    /// Seconds the scoreboard has been up.
    shown: f32,
    /// What the line under the board says, where it is not "play again":
    /// the next round of a cup.
    pub footer: Option<String>,
    /// Who holds the relic now, in a relic match: the holder when the clock
    /// runs out takes a tie on points (relic.rs keeps it current).
    pub holder: Option<usize>,
    /// The juggernaut, by fighter, in a match played under it
    /// (juggernaut.rs): the final board marks their row.
    pub juggernaut: Option<usize>,
    /// The mutators the match is played with, as the board's heading names
    /// them ("RELIC, LOW GRAVITY"); empty with none.
    pub mutators: String,
    /// When the board was first drawn, in `shown`'s seconds: it waits out a
    /// match run on in slow motion, and its reveal is timed from here. And
    /// whether it is being revealed at all (announcements on).
    drawn: Cell<Option<f32>>,
    staged: Cell<bool>,
    /// Reveal steps told so far, and the reveal skipped to its end.
    told: usize,
    skipped: bool,
    /// The second page, every fighter's numbers, is up (Tab).
    pub page: bool,
}

/// Rows in fighter order put in the order they placed (a stable sort on
/// `key`), with the row the first fighter, the player, ended up in.
type Placed = (Vec<(String, Score, Option<u8>)>, Option<usize>, Vec<usize>);

fn placed<K: Ord>(rows: Vec<(String, Score, Option<u8>)>, key: impl Fn(usize, &(String, Score, Option<u8>)) -> K) -> Placed {
    let mut rows: Vec<(usize, (String, Score, Option<u8>))> = rows.into_iter().enumerate().collect();
    rows.sort_by_key(|(i, r)| key(*i, r));
    let me = rows.iter().position(|(i, _)| *i == 0);
    let fighters = rows.iter().map(|(i, _)| *i).collect();
    (rows.into_iter().map(|(_, r)| r).collect(), me, fighters)
}

/// Each side's kills, from the board and who is on which side.
pub fn team_kills(scores: &[(String, Score)], teams: &[Option<u8>]) -> [u32; 2] {
    let mut t = [0, 0];
    for (i, (_, s)) in scores.iter().enumerate() {
        if let Some(Some(k)) = teams.get(i) {
            t[(*k as usize).min(1)] += s.kills;
        }
    }
    t
}

impl Round {
    pub fn new(target: u32) -> Round {
        Round::playing(Goal::Kills, target, 0.0)
    }

    pub fn playing(goal: Goal, target: u32, time_s: f32) -> Round {
        Round {
            target,
            goal,
            time_s: time_s.max(0.0),
            clock: 0.0,
            over: None,
            shown: 0.0,
            footer: None,
            holder: None,
            juggernaut: None,
            mutators: String::new(),
            drawn: Cell::new(None),
            staged: Cell::new(false),
            told: 0,
            skipped: false,
            page: false,
        }
    }

    /// What wins the match.
    pub fn goal(&self) -> Goal {
        self.goal
    }

    /// Kills or captures that win, or None in a match that plays on forever.
    pub fn target(&self) -> Option<u32> {
        (self.target > 0).then_some(self.target)
    }

    /// Seconds left on the clock, in a match that has one.
    pub fn left(&self) -> Option<f32> {
        (self.time_s > 0.0).then(|| (self.time_s - self.clock).max(0.0))
    }

    /// The board has been up long enough to take a key.
    pub fn ready(&self) -> bool {
        self.over.is_some() && self.shown >= SETTLE_S
    }

    /// The names on the final board, in the order they placed: the winner
    /// first, and in a team match the winning side first. None while the
    /// match is being fought.
    pub fn order(&self) -> Option<Vec<String>> {
        self.over.as_ref().map(|b| b.rows.iter().map(|(n, _, _)| n.clone()).collect())
    }

    /// True once the match is over: the world holds still behind the
    /// scoreboard, so the bots stop fighting over a finished match.
    pub fn frozen(&self) -> bool {
        self.over.is_some()
    }

    /// Who won, once there is a winner: the top row of the board.
    pub fn winner(&self) -> Option<&str> {
        self.over.as_ref().and_then(|b| b.rows.first()).map(|(n, _, _)| n.as_str())
    }

    /// Whether the top row of the final board is the player's own.
    pub fn won_by_me(&self) -> bool {
        self.over.as_ref().is_some_and(|b| b.me == Some(0))
    }

    /// The side that won a team match that is over; None while it is being
    /// fought, for a draw, and in a deathmatch.
    pub fn winning_side(&self) -> Option<u8> {
        self.over.as_ref().and_then(|b| b.side)
    }

    /// Put the board up for a team match: the winning side's rows first,
    /// each side best first.
    fn end_teams(&mut self, totals: [u32; 2], scores: &[(String, Score)], teams: &[Option<u8>]) {
        let ahead = |t: [u32; 2]| match t[0].cmp(&t[1]) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            std::cmp::Ordering::Equal => None,
        };
        let mut side = ahead(totals);
        // Level on the relic: the side holding it takes it, and with nobody
        // holding it the side with more kills.
        if side.is_none() && self.goal == Goal::Relic {
            side = self.holder.and_then(|h| teams.get(h).copied().flatten()).or_else(|| ahead(team_kills(scores, teams)));
        }
        let first = side.unwrap_or(0);
        let rows: Vec<(String, Score, Option<u8>)> = scores.iter().enumerate().map(|(i, (n, s))| (n.clone(), *s, teams.get(i).copied().flatten())).collect();
        let (rows, me, fighters) = placed(rows, |_, (_, s, t)| (*t != Some(first), !s.topped, std::cmp::Reverse(s.rung), std::cmp::Reverse(s.relic), std::cmp::Reverse(s.caps), std::cmp::Reverse(s.kills), s.deaths));
        let awards = awards(&rows, true, self.goal == Goal::Captures);
        self.put_up(Board {
            rows,
            totals: Some(totals),
            side,
            awards,
            me,
            fighters,
            extras: Vec::new(),
            heads: Vec::new(),
        });
    }

    fn put_up(&mut self, b: Board) {
        self.over = Some(b);
        self.shown = 0.0;
        self.drawn.set(None);
        self.told = 0;
        self.skipped = false;
        self.page = false;
    }

    /// The deathmatch board: most kills first, then fewest deaths, so a tie
    /// on the target goes to whoever died less getting there. With the
    /// relic, most relic points first; level on those, whoever holds it
    /// now, then the kills. On the gun ladder, whoever finished it, then
    /// the highest rung (all others are level on both).
    fn end_alone(&mut self, scores: &[(String, Score)]) {
        let rows: Vec<(String, Score, Option<u8>)> = scores.iter().map(|(n, s)| (n.clone(), *s, None)).collect();
        let holder = self.holder;
        let (rows, me, fighters) = placed(rows, |i, (_, s, _)| (!s.topped, std::cmp::Reverse(s.rung), std::cmp::Reverse(s.relic), holder != Some(i), std::cmp::Reverse(s.kills), s.deaths));
        let awards = awards(&rows, false, false);
        self.put_up(Board {
            rows,
            totals: None,
            side: None,
            awards,
            me,
            fighters,
            extras: Vec::new(),
            heads: Vec::new(),
        });
    }

    /// Somebody died. `scores` is the board after the kill was counted, in
    /// fighter order; the match ends here if that kill was the last one it
    /// needed.
    pub fn after_kill(&mut self, who: usize, by: usize, scores: &[(String, Score)]) {
        self.after_kill_in(who, by, scores, &[]);
    }

    /// The same, with each fighter's side, for team deathmatch.
    pub fn after_kill_in(&mut self, _who: usize, _by: usize, scores: &[(String, Score)], teams: &[Option<u8>]) {
        if self.over.is_some() || self.target == 0 {
            return;
        }
        match self.goal {
            Goal::Kills => {
                if scores.iter().any(|(_, s)| s.kills >= self.target) {
                    self.end_alone(scores);
                }
            }
            Goal::TeamKills => {
                let t = team_kills(scores, teams);
                if t.iter().any(|&k| k >= self.target) {
                    self.end_teams(t, scores, teams);
                }
            }
            Goal::Captures | Goal::Relic | Goal::Ladder => {}
        }
    }

    /// A side scored. `totals` is both sides' captures after it.
    pub fn after_capture(&mut self, totals: [u32; 2], scores: &[(String, Score)], teams: &[Option<u8>]) {
        if self.over.is_some() || self.goal != Goal::Captures || self.target == 0 {
            return;
        }
        if totals.iter().any(|&t| t >= self.target) {
            self.end_teams(totals, scores, teams);
        }
    }

    /// The clock, in a match that has one: when it runs out the side ahead
    /// wins and a level match is a draw. `totals` is whatever the goal
    /// counts, captures or a side's kills.
    pub fn tick(&mut self, dt: f32, totals: [u32; 2], scores: &[(String, Score)], teams: &[Option<u8>]) {
        if self.over.is_some() || self.time_s <= 0.0 {
            return;
        }
        self.clock += dt;
        if self.clock >= self.time_s {
            match self.goal {
                Goal::Kills => self.end_alone(scores),
                Goal::Relic | Goal::Ladder if teams.iter().all(|t| t.is_none()) => self.end_alone(scores),
                _ => self.end_teams(totals, scores, teams),
            }
        }
    }

    /// Back to a match being fought, from wherever it was: the pause
    /// menu's RESTART MATCH.
    pub fn reset(&mut self) {
        self.over = None;
        self.shown = 0.0;
        self.clock = 0.0;
        self.page = false;
    }

    /// End it now, as the clock would: for the headless tools.
    pub fn end_now(&mut self, totals: [u32; 2], scores: &[(String, Score)], teams: &[Option<u8>]) {
        if self.over.is_some() {
            return;
        }
        match self.goal {
            Goal::Kills => self.end_alone(scores),
            Goal::Relic | Goal::Ladder if teams.iter().all(|t| t.is_none()) => self.end_alone(scores),
            Goal::TeamKills => self.end_teams(team_kills(scores, teams), scores, teams),
            _ => self.end_teams(totals, scores, teams),
        }
    }

    /// Seconds played of a match with a clock, and how long it lasts.
    pub fn clock(&self) -> (f32, f32) {
        (self.clock, self.time_s)
    }

    /// One frame. Returns what the rules should put back when the player
    /// asks for another match. Enter while the board is still coming in
    /// finishes it instead.
    pub fn step(&mut self, dt: f32, _scores: &[(String, Score)], actions: &mut Actions) -> Option<Reset> {
        let again = std::mem::take(&mut actions.accept);
        if self.over.is_none() {
            return None;
        }
        self.shown += dt;
        if again && self.skip() {
            return None;
        }
        if again && self.shown >= SETTLE_S {
            self.over = None;
            self.shown = 0.0;
            self.clock = 0.0;
            return Some(Reset { scores: true });
        }
        None
    }

    /// Each fighter's extras, in fighter order: the board puts them in its
    /// own order.
    pub fn set_extras(&mut self, by_fighter: &[Extra]) {
        if let Some(b) = &mut self.over {
            b.extras = b.fighters.iter().map(|&f| by_fighter.get(f).cloned().unwrap_or_default()).collect();
        }
    }

    /// The player's head-to-head with each bot, for the board's panel.
    pub fn set_heads(&mut self, heads: Vec<Head>) {
        if let Some(b) = &mut self.over {
            b.heads = heads;
        }
    }

    /// The row fighter `who` placed in on the final board, from 0.
    pub fn place_of(&self, who: usize) -> Option<usize> {
        self.over.as_ref()?.fighters.iter().position(|&f| f == who)
    }

    /// The board's reveal, in time order: when each step comes, seconds
    /// after the board is first drawn.
    fn timeline(board: &Board) -> Vec<(f32, Reveal)> {
        let n = board.rows.len();
        let mut out = vec![(0.0, Reveal::Winner)];
        for k in 0..n {
            let i = n - 1 - k;
            out.push((ROW_AFTER + ROW_GAP * k as f32, Reveal::Row { place: i + 1, mine: board.me == Some(i) }));
        }
        let awards = ROW_AFTER + ROW_GAP * n as f32 + AWARD_AFTER;
        for (j, a) in board.awards.iter().enumerate() {
            out.push((awards + AWARD_GAP * j as f32, Reveal::Award { mine: board.me == Some(a.row), n: j }));
        }
        let heads = awards + AWARD_GAP * board.awards.len() as f32 + HEAD_AFTER;
        for (k, h) in board.heads.iter().enumerate() {
            out.push((heads + HEAD_GAP * k as f32, Reveal::Rival { turned: h.turned.is_some() }));
        }
        out
    }

    /// Seconds into the reveal: none before the board is drawn, and past
    /// its end when it is not staged or was skipped.
    fn reveal_t(&self) -> Option<f32> {
        let start = self.drawn.get()?;
        Some(if !self.staged.get() || self.skipped { f32::INFINITY } else { self.shown - start })
    }

    /// Whether the board is still coming in.
    pub fn revealing(&self) -> bool {
        let Some(b) = &self.over else { return false };
        let end = Self::timeline(b).last().map_or(0.0, |s| s.0);
        self.reveal_t().is_some_and(|t| t < end + 0.3)
    }

    /// Finish the reveal at once: true if there was one to finish.
    pub fn skip(&mut self) -> bool {
        let going = self.revealing();
        self.skipped |= going;
        going
    }

    /// The reveal's steps that have come since last asked, for the juice
    /// layer to sound. A skipped or unstaged reveal sounds nothing.
    pub fn reveal_due(&mut self) -> Vec<Reveal> {
        let (Some(b), Some(t)) = (&self.over, self.reveal_t()) else { return Vec::new() };
        let steps = Self::timeline(b);
        if t.is_infinite() {
            self.told = steps.len();
            return Vec::new();
        }
        let due: Vec<Reveal> = steps.iter().skip(self.told).take_while(|s| s.0 <= t).map(|s| s.1.clone()).collect();
        self.told += due.len();
        due
    }

    /// Which columns the sheet wants for this match.
    pub fn kinds(&self) -> Kinds {
        Kinds { flags: self.goal == Goal::Captures, relic: self.goal == Goal::Relic, ladder: self.goal == Goal::Ladder }
    }

    /// The board's rows as the sheet's lines.
    fn lines(board: &Board) -> Vec<sheet::Line> {
        board
            .rows
            .iter()
            .enumerate()
            .map(|(i, (name, sc, team))| sheet::Line { name: name.clone(), team: *team, me: board.me == Some(i), score: *sc, extra: board.extras.get(i).cloned().unwrap_or_default() })
            .collect()
    }

    /// The final scoreboard, drawn over the HUD once the match is over and
    /// nothing at all before that. It waits for a match that is running on,
    /// and with the juice layer's announcements on it comes in a step at a
    /// time (`timeline`): the winner's name, the rows from the last place
    /// up, the player's own numbers counting up, the awards, and the
    /// head-to-head lines. Tab turns to every fighter's numbers.
    pub fn draw(&self, hud: &mut Hud, pops: &crate::juice::Pops, w: f32, h: f32, s: f32) {
        let Some(board) = self.over.as_ref().filter(|_| !pops.running_on) else { return };
        if self.drawn.get().is_none() {
            self.drawn.set(Some(self.shown));
            self.staged.set(pops.reveal);
        }
        let t = self.reveal_t().unwrap_or(0.0);
        // Everything the match was is behind this; dim it.
        hud.rect(0.0, 0.0, w, h, [0.04, 0.03, 0.05, 0.7]);
        let ink = [1.0, 0.97, 0.94, 0.95];
        let dim = [1.0, 0.97, 0.94, 0.6];
        let won = [1.0, 0.86, 0.6, 1.0];
        let footer = self.footer.as_deref().unwrap_or("ENTER REMATCH      ESC CHANGE MAP OR QUIT");
        let tab = if self.page { "TAB BACK TO THE BOARD" } else { "TAB EVERY NUMBER" };
        if self.page {
            let lines = Self::lines(board);
            let nemesis = board.heads.iter().find(|h| h.nemesis).map(|h| h.name.as_str());
            let end = sheet::table(hud, "EVERY NUMBER", &lines, self.kinds(), nemesis, w, h * 0.1, s);
            sheet::heads(hud, &board.heads, 22.0 * s, end + 6.0 * s, s, board.heads.len());
            let mut c = Corner::new(Side::BottomMiddle, w, h, s);
            c.text(hud, 1.0, dim, footer);
            c.text(hud, 0.9, dim, tab);
            return;
        }
        let times = Self::timeline(board);
        let row_at = |i: usize| times.iter().find(|s| matches!(s.1, Reveal::Row { place, .. } if place == i + 1)).map_or(0.0, |s| s.0);
        let rows_end = ROW_AFTER + ROW_GAP * board.rows.len() as f32;
        self.draw_awards(hud, board, t, rows_end + AWARD_AFTER, w, h, s);
        // The columns this match counts: captures first in capture the flag.
        let mut cols: Vec<(&str, fn(&Score) -> u32)> = Vec::new();
        if self.goal == Goal::Ladder {
            cols.push(("RUNG", |s: &Score| s.rung));
        }
        if self.goal == Goal::Captures {
            cols.push(("CAPS", |s: &Score| s.caps));
        }
        if self.goal == Goal::Relic {
            cols.push(("RELIC", |s: &Score| s.relic));
        }
        cols.push(("KILLS", |s: &Score| s.kills));
        cols.push(("DEATHS", |s: &Score| s.deaths));
        // The stack grows upward, so this is drawn bottom first: the footer,
        // then the places from last to first, then the heading on top. The
        // screen is passed short so the block sits above the middle.
        let mut c = Corner::new(Side::BottomMiddle, w, h * 0.78, s);
        c.text(hud, 0.9, dim, tab);
        c.text(hud, 1.0, dim, footer);
        c.gap(1.0);
        // One size for every row, the winner told apart by its colour, so
        // the name column is the same width for all of them. The number
        // columns are as wide as their own headings, which are wider than
        // any score.
        let big = s * 1.5;
        let name_w = board.rows.iter().map(|(n, _, _)| Hud::text_width(n, big)).fold(0.0, f32::max);
        let num_w = Hud::text_width("DEATHS", s).max(Hud::text_width(if self.goal == Goal::Relic { "000" } else { "00" }, big));
        let col = 6.0 * s;
        let table = name_w + (num_w + col) * cols.len() as f32;
        let right = |k: usize| name_w + (col + num_w) * (k as f32 + 1.0);
        for (i, (name, sc, team)) in board.rows.iter().enumerate().rev() {
            let row = c.row(table, 13.0 * big);
            let age = t - row_at(i);
            if age < 0.0 {
                continue;
            }
            // Slid in from the left and brightening, its numbers counting
            // up from nothing.
            let u = (age / ROW_IN).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - u) * (1.0 - u);
            let dx = -(1.0 - ease) * 30.0 * s;
            let count = (age / (ROW_IN * 2.5)).clamp(0.0, 1.0);
            // In a team match a row is its side's colour, the player's own
            // row at full strength.
            let mut tint = match team {
                Some(t) => {
                    let k = TEAM_INK[(*t as usize).min(1)];
                    [k[0], k[1], k[2], if board.me == Some(i) { 1.0 } else { 0.75 }]
                }
                None if i == 0 => won,
                None if board.me == Some(i) => ink,
                None => dim,
            };
            tint[3] *= ease;
            if board.me == Some(i) {
                hud.rect(row.x - 4.0 * s + dx, row.y, table + 8.0 * s, 13.0 * big - 2.0 * s, [1.0, 0.86, 0.6, 0.12 * ease]);
            }
            let base = row.y + 1.0 * s;
            hud.label(row.x + dx, base, big, tint, name);
            // Right-aligned on their own columns, so the numbers line up
            // however long the names are.
            for (k, (_, f)) in cols.iter().enumerate() {
                let v = ((f(sc) as f32 * count).round() as u32).to_string();
                hud.label(row.x + dx + right(k) - Hud::text_width(&v, big), base, big, tint, &v);
            }
            // The juggernaut's row says so, past its numbers, loud.
            if self.juggernaut.is_some() && board.fighters.get(i).copied() == self.juggernaut {
                let tag = "JUGGERNAUT";
                let x = row.x + dx + table + 8.0 * s;
                let y = base + 2.0 * s;
                let pulse = 0.85 + 0.15 * (self.shown * 5.0).sin();
                hud.label(x + s, y + s, s * 1.2, [0.2, 0.0, 0.15, 0.8 * ease], tag);
                hud.label(x, y, s * 1.2, [1.0, 0.3 * pulse + 0.2, 0.55, ease], tag);
            }
        }
        // The column headings sit over the table, so above it in the stack.
        let caption = [1.0, 0.97, 0.94, 0.45];
        let head = c.row(table, 12.0 * s);
        for (k, (text, _)) in cols.iter().enumerate() {
            hud.label(head.x + right(k) - Hud::text_width(text, s), head.y, s, caption, text);
        }
        c.gap(0.5);
        // A hairline under the heading, the width of the table.
        let rule = c.row(table, 2.0 * s);
        hud.rect(rule.x, rule.y, rule.w, (0.6 * s).max(1.0), [1.0, 0.86, 0.6, 0.5]);
        c.gap(0.4);
        let (heading, colour) = match (board.totals, board.side) {
            (Some(t), Some(side)) => {
                let k = side as usize;
                (format!("{} WINS {} - {}", TEAM_NAMES[k], t[k], t[1 - k]), TEAM_INK[k])
            }
            (Some(t), None) => (format!("A DRAW, {} - {}", t[0], t[1]), won),
            _ => match self.winner() {
                Some(_) if board.me == Some(0) => ("YOU WIN".to_string(), won),
                Some(n) => (format!("{n} WINS"), won),
                None => ("MATCH OVER".to_string(), won),
            },
        };
        // The winner's name in the game's loudest lettering, first of all.
        let size = s * 2.6;
        let lettered = [colour[0], colour[1], colour[2]];
        let ink = board.totals.map(|_| lettered);
        let hw = pops.headline_width_in(&heading, size, ink);
        let r = c.row(hw, 12.0 * size);
        // A side's win in its colour; a deathmatch's in every colour.
        pops.headline(hud, (w - hw) * 0.5, r.y, size, ink, colour, t.min(100.0), &heading);
        let what = match (self.target(), self.goal) {
            (_, Goal::Relic) => Some("MOST TIME WITH THE RELIC".to_string()),
            (_, Goal::Ladder) => Some("FIRST TO THE TOP OF THE LADDER".to_string()),
            (Some(t), Goal::Captures) => Some(format!("FIRST TO {t} CAPTURES")),
            (Some(t), _) => Some(format!("FIRST TO {t}")),
            (None, _) => None,
        };
        // What was played for, and with what mutators.
        let what = match (what, self.mutators.is_empty()) {
            (Some(w), false) => Some(format!("{w}   WITH {}", self.mutators)),
            (None, false) => Some(format!("WITH {}", self.mutators)),
            (w, true) => w,
        };
        if let Some(what) = what {
            c.gap(0.4);
            c.text(hud, 1.0, dim, &what);
        }
        // Down the left: the player's own numbers, counting up once the rows
        // are in, and their head-to-head with each bot, a line at a time.
        // Under the stats overlay (F3), which takes the top left.
        let x = 22.0 * s;
        let mut y = h * 0.18;
        if let (Some(me), true) = (board.me, t >= rows_end) {
            let lines = Self::lines(board);
            let count = ((t - rows_end) / COUNT_S).clamp(0.0, 1.0);
            y = sheet::mine(hud, &lines[me], self.kinds(), x, y, 170.0 * s, s, count) + 6.0 * s;
        }
        let heads_from = times.iter().find(|s| matches!(s.1, Reveal::Rival { .. })).map_or(f32::INFINITY, |s| s.0);
        let shown = if t >= heads_from { 1 + ((t - heads_from) / HEAD_GAP) as usize } else { 0 };
        if shown > 0 {
            sheet::heads(hud, &board.heads, x, y, s, shown.min(board.heads.len()));
        }
    }
}

impl Round {
    /// The awards in a row of cards along the bottom, under the board,
    /// coming in one by one after its last row, each rising into place.
    #[allow(clippy::too_many_arguments)]
    fn draw_awards(&self, hud: &mut Hud, board: &Board, t: f32, after: f32, w: f32, h: f32, s: f32) {
        let n = board.awards.len();
        if n == 0 {
            return;
        }
        let gap = 6.0 * s;
        let card_w = ((w * 0.86 - gap * (n as f32 - 1.0)) / n as f32).min(130.0 * s);
        let card_h = 40.0 * s;
        let total = card_w * n as f32 + gap * (n as f32 - 1.0);
        let (x0, y0) = ((w - total) * 0.5, h * 0.82);
        for (i, a) in board.awards.iter().enumerate() {
            let age = t - (after + AWARD_GAP * i as f32);
            if age < 0.0 {
                continue;
            }
            let u = (age / 0.25).clamp(0.0, 1.0);
            let k = 1.0 - (1.0 - u) * (1.0 - u);
            let y = y0 + (1.0 - k) * 12.0 * s;
            let x = x0 + i as f32 * (card_w + gap);
            let mine = board.me == Some(a.row);
            hud.rect(x, y, card_w, card_h, [0.1, 0.07, 0.12, 0.85 * k]);
            hud.rect(x, y, card_w, (1.2 * s).max(1.0), if mine { [1.0, 0.75, 0.2, k] } else { [1.0, 0.86, 0.6, 0.8 * k] });
            let centre = |hud: &mut Hud, yy: f32, size: f32, tint: [f32; 4], text: &str| {
                let tw = Hud::text_width(text, size);
                let size = if tw > card_w - 4.0 * s { size * (card_w - 4.0 * s) / tw } else { size };
                let tw = Hud::text_width(text, size);
                hud.label(x + (card_w - tw) * 0.5, yy, size, [tint[0], tint[1], tint[2], tint[3] * k], text);
            };
            centre(hud, y + 5.0 * s, s * 0.9, [1.0, 0.86, 0.6, 0.85], a.title);
            let tint = if mine { [1.0, 0.97, 0.94, 1.0] } else { [1.0, 0.97, 0.94, 0.85] };
            centre(hud, y + 15.0 * s, s * 1.3, tint, &a.name);
            centre(hud, y + 29.0 * s, s * 0.9, [1.0, 0.97, 0.94, 0.55], &a.figure);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each award goes to whoever leads it, the first on the board where
    /// two are level, and aim needs enough rounds fired to count.
    #[test]
    fn awards_go_to_who_earned_them() {
        let row = |n: &str, s: Score| (n.to_string(), s, None);
        let rows = vec![
            row(
                "YOU",
                Score {
                    kills: 9,
                    dealt: 900.0,
                    shots: 10,
                    hits: 9,
                    best_run: 4,
                    ..Default::default()
                },
            ),
            row(
                "KILN",
                Score {
                    kills: 7,
                    dealt: 1200.0,
                    shots: 40,
                    hits: 20,
                    best_run: 4,
                    heads: 3,
                    ..Default::default()
                },
            ),
            row(
                "FLUX",
                Score {
                    kills: 2,
                    dealt: 300.0,
                    shots: 30,
                    hits: 21,
                    heads: 1,
                    ..Default::default()
                },
            ),
        ];
        let a = awards(&rows, false, false);
        let of = |t: &str| a.iter().find(|x| x.title == t).map(|x| x.name.as_str());
        assert_eq!(of("MOST DAMAGE"), Some("KILN"));
        assert_eq!(of("BEST AIM"), Some("FLUX"), "ten rounds is too few to count");
        assert_eq!(of("LONGEST RUN"), Some("YOU"), "level runs go to the first on the board");
        assert_eq!(of("HEAD HUNTER"), Some("KILN"));
        assert_eq!(of("MOST VALUABLE"), None, "a deathmatch names no most valuable player");
        assert_eq!(of("FLAG RUNNER"), None);
        let none = awards(&[row("YOU", Score::default())], true, true);
        assert!(none.is_empty(), "a match where nothing happened has no awards: {none:?}");
    }

    fn board(kills: &[u32]) -> Vec<(String, Score)> {
        kills
            .iter()
            .enumerate()
            .map(|(i, k)| {
                (
                    if i == 0 { "YOU".to_string() } else { format!("BOT{i}") },
                    Score {
                        kills: *k,
                        deaths: 1,
                        ..Default::default()
                    },
                )
            })
            .collect()
    }

    #[test]
    fn the_match_ends_when_somebody_reaches_the_target() {
        let mut r = Round::new(3);
        r.after_kill(1, 0, &board(&[2, 0]));
        assert!(!r.frozen(), "two of three is not a win");
        r.after_kill(1, 0, &board(&[3, 0]));
        assert!(r.frozen() && r.winner() == Some("YOU"));
    }

    #[test]
    fn a_target_of_zero_plays_on_forever() {
        let mut r = Round::new(0);
        r.after_kill(1, 0, &board(&[99, 0]));
        assert!(!r.frozen() && r.target().is_none());
    }

    #[test]
    fn the_winner_is_whoever_has_the_most_kills() {
        let mut r = Round::new(5);
        r.after_kill(0, 2, &board(&[1, 3, 5]));
        assert_eq!(r.winner(), Some("BOT2"));
    }

    #[test]
    fn play_again_waits_out_the_shot_that_ended_it() {
        let mut r = Round::new(1);
        let b = board(&[1, 0]);
        r.after_kill(1, 0, &b);
        let mut a = Actions { accept: true, ..Default::default() };
        assert_eq!(r.step(0.1, &b, &mut a), None, "the key that ended the match restarted it");
        assert!(r.frozen());
        a.accept = true;
        assert_eq!(r.step(SETTLE_S, &b, &mut a), Some(Reset { scores: true }));
        assert!(!r.frozen(), "the match did not start again");
    }

    /// The scoreboard is drawn only once there is one, and it stays inside
    /// the screen it is given.
    #[test]
    fn the_scoreboard_comes_up_with_the_result_and_not_before() {
        let (w, h) = (1600.0, 900.0);
        let mut hud = Hud::default();
        let mut r = Round::new(2);
        r.draw(&mut hud, &Default::default(), w, h, 2.0);
        assert!(hud.items.is_empty(), "a match still being fought drew a scoreboard");
        let done = board(&[2, 0, 1]);
        r.after_kill(1, 0, &done);
        r.draw(&mut hud, &Default::default(), w, h, 2.0);
        assert!(hud.items.len() > 10, "the scoreboard drew almost nothing: {} items", hud.items.len());
        for it in &hud.items {
            let [x, y, iw, ih] = it.rect;
            assert!(x >= -1.0 && y >= -1.0 && x + iw <= w + 1.0 && y + ih <= h + 1.0, "the scoreboard ran off the screen: {:?}", it.rect);
        }
    }

    #[test]
    fn nothing_is_taken_from_the_actions_of_a_running_match() {
        let mut r = Round::new(5);
        let b = board(&[1, 0]);
        let mut a = Actions::default();
        a.accept = true;
        assert_eq!(r.step(0.1, &b, &mut a), None);
        assert!(!a.accept, "the match left Enter lying in the actions");
    }

    fn teams() -> Vec<Option<u8>> {
        vec![Some(0), Some(1), Some(0)]
    }

    /// In team deathmatch it is a side's kills between them that count, so
    /// nobody has to reach the target alone.
    #[test]
    fn a_side_wins_on_its_kills_between_them() {
        let mut r = Round::playing(Goal::TeamKills, 5, 0.0);
        r.after_kill_in(1, 0, &board(&[2, 4, 2]), &teams());
        assert!(!r.frozen(), "four kills of five ended it");
        r.after_kill_in(1, 0, &board(&[3, 4, 2]), &teams());
        assert!(r.frozen(), "the cyan side has five between them and played on");
        assert_eq!(r.winning_side(), Some(0));
    }

    #[test]
    fn captures_end_a_match_and_the_clock_ends_a_level_one_as_a_draw() {
        let mut r = Round::playing(Goal::Captures, 3, 60.0);
        r.after_capture([1, 2], &board(&[0, 0, 0]), &teams());
        assert!(!r.frozen());
        r.after_capture([1, 3], &board(&[0, 0, 0]), &teams());
        assert!(r.frozen() && r.winning_side() == Some(1));
        let mut r = Round::playing(Goal::Captures, 3, 1.0);
        r.tick(0.6, [1, 1], &board(&[0, 0, 0]), &teams());
        assert!(!r.frozen());
        r.tick(0.6, [1, 1], &board(&[0, 0, 0]), &teams());
        assert!(r.frozen() && r.winning_side().is_none(), "a level match on time was not a draw");
    }

    /// With announcements on the board comes in a step at a time: the
    /// winner, the rows from last place up, the awards, the head-to-heads.
    /// Enter finishes it before it plays again, and a skipped reveal sounds
    /// nothing more.
    #[test]
    fn the_board_is_revealed_a_step_at_a_time() {
        let mut r = Round::new(2);
        let done = board(&[2, 0, 1]);
        r.after_kill(1, 0, &done);
        assert!(r.reveal_due().is_empty(), "nothing is told before the board is drawn");
        let staged = crate::juice::Pops::revealing();
        let mut hud = Hud::default();
        r.draw(&mut hud, &staged, 1600.0, 900.0, 2.0);
        let mut a = Actions::default();
        r.step(0.05, &done, &mut a);
        assert_eq!(r.reveal_due(), vec![Reveal::Winner]);
        r.step(ROW_AFTER + ROW_GAP * 0.5, &done, &mut a);
        // The last place first: BOT1 on no kills.
        assert_eq!(r.reveal_due(), vec![Reveal::Row { place: 3, mine: false }]);
        assert!(r.revealing());
        a.accept = true;
        assert_eq!(r.step(0.1, &done, &mut a), None, "Enter finished the reveal and did not play again");
        assert!(!r.revealing() && r.frozen());
        assert!(r.reveal_due().is_empty(), "a skipped reveal sounded the rest");
        a.accept = true;
        assert_eq!(r.step(0.1, &done, &mut a), Some(Reset { scores: true }));
    }

    /// The rows know their fighters, so the extras and the places follow
    /// fighter order however the board sorted.
    #[test]
    fn the_board_keeps_each_rows_fighter() {
        let mut r = Round::new(2);
        r.after_kill(1, 0, &board(&[1, 0, 2]));
        assert_eq!(r.place_of(2), Some(0), "fighter 2 won");
        assert_eq!(r.place_of(0), Some(1));
        let extra = |g: &str| Extra { gun: Some(g.into()), medals: 1, best: None };
        r.set_extras(&[extra("A"), extra("B"), extra("C")]);
        let b = r.over.as_ref().unwrap();
        assert_eq!(b.extras[0].gun.as_deref(), Some("C"));
        let lines = Round::lines(b);
        assert!(lines[1].me && lines[1].extra.gun.as_deref() == Some("A"));
    }

    /// A team board is drawn in the sides' colours and stays on screen.
    #[test]
    fn a_team_board_stays_on_the_screen() {
        let (w, h) = (1600.0, 900.0);
        let mut hud = Hud::default();
        let mut r = Round::playing(Goal::Captures, 1, 0.0);
        r.after_capture([1, 0], &board(&[2, 1, 0]), &teams());
        r.draw(&mut hud, &Default::default(), w, h, 2.0);
        assert!(hud.items.len() > 10);
        // The second page, too.
        r.page = true;
        r.draw(&mut hud, &Default::default(), w, h, 2.0);
        for it in &hud.items {
            let [x, y, iw, ih] = it.rect;
            assert!(x >= -1.0 && y >= -1.0 && x + iw <= w + 1.0 && y + ih <= h + 1.0, "the board ran off the screen: {:?}", it.rect);
        }
    }
}
