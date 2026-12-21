//! The race's director: what each moment of a race looks like. Banners are
//! the race's own business (GO, laps, the finish), callouts the player's.

use super::moment::{RaceMoment, Reveal, Rival, Start};
use super::{Director, Feel, Moment, Play, Say};
use crate::noises::{Kick, Kind};

/// Seconds between the beats of an incoming rocket, far off and close. The
/// close one keeps the edge's pulses under three a second.
const BEAT_S: [f32; 2] = [0.9, 0.36];
/// Seconds between a shield's flares, so a burst of rounds is one or two.
const FLARE_S: f32 = 0.3;
/// How big a slam is the full effect, with words, 0 to 1. A smaller one is
/// only felt and heard.
const SLAM_SAID: f32 = 0.4;
/// How much harder an overtake lands on the last lap.
const LAST_LAP: f32 = 1.3;
/// Seconds between hit sounds, so a burst of the gun ticks rather than
/// buzzes; and the hull points of a hit that sounds and pops fullest.
const TICK_S: f32 = 0.07;
const TICK_FULL: f32 = 25.0;
/// A landing's tiers by air time, seconds: under `AIR_SAID` a hop, felt and
/// heard but not lettered; then the seconds, BIG AIR and HUGE AIR, each
/// lettered bigger. A bad landing from as long is lettered small and plain
/// (LANDED FLAT under the seconds), and from a strike of `HARD_HIT` m/s or
/// more it is HARD LANDING.
const AIR_SAID: f32 = 0.9;
const AIR_BIG: f32 = 1.6;
const AIR_HUGE: f32 = 2.6;
const HARD_HIT: f32 = 9.0;
/// How long after a landing's words LOW GRAVITY's HANG TIME stays quiet,
/// seconds: one landing gets one line.
const ONE_LANDING_S: f32 = 0.5;
/// Spring strikes, m/s, that are a landing's full thump.
const THUMP_FULL: f32 = 8.0;

pub struct Race {
    last_lap: bool,
    beat: f32,
    flare: f32,
    tick: f32,
    /// The finish as announced, for a record to be added to.
    finish: Option<(String, String)>,
    /// Seconds since a landing was lettered.
    landed: f32,
}

/// A landing of the player's kart. The clean one is celebrated: its air
/// time lettered bigger the longer it flew, the view dipping and coming
/// back. A flat or bad one is smaller and duller, with a deeper dip and no
/// celebration, and a hard one says so. An air trick is named, a tier
/// up. Every one thumps,
/// sized by the strike (`Kind::Touchdown`). The landing boost's kick
/// (`Boost(Kick::Landing)`) has no words, so a clean landing has one line.
pub(super) fn landed(air: f32, impact: f32, clean: bool, trick: Option<&str>) -> Play {
    let amount = (impact / THUMP_FULL).clamp(0.3, 1.4);
    let noise = Some(Kind::Touchdown(impact));
    // An air trick landed clean (vehicle/trick.rs), however short the
    // flight, is lettered a tier up from its air time: its name the big
    // line, the time under it.
    if let (true, Some(name)) = (clean, trick) {
        let recipe = if air < AIR_BIG { "race_landed_big" } else { "race_landed_huge" };
        let say = Say { text: name.to_string(), sub: format!("{air:.1} S   CLEAN"), key: "air", needed: false };
        return Play { amount: (air / AIR_HUGE + 0.3).clamp(0.8, 1.3), noise, say: Some(say), ..Play::of(recipe) };
    }
    if air < AIR_SAID {
        return Play { amount: if clean { amount * 0.7 } else { amount.max(0.7) }, noise, ..Play::of("race_touchdown") };
    }
    if !clean {
        if impact >= HARD_HIT {
            return Play { amount, noise, say: with("HARD LANDING", format!("{air:.1} S AIR"), "air"), ..Play::of("race_landed_hard") };
        }
        return Play { amount, noise, say: with(format!("{air:.1} S AIR"), "LANDED FLAT", "air"), ..Play::of("race_landed_flat") };
    }
    let (recipe, text, sub) = match air {
        a if a < AIR_BIG => ("race_landed", format!("{a:.1} S AIR"), "CLEAN".to_string()),
        a if a < AIR_HUGE => ("race_landed_big", "BIG AIR".to_string(), format!("{a:.1} S   CLEAN")),
        a => ("race_landed_huge", "HUGE AIR".to_string(), format!("{a:.1} S   CLEAN")),
    };
    Play { amount: (air / AIR_HUGE).clamp(0.6, 1.2), noise, say: Some(Say { text, sub, key: "air", needed: false }), ..Play::of(recipe) }
}

