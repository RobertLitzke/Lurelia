//! What the player watches when they are not playing: the opening of a
//! match, and their own death.
//!
//! The opening is one shot under three seconds long. The world holds still
//! (`Activity::pauses_world`) while the camera starts at the far end of a
//! sight line onto the player's spawn and runs along it into their eyes,
//! turning at the end to look where they will look, with the map's name and
//! what wins it across the screen. The streaming that a fresh map needs goes
//! on behind it. The line has open air a body's width round it
//! (`wide_sees`), so the shot never threads a window or shows the inside of the rock.
//!
//! The death view is the respawn wait. The camera stays where the player
//! fell, sinks to the floor, and turns to whoever killed them, narrowing the
//! view on them if they are far off, while the HUD says who it was, what
//! they hold and how much health they kept.

use super::{Arena, Shooter};
use crate::combat::shot::sees;
use crate::juice::ArenaMoment;
use crate::player::Player;
use crate::rig::Camera;
use crate::world::store::Store;
use glam::{Quat, Vec3};

/// How long the opening shot runs, from the moment the player is standing
/// on their spawn.
pub const INTRO_S: f32 = 2.8;
/// The longest the player's spawn may take to stream in before the match
/// starts without its shot.
const INTRO_WAIT_S: f32 = 2.0;
/// How high over a floor the shot may start, and how near and far from the
/// player's eyes.
const RISE: f32 = 2.4;
const NEAR_M: f32 = 9.0;
const FAR_M: f32 = 45.0;
/// How far round the sight line the shot needs open air, metres: about a
/// body's width each side, so it never threads a window or a gap.
const CLEAR_M: f32 = 0.7;
/// The share of the shot spent turning from the player's spot to the way
/// they face, at its end.
const TURN_FROM: f32 = 0.6;

/// The death view: how long the turn to the killer takes, how far the eye
/// sinks, and the narrowest the view closes to on a killer far away.
const DEATH_TURN_S: f32 = 0.55;
const DEATH_SINK_M: f32 = 0.9;
const DEATH_ZOOM_MOST: f32 = 0.5;
/// Metres at which a killer fills about as much of the view as one at this
/// distance does without any narrowing.
const DEATH_FRAME_M: f32 = 12.0;

/// The opening shot.
pub struct Intro {
    /// Seconds into the shot, once it has started.
    pub t: f32,
    /// Seconds spent waiting for the player's spawn.
    waited: f32,
    /// Where the shot starts and where it ends: the player's eyes, and the
    /// way they face. None until the player is standing on the field.
    path: Option<(Vec3, Vec3, Vec3)>,
    /// The words, told once when the shot starts.
    title: String,
    rules: String,
}

impl Intro {
    pub fn new(title: String, rules: String) -> Intro {
        Intro {
            t: 0.0,
            waited: 0.0,
            path: None,
            title,
            rules,
        }
    }
}

/// The death view.
pub struct DeathView {
    /// The eye and the way it faced when the player went down.
    eye: Vec3,
    fwd: Vec3,
    /// Who killed them, fighter index, where it was somebody else.
    pub by: Option<usize>,
    /// Seconds since.
    pub t: f32,
}

impl DeathView {
    pub fn new(player: &Player, by: Option<usize>) -> DeathView {
        DeathView {
            eye: player.eye(1.0),
            fwd: player.forward(),
            by,
            t: 0.0,
        }
    }
}

/// Smoothstep on 0 to 1.
fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Open air from `a` to `b`, and along four lines `CLEAR_M` beside it: a
/// line a camera can fly down without brushing anything.
fn wide_sees(store: &Store, a: Vec3, b: Vec3) -> bool {
    let along = (b - a).normalize_or(Vec3::Z);
    let side = along.cross(Vec3::Y).normalize_or(Vec3::X) * CLEAR_M;
    let up = side.cross(along).normalize_or(Vec3::Y) * CLEAR_M;
    sees(store, a, b) && [side, -side, up, -up].iter().all(|o| sees(store, a + *o, b + *o))
}

/// `a` turned toward `b` by `k` of the way, both unit vectors.
fn turn(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    let q = Quat::from_rotation_arc(a, b);
    (Quat::IDENTITY.slerp(q, k) * a).normalize_or(a)
}

impl Shooter {
    /// Open the match with its shot, under these words. Not for a bench
    /// match, which nobody watches, nor under rules that have no use for
    /// one.
    pub fn set_intro(&mut self, title: String, rules: String) {
        if !self.bench && self.rules.opens_with_shot() {
            self.arena.intro = Some(Intro::new(title, rules));
        }
    }
}

impl Arena {
    /// One step of the opening shot. True while it holds the match back.
    pub(super) fn intro_step(&mut self, player: &Player, store: &Store, dt: f32) -> bool {
        let standing = self.me_to_the_field == 0;
        let Some(intro) = self.intro.as_mut() else { return false };
        if intro.path.is_none() {
            intro.waited += dt;
            if !standing {
                if intro.waited < INTRO_WAIT_S {
                    return true;
                }
                // The spawn never came in: play without the shot.
                self.intro = None;
                return false;
            }
            let to = player.eye(1.0);
            let fwd = player.forward();
            let from = self.intro_start(store, to, fwd);
            let intro = self.intro.as_mut().expect("still there");
            intro.path = Some((from, to, fwd));
            let (title, rules) = (intro.title.clone(), intro.rules.clone());
            self.feats.tell(ArenaMoment::Intro { title, rules });
            return true;
        }
        intro.t += dt;
        if intro.t < INTRO_S {
            return true;
        }
        self.intro = None;
        self.feats.tell(ArenaMoment::Fight);
        false
    }

