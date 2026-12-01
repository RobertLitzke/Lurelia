//! The arena's director: crisp and competitive. Banners are the match's
//! (the lead, the flags, the end), callouts the player's own kills.

use super::fight::Fight;
use super::moment::{ArenaMoment, FightMoment, Kill, Outcome};
use super::{extra, needed, Director, Feel, Moment, Play};

#[derive(Default)]
pub struct Arena {
    fight: Fight,
}

/// How much higher each kill of a streak sounds than the one before, and
/// the highest it goes.
const STEP_UP: f32 = 0.12;
const TOP: f32 = 1.8;

/// What a kill earned, most telling first.
fn medals(k: &Kill) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    match k.streak {
        0 | 1 => {}
        2 => out.push("DOUBLE KILL".into()),
        3 => out.push("TRIPLE KILL".into()),
        4 => out.push("FOUR IN A ROW".into()),
        5 => out.push("FIVE IN A ROW".into()),
        n => out.push(format!("{n} IN A ROW")),
    }
    for (earned, name) in [(k.midair, "OUT OF THE AIR"), (k.revenge, "REVENGE"), (k.ended_run, "RUN ENDED"), (k.close_call, "CLOSE CALL")] {
        if earned {
            out.push(name.into());
        }
    }
    if k.run > 0 && k.run.is_multiple_of(5) {
        out.push(format!("{} WITHOUT DYING", k.run));
    }
    out
}

fn kill(k: &Kill) -> Play {
    let medals = medals(k);
    let recipe = if medals.is_empty() { "arena_kill" } else { "arena_medal" };
    // Two fit under the name.
    let sub = medals.into_iter().take(2).collect::<Vec<_>>().join("   ");
    let pitch = (1.0 + STEP_UP * k.streak.saturating_sub(1) as f32).min(TOP);
    Play { pitch, say: needed(format!("KILLED {}", k.name), sub, "kill"), ..Play::of(recipe) }
}

impl Director for Arena {
    fn moment(&mut self, m: &Moment, out: &mut Vec<Play>) {
        let m = match m {
            Moment::Fight(FightMoment::Kill(k)) => {
                out.push(kill(k));
                return;
            }
            Moment::Fight(m) => return self.fight.moment(m, out),
            Moment::Arena(m) => m,
            _ => return,
        };
        let play = match m {
            ArenaMoment::Lead(true) => Play { say: extra("INTO THE LEAD", "", "lead"), ..Play::of("arena_lead") },
            ArenaMoment::Lead(false) => Play { say: extra("LEAD LOST", "", "lead"), ..Play::of("arena_lead_lost") },
            ArenaMoment::MatchPoint(who) => Play { say: extra("MATCH POINT", who.clone(), "point"), ..Play::of("arena_match_point") },
            ArenaMoment::MinuteLeft => Play { say: extra("ONE MINUTE LEFT", "", "time"), ..Play::of("arena_minute") },
            ArenaMoment::Flag { text, ink, captured } => {
                let recipe = if *captured { "arena_capture" } else { "arena_flag" };
                Play { ink: Some(*ink), say: needed(text.clone(), "", "flag"), ..Play::of(recipe) }
            }
            ArenaMoment::Over { how, struck } => {
                if *struck {
                    out.push(Play::of("arena_last_blow"));
                }
                // The board under it says who won.
                match how {
                    Outcome::Won => Play { say: extra("VICTORY", "", "over"), ..Play::of("arena_won") },
                    Outcome::Lost => Play { say: extra("DEFEAT", "", "over"), ..Play::of("arena_lost") },
                    Outcome::Draw => Play { say: extra("LEVEL", "", "over"), ..Play::of("arena_draw") },
                }
            }
        };
        out.push(play);
    }

    fn feel(&mut self, _f: &Feel, dt: f32, out: &mut Vec<Play>) {
        self.fight.step(dt, out);
    }
}
