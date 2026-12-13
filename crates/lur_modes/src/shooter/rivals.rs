//! The player's record against each bot: this match's kills each way, who
//! is the player's nemesis, and the head-to-head kept from one session to
//! the next in `rivals.json` in the save folder, beside the race records.
//!
//! A bot is known by its name (KILN, SLAG), whatever its skill, so the
//! record follows it from map to map; the split by skill is kept under it.
//! Bots with no name of their own (BOT1, a guest's P2) are not kept. Only a
//! match with a person in it counts, never the zombie round. Kills are
//! written as they happen, so a match left early still counts its kills; a
//! match is only counted as played once it is over.

use super::rules::Rules;
use super::sheet::Extra;
use super::{Arena, Book};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Kills of the player in a row, unanswered, that make a bot their nemesis.
pub const NEMESIS_AT: u32 = 2;
/// Matches running before a run is worth a word.
const RUN_TOLD: i32 = 2;

/// This match between the player and one bot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The player's kills of them, and theirs of the player.
    pub kills: u32,
    pub deaths: u32,
    /// Their kills of the player since the player last killed them.
    pub unanswered: u32,
}

/// This match's tallies, one a bot in bot order.
#[derive(Clone, Debug, Default)]
pub struct Feud {
    pub tally: Vec<Tally>,
}

impl Feud {
    fn of(&mut self, bot: usize) -> &mut Tally {
        if self.tally.len() <= bot {
            self.tally.resize(bot + 1, Tally::default());
        }
        &mut self.tally[bot]
    }

    /// Bot `bot` killed the player.
    pub fn died_to(&mut self, bot: usize) {
        let t = self.of(bot);
        t.deaths += 1;
        t.unanswered += 1;
    }

    /// The player killed bot `bot`. True if it was their nemesis: payback.
    pub fn killed(&mut self, bot: usize) -> bool {
        let payback = self.nemesis() == Some(bot);
        let t = self.of(bot);
        t.kills += 1;
        t.unanswered = 0;
        payback
    }

    /// The bot that has killed the player most without being killed back,
    /// at least `NEMESIS_AT` times; level, the one with more kills of the
    /// player this match, then the first.
    pub fn nemesis(&self) -> Option<usize> {
        let mut best: Option<(usize, &Tally)> = None;
        for (i, t) in self.tally.iter().enumerate() {
            if t.unanswered < NEMESIS_AT {
                continue;
            }
            if best.is_none_or(|(_, b)| (t.unanswered, t.deaths) > (b.unanswered, b.deaths)) {
                best = Some((i, t));
            }
        }
        best.map(|(i, _)| i)
    }

    pub fn get(&self, bot: usize) -> Tally {
        self.tally.get(bot).copied().unwrap_or_default()
    }
}

/// Matches and kills between the player and one bot, at one skill or all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Line {
    /// Matches played to the end together, and of those the ones where the
    /// player finished above the bot on the final board.
    pub played: u32,
    pub above: u32,
    /// The player's kills of the bot, and the bot's of the player.
    pub kills: u32,
    pub deaths: u32,
}

/// The player against one bot, all time.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rival {
    #[serde(flatten)]
    pub all: Line,
    /// How the last match went: "above" or "below" the bot; empty before
    /// the first.
    pub last: String,
    /// Matches running the same way: above it that many in a row when
    /// positive, below when negative.
    pub run: i32,
    /// The same by the bot's skill (novice to godlike).
    pub skills: BTreeMap<String, Line>,
}

impl Rival {
    /// The player's kills of the bot less the bot's of the player.
    pub fn lead(&self) -> i64 {
        self.all.kills as i64 - self.all.deaths as i64
    }
}

/// Every bot the player has met.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rivals {
    /// By the bot's name in capitals.
    pub bots: BTreeMap<String, Rival>,
}

/// Whether a bot's name is its own, worth keeping a record under: not a
/// numbered stand-in (BOT2) or a guest's seat (P2).
pub fn named(name: &str) -> bool {
    let n = name.trim().to_uppercase();
    let numbered = |prefix: &str| n.strip_prefix(prefix).is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()));
    !n.is_empty() && !numbered("BOT") && !numbered("P") && !n.starts_with('#')
}

impl Rivals {
    pub fn path(save_dir: &Path) -> PathBuf {
        save_dir.join("rivals.json")
    }

