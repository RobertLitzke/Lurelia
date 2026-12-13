//! What the arena records of itself, thirty times a second
//! (`crate::replay::Ring`): every fighter as it is drawn, and what is in the
//! air, as pictures only. Reading it back draws the fighters and the shots
//! as they were while the world itself is drawn as it is now. Nothing in a
//! recording is read by the rules.
//!
//! The kill camera (killcam.rs) is its one reader so far. A play of the
//! match would be another: it would keep a longer ring, or copy the samples
//! out of this one when something worth showing happens.

use super::{avatar, draw_bot, figure, teams, viewmodel, Arena};
use crate::models::{Instance, Model};
use crate::player::Player;
use glam::{Quat, Vec3};

/// One fighter as it was drawn.
#[derive(Clone, Debug)]
pub struct Body {
    /// Fighter index: 0 the player, the bots from 1.
    pub who: usize,
    pub alive: bool,
    pub pos: Vec3,
    pub yaw: f32,
    /// Where it was looking from and toward.
    pub eye: Vec3,
    pub fwd: Vec3,
    /// The build it is drawn as, its pose, and the gun in its hands.
    pub build: usize,
    pub snap: figure::Snap,
    pub gun: Option<usize>,
    /// Its plates' colour, its lamps' (which say how whole it was) and its
    /// hit flash, 0 to 1.
    pub tint: [f32; 3],
    pub lit: [f32; 3],
    pub hurt: f32,
}

/// A shell in flight: its look, where, which way and its turn.
#[derive(Clone, Copy, Debug)]
pub struct Shell {
    pub look: usize,
    pub pos: Vec3,
    pub dir: Vec3,
    pub spin: f32,
    pub tint: [f32; 3],
    pub motor: bool,
}

/// The arena at one moment.
#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub bodies: Vec<Body>,
    pub shells: Vec<Shell>,
    /// Tracers and beams as lines: ends, width and colour.
    pub lines: Vec<(Vec3, Vec3, f32, [f32; 4])>,
}

impl Sample {
    pub fn body(&self, who: usize) -> Option<&Body> {
        self.bodies.iter().find(|b| b.who == who)
    }
}

