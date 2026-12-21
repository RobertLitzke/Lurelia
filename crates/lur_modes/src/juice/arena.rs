//! The arena's director: crisp and competitive. Banners are the match's
//! (the lead, the flags, the end), callouts the player's own kills.

use super::fight::Fight;
use super::moment::{ArenaMoment, FightMoment, Kill, Outcome, Reveal};
use super::{extra, needed, Director, Feel, Moment, Play};

#[derive(Default)]
pub struct Arena {
    fight: Fight,
}

/// How much higher each kill of a streak sounds than the one before, and
/// the highest it goes.
const STEP_UP: f32 = 0.12;
const TOP: f32 = 1.8;

fn kill(k: &Kill) -> Play {
    let medals = k.medals();
    // Payback on the nemesis is louder than any medal.
    let recipe = match (k.payback, medals.is_empty()) {
        (true, _) => "arena_payback",
        (false, true) => "arena_kill",
        (false, false) => "arena_medal",
    };
    // Two fit under the name.
    let sub = medals.into_iter().take(2).collect::<Vec<_>>().join("   ");
    let pitch = (1.0 + STEP_UP * k.streak.saturating_sub(1) as f32).min(TOP);
    Play {
        pitch,
        say: needed(format!("KILLED {}", k.name), sub, "kill"),
        ..Play::of(recipe)
    }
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
            ArenaMoment::Lead(true) => Play {
                say: extra("INTO THE LEAD", "", "lead"),
                ..Play::of("arena_lead")
            },
            ArenaMoment::Lead(false) => Play {
                say: extra("LEAD LOST", "", "lead"),
                ..Play::of("arena_lead_lost")
            },
            ArenaMoment::MatchPoint(who) => Play {
                say: extra("MATCH POINT", who.clone(), "point"),
                ..Play::of("arena_match_point")
            },
            ArenaMoment::MinuteLeft => Play {
                say: extra("ONE MINUTE LEFT", "", "time"),
                ..Play::of("arena_minute")
            },
            ArenaMoment::Intro { title, rules } => Play {
                say: extra(title.clone(), rules.clone(), "intro"),
                ..Play::of("arena_intro")
            },
            ArenaMoment::Fight => Play {
                say: extra("FIGHT", "", "intro"),
                ..Play::of("arena_fight")
            },
            ArenaMoment::Run { name, run } => Play {
                say: extra(format!("{name} IS ON A RUN"), format!("{run} WITHOUT DYING"), "run"),
                ..Play::of("arena_run")
            },
            ArenaMoment::Flag { text, ink, captured } => {
                let recipe = if *captured { "arena_capture" } else { "arena_flag" };
                Play {
                    ink: Some(*ink),
                    say: needed(text.clone(), "", "flag"),
                    ..Play::of(recipe)
                }
            }
            // The relic's news is the flag's, and as needed: who has it is
            // the match. Its step up in worth has a recipe of its own.
            ArenaMoment::Relic { text, sub, ink, worth } => {
                let recipe = if *worth { "arena_relic_worth" } else { "arena_flag" };
                Play {
                    ink: Some(*ink),
                    say: needed(text.clone(), sub.clone(), "flag"),
                    ..Play::of(recipe)
                }
            }
            // Through the killer's eyes: who, with what, and the score
            // between the two of you.
            ArenaMoment::KilledBy { name, sub, nemesis } => Play {
                say: needed(format!("KILLED BY {name}"), sub.clone(), "killcam"),
                amount: if *nemesis { 1.3 } else { 1.0 },
                ..Play::of("arena_killed_by")
            },
            // The final board coming in: a tick a row, rising to the top
            // place, a chime an award, and the head-to-head lines.
            ArenaMoment::Reveal(r) => match r {
                Reveal::Winner => Play::of("arena_board_winner"),
                Reveal::Row { place, mine } => Play {
                    pitch: (1.0 + 0.07 * (8usize.saturating_sub(*place)) as f32).min(TOP),
                    amount: if *mine { 1.3 } else { 1.0 },
                    ..Play::of("arena_board_row")
                },
                Reveal::Award { mine, n } => Play {
                    pitch: 1.0 + STEP_UP * *n as f32,
                    amount: if *mine { 1.3 } else { 1.0 },
                    ..Play::of("arena_board_award")
                },
                Reveal::Rival { turned } => Play::of(if *turned { "arena_board_turned" } else { "arena_board_rival" }),
            },
            // The juggernaut: a new one is a banner in their colour, and
            // each step they grow a callout. Either is louder when it is the
            // player, who has just become everybody's biggest target.
            ArenaMoment::Juggernaut { name, size, grew, mine, ink } => {
                let pct = ((size - 1.0) * 100.0).round().max(0.0);
                if *grew {
                    let text = if *mine { "YOU GROW".to_string() } else { format!("{name} GROWS") };
                    Play {
                        ink: Some(*ink),
                        amount: if *mine { 1.3 } else { 1.0 },
                        pitch: (1.0 + (size - 1.0) * 0.5).min(TOP),
                        say: extra(text, format!("{pct:.0}% BIGGER"), "juggernaut"),
                        ..Play::of("arena_juggernaut_grow")
                    }
                } else {
                    let text = if *mine { "YOU ARE THE JUGGERNAUT".to_string() } else { format!("{name} IS THE JUGGERNAUT") };
                    let sub = if *mine { "EVERYBODY CAN HIT YOU NOW" } else { "BIGGER AND EASIER TO HIT" };
                    Play {
                        ink: Some(*ink),
                        amount: if *mine { 1.3 } else { 1.0 },
                        say: needed(text, sub, "juggernaut"),
                        ..Play::of("arena_juggernaut")
                    }
                }
            }
            // The gun ladder: the player's step up names the new gun, the
            // last rung louder still, and anybody else reaching it is a
            // warning to everybody.
            ArenaMoment::Ladder { name, gun, rung, of, mine, down, ink } => {
                let last = rung >= of;
                match (*mine, *down, last) {
                    (true, true, _) => Play {
                        say: extra(gun.clone(), format!("DOWN TO RUNG {rung} OF {of}"), "ladder"),
                        ..Play::of("arena_ladder_down")
                    },
                    (true, false, true) => Play {
                        say: needed(gun.clone(), "LAST RUNG   ONE KILL WINS", "ladder"),
                        ..Play::of("arena_ladder_last")
                    },
                    (true, false, false) => Play {
                        pitch: (1.0 + STEP_UP * rung.saturating_sub(2) as f32).min(TOP),
                        say: extra(gun.clone(), format!("RUNG {rung} OF {of}"), "ladder"),
                        ..Play::of("arena_ladder_up")
                    },
                    (false, _, _) => Play {
                        ink: Some(*ink),
                        say: needed(format!("{name} HAS THE {gun}"), "ONE KILL FROM THE WIN", "ladder"),
                        ..Play::of("arena_ladder_warn")
                    },
                }
            }
            ArenaMoment::SecondsLeft(n) => Play {
                say: extra(format!("{n} SECONDS LEFT"), "", "time"),
                ..Play::of("arena_minute")
            },
            ArenaMoment::Over { how, struck } => {
                if *struck {
                    out.push(Play::of("arena_last_blow"));
                }
                // The board under it says who won.
                match how {
                    Outcome::Won => Play {
                        say: extra("VICTORY", "", "over"),
                        ..Play::of("arena_won")
                    },
                    Outcome::Lost => Play {
                        say: extra("DEFEAT", "", "over"),
                        ..Play::of("arena_lost")
                    },
                    Outcome::Draw => Play {
                        say: extra("LEVEL", "", "over"),
                        ..Play::of("arena_draw")
                    },
                }
            }
        };
        out.push(play);
    }

    fn feel(&mut self, _f: &Feel, dt: f32, out: &mut Vec<Play>) {
        self.fight.step(dt, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The feats come most telling first, so the two that fit under the
    /// name are the ones worth reading.
    #[test]
    fn the_most_telling_medals_come_first() {
        let k = Kill {
            name: "KILN".into(),
            streak: 2,
            at_once: 2,
            first_blood: true,
            range: 55.0,
            ..Default::default()
        };
        assert_eq!(k.medals(), ["TWO WITH ONE", "FIRST BLOOD", "DOUBLE KILL", "LONG SHOT"]);
        let near = Kill {
            range: 12.0,
            pushed: true,
            ..Default::default()
        };
        assert_eq!(near.medals(), ["PUSHED IN"]);
        // Payback says revenge and more, and comes before it.
        let back = Kill {
            revenge: true,
            payback: true,
            close_call: true,
            ..Default::default()
        };
        assert_eq!(back.medals(), ["PAYBACK", "CLOSE CALL"]);
    }
}