    /// The record in `save_dir`; empty where the file is missing or
    /// unreadable.
    pub fn load(save_dir: &Path) -> Rivals {
        std::fs::read_to_string(Self::path(save_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, save_dir: &Path) {
        crate::race::records::write_json(&Self::path(save_dir), self, "rivals");
    }

    pub fn get(&self, name: &str) -> Option<&Rival> {
        self.bots.get(&name.to_uppercase())
    }

    fn entry(&mut self, name: &str) -> &mut Rival {
        self.bots.entry(name.to_uppercase()).or_default()
    }

    /// A kill between the player and bot `name` at `skill`: the player's
    /// (`mine`) or the bot's.
    pub fn kill(&mut self, name: &str, skill: &str, mine: bool) {
        let r = self.entry(name);
        for l in [&mut r.all, r.skills.entry(skill.to_string()).or_default()] {
            if mine {
                l.kills += 1;
            } else {
                l.deaths += 1;
            }
        }
    }

    /// A match against bot `name` at `skill` played to the end, the player
    /// finishing above it or not.
    pub fn finish(&mut self, name: &str, skill: &str, above: bool) {
        let r = self.entry(name);
        for l in [&mut r.all, r.skills.entry(skill.to_string()).or_default()] {
            l.played += 1;
            l.above += u32::from(above);
        }
        r.run = match (above, r.run) {
            (true, n) if n > 0 => n + 1,
            (true, _) => 1,
            (false, n) if n < 0 => n - 1,
            (false, _) => -1,
        };
        r.last = if above { "above" } else { "below" }.to_string();
    }
}

/// Who leads on kills, from the player's side: 1 the player, -1 the bot, 0
/// level.
fn side(lead: i64) -> i64 {
    lead.signum()
}

/// What the head-to-head says of one bot at the end of a match: this
/// match's kills each way, the record now, and a line for a lead that
/// changed hands or a run worth telling.
#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub name: String,
    pub now: Tally,
    pub all: Line,
    /// The lead changed this match: "YOU NOW LEAD SLAG 14-12".
    pub turned: Option<String>,
    /// "SLAG HAS BEATEN YOU 3 MATCHES RUNNING".
    pub run: Option<String>,
    pub nemesis: bool,
}

/// The head-to-head for bot `name`: `before` is its all-time line at the
/// start of the match, `rival` the record now (None for a bot with no
/// record kept).
pub fn head(name: &str, now: Tally, before: Line, rival: Option<&Rival>, nemesis: bool) -> Head {
    let all = rival.map_or(Line { kills: now.kills, deaths: now.deaths, ..Line::default() }, |r| r.all);
    let (was, is) = (side(before.kills as i64 - before.deaths as i64), side(all.kills as i64 - all.deaths as i64));
    let turned = (rival.is_some() && was != is && now.kills + now.deaths > 0).then(|| match is {
        1 => format!("YOU NOW LEAD {name} {}-{}", all.kills, all.deaths),
        -1 => format!("{name} NOW LEADS YOU {}-{}", all.deaths, all.kills),
        _ => format!("LEVEL WITH {name} AT {}-{}", all.kills, all.deaths),
    });
    let run = rival.map(|r| r.run).filter(|r| r.abs() >= RUN_TOLD).map(|r| {
        if r > 0 {
            format!("YOU HAVE BEATEN {name} {r} MATCHES RUNNING")
        } else {
            format!("{name} HAS BEATEN YOU {} MATCHES RUNNING", -r)
        }
    });
    Head { name: name.to_string(), now, all, turned, run, nemesis }
}

impl Arena {
    /// Whether this match counts toward the record: a person is playing, by
    /// rules that keep one, in a run that keeps it.
    fn keeps(&self, rules: &dyn Rules) -> bool {
        self.keep_records && !self.bench && rules.records()
    }

    /// Read the record from the save folder `saves`, once, and note where
    /// each bot stood at the start.
    pub(super) fn open_book(&mut self, rules: &dyn Rules, saves: &Path) {
        if self.book.is_some() || !self.keeps(rules) || saves.as_os_str().is_empty() {
            return;
        }
        let rivals = Rivals::load(saves);
        self.book = Some(Book { dir: saves.to_path_buf(), rivals, before: Vec::new(), counted: false });
        self.restart_book();
    }

