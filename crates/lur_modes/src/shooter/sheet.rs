//! The stats sheet: every fighter's numbers in one table, and the player's
//! head-to-head with each bot. Tab puts it up during a match (`Arena::sheet`)
//! and it is the final board's second page; the final board's own panels
//! ("YOUR MATCH", "HEAD TO HEAD") are drawn from the same pieces.

use super::rivals::Head;
use super::round::TEAM_INK;
use crate::brain::Score;
use lur_ui::hud::Hud;

/// What the final board knows of a fighter beyond their `Score`: the gun
/// they killed most with, and the medals they earned (`feats::Earned`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extra {
    pub gun: Option<String>,
    pub medals: u32,
    pub best: Option<String>,
}

/// One fighter's line of the sheet.
#[derive(Clone, Debug)]
pub struct Line {
    pub name: String,
    pub team: Option<u8>,
    pub me: bool,
    pub score: Score,
    pub extra: Extra,
}

/// Which columns a match has beyond the usual: flags, and the relic.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kinds {
    pub flags: bool,
    pub relic: bool,
    /// GUN LADDER: the rung each fighter reached.
    pub ladder: bool,
}

const INK: [f32; 4] = [1.0, 0.97, 0.94, 0.95];
const DIM: [f32; 4] = [1.0, 0.97, 0.94, 0.6];
const CAPTION: [f32; 4] = [1.0, 0.86, 0.6, 0.85];
const GOLD: [f32; 4] = [1.0, 0.86, 0.6, 1.0];
/// The colours a head-to-head line is told in: the player ahead, behind,
/// and a lead that turned this match.
const AHEAD: [f32; 4] = [0.55, 1.0, 0.6, 1.0];
const BEHIND: [f32; 4] = [1.0, 0.45, 0.4, 1.0];
const HOT: [f32; 4] = [1.0, 0.75, 0.2, 1.0];

/// Share of hits to rounds fired, as a percentage; "-" with none fired.
pub fn accuracy(s: &Score) -> String {
    match s.shots {
        0 => "-".to_string(),
        n => format!("{:.0}%", (s.hits as f32 / n as f32 * 100.0).min(100.0)),
    }
}

/// Seconds as m:ss.
pub fn clock(secs: f32) -> String {
    let t = secs.max(0.0).round() as u32;
    format!("{}:{:02}", t / 60, t % 60)
}

/// The sheet's columns: heading and the value for a line.
fn columns(k: Kinds) -> Vec<(&'static str, Box<dyn Fn(&Line) -> String>)> {
    let mut c: Vec<(&'static str, Box<dyn Fn(&Line) -> String>)> = Vec::new();
    if k.ladder {
        c.push(("RUNG", Box::new(|l: &Line| if l.score.topped { "TOP".into() } else { l.score.rung.to_string() })));
    }
    c.extend::<Vec<(&'static str, Box<dyn Fn(&Line) -> String>)>>(vec![
        ("KILLS", Box::new(|l: &Line| l.score.kills.to_string())),
        ("DEATHS", Box::new(|l: &Line| l.score.deaths.to_string())),
        ("DEALT", Box::new(|l: &Line| format!("{:.0}", l.score.dealt))),
        ("TAKEN", Box::new(|l: &Line| format!("{:.0}", l.score.taken))),
        ("AIM", Box::new(|l: &Line| accuracy(&l.score))),
        ("RUN", Box::new(|l: &Line| l.score.best_run.to_string())),
    ]);
    if k.flags {
        c.push(("TAKES", Box::new(|l: &Line| l.score.grabs.to_string())));
        c.push(("CAPS", Box::new(|l: &Line| l.score.caps.to_string())));
        c.push(("RETURNS", Box::new(|l: &Line| l.score.returns.to_string())));
    }
    if k.relic {
        c.push(("RELIC", Box::new(|l: &Line| l.score.relic.to_string())));
        c.push(("HELD", Box::new(|l: &Line| clock(l.score.relic_s))));
    }
    c.push(("MEDALS", Box::new(|l: &Line| l.extra.medals.to_string())));
    c.push(("FAVOURITE", Box::new(|l: &Line| l.extra.gun.clone().unwrap_or_else(|| "-".into()))));
    c.push(("BEST MEDAL", Box::new(|l: &Line| l.extra.best.clone().unwrap_or_else(|| "-".into()))));
    c
}

