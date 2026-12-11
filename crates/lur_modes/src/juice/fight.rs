//! What every game with guns in it shares: the feel of hitting, being hit
//! and standing near a blast. The arena's and the zombie round's directors
//! each keep one of these and decide for themselves what a kill is.

use super::moment::FightMoment;
use super::Play;
use glam::Vec3;

/// Seconds between the marks of a fast gun's hits, so a stream of them
/// buzzes rather than blurs. A head shot never waits.
const HIT_GAP: f32 = 0.06;
/// Hurts closer together than this are one pulse, and less than this share
/// of the player's health waits for more.
const HURT_GAP: f32 = 0.3;
const HURT_LEAST: f32 = 0.03;

#[derive(Default)]
pub struct Fight {
    hit_wait: f32,
    hurt_wait: f32,
    hurt: f32,
    from: Option<Vec3>,
}

impl Fight {
    /// What `m` looks like; nothing for a kill, which is the game's own.
    pub fn moment(&mut self, m: &FightMoment, out: &mut Vec<Play>) {
        match m {
            FightMoment::Hit { head, armour, damage, .. } => {
                if self.hit_wait > 0.0 && !head {
                    return;
                }
                self.hit_wait = HIT_GAP;
                let recipe = match (head, armour) {
                    (true, _) => "fight_hit_head",
                    (_, true) => "fight_hit_armour",
                    _ => "fight_hit",
                };
                out.push(Play { amount: (damage / 40.0).clamp(0.4, 1.0), ..Play::of(recipe) });
            }
            FightMoment::Hurt { share, from } => {
                self.hurt += share;
                self.from = from.or(self.from);
            }
            FightMoment::Died => {
                (self.hurt, self.from) = (0.0, None);
                out.push(Play::of("fight_died"));
            }
            FightMoment::Blast { at, near } => {
                // Either way over, by where it was.
                let side = if (at.x + at.z).floor() as i64 % 2 == 0 { 1.0 } else { -1.0 };
                out.push(Play { amount: *near, side, at: Some(*at), ..Play::of("fight_blast") });
            }
            FightMoment::Kill(_) => {}
        }
    }

    pub fn step(&mut self, dt: f32, out: &mut Vec<Play>) {
        self.hit_wait -= dt;
        self.hurt_wait -= dt;
        if self.hurt >= HURT_LEAST && self.hurt_wait <= 0.0 {
            out.push(Play { amount: (0.5 + 2.0 * self.hurt).min(1.2), at: self.from, ..Play::of("fight_hurt") });
            (self.hurt, self.from) = (0.0, None);
            self.hurt_wait = HURT_GAP;
        }
    }
}