    /// A new match: where each bot stands now is the start of it.
    pub(super) fn restart_book(&mut self) {
        let Some(book) = &mut self.book else { return };
        book.before = self.bots.iter().map(|b| book.rivals.get(&b.name).map_or_else(Line::default, |r| r.all)).collect();
        book.counted = false;
    }

    /// Bot `bot` and the record kept against it, if it is one with a name.
    fn kept(&self, bot: usize) -> Option<(&str, String)> {
        let b = self.bots.get(bot)?;
        named(&b.name).then(|| (b.name.as_str(), self.skills.get(bot).cloned().unwrap_or_default()))
    }

    /// A credited kill between the player and a bot goes in the record at
    /// once, so a match left early still counts it.
    pub(super) fn book_kill(&mut self, who: usize, by: usize) {
        let (bot, mine) = match (who, by) {
            (0, b) if b > 0 => (b - 1, false),
            (w, 0) if w > 0 => (w - 1, true),
            _ => return,
        };
        let Some((name, skill)) = self.kept(bot).map(|(n, s)| (n.to_string(), s)) else { return };
        let Some(book) = &mut self.book else { return };
        book.rivals.kill(&name, &skill, mine);
        book.rivals.save(&book.dir);
    }

    /// The match is over: it counts as played against every bot in it, the
    /// player above or below each on the final board.
    /// In a team match only the other side's bots count, and the player is
    /// above them when their side won.
    pub(super) fn book_finish(&mut self) {
        let Some(me) = self.round.place_of(0) else { return };
        let team = self.me.team;
        let won = team.is_some() && self.round.winning_side() == team;
        let kept: Vec<(String, String, bool)> = (0..self.bots.len())
            .filter(|&i| team.is_none() || self.bots[i].fighter.team != team)
            .filter_map(|i| {
                let above = if team.is_some() { won } else { self.round.place_of(i + 1).is_some_and(|p| me < p) };
                self.kept(i).map(|(n, s)| (n.to_string(), s, above))
            })
            .collect();
        let Some(book) = &mut self.book else { return };
        if std::mem::replace(&mut book.counted, true) {
            return;
        }
        for (name, skill, above) in kept {
            book.rivals.finish(&name, &skill, above);
        }
        book.rivals.save(&book.dir);
    }

    /// The head-to-head with every bot against the player in this match:
    /// this match's kills, the record, and the news. Teammates have none.
    pub(super) fn heads(&self, rules: &dyn Rules) -> Vec<Head> {
        if self.bench || !rules.records() {
            return Vec::new();
        }
        let nemesis = self.feats.feud.nemesis();
        self.bots
            .iter()
            .enumerate()
            .filter(|(_, b)| self.me.team.is_none() || b.fighter.team != self.me.team)
            .map(|(i, b)| {
                let now = self.feats.feud.get(i);
                let kept = self.book.as_ref().filter(|_| named(&b.name));
                let before = kept.and_then(|k| k.before.get(i).copied()).unwrap_or_default();
                head(&b.name.to_uppercase(), now, before, kept.and_then(|k| k.rivals.get(&b.name)), nemesis == Some(i))
            })
            .collect()
    }

