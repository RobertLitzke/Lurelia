//! The zombie round's director: dread, then release. It says much less than
//! the arena's. An ordinary kill is only felt, so that the quiet means
//! something and a horde lands harder.

use super::fight::Fight;
use super::moment::{FightMoment, ZombieMoment};
use super::{extra, needed, Director, Feel, Moment, Play};

/// Past this much danger the heart is heard, and the seconds between its
/// beats just past it and at the most.
const HEARD: f32 = 0.35;
const BEAT_S: [f32; 2] = [1.15, 0.6];
/// How fast the danger the heart follows rises and falls, per second.
const PULSE_RATE: [f32; 2] = [1.2, 0.3];

#[derive(Default)]
pub struct Zombies {
    fight: Fight,
    danger: f32,
    beat: f32,
    held: u32,
}

fn clock(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

impl Director for Zombies {
    fn moment(&mut self, m: &Moment, out: &mut Vec<Play>) {
        let m = match m {
            Moment::Fight(FightMoment::Kill(k)) => {
                out.push(Play { pitch: if k.head { 1.25 } else { 1.0 }, ..Play::of("zombie_kill") });
                return;
            }
            Moment::Fight(m) => return self.fight.moment(m, out),
            Moment::Zombie(m) => m,
            _ => return,
        };
        out.push(match m {
            ZombieMoment::Horde { from, heard: true } => Play { at: Some(*from), say: needed("THEY HEARD YOU", "", "horde"), ..Play::of("zombie_heard") },
            ZombieMoment::Horde { from, heard: false } => Play { at: Some(*from), say: needed("A HORDE IS COMING", "", "horde"), ..Play::of("zombie_horde") },
            ZombieMoment::HordeBeaten => Play { say: extra("THE HORDE IS DOWN", "", "horde"), ..Play::of("zombie_horde_beaten") },
            ZombieMoment::AtOnce(n) => Play { say: extra(format!("{n} AT ONCE"), "", "feat"), ..Play::of("zombie_feat") },
            ZombieMoment::Saved(name) => Play { say: extra(format!("SAVED {name}"), "", "feat"), ..Play::of("zombie_feat") },
            ZombieMoment::PartyDown { name, at } => Play { at: Some(*at), say: needed(format!("{name} IS DOWN"), "", "down"), ..Play::of("zombie_party_down") },
            ZombieMoment::Leg { leg, of, to, condition } => Play { say: needed(format!("LEG {leg} OF {of}"), format!("TO {to}   {condition}"), "stage"), ..Play::of("zombie_leg") },
            ZombieMoment::Refuge => Play { say: needed("REFUGE", "HEAL AND RESUPPLY, LEAVE WHEN READY", "stage"), ..Play::of("zombie_refuge") },
            ZombieMoment::Finale(s) => Play { say: needed("EXTRACTION CALLED", format!("HOLD OUT {}", clock(*s)), "stage"), ..Play::of("zombie_finale") },
            // Harder as the end comes; the clock itself is always up.
            ZombieMoment::HoldOut(s) => {
                let amount = if *s <= 10 { 1.2 } else { 1.0 };
                Play { amount, say: extra(format!("{} TO GO", clock(*s)), "", "stage"), ..Play::of("zombie_hold_out") }
            }
            ZombieMoment::WayOut => Play { say: needed("THE WAY OUT IS OPEN", "GET TO THE MARK", "stage"), ..Play::of("zombie_way_out") },
            // How it ended is across the middle of the screen already.
            ZombieMoment::Over(true) => Play::of("zombie_made_it"),
            ZombieMoment::Over(false) => Play::of("zombie_lost"),
        });
    }

    fn feel(&mut self, f: &Feel, dt: f32, out: &mut Vec<Play>) {
        self.fight.step(dt, out);
        // Out of their hands: the view springs back.
        if f.held == 0 && self.held > 0 {
            out.push(Play { amount: (self.held as f32 / 3.0).clamp(0.5, 1.0), ..Play::of("zombie_free") });
        }
        self.held = f.held;
        let rate = PULSE_RATE[usize::from(f.danger <= self.danger)];
        self.danger += (f.danger - self.danger) * (1.0 - (-rate * dt).exp());
        self.beat -= dt;
        if self.danger > HEARD && self.beat <= 0.0 {
            let k = ((self.danger - HEARD) / (1.0 - HEARD)).clamp(0.0, 1.0);
            self.beat = BEAT_S[0] + (BEAT_S[1] - BEAT_S[0]) * k;
            out.push(Play { amount: 0.5 + 0.5 * k, ..Play::of("zombie_heartbeat") });
        }
    }
}