/// The whole table, centred, its top at `top`; returns where it ends.
/// `nemesis` names the bot the word goes beside.
#[allow(clippy::too_many_arguments)]
pub fn table(hud: &mut Hud, title: &str, lines: &[Line], k: Kinds, nemesis: Option<&str>, w: f32, top: f32, s: f32) -> f32 {
    let cols = columns(k);
    // Sized down until it fits the screen with a margin.
    let mut size = s * 1.1;
    let gap = |size: f32| 5.0 * size;
    let widths = |size: f32| -> (f32, Vec<f32>) {
        let name = lines.iter().map(|l| Hud::text_width(&l.name, size) + if nemesis == Some(l.name.as_str()) { Hud::text_width("  NEMESIS", size * 0.8) } else { 0.0 }).fold(Hud::text_width("NAME", size), f32::max);
        let each = cols.iter().map(|(h, f)| lines.iter().map(|l| Hud::text_width(&f(l), size)).fold(Hud::text_width(h, size * 0.8), f32::max)).collect();
        (name, each)
    };
    let (mut name_w, mut each) = widths(size);
    for _ in 0..6 {
        let total = name_w + each.iter().map(|c| c + gap(size)).sum::<f32>();
        if total <= w * 0.94 {
            break;
        }
        size *= 0.88;
        (name_w, each) = widths(size);
    }
    let total = name_w + each.iter().map(|c| c + gap(size)).sum::<f32>();
    let x0 = ((w - total) * 0.5).floor();
    let line_h = 12.0 * size;
    let mut y = top;
    let title_w = Hud::text_width(title, s * 1.6);
    hud.label(((w - title_w) * 0.5).floor(), y, s * 1.6, GOLD, title);
    y += 20.0 * s;
    // The panel behind it all.
    let rows_h = line_h * (lines.len() as f32 + 1.0) + 4.0 * s;
    hud.rect(x0 - 6.0 * s, y - 4.0 * s, total + 12.0 * s, rows_h + 8.0 * s, [0.05, 0.04, 0.08, 0.82]);
    hud.label(x0, y, size * 0.8, CAPTION, "NAME");
    let mut x = x0 + name_w;
    for ((h, _), cw) in cols.iter().zip(&each) {
        x += gap(size);
        hud.label(x + cw - Hud::text_width(h, size * 0.8), y, size * 0.8, CAPTION, h);
        x += cw;
    }
    y += line_h;
    hud.rect(x0, y - 2.0 * s, total, (0.6 * s).max(1.0), [1.0, 0.86, 0.6, 0.5]);
    for l in lines {
        let tint = match l.team {
            Some(t) => {
                let c = TEAM_INK[(t as usize).min(1)];
                [c[0], c[1], c[2], if l.me { 1.0 } else { 0.8 }]
            }
            None if l.me => GOLD,
            None => INK,
        };
        if l.me {
            hud.rect(x0 - 4.0 * s, y - 1.0 * s, total + 8.0 * s, line_h, [1.0, 0.86, 0.6, 0.12]);
        }
        let end = x0 + hud.label(x0, y, size, tint, &l.name);
        if nemesis == Some(l.name.as_str()) {
            hud.label(end + Hud::text_width(" ", size), y + 1.5 * size, size * 0.8, BEHIND, "NEMESIS");
        }
        let mut x = x0 + name_w;
        for ((_, f), cw) in cols.iter().zip(&each) {
            x += gap(size);
            let v = f(l);
            hud.label(x + cw - Hud::text_width(&v, size), y, size, tint, &v);
            x += cw;
        }
        y += line_h;
    }
    y + 8.0 * s
}