    /// The final board's extras and head-to-head, once, when it goes up.
    pub(super) fn dress_board(&mut self, rules: &dyn Rules) {
        if !self.round.frozen() || std::mem::replace(&mut self.dressed, true) {
            return;
        }
        if self.keeps(rules) {
            self.book_finish();
        }
        let extras: Vec<Extra> = (0..=self.bots.len())
            .map(|f| {
                let e = self.feats.earned.get(f).cloned().unwrap_or_default();
                Extra { gun: e.favourite().map(str::to_string), medals: e.medals, best: e.best.map(|b| b.2) }
            })
            .collect();
        self.round.set_extras(&extras);
        let heads = self.heads(rules);
        self.round.set_heads(heads);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The nemesis is whoever has the most unanswered kills of the player,
    /// two or more, and killing them is payback that ends it.
    #[test]
    fn a_nemesis_is_made_and_paid_back() {
        let mut f = Feud::default();
        f.died_to(1);
        assert_eq!(f.nemesis(), None, "one kill is not a nemesis");
        f.died_to(1);
        f.died_to(2);
        assert_eq!(f.nemesis(), Some(1));
        f.died_to(2);
        f.died_to(2);
        assert_eq!(f.nemesis(), Some(2), "three unanswered beat two");
        assert!(!f.killed(1), "killing somebody else is not payback");
        assert!(f.killed(2), "killing the nemesis is payback");
        assert_eq!(f.nemesis(), None, "bot 1 was answered as well");
        assert_eq!(f.get(2), Tally { kills: 1, deaths: 3, unanswered: 0 });
        assert_eq!(f.get(7), Tally::default());
    }

    /// Kills and matches add up on the whole line and on the skill's, and
    /// the run counts matches going one way.
    #[test]
    fn the_record_adds_up_by_bot_and_by_skill() {
        let mut r = Rivals::default();
        r.kill("Kiln", "easy", true);
        r.kill("KILN", "easy", true);
        r.kill("KILN", "godlike", false);
        r.finish("KILN", "easy", true);
        r.finish("KILN", "easy", true);
        let k = r.get("kiln").unwrap();
        assert_eq!(k.all, Line { played: 2, above: 2, kills: 2, deaths: 1 });
        assert_eq!(k.skills["easy"], Line { played: 2, above: 2, kills: 2, deaths: 0 });
        assert_eq!(k.skills["godlike"].deaths, 1);
        assert_eq!((k.run, k.last.as_str()), (2, "above"));
        r.finish("KILN", "godlike", false);
        let k = r.get("KILN").unwrap();
        assert_eq!((k.run, k.last.as_str(), k.all.played, k.all.above), (-1, "below", 3, 2));
    }

    /// The file reads back as written; a missing or broken one is an empty
    /// record, and an older one without the skills still loads.
    #[test]
    fn the_record_saves_and_loads() {
        let dir = std::env::temp_dir().join(format!("lurelia_rivals_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Rivals::load(&dir), Rivals::default(), "no file is no record");
        let mut r = Rivals::default();
        r.kill("SLAG", "average", false);
        r.finish("SLAG", "average", false);
        r.save(&dir);
        assert_eq!(Rivals::load(&dir), r);
        std::fs::write(Rivals::path(&dir), r#"{"bots": {"RIG": {"played": 4, "above": 1, "kills": 9, "deaths": 12}}}"#).unwrap();
        let old = Rivals::load(&dir);
        assert_eq!(old.get("RIG").map(|g| g.all), Some(Line { played: 4, above: 1, kills: 9, deaths: 12 }));
        assert!(old.get("RIG").unwrap().skills.is_empty());
        std::fs::write(Rivals::path(&dir), "not json").unwrap();
        assert_eq!(Rivals::load(&dir), Rivals::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_named_bots_are_kept() {
        assert!(named("KILN") && named("Slag") && named("Rig"));
        assert!(!named("BOT2") && !named("bot11") && !named("P2") && !named("#3") && !named(""));
        assert!(named("BOTANIST") && named("PIP"));
    }

    /// The lead changing hands is told, and a run of two or more.
    #[test]
    fn the_head_to_head_tells_a_lead_turning() {
        let before = Line { kills: 12, deaths: 13, ..Line::default() };
        let mut r = Rival { all: Line { played: 5, above: 3, kills: 14, deaths: 13 }, run: 2, ..Rival::default() };
        let now = Tally { kills: 2, deaths: 0, unanswered: 0 };
        let h = head("SLAG", now, before, Some(&r), false);
        assert_eq!(h.turned.as_deref(), Some("YOU NOW LEAD SLAG 14-13"));
        assert_eq!(h.run.as_deref(), Some("YOU HAVE BEATEN SLAG 2 MATCHES RUNNING"));
        r.run = -3;
        r.all = before;
        let h = head("SLAG", Tally::default(), before, Some(&r), true);
        assert_eq!(h.turned, None, "nothing changed");
        assert_eq!(h.run.as_deref(), Some("SLAG HAS BEATEN YOU 3 MATCHES RUNNING"));
        r.all = Line { kills: 13, deaths: 14, ..Line::default() };
        let h = head("SLAG", Tally { kills: 0, deaths: 1, unanswered: 1 }, Line { kills: 13, deaths: 13, ..Line::default() }, Some(&r), false);
        assert_eq!(h.turned.as_deref(), Some("SLAG NOW LEADS YOU 14-13"));
    }
}