impl Default for Race {
    fn default() -> Race {
        Race { last_lap: false, beat: 0.0, flare: 0.0, tick: 0.0, finish: None, landed: ONE_LANDING_S }
    }
}

fn say(text: impl Into<String>, key: &'static str, needed: bool) -> Option<Say> {
    Some(Say { text: text.into(), sub: String::new(), key, needed })
}

fn with(text: impl Into<String>, sub: impl Into<String>, key: &'static str) -> Option<Say> {
    Some(Say { text: text.into(), sub: sub.into(), key, needed: true })
}

impl Race {
    fn place(&self, from: usize, to: usize, rival: Rival) -> Play {
        let amount = if self.last_lap { LAST_LAP } else { 1.0 };
        let ink = Some(rival.ink);
        if to > from {
            return Play { amount, ink, side: -1.0, say: say(format!("{} PASSED YOU", rival.name), "place", false), ..Play::of("race_passed") };
        }
        let text = match from - to {
            1 => format!("PASSED {}", rival.name),
            n => format!("UP {n} PLACES"),
        };
        if to == 1 {
            let sub = Say { text: "INTO THE LEAD".into(), sub: text, key: "place", needed: false };
            return Play { amount, say: Some(sub), ..Play::of("race_lead") };
        }
        Play { amount, ink, say: say(text, "place", false), ..Play::of("race_pass") }
    }
}