/// The colour a head-to-head is told in: green with the player ahead on
/// kills all time, red behind.
fn lead_ink(h: &Head) -> [f32; 4] {
    match (h.all.kills as i64 - h.all.deaths as i64).signum() {
        1 => AHEAD,
        -1 => BEHIND,
        _ => INK,
    }
}

/// The head-to-head panel, its top left at (x, y): a row a bot with this
/// match's kills each way, all time's, and the matches finished above it,
/// and under a row the news it makes (the lead turning, a run). The first
/// `shown` rows are drawn. Returns where it ends.
pub fn heads(hud: &mut Hud, heads: &[Head], x: f32, y: f32, s: f32, shown: usize) -> f32 {
    if heads.is_empty() {
        return y;
    }
    let size = s * 0.9;
    let small = s * 0.75;
    let name_w = heads.iter().map(|h| Hud::text_width(&h.name, size)).fold(Hud::text_width("BOT", size), f32::max) + 6.0 * s;
    let col = Hud::text_width("THIS MATCH", small).max(Hud::text_width("000 - 000", size)) + 6.0 * s;
    let news_w = heads.iter().flat_map(|h| [&h.turned, &h.run]).flatten().map(|t| Hud::text_width(t, small) + 8.0 * s).fold(0.0, f32::max);
    let width = (name_w + col * 3.0).max(news_w);
    let rows: usize = heads.iter().take(shown).map(|h| 1 + usize::from(h.turned.is_some()) + usize::from(h.run.is_some())).sum();
    hud.rect(x - 6.0 * s, y - 4.0 * s, width + 12.0 * s, 26.0 * s + rows as f32 * 10.0 * size + 4.0 * s, [0.05, 0.04, 0.08, 0.78]);
    hud.label(x, y, s * 1.1, GOLD, "HEAD TO HEAD");
    let y = y + 14.0 * s;
    let right = |k: usize| x + name_w + col * (k as f32 + 1.0);
    for (k, h) in ["THIS MATCH", "ALL TIME", "ABOVE"].iter().enumerate() {
        hud.label(right(k) - Hud::text_width(h, small), y, small, CAPTION, h);
    }
    let mut y = y + 10.0 * s;
    for h in heads.iter().take(shown) {
        let ink = lead_ink(h);
        let w = hud.label(x, y, size, INK, &h.name);
        if h.nemesis {
            hud.label(x + w + 3.0 * s, y + 1.5 * s, small, BEHIND, "NEMESIS");
        }
        let now = format!("{} - {}", h.now.kills, h.now.deaths);
        let all = format!("{} - {}", h.all.kills, h.all.deaths);
        let above = if h.all.played > 0 { format!("{} OF {}", h.all.above, h.all.played) } else { "-".into() };
        for (k, v) in [now, all, above].iter().enumerate() {
            hud.label(right(k) - Hud::text_width(v, size), y, size, if k == 1 { ink } else { INK }, v);
        }
        y += 10.0 * size;
        for news in [&h.turned, &h.run].into_iter().flatten() {
            hud.label(x + 8.0 * s, y, small, HOT, news);
            y += 10.0 * size;
        }
    }
    y + 6.0 * s
}

