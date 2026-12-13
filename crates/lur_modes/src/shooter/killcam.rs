//! The kill camera: when another fighter kills the player, the respawn wait
//! shows the last few seconds again through the killer's eyes, from the
//! arena's own recording (tape.rs), ending on the kill. The match goes on
//! underneath and the respawn clock is not touched; the world is drawn as
//! it is now, only the fighters and the shots are the recording's.
//!
//! Fire or jump leaves it for the ordinary death view (show.rs). There is
//! none for a death to the void, to the floor, to the player's own blast,
//! in the zombie round, or with KILL CAMERA off in the settings.

use super::rules::Rules;
use super::tape::{body_between, Sample};
use super::Arena;
use crate::juice::ArenaMoment;
use crate::models::{Instance, Model};
use crate::rig::Camera;
use glam::Vec3;

/// How far back the replay starts, seconds before the kill, and the least
/// recording worth showing.
const BACK_S: f32 = 3.5;
const LEAST_S: f32 = 1.0;
/// It ends this long before the respawn, so the kill is seen.
const SPARE_S: f32 = 0.4;
/// The view narrows a little on the last second, onto the kill.
const CLOSE_IN: f32 = 0.85;

/// A replay running.
pub struct KillCam {
    /// The killer, by fighter index.
    pub killer: usize,
    /// The recording's times it runs between: back from the kill, and the
    /// kill.
    from: f32,
    to: f32,
    /// Seconds it has played.
    pub t: f32,
    /// Fire and jump as they were last step: a press skips it, not a hold.
    keys: (bool, bool),
}

impl KillCam {
    /// The recording's time `t` seconds in, held on the kill at the end.
    fn when(&self) -> f32 {
        (self.from + self.t).min(self.to)
    }

    /// Share of the way to the kill, 0 to 1.
    pub fn done(&self) -> f32 {
        ((self.when() - self.from) / (self.to - self.from).max(1e-3)).clamp(0.0, 1.0)
    }
}

/// Where a replay of `back` seconds before `now` starts, given what the
/// recording holds and the respawn wait; None if too little would be seen.
pub fn span(first: f32, now: f32, respawn_s: f32) -> Option<f32> {
    let back = BACK_S.min(respawn_s - SPARE_S).min(now - first);
    (back >= LEAST_S).then_some(now - back)
}

impl Arena {
    /// Whether the arena keeps a recording: a person is playing and wants
    /// the kill camera.
    pub(super) fn taping(&self) -> bool {
        !self.bench && self.kill_camera
    }

    /// One recording step, after everything has moved.
    pub(super) fn tape_step(&mut self, player: &crate::player::Player) {
        if !self.taping() {
            return;
        }
        if self.tape.due(self.now) {
            let s = self.sample(player);
            self.tape.push(self.now, s);
        }
    }

    /// The player was killed by `by`: start the replay if this is a death
    /// it is for. `ground` says the floor or the void finished them.
    pub(super) fn start_killcam(&mut self, rules: &dyn Rules, by: usize, ground: bool, player: &crate::player::Player) {
        self.killcam = None;
        if !self.taping() || ground || by == 0 || !rules.kill_camera() || self.bots.get(by - 1).is_none() {
            return;
        }
        // The moment of the kill, with the player still standing in it.
        let s = self.sample(player);
        self.tape.put(self.now + 1e-3, s);
        let Some((first, now)) = self.tape.span() else { return };
        let Some(from) = span(first, now, self.def.respawn_s) else { return };
        self.killcam = Some(KillCam { killer: by, from, to: now, t: 0.0, keys: (true, true) });
        // The caption: who, with what, how they stand, and the score
        // between the two of you this match.
        let b = &self.bots[by - 1];
        let name = b.name.to_uppercase();
        let gun = b.fighter.arsenal.current().map(|g| g.def.display.to_uppercase());
        let health = if b.fighter.alive() { format!("{} HEALTH LEFT", b.fighter.health.max(0.0).ceil() as i32) } else { "DOWN TOO".to_string() };
        let t = self.feats.feud.get(by - 1);
        let nemesis = rules.records() && self.feats.feud.nemesis() == Some(by - 1);
        let mut sub: Vec<String> = Vec::new();
        if nemesis {
            sub.push("NEMESIS".into());
        }
        sub.extend(gun);
        sub.push(health);
        if rules.records() {
            sub.push(format!("YOU {} - {} {name}", t.kills, t.deaths));
        }
        self.feats.tell(ArenaMoment::KilledBy { name, sub: sub.join("   "), nemesis });
    }

    /// One step of the replay: it plays on until the player is back, and
    /// fire or jump pressed leaves it.
    pub(super) fn killcam_step(&mut self, fire: bool, jump: bool, dt: f32) {
        let alive = self.me.alive();
        let Some(k) = &mut self.killcam else { return };
        let pressed = (fire && !k.keys.0) || (jump && !k.keys.1);
        k.keys = (fire, jump);
        k.t += dt;
        if pressed || alive {
            self.killcam = None;
        }
    }

    /// The recording at the replay's time, and the share between its two
    /// samples.
    fn killcam_now(&self) -> Option<(&KillCam, &Sample, &Sample, f32)> {
        let k = self.killcam.as_ref()?;
        let (a, b, f) = self.tape.at(k.when())?;
        Some((k, a, b, f))
    }

    /// The camera through the killer's eyes.
    pub(super) fn killcam_camera(&self) -> Option<Camera> {
        let (k, a, b, f) = self.killcam_now()?;
        let body = body_between(a, b, f, k.killer)?;
        let close = 1.0 + (CLOSE_IN - 1.0) * ((k.done() - 0.7) / 0.3).clamp(0.0, 1.0);
        Some(Camera {
            eye: body.eye,
            fwd: body.fwd.normalize_or(Vec3::NEG_Z),
            up: Vec3::Y,
            fov_scale: close,
        })
    }

    /// The recorded fighters and shells, while the replay runs: true if it
    /// drew them, and the live ones are to be left out.
    pub(super) fn killcam_instances(&self, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) -> bool {
        let Some((k, a, b, f)) = self.killcam_now() else { return false };
        self.draw_sample(a, b, f, Some(k.killer), base, models, out);
        true
    }

    /// The recorded lines, while the replay runs: true if it drew them.
    pub(super) fn killcam_overlay(&self, out: &mut lur_scene::overlay::Overlay) -> bool {
        let Some(cam) = self.killcam_camera() else { return false };
        let Some((_, a, _, _)) = self.killcam_now() else { return false };
        Arena::draw_sample_lines(a, cam.eye, out);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The replay goes back three and a half seconds, less where the
    /// recording or the respawn wait is shorter, and not at all on too
    /// little.
    #[test]
    fn the_replay_fits_the_recording_and_the_wait() {
        assert_eq!(span(0.0, 10.0, 4.0), Some(10.0 - BACK_S));
        assert_eq!(span(8.0, 10.0, 4.0), Some(8.0), "only two seconds were recorded");
        assert_eq!(span(0.0, 10.0, 2.0), Some(10.0 - (2.0 - SPARE_S)), "a short wait has a short replay");
        assert_eq!(span(9.5, 10.0, 4.0), None, "half a second is not worth showing");
    }
}
