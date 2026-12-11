//! A match played as one round of a cup (`crate::cup`): the round is scored
//! when it is over, its board shows the cup's table beside it, and Enter goes
//! on to the next round's map rather than playing this one again. After the
//! last round the final table comes up, with the trophy, and Enter on that
//! goes back to the arena's cards. A rotation is the same without the
//! table: Enter on a board goes to the next map, and round again.
//!
//! The cup knows the fighters by name, so a bot is the same entrant on every
//! map; the launch plays the cup's own roster each time (`games.rs`).

use super::Shooter;
use crate::cup::{Cup, Finish};
use lur_ui::hud::Hud;

/// The least time the final table is up before Enter will leave it.
const FINAL_SETTLE_S: f32 = 1.2;

#[derive(Default)]
pub struct Series {
    /// The cup, on the round being played.
    pub cup: Option<Cup>,
    /// The cup on its next round, once the player has asked for it.
    pub next: Option<Cup>,
    /// Enter on the final table: back to the cards.
    pub leave: bool,
    /// Seconds the final table has been up, once it is.
    table: Option<f32>,
    /// The finish has gone to the trophies.
    reported: bool,
    /// Each entrant's points before this round, for what it gained them.
    before: Vec<u32>,
}

impl Series {
    pub fn final_up(&self) -> bool {
        self.table.is_some()
    }
}

/// The trophy for a place in the final table, and its colour.
pub fn trophy(place: usize) -> Option<(&'static str, [f32; 4])> {
    match place {
        1 => Some(("GOLD TROPHY", [1.0, 0.82, 0.2, 1.0])),
        2 => Some(("SILVER TROPHY", [0.75, 0.85, 0.95, 1.0])),
        3 => Some(("BRONZE TROPHY", [0.95, 0.6, 0.3, 1.0])),
        _ => None,
    }
}

fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "TH",
        (1, _) => "ST",
        (2, _) => "ND",
        (3, _) => "RD",
        _ => "TH",
    };
    format!("{n}{suffix}")
}

impl Shooter {
    /// Make this match a round of a cup, or of nothing.
    pub fn set_cup(&mut self, cup: Option<Cup>) {
        self.round.footer = cup.as_ref().map(|c| {
            let next = c.upcoming().map(|s| s.title.to_uppercase());
            match next {
                _ if c.last() => "ENTER FOR THE FINAL TABLE      ESC FOR THE MENU".to_string(),
                Some(n) if c.rotation => format!("ENTER FOR THE NEXT MAP, {n}      ESC FOR THE MENU"),
                Some(n) => format!("ENTER FOR ROUND {}, {n}      ESC FOR THE MENU", c.at + 2),
                None => "ESC FOR THE MENU".to_string(),
            }
        });
        self.series = Series {
            before: cup.as_ref().map(|c| c.points.clone()).unwrap_or_default(),
            cup,
            ..Series::default()
        };
    }

    /// The round is over: score it in the cup, once.
    pub(super) fn series_score(&mut self) {
        if self.bench {
            return;
        }
        let Some(order) = self.round.order() else { return };
        if let Some(c) = &mut self.series.cup {
            if !c.scored() {
                c.score_names(&order);
            }
        }
    }

    /// Enter on the board of a cup's round: on to the next round, or to the
    /// final table after the last.
    pub(super) fn series_enter(&mut self) {
        let Some(c) = &self.series.cup else { return };
        if c.done() {
            self.series.table.get_or_insert(0.0);
        } else if self.series.next.is_none() {
            self.series.next = Some(c.next());
        }
    }

    /// The final table's clock, and Enter on it.
    pub(super) fn series_step(&mut self, dt: f32, enter: bool) {
        if let Some(t) = &mut self.series.table {
            *t += dt;
            if enter && *t >= FINAL_SETTLE_S {
                self.series.leave = true;
            }
        }
    }

    /// The cup's final standing, once, for the trophies.
    pub(super) fn series_final(&mut self) -> Option<(String, Finish)> {
        let c = self.series.cup.as_ref().filter(|c| c.done())?;
        if self.series.reported || self.bench {
            return None;
        }
        self.series.reported = true;
        let (place, points) = c.standing();
        Some((c.name.clone(), Finish { place, points }))
    }

    /// The cup over the board: its table to the right of a round's board, or
    /// the final table on its own.
    pub(super) fn series_draw(&self, hud: &mut Hud, pops: &crate::juice::Pops, w: f32, h: f32, s: f32) {
        let Some(c) = &self.series.cup else { return };
        if c.rotation || pops.running_on {
            return;
        }
        if let Some(t) = self.series.table {
            draw_final(hud, c, t >= FINAL_SETTLE_S, w, h, s);
        } else if self.round.frozen() && c.scored() {
            draw_standings(hud, c, &self.series.before, w, h, s);
        }
    }
}