/// The player's own match in a panel, top left at (x, y): the numbers
/// past the board's kills and deaths. `count` runs 0 to 1 as they count up.
#[allow(clippy::too_many_arguments)]
pub fn mine(hud: &mut Hud, l: &Line, k: Kinds, x: f32, y: f32, width: f32, s: f32, count: f32) -> f32 {
    let up = |v: f32| (v * count.clamp(0.0, 1.0)).round();
    let mut lines: Vec<(&str, String)> = vec![
        ("DAMAGE DEALT", format!("{:.0}", up(l.score.dealt))),
        ("DAMAGE TAKEN", format!("{:.0}", up(l.score.taken))),
        ("ACCURACY", if l.score.shots == 0 { "-".into() } else { format!("{:.0}%", up((l.score.hits as f32 / l.score.shots as f32 * 100.0).min(100.0))) }),
        ("BEST STREAK", format!("{:.0}", up(l.score.best_run as f32))),
        ("FAVOURITE GUN", l.extra.gun.clone().unwrap_or_else(|| "-".into())),
        ("MEDALS", format!("{:.0}", up(l.extra.medals as f32))),
    ];
    if let Some(b) = &l.extra.best {
        lines.push(("BEST MEDAL", b.clone()));
    }
    if k.flags {
        lines.push(("FLAGS TAKEN", format!("{:.0}", up(l.score.grabs as f32))));
        lines.push(("CAPTURED", format!("{:.0}", up(l.score.caps as f32))));
        lines.push(("RETURNED", format!("{:.0}", up(l.score.returns as f32))));
    }
    if k.ladder {
        lines.push(("RUNG REACHED", if l.score.topped { "TOP".to_string() } else { l.score.rung.to_string() }));
    }
    if k.relic {
        lines.push(("RELIC POINTS", format!("{:.0}", up(l.score.relic as f32))));
        lines.push(("RELIC HELD", clock(up(l.score.relic_s))));
    }
    let size = s * 0.9;
    hud.rect(x - 6.0 * s, y - 4.0 * s, width + 12.0 * s, 16.0 * s + lines.len() as f32 * 10.0 * size + 6.0 * s, [0.05, 0.04, 0.08, 0.78]);
    hud.label(x, y, s * 1.1, GOLD, "YOUR MATCH");
    let mut y = y + 15.0 * s;
    for (what, v) in &lines {
        hud.label(x, y, size, DIM, what);
        hud.label(x + width - Hud::text_width(v, size), y, size, INK, v);
        y += 10.0 * size;
    }
    y + 6.0 * s
}

impl super::Arena {
    /// Tab's sheet over a match being fought: everyone's numbers so far,
    /// best first, and the player's head-to-head with each bot.
    pub(super) fn draw_sheet(&self, rules: &dyn super::rules::Rules, hud: &mut Hud, w: f32, h: f32, s: f32) {
        hud.rect(0.0, 0.0, w, h, [0.03, 0.02, 0.05, 0.55]);
        let sides = self.sides();
        let mut lines: Vec<Line> = self
            .scores()
            .into_iter()
            .enumerate()
            .map(|(i, (name, score))| {
                let e = self.feats.earned.get(i).cloned().unwrap_or_default();
                Line {
                    name,
                    team: sides.get(i).copied().flatten(),
                    me: i == 0 && !self.bench,
                    score,
                    extra: Extra { gun: e.favourite().map(str::to_string), medals: e.medals, best: e.best.map(|b| b.2) },
                }
            })
            .collect();
        let count = |s: &Score| rules.points(s).unwrap_or(s.kills);
        lines.sort_by_key(|l| (l.team, std::cmp::Reverse(count(&l.score)), l.score.deaths));
        let heads = self.heads(rules);
        let nemesis = heads.iter().find(|h| h.nemesis).map(|h| h.name.clone());
        let end = table(hud, "THE MATCH SO FAR", &lines, self.round.kinds(), nemesis.as_deref(), w, h * 0.1, s);
        let end = heads_panel(hud, &heads, w, end + 6.0 * s, s);
        let tip = "TAB TO CLOSE";
        hud.label((w - Hud::text_width(tip, s)) * 0.5, end.max(h * 0.5) + 4.0 * s, s, DIM, tip);
    }
}