impl Director for Race {
    fn moment(&mut self, m: &Moment, out: &mut Vec<Play>) {
        let Moment::Race(m) = m else { return };
        let play = match m {
            RaceMoment::Count(_) => Play::of("race_count"),
            RaceMoment::Started(Start::Clean) => Play { say: say("GO", "start", true), ..Play::of("race_go") },
            RaceMoment::Started(Start::Rocket) => Play { say: with("GO", "ROCKET START", "start"), noise: Some(Kind::Kick(Kick::Rocket)), ..Play::of("race_rocket_start") },
            RaceMoment::Started(Start::Bogged) => Play { say: with("GO", "BOGGED DOWN", "start"), ..Play::of("race_bogged") },
            RaceMoment::DriftTier(t) => {
                // The colour of the player's drift smoke and sparks.
                let ink = Some(crate::vehicle::draw::drift_colour(0, *t).map(|c| c as f32 / 255.0));
                let recipe = match t {
                    1 => "race_drift_1",
                    2 => "race_drift_2",
                    _ => "race_drift_3",
                };
                Play { ink, ..Play::of(recipe) }
            }
            // A boost's sound says where it came from (`Kind::Kick`), in
            // place of the recipe's chime, which older builds still play.
            RaceMoment::DriftBoost(t) => Play { amount: *t as f32 / 3.0, noise: Some(Kind::Kick(Kick::Drift)), ..Play::of("race_drift_boost") },
            RaceMoment::Boost(k) => {
                let recipe = match k {
                    Kick::Pad => "race_boost_pad",
                    Kick::Landing => "race_boost_landing",
                    _ => "race_boost_item",
                };
                Play { noise: Some(Kind::Kick(*k)), ..Play::of(recipe) }
            }
            RaceMoment::Slipstream => Play::of("race_slipstream"),
            RaceMoment::Slingshot => Play { say: say("SLINGSHOT", "draft", false), ..Play::of("race_slingshot") },
            RaceMoment::Place { from, to, rival } => self.place(*from, *to, *rival),
            RaceMoment::Hit { rival, at } => Play { ink: Some(rival.ink), at: Some(*at), say: say(format!("HIT {}", rival.name), "hit", true), ..Play::of("race_hit") },
            RaceMoment::HitBy { rival, at } => Play { at: Some(*at), say: say(format!("HIT BY {}", rival.name), "hit_by", true), ..Play::of("race_hit_by") },
            RaceMoment::Slam { rival, at, power, mine } => {
                let amount = 0.35 + 0.65 * power;
                if *power < SLAM_SAID {
                    Play { amount, at: Some(*at), ..Play::of("race_thump") }
                } else if *mine {
                    Play { amount, ink: Some(rival.ink), at: Some(*at), say: say(format!("SLAMMED {}", rival.name), "slam", false), ..Play::of("race_slam") }
                } else {
                    Play { amount, at: Some(*at), say: say(format!("{} SLAMMED YOU", rival.name), "slam", false), ..Play::of("race_slammed") }
                }
            }
            RaceMoment::Bowled { at } => Play { at: Some(*at), ..Play::of("race_bowled") },
            RaceMoment::RocketLock(r) => {
                // The first beat comes at once.
                self.beat = 0.0;
                Play { say: say(format!("{} ROCKET LOCKED ON YOU", r.name), "lock", true), ..Play::of("race_lock") }
            }
            RaceMoment::ShieldUp => Play { say: say("SHIELD UP", "shield", true), ..Play::of("race_shield") },
            RaceMoment::ShieldTurned { at } => {
                if self.flare > 0.0 {
                    return;
                }
                self.flare = FLARE_S;
                Play { at: Some(*at), ..Play::of("race_shield_hit") }
            }
            RaceMoment::Repaired => Play { say: say("REPAIRED", "repair", true), ..Play::of("race_repaired") },
            RaceMoment::Mended => Play { say: say("PATCHED UP", "repair", false), ..Play::of("race_mended") },
            RaceMoment::Damaged { rival, at, points, .. } => {
                // A light hit inside the last one's tick is shown by its
                // number alone.
                if self.tick > 0.0 && *points < TICK_FULL * 0.5 {
                    return;
                }
                self.tick = TICK_S;
                let amount = (0.35 + 0.65 * points / TICK_FULL).min(1.0);
                Play { amount, ink: Some(rival.ink), at: Some(*at), ..Play::of("race_damage") }
            }
            RaceMoment::Crippled { rival, at } => Play { ink: Some(rival.ink), at: Some(*at), say: with(format!("CRIPPLED {}", rival.name), "HULL CRITICAL", "hull"), ..Play::of("race_crippled") },
            RaceMoment::HullLow => Play { say: with("HULL CRITICAL", "PATCH UP OR FIND A WRENCH", "hull"), ..Play::of("race_hull_low") },
            RaceMoment::Wrecked { rival, at } => Play { ink: Some(rival.ink), at: Some(*at), say: say(format!("WRECKED {}", rival.name), "wreck", true), ..Play::of("race_wrecked") },
            RaceMoment::WreckedBy { rival, at } => {
                let sub = rival.map_or(String::new(), |r| format!("BY {}", r.name));
                Play { at: Some(*at), say: with("WRECKED", sub, "wreck"), ..Play::of("race_wrecked_by") }
            }
            RaceMoment::Block => Play { say: say("BLOCK", "block", true), ..Play::of("race_block") },
            RaceMoment::BestSector => Play::of("race_best_sector"),
            RaceMoment::Lap { next, of, time, best } => {
                self.last_lap = next == of;
                let text = if self.last_lap { "FINAL LAP".to_string() } else { format!("LAP {next}/{of}") };
                let sub = if *best { format!("{time}   BEST LAP") } else { time.clone() };
                if *best {
                    out.push(Play::of("race_best_lap"));
                }
                Play { say: with(text, sub, "lap"), ..Play::of(if self.last_lap { "race_final_lap" } else { "race_lap" }) }
            }
            RaceMoment::Finish { place, ordinal, time } => {
                let amount = if *place == 1 { 1.0 } else { 0.5 };
                // A time trial has no place to say.
                let text = if ordinal.is_empty() { "FINISHED".to_string() } else { format!("FINISHED {ordinal}") };
                self.finish = Some((text.clone(), time.clone()));
                Play { amount, say: with(text, time.clone(), "finish"), ..Play::of("race_finish") }
            }
            RaceMoment::PhotoFinish { ordinal, rival, margin, ahead } => {
                let sub = if *ahead {
                    format!("{ordinal}   {margin:.2} S AHEAD OF {}", rival.name)
                } else {
                    format!("{ordinal}   {margin:.2} S BEHIND {}", rival.name)
                };
                Play { ink: Some(rival.ink), say: with("PHOTO FINISH", sub, "finish"), ..Play::of("race_photo_finish") }
            }
            RaceMoment::Record(what) => {
                let words = match &self.finish {
                    Some((text, time)) => with(text.clone(), format!("{time}   {what}"), "finish"),
                    None => say(*what, "finish", true),
                };
                Play { say: words, ..Play::of("race_record") }
            }
            RaceMoment::BackOnTrack => Play { say: say("BACK ON THE TRACK", "track", true), ..Play::of("race_back_on_track") },
            // A cup's sky turning with the lap: the line loud, and a sound
            // for what is coming. Night falling is darker than any weather.
            RaceMoment::Sky { text, kind, dark, last } => {
                let recipe = match *kind {
                    "rain" => "race_sky_wet",
                    "thunder" | "storm" => "race_sky_storm",
                    "snow" => "race_sky_snow",
                    "fog" => "race_sky_dark",
                    _ if *dark => "race_sky_dark",
                    _ => "race_sky_clear",
                };
                let amount = if *last { LAST_LAP } else { 1.0 };
                Play { amount, say: say(text.clone(), "sky", true), ..Play::of(recipe) }
            }
            // The results board: a tick a row, rising to first place, and a
            // chime an award, each a step higher (the arena's board sounds).
            RaceMoment::Board(r) => match r {
                Reveal::Winner => Play::of("arena_board_winner"),
                Reveal::Row { place, mine } => Play {
                    pitch: (1.0 + 0.07 * (8usize.saturating_sub(*place)) as f32).min(1.8),
                    amount: if *mine { 1.3 } else { 1.0 },
                    ..Play::of("arena_board_row")
                },
                Reveal::Award { mine, n } => Play {
                    pitch: 1.0 + 0.12 * *n as f32,
                    amount: if *mine { 1.3 } else { 1.0 },
                    ..Play::of("arena_board_award")
                },
                Reveal::Rival { .. } => return,
            },
            // ELIMINATION: the warning rises a step each time it is told.
            RaceMoment::Danger { step, metres } => Play {
                pitch: 1.0 + 0.2 * *step as f32,
                amount: 0.7 + 0.15 * *step as f32,
                say: with("YOU ARE LAST", format!("OUT IN {metres} M"), "danger"),
                ..Play::of("race_danger")
            },
            RaceMoment::Saved => Play { say: say("SAVED", "danger", true), ..Play::of("race_saved") },
            RaceMoment::Out { mine: true, ordinal, .. } => Play { say: with("YOU ARE OUT", ordinal.clone(), "out"), ..Play::of("race_out") },
            RaceMoment::Out { rival, mine: false, .. } => Play { ink: Some(rival.ink), say: say(format!("{} IS OUT", rival.name), "out", true), ..Play::of("race_out") },
            RaceMoment::FinalTwo { rival, mine } => {
                let sub = if *mine { format!("YOU AND {}", rival.name) } else { String::new() };
                Play { ink: Some(rival.ink), say: with("FINAL TWO", sub, "out"), ..Play::of("race_final_two") }
            }
            RaceMoment::BountyOn { mine: true, .. } => Play { say: with("BOUNTY ON YOU", "NO ITEMS FOR THE LEADER", "bounty"), ..Play::of("race_bounty_on") },
            RaceMoment::BountyOn { rival, mine: false } => Play { ink: Some(rival.ink), say: say(format!("BOUNTY ON {}", rival.name), "bounty", true), ..Play::of("race_bounty_on") },
            RaceMoment::BountyPaid { rival, mine: true } => Play {
                ink: Some(rival.ink),
                say: with("BOUNTY", format!("{} HIT  BOOST", rival.name), "bounty"),
                noise: Some(Kind::Kick(Kick::Bounty)),
                ..Play::of("race_bounty_paid")
            },
            RaceMoment::BountyPaid { rival, mine: false } => Play { say: say(format!("{} TOOK THE BOUNTY", rival.name), "bounty", false), ..Play::of("race_hit_by") },
            // The landing's own line wins: HANG TIME only where no landing
            // was lettered just now. Either way round, the two share the key
            // "air", so the later replaces the earlier.
            RaceMoment::Float { secs } => {
                if self.landed < ONE_LANDING_S {
                    return;
                }
                Play { amount: (secs / 3.0).clamp(0.5, 1.0), say: say(format!("HANG TIME {secs:.1} S"), "air", false), ..Play::of("race_float") }
            }
            RaceMoment::Landed { air, impact, clean, trick } => {
                let p = landed(*air, *impact, *clean, trick.as_deref());
                if p.say.is_some() {
                    self.landed = 0.0;
                }
                p
            }
        };
        out.push(play);
    }

    fn feel(&mut self, f: &Feel, dt: f32, out: &mut Vec<Play>) {
        self.flare -= dt;
        self.beat -= dt;
        self.tick -= dt;
        self.landed += dt;
        if let Some((at, near)) = f.threat {
            if self.beat <= 0.0 {
                self.beat = BEAT_S[0] + (BEAT_S[1] - BEAT_S[0]) * near;
                out.push(Play { amount: 0.5 + 0.5 * near, at: Some(at), ..Play::of("race_rocket_near") });
            }
        }
    }
}