    /// Where the opening shot starts: the farthest of the spawn points and
    /// pads that can see the player's eyes, raised off its floor; else a
    /// crane shot back and up from behind them, as far as the room allows.
    fn intro_start(&self, store: &Store, eye: Vec3, fwd: Vec3) -> Vec3 {
        let mut spots: Vec<Vec3> = Vec::new();
        for s in &self.def.spawns {
            let (at, found) = self.floor_at(store, s.at[0], s.at[1], s.ceiling, self.home.0.y);
            if found {
                spots.push(at);
            }
        }
        spots.extend(self.pickups.pads.iter().filter(|p| p.placed).map(|p| p.at));
        let best = spots
            .into_iter()
            .map(|at| at + Vec3::Y * RISE)
            .filter(|at| {
                let d = at.distance(eye);
                (NEAR_M..=FAR_M).contains(&d) && wide_sees(store, *at, eye)
            })
            .max_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
        if let Some(at) = best {
            return at;
        }
        // Back along the way they face and up, shortened until it is clear.
        let back = (-fwd * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::Z) * 10.0 + Vec3::Y * 4.0;
        for k in [1.0, 0.75, 0.5, 0.3] {
            let at = eye + back * k;
            if wide_sees(store, eye, at) {
                return at;
            }
        }
        eye + Vec3::Y * 0.5
    }

    /// The camera while the opening shot runs.
    pub(super) fn intro_camera(&self, player: &Player) -> Option<Camera> {
        let intro = self.intro.as_ref()?;
        let Some((from, to, fwd)) = intro.path else {
            // Waiting for the spawn: hold the player's own view.
            return Some(Camera::looking(player.eye(1.0), player.yaw, player.pitch));
        };
        let u = (intro.t / INTRO_S).clamp(0.0, 1.0);
        // Slow off the start and into the eyes.
        let eye = from.lerp(to, ease(u));
        let at_spot = (to - from).normalize_or(fwd);
        let look = turn(at_spot, fwd, ease((u - TURN_FROM) / (1.0 - TURN_FROM)));
        Some(Camera {
            eye,
            fwd: look,
            up: Vec3::Y,
            fov_scale: 1.0,
        })
    }

    /// The camera while the player is dead.
    pub(super) fn death_camera(&self) -> Option<Camera> {
        if self.me.alive() {
            return None;
        }
        let d = self.death.as_ref()?;
        let k = ease(d.t / DEATH_TURN_S);
        let eye = d.eye - Vec3::Y * DEATH_SINK_M * ease(d.t / (DEATH_TURN_S * 1.5));
        let killer = d.by.and_then(|i| self.bots.get(i.checked_sub(1)?)).map(|b| b.pos() + Vec3::Y * 1.3);
        let Some(target) = killer else {
            return Some(Camera {
                eye,
                fwd: d.fwd,
                up: Vec3::Y,
                fov_scale: 1.0,
            });
        };
        let to = (target - eye).normalize_or(d.fwd);
        let far = target.distance(eye);
        let zoom = (DEATH_FRAME_M / far.max(0.1)).clamp(DEATH_ZOOM_MOST, 1.0);
        Some(Camera {
            eye,
            fwd: turn(d.fwd, to, k),
            up: Vec3::Y,
            fov_scale: 1.0 + (zoom - 1.0) * k,
        })
    }

    /// What the HUD says under YOU DIED: who did it, with what, and the
    /// health they kept.
    pub fn killed_by(&self) -> Option<String> {
        let by = self.death.as_ref()?.by?;
        let b = self.bots.get(by.checked_sub(1)?)?;
        let gun = b.fighter.arsenal.current().map(|g| g.def.display.to_uppercase());
        let health = b.fighter.health.max(0.0).ceil() as i32;
        let state = if b.fighter.alive() { format!("{health} HEALTH LEFT") } else { "DOWN TOO".to_string() };
        Some(match gun {
            Some(g) => format!("KILLED BY {} WITH THE {g}, {state}", b.name.to_uppercase()),
            None => format!("KILLED BY {}, {state}", b.name.to_uppercase()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half a turn is halfway round, and the turn ends exactly on the target.
    #[test]
    fn a_turn_ends_where_it_was_going() {
        let (a, b) = (Vec3::X, Vec3::Z);
        assert!(turn(a, b, 1.0).distance(b) < 1e-4);
        assert!(turn(a, b, 0.0).distance(a) < 1e-4);
        let half = turn(a, b, 0.5);
        assert!((half.angle_between(a) - std::f32::consts::FRAC_PI_4).abs() < 1e-3);
    }

    /// The shot is under three seconds, as asked.
    #[test]
    fn the_opening_is_short() {
        const { assert!(INTRO_S <= 3.0) };
    }
}