/// The table after a round, at the right: place, name, points and what this
/// round gave them (`before` is each entrant's points before it).
pub fn draw_standings(hud: &mut Hud, c: &Cup, before: &[u32], w: f32, h: f32, s: f32) {
    let ink = [1.0, 0.97, 0.94, 0.9];
    let dim = [1.0, 0.97, 0.94, 0.55];
    let gold = [1.0, 0.86, 0.6, 1.0];
    let size = s * 1.2;
    let line = 12.0 * size;
    let rows = c.table();
    let panel_w = 120.0 * s;
    let x = w - panel_w - 14.0 * s;
    let mut y = h * 0.2;
    hud.rect(x - 6.0 * s, y - 8.0 * s, panel_w + 12.0 * s, line * (rows.len() as f32 + 3.4) + 8.0 * s, [0.04, 0.03, 0.05, 0.55]);
    hud.label(x, y, size, gold, &c.title);
    y += line;
    hud.label(x, y, s, dim, &format!("AFTER ROUND {} OF {}", c.at + 1, c.len()));
    y += line * 1.2;
    for (place, (k, pts)) in rows.iter().enumerate() {
        let name = c.name_of(*k).unwrap_or("?");
        let tint = if *k == 0 { gold } else { ink };
        hud.label(x, y, size, tint, &format!("{}  {name}", place + 1));
        let gained = pts.saturating_sub(before.get(*k).copied().unwrap_or(0));
        let num = format!("{pts}");
        let plus = format!("+{gained}");
        let pw = Hud::text_width(&plus, s);
        hud.label(x + panel_w - pw, y + 1.0 * s, s, dim, &plus);
        let nw = Hud::text_width(&num, size);
        hud.label(x + panel_w - pw - 6.0 * s - nw, y, size, tint, &num);
        y += line;
    }
    if let Some((k, gap)) = c.rival() {
        let who = c.name_of(k).unwrap_or("?");
        let words = match gap {
            g if g > 0 => format!("CHASING {who}, {g} BEHIND"),
            0 => format!("LEVEL WITH {who}"),
            g => format!("{who} IS {} BEHIND YOU", -g),
        };
        hud.label(x, y + 0.4 * line, s, dim, &words);
    }
}

/// The final table, in the middle of the screen, and the trophy; `settled`
/// once Enter will leave it.
pub fn draw_final(hud: &mut Hud, c: &Cup, settled: bool, w: f32, h: f32, s: f32) {
    hud.rect(0.0, 0.0, w, h, [0.04, 0.03, 0.05, 0.78]);
    let ink = [1.0, 0.97, 0.94, 0.9];
    let dim = [1.0, 0.97, 0.94, 0.6];
    let gold = [1.0, 0.86, 0.6, 1.0];
    let centre = |hud: &mut Hud, y: f32, size: f32, tint: [f32; 4], text: &str| {
        let tw = Hud::text_width(text, size);
        hud.label((w - tw) * 0.5, y, size, tint, text);
    };
    let mut y = h * 0.18;
    centre(hud, y, s * 2.6, gold, &c.title);
    y += 30.0 * s;
    centre(hud, y, s * 1.1, dim, "FINAL TABLE");
    y += 22.0 * s;
    let size = s * 1.5;
    let line = 13.0 * size;
    let rows = c.table();
    let name_w = rows.iter().map(|(k, _)| Hud::text_width(c.name_of(*k).unwrap_or("?"), size)).fold(0.0, f32::max);
    let table_w = name_w + 60.0 * s;
    let x = (w - table_w) * 0.5;
    for (place, (k, pts)) in rows.iter().enumerate() {
        let tint = match trophy(place + 1) {
            Some((_, t)) if place < 3 => t,
            _ if *k == 0 => ink,
            _ => dim,
        };
        let tint = if *k == 0 { [tint[0], tint[1], tint[2], 1.0] } else { tint };
        hud.label(x - 18.0 * s, y, size, tint, &format!("{}", place + 1));
        hud.label(x, y, size, tint, c.name_of(*k).unwrap_or("?"));
        let num = pts.to_string();
        hud.label(x + table_w - Hud::text_width(&num, size), y, size, tint, &num);
        y += line;
    }
    y += 10.0 * s;
    let (place, pts) = c.standing();
    let (words, tint) = match trophy(place) {
        Some((t, k)) => (t.to_string(), k),
        None => (format!("{} PLACE, NO TROPHY THIS TIME", ordinal(place)), dim),
    };
    centre(hud, y, s * 2.0, tint, &words);
    y += 24.0 * s;
    centre(hud, y, s * 1.1, dim, &format!("{pts} POINTS OVER {} ROUNDS", c.len()));
    if settled {
        centre(hud, h * 0.9, s, dim, "ENTER TO FINISH");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_read_as_ordinals() {
        assert_eq!([1, 2, 3, 4, 11, 12, 13, 21, 22].map(ordinal), ["1ST", "2ND", "3RD", "4TH", "11TH", "12TH", "13TH", "21ST", "22ND"]);
    }
}