/// The head-to-head panel centred under the sheet.
fn heads_panel(hud: &mut Hud, h: &[Head], w: f32, y: f32, s: f32) -> f32 {
    // Measured by drawing it off screen first would cost a frame's items;
    // the width is the same sum `heads` makes.
    let size = s * 0.9;
    let small = s * 0.75;
    let name_w = h.iter().map(|h| Hud::text_width(&h.name, size)).fold(Hud::text_width("BOT", size), f32::max) + 6.0 * s;
    let col = Hud::text_width("THIS MATCH", small).max(Hud::text_width("000 - 000", size)) + 6.0 * s;
    let x = ((w - (name_w + col * 3.0)) * 0.5).floor();
    heads(hud, h, x, y, s, h.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::rivals::{Line as Record, Tally};

    fn line(name: &str, me: bool) -> Line {
        Line {
            name: name.into(),
            team: None,
            me,
            score: Score { kills: 7, deaths: 3, shots: 40, hits: 10, dealt: 812.4, taken: 650.0, best_run: 4, grabs: 2, caps: 1, returns: 3, relic: 45, relic_s: 75.0, ..Default::default() },
            extra: Extra { gun: Some("RAIL".into()), medals: 5, best: Some("TRIPLE KILL".into()) },
        }
    }

    /// Each column reads its own number, the flag and relic ones only where
    /// the match has them.
    #[test]
    fn the_sheet_has_a_column_for_each_stat() {
        let l = line("KILN", false);
        let read = |k: Kinds| columns(k).into_iter().map(|(h, f)| (h, f(&l))).collect::<Vec<_>>();
        let plain = read(Kinds::default());
        let get = |v: &[(&str, String)], h: &str| v.iter().find(|c| c.0 == h).map(|c| c.1.clone());
        assert_eq!(get(&plain, "DEALT").as_deref(), Some("812"));
        assert_eq!(get(&plain, "TAKEN").as_deref(), Some("650"));
        assert_eq!(get(&plain, "AIM").as_deref(), Some("25%"));
        assert_eq!(get(&plain, "RUN").as_deref(), Some("4"));
        assert_eq!(get(&plain, "FAVOURITE").as_deref(), Some("RAIL"));
        assert_eq!(get(&plain, "MEDALS").as_deref(), Some("5"));
        assert_eq!(get(&plain, "BEST MEDAL").as_deref(), Some("TRIPLE KILL"));
        assert_eq!(get(&plain, "CAPS"), None, "a deathmatch has no flag columns");
        let all = read(Kinds { flags: true, relic: true, ladder: false });
        assert_eq!(get(&all, "TAKES").as_deref(), Some("2"));
        assert_eq!(get(&all, "RETURNS").as_deref(), Some("3"));
        assert_eq!(get(&all, "HELD").as_deref(), Some("1:15"));
        assert_eq!(accuracy(&Score::default()), "-");
    }

    /// The table and the panels stay on a small screen however many stats
    /// a match has.
    #[test]
    fn the_sheet_fits_the_screen() {
        let (w, h, s) = (1280.0, 720.0, 2.0);
        let mut hud = Hud::default();
        let lines: Vec<Line> = ["YOU", "CRUCIBLE", "BELLOWS", "TAPHOLE", "SCORIA", "DROSSEL"].iter().enumerate().map(|(i, n)| line(n, i == 0)).collect();
        let end = table(&mut hud, "THE MATCH SO FAR", &lines, Kinds { flags: true, relic: true, ladder: true }, Some("CRUCIBLE"), w, 40.0, s);
        let head = Head { name: "CRUCIBLE".into(), now: Tally { kills: 2, deaths: 3, unanswered: 2 }, all: Record { played: 4, above: 1, kills: 14, deaths: 12 }, turned: Some("YOU NOW LEAD CRUCIBLE 14-12".into()), run: None, nemesis: true };
        let end = heads(&mut hud, &[head.clone(), head], 40.0, end, s, 2);
        mine(&mut hud, &lines[0], Kinds { flags: true, relic: true, ladder: true }, 40.0, 20.0, 240.0, s, 1.0);
        assert!(end < h);
        for it in &hud.items {
            let [x, y, iw, ih] = it.rect;
            assert!(x >= -1.0 && y >= -1.0 && x + iw <= w + 1.0 && y + ih <= h + 1.0, "the sheet ran off the screen: {:?}", it.rect);
        }
    }
}