/// Fighter `who` part way from `a` to `b`, by `k`; as `a` has it where `b`
/// lost it.
pub fn body_between(a: &Sample, b: &Sample, k: f32, who: usize) -> Option<Body> {
    let x = a.body(who)?;
    let Some(y) = b.body(who).filter(|y| y.alive == x.alive) else { return Some(x.clone()) };
    let turn = (y.yaw - x.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    Some(Body {
        pos: x.pos.lerp(y.pos, k),
        yaw: x.yaw + turn * k,
        eye: x.eye.lerp(y.eye, k),
        fwd: x.fwd.lerp(y.fwd, k).normalize_or(x.fwd),
        snap: x.snap.lerp(&y.snap, k),
        hurt: x.hurt + (y.hurt - x.hurt) * k,
        ..x.clone()
    })
}

impl Arena {
    /// The arena as it is drawn now, `player` being the first seat's body.
    pub(super) fn sample(&self, player: &Player) -> Sample {
        let mut bodies = Vec::with_capacity(self.bots.len() + 1);
        if let Some(me) = &self.me_body {
            let side = self.me.team.map_or([1.0, 0.55, 0.2], |t| teams::tint(t, 0));
            bodies.push(Body {
                who: 0,
                alive: self.me.alive(),
                pos: player.pos,
                yaw: player.yaw,
                eye: player.eye(1.0),
                fwd: player.forward(),
                build: me.build,
                snap: me.figure.snap(1.0),
                gun: self.me.arsenal.current().map(|g| viewmodel::shape(&g.def.view)),
                tint: side,
                lit: avatar::lamp_colour(side, self.me.health / self.me.full_health.max(1.0)),
                hurt: self.me.hurt / crate::brain::HURT_S,
            });
        }
        for (i, b) in self.bots.iter().enumerate() {
            bodies.push(Body {
                who: i + 1,
                alive: b.fighter.alive(),
                pos: b.body.pos,
                yaw: b.body.yaw,
                eye: b.body.eye(1.0),
                fwd: b.body.forward(),
                build: b.build,
                snap: b.figure.snap(1.0),
                gun: b.fighter.arsenal.current().map(|g| viewmodel::shape(&g.def.view)),
                tint: b.tint,
                lit: avatar::lamp_colour(b.fighter.team.map_or(b.tint, |t| teams::tint(t, 0)), b.whole()),
                hurt: b.fighter.hurt / crate::brain::HURT_S,
            });
        }
        let shells = self
            .combat
            .shells
            .iter()
            .map(|s| Shell {
                look: s.look,
                pos: s.pos,
                dir: s.vel.normalize_or(Vec3::NEG_Z),
                spin: s.spin,
                tint: s.tint,
                motor: s.splash.is_some() && !s.stuck,
            })
            .collect();
        Sample { bodies, shells, lines: self.combat.tracer_lines().collect() }
    }

    /// The fighters and shells of a recording, `k` of the way from `a` to
    /// `b`, leaving out fighter `skip` (whose eyes it is seen through).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_sample(&self, a: &Sample, b: &Sample, k: f32, skip: Option<usize>, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        let mut fk = Vec::new();
        for x in &a.bodies {
            if Some(x.who) == skip || !x.alive {
                continue;
            }
            let Some(at) = body_between(a, b, k, x.who) else { continue };
            let av = self.avatar.body(at.build);
            let fig = figure::Figure::posed(&av.rig, &at.snap);
            let tint = [at.tint[0], at.tint[1], at.tint[2], at.hurt];
            draw_bot(av, &fig, at.pos, at.yaw, 1.0, tint, at.lit, at.gun, base, models, &mut fk, out);
        }
        for s in &a.shells {
            let Some(md) = models.get(base + s.look) else { continue };
            let yaw = (-s.dir.x).atan2(-s.dir.z);
            let rot = Quat::from_rotation_x(s.dir.y.clamp(-1.0, 1.0).asin()) * Quat::from_rotation_z(s.spin);
            out.push((
                base + s.look,
                Instance {
                    pos_yaw: [s.pos.x, s.pos.y, s.pos.z, yaw],
                    info: [md.voxel, md.pivot.x, md.pivot.y, md.pivot.z],
                    tint: [1.0, 1.0, 1.0, 0.0],
                    rot: [rot.x, rot.y, rot.z, rot.w],
                    shift: [0.0; 4],
                    flesh: [[0.0; 4]; 3],
                    glow: [0.0; 4],
                    fade: [0.0; 4],
                },
            ));
        }
    }

    /// The lines of a recording seen from `eye`: tracers and beams, and a
    /// streak behind each shell, as `Combat::draw` has them.
    pub(super) fn draw_sample_lines(s: &Sample, eye: Vec3, out: &mut lur_scene::overlay::Overlay) {
        const NEAR: f32 = 0.6;
        for &(a, b, width, ink) in &s.lines {
            let v = b - a;
            let len = v.length();
            if len < 0.1 {
                continue;
            }
            let start = a + v / len * (NEAR - (a - eye).length()).clamp(0.0, len);
            out.line(start, b, width, ink);
        }
        for sh in &s.shells {
            if (sh.pos - eye).length() < NEAR {
                continue;
            }
            if sh.motor {
                out.line(sh.pos - sh.dir * 0.3, sh.pos - sh.dir * 3.2, 0.34, [0.62, 0.6, 0.58, 0.2]);
                out.line(sh.pos - sh.dir * 0.2, sh.pos - sh.dir * 1.1, 0.14, [sh.tint[0], sh.tint[1], sh.tint[2], 0.5]);
            } else {
                out.line(sh.pos, sh.pos - sh.dir * 0.9, 0.05, [sh.tint[0], sh.tint[1], sh.tint[2], 0.55]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(who: usize, x: f32, yaw: f32) -> Body {
        Body {
            who,
            alive: true,
            pos: Vec3::new(x, 0.0, 0.0),
            yaw,
            eye: Vec3::new(x, 1.6, 0.0),
            fwd: Vec3::NEG_Z,
            build: 0,
            snap: figure::Snap::default(),
            gun: None,
            tint: [1.0; 3],
            lit: [1.0; 3],
            hurt: 0.0,
        }
    }

    /// A fighter between two samples is between them, turning the short way
    /// round; one gone from the second stays as the first had it.
    #[test]
    fn a_fighter_is_drawn_between_its_samples() {
        let a = Sample { bodies: vec![body(1, 0.0, 3.0), body(2, 5.0, 0.0)], ..Sample::default() };
        let b = Sample { bodies: vec![body(1, 2.0, -3.0)], ..Sample::default() };
        let m = body_between(&a, &b, 0.5, 1).unwrap();
        assert!((m.pos.x - 1.0).abs() < 1e-4);
        // From 3 to -3 radians is the short way through pi, not through 0.
        assert!(m.yaw.abs() > 3.0, "turned the long way: {}", m.yaw);
        assert_eq!(body_between(&a, &b, 0.5, 2).unwrap().pos.x, 5.0);
        assert!(body_between(&a, &b, 0.5, 3).is_none());
    }
}
