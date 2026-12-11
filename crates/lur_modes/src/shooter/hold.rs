//! Where a gun sits in the player's hands.
//!
//! Everything about holding a weapon in the camera's frame: the walk bob,
//! the swing after a turn, the recoil settling, the drop to the hip at a
//! sprint, the muzzle flash, and the frame that turns a point on a gun's
//! voxel grid into a point in the world.
//!
//! The rules (`super`) own a `Hold` and ask this file where the gun is. It
//! knows nothing about health, bots or score, and nothing about a `Shooter`.

use crate::combat::viewmodel;
use crate::models::{Instance, Model};
use crate::player::Player;
use glam::{Quat, Vec2, Vec3};


/// The nearest a shouldered gun's butt comes to the eye, metres ahead.
const BUTT_CLEAR: f32 = 0.45;
/// How far down the frame a gun's bore sits, as a share of the way from the
/// middle to the bottom edge.
const BORE_LOW: f32 = 0.95;

/// Where a shape's grip is held, from the eye: right, up, ahead, metres.
///
/// Every gun is placed by its bore rather than its grip: the line it shoots
/// along sits low in the frame (`BORE_LOW` of the way from the middle to the
/// bottom edge at the grip's distance) and to the right, so the grip and the
/// hand are below the bottom of the screen and what shows is the top of the
/// gun reaching in from the corner. A long gun's grip sits further out, its
/// butt `BUTT_CLEAR` ahead of the eye, so the stock never fills the view; a
/// pistol is closer in and nearer the middle, a rocket tube higher on the
/// shoulder. A knife or a shovel is low on the right.
fn hold_at(shape: usize) -> Vec3 {
    use crate::combat::real::Hands;
    // The bottom edge of the view at one metre out.
    let edge = (crate::rig::FOV_Y * 0.5).tan();
    let bore = (viewmodel::muzzle(shape).y) * viewmodel::VOXEL;
    let at = |right: f32, low: f32, z: f32| Vec3::new(right * z, -low * edge * z - bore, z);
    match viewmodel::hands(shape) {
        Hands::Pistol => at(0.3, 0.72, 0.5),
        Hands::One | Hands::Haft => Vec3::new(0.34, -0.40, 0.58),
        Hands::Tube => at(0.6, 0.95, (BUTT_CLEAR + viewmodel::butt(shape).z).max(1.0)),
        // The minigun is six barrels and a drum over its bore, so held like
        // a rifle its bulk fills the corner: it is carried lower, further
        // out and further right, at the hip, with the barrels reaching in.
        Hands::Shoulder if viewmodel::spins(shape) => at(0.72, 1.32, (BUTT_CLEAR + viewmodel::butt(shape).z).max(0.7) + 0.3),
        Hands::Shoulder => at(0.55, BORE_LOW, (BUTT_CLEAR + viewmodel::butt(shape).z).max(0.7)),
    }
}

/// How far a reload takes the gun: 0 at either end, 1 in the middle, eased
/// so it dips and comes back up rather than jerking.
fn reload_dip(h: &Hold) -> f32 {
    h.reload.map_or(0.0, |t| {
        let k = (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
        k * k * (3.0 - 2.0 * k)
    })
}
/// How far the muzzle is turned in toward the middle of the screen, radians:
/// a gun held parallel to the view points off to the side of everything the
/// crosshair is on.
const TOE_IN: f32 = 0.085;
/// How far the gun is canted over in the hand, radians.
const CANT: f32 = -0.07;
/// How far the gun drops and turns away when sprinting.
const LOWER: Vec3 = Vec3::new(0.06, -0.16, -0.06);
/// Seconds the muzzle flash is drawn for.
const FLASH_S: f32 = 0.055;
/// A reload, at its deepest: the gun comes in toward the middle and a
/// little up, its muzzle lifts and it rolls over onto its side so the
/// magazine well faces the free hand, which is then in view.
const RELOAD_DROP: Vec3 = Vec3::new(-0.09, 0.03, -0.08);
const RELOAD_TILT: f32 = 0.18;
const RELOAD_ROLL: f32 = 0.5;

/// Everything about where the player's gun is held this frame: how far
/// through its walk cycle it is, how far it is still swinging after a turn,
/// how far the last shot drove it back, how far the barrels have turned, and
/// how long the muzzle flash has left.
#[derive(Default)]
pub struct Hold {
    walk: f32,
    bob: Vec3,
    sway: Vec2,
    last_look: Vec2,
    kick: f32,
    kick_v: f32,
    /// Radians the minigun's barrels have turned.
    pub spin: f32,
    /// Seconds of muzzle flash left.
    pub flash: f32,
    /// 0 held up, 1 dropped to the hip while sprinting.
    lowered: f32,
    /// How far through a reload the gun in hand is, 0 to 1, or None when it
    /// is not reloading. Set by the rules each step.
    pub reload: Option<f32>,
    /// Seconds since the last blow of a blade or a shovel began, or None
    /// before the first (`chop`).
    swung_s: Option<f32>,
}

/// A blow, for a blade or a shovel: seconds the blade takes to come down,
/// stays down, and takes to come back up.
const CHOP_DOWN_S: f32 = 0.1;
const CHOP_HOLD_S: f32 = 0.06;
const CHOP_BACK_S: f32 = 0.32;

/// How far through a blow the blade is: 0 at rest, raised, 1 at the bottom
/// of the stroke. The blow lands on the click, but the blade is drawn coming
/// down over a few frames, accelerating like a swung weight, and goes back
/// up more slowly. Snapped down at once and eased back, all anyone sees is
/// the slow rise, which reads as a swing done backwards.
fn chop(h: &Hold) -> f32 {
    let Some(t) = h.swung_s else { return 0.0 };
    if t < CHOP_DOWN_S {
        let k = t / CHOP_DOWN_S;
        k * k
    } else if t < CHOP_DOWN_S + CHOP_HOLD_S {
        1.0
    } else {
        let k = ((t - CHOP_DOWN_S - CHOP_HOLD_S) / CHOP_BACK_S).min(1.0);
        1.0 - k * k * (3.0 - 2.0 * k)
    }
}

/// Shortest way round from `a` to `b`, radians.
fn turn(a: f32, b: f32) -> f32 {
    crate::util::wrap_angle(b - a)
}

impl Hold {
    /// One step of the walk cycle, the swing after a turn, the kick settling
    /// and the barrels turning. `spin` is how far the barrels are wound up.
    pub fn step(&mut self, player: &Player, sprinting: bool, spin: f32, dt: f32) {
        let speed = Vec2::new(player.body.vel.x, player.body.vel.z).length();
        let amp = (speed / 5.0).min(1.3) * if player.body.on_ground { 1.0 } else { 0.25 };
        self.walk += dt * (3.0 + speed * 1.5);
        self.bob = Vec3::new(self.walk.sin() * 0.022, -(self.walk * 2.0).sin().abs() * 0.015, 0.0) * amp;
        // Sway: the gun lags the view, then swings back.
        let look = Vec2::new(player.yaw, player.pitch);
        let d = Vec2::new(turn(self.last_look.x, look.x), look.y - self.last_look.y);
        self.last_look = look;
        let rate = d / dt.max(1e-4);
        let want = Vec2::new((rate.x * 0.016).clamp(-0.10, 0.10), (rate.y * -0.014).clamp(-0.09, 0.09));
        self.sway = self.sway.lerp(want, (dt * 7.0).min(1.0));
        // Recoil settles with a spring, so a burst stacks and then recovers.
        let (k, v) = crate::player::smooth_damp(self.kick, self.kick_v, 0.14, dt);
        self.kick = k;
        self.kick_v = v;
        self.flash = (self.flash - dt).max(0.0);
        self.swung_s = self.swung_s.map(|t| t + dt);
        self.spin += dt * spin * 26.0;
        let want = if sprinting && speed > 6.0 { 1.0 } else { 0.0 };
        self.lowered += (want - self.lowered).clamp(-6.0 * dt, 6.0 * dt);
    }

    /// Driven back by a shot.
    pub fn fired(&mut self, kick_deg: f32, shots: u32) {
        self.kick = (self.kick + kick_deg * 0.013 * shots as f32).min(0.14);
        self.flash = FLASH_S;
        self.swung_s = Some(0.0);
    }
}

/// One instance of `model`, placed at `at` with its own pivot there.
/// The same, drawn `k` times its own size.
///
/// The shader takes a model voxel as `(cell - pivot) * voxel` and the pivot
/// is in voxels, so multiplying the voxel edge alone scales the whole thing
/// about the point it is placed at. That is cheaper than three models of
/// three sizes and it cannot drift out of step with them.
#[allow(clippy::too_many_arguments)] // a placement is a point, a turn, a colour and now a size
pub fn sized(model: usize, models: &[Model], at: Vec3, yaw: f32, rot: Quat, tint: [f32; 3], k: f32) -> Option<(usize, Instance)> {
    let (m, mut inst) = placed(model, models, at, yaw, rot, tint)?;
    inst.info[0] *= k;
    Some((m, inst))
}

pub fn placed(model: usize, models: &[Model], at: Vec3, yaw: f32, rot: Quat, tint: [f32; 3]) -> Option<(usize, Instance)> {
    let md = models.get(model)?;
    Some((
        model,
        Instance {
            pos_yaw: [at.x, at.y, at.z, yaw],
            info: [md.voxel, md.pivot.x, md.pivot.y, md.pivot.z],
            tint: [tint[0], tint[1], tint[2], 0.0],
            rot: [rot.x, rot.y, rot.z, rot.w],
            shift: [0.0; 4],
            flesh: [[0.0; 4]; 3],
            glow: [0.0; 4],
            fade: [0.0; 4],
        },
    ))
}

/// Where a held model's grid sits in the world this frame. The shader turns
/// a model by its yaw about world Y after the instance's own rotation, so
/// model +x is the level right, +y is up and +z is level backward; the pitch
/// rides in `rot`.
pub struct Grip {
    pub pos: Vec3,
    yaw: f32,
    rot: Quat,
    ax: Vec3,
    az: Vec3,
}

impl Grip {
    /// A point of the model's 32-cube, in world metres.
    pub fn at(&self, v: Vec3) -> Vec3 {
        let r = self.rot * ((v - Vec3::new(16.0, 0.0, 16.0)) * viewmodel::VOXEL);
        self.pos + self.ax * r.x + Vec3::Y * r.y + self.az * r.z
    }

    /// An instance of `model`, placed as this grip holds it, with `extra`
    /// turned in before the pitch (the barrels' spin).
    pub fn instance(&self, model: usize, models: &[Model], pivot_at: Vec3, extra: Quat) -> Option<(usize, Instance)> {
        placed(model, models, pivot_at, self.yaw, self.rot * extra, [1.0; 3])
    }
}

/// Where the player's gun is held this frame.
pub fn grip(h: &Hold, player: &Player, alpha: f32, shape: usize) -> Grip {
    let (yaw, pitch) = (player.yaw, player.pitch);
    let fwd = player.forward();
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let up = right.cross(fwd).normalize_or(Vec3::Y);
    let dip = reload_dip(h);
    let o = hold_at(shape) + h.bob + Vec3::new(h.sway.x, h.sway.y, -h.kick) + LOWER * h.lowered + RELOAD_DROP * dip;
    let pos = player.eye(alpha) + right * o.x + up * o.y + fwd * o.z;
    // The kick lifts the muzzle and the sprint drops it. A blade or a shovel
    // has no recoil: it swings instead (`chop`), down and across to the
    // left and back.
    let swung = matches!(viewmodel::hands(shape), crate::combat::real::Hands::One | crate::combat::real::Hands::Haft);
    let swing = if swung { chop(h) } else { 0.0 };
    // Between swings the blade rests raised a little, ready to come down.
    let tilt = if swung { 0.3 - swing * 1.4 } else { h.kick * 2.6 } - h.lowered * 0.5 + RELOAD_TILT * dip;
    // The model's own yaw is the view's, turned in a little; `ax` and `az`
    // must be that same yaw, or the muzzle this works out would not be the
    // muzzle that is drawn.
    let gy = yaw + TOE_IN - h.lowered * 0.25 + swing * 0.6;
    Grip {
        pos,
        yaw: gy,
        rot: Quat::from_rotation_x(pitch + tilt) * Quat::from_rotation_z(CANT + RELOAD_ROLL * dip),
        ax: Vec3::new(gy.cos(), 0.0, -gy.sin()),
        az: Vec3::new(gy.sin(), 0.0, gy.cos()),
    }
}

/// Where the drawn gun's muzzle is, in the world. The shot has to leave from
/// here and not from the eye: a tracer down the line of sight is end-on and
/// invisible, and one that starts anywhere else looks wrong.
pub fn muzzle(h: &Hold, player: &Player, alpha: f32, shape: usize) -> Vec3 {
    grip(h, player, alpha, shape).at(viewmodel::muzzle(shape))
}

/// The player's two shoulders this frame, in the world: under the eye and to
/// each side, a little behind it. They are what the arms hang from; they do
/// not bob with the gun, so the arms bend as it moves.
fn shoulders(player: &Player, alpha: f32) -> [Vec3; 2] {
    let (yaw, eye, fwd) = (player.yaw, player.eye(alpha), player.forward());
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let up = right.cross(fwd).normalize_or(Vec3::Y);
    let at = |side: f32| eye + right * (SHOULDER_OUT * side) - up * SHOULDER_DOWN - fwd * SHOULDER_BACK;
    [at(1.0), at(-1.0)]
}

const SHOULDER_OUT: f32 = 0.19;
const SHOULDER_DOWN: f32 = 0.27;
const SHOULDER_BACK: f32 = 0.04;

/// Where the elbow goes between a shoulder and a hand, for an arm of
/// `upper` and `fore` metres, bent toward `pole`. Out of reach, the
/// shoulder is slid along the line toward the hand until it reaches:
/// the shoulder is below the bottom of the frame and nobody sees it move,
/// while a gun held at arm's length plus half a metre (as long guns are, so
/// the stock clears the view) still gets two hands on it.
pub fn elbow(shoulder: Vec3, hand: Vec3, upper: f32, fore: f32, pole: Vec3) -> (Vec3, Vec3) {
    let reach = (upper + fore) * 0.985;
    let mut s = shoulder;
    let mut v = hand - s;
    let mut d = v.length();
    if d > reach {
        s = hand - v / d * reach;
        v = hand - s;
        d = reach;
    }
    let d = d.max(1e-3);
    let dir = v / d;
    let along = ((upper * upper + d * d - fore * fore) / (2.0 * upper * d)).clamp(-1.0, 1.0);
    let side = (1.0 - along * along).max(0.0).sqrt();
    let bend = (pole - dir * pole.dot(dir)).normalize_or(Vec3::NEG_Y);
    (s, s + dir * upper * along + bend * upper * side)
}

/// Where each hand is on the gun, in the shared frame (`viewmodel`): the
/// right on the grip, the left on the fore-end, or on the grip under the
/// right for a pistol, or nowhere for a knife. In a reload the left goes to
/// the magazine, away below the frame for a fresh one, and back.
fn hand_points(h: &Hold, shape: usize) -> (Vec3, Option<Vec3>, f32) {
    let grip = Vec3::new(16.0, 3.5, 16.3);
    let fore = viewmodel::grasp(shape).fore.map(|m| Vec3::new(16.0, 0.0, 16.0) + m / viewmodel::VOXEL);
    let Some(fore) = fore else { return (grip, None, 0.0) };
    let Some(t) = h.reload else { return (grip, Some(fore), 0.0) };
    // The magazine: ahead of the grip and under the gun on a long gun, in
    // the grip itself on a pistol.
    let mag = match viewmodel::hands(shape) {
        crate::combat::real::Hands::Pistol => Vec3::new(16.0, -1.5, 16.5),
        _ => Vec3::new(16.0, 1.0, 16.0 - 7.0),
    };
    let ease = |a: f32, b: f32, x: f32| {
        let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    // 0 on the gun at `fore` or `mag`, 1 away under the frame.
    let (at, away) = if t < 0.25 {
        (fore.lerp(mag, ease(0.0, 0.25, t)), 0.0)
    } else if t < 0.7 {
        (mag, ease(0.25, 0.4, t) * (1.0 - ease(0.55, 0.7, t)))
    } else {
        (mag.lerp(fore, ease(0.75, 1.0, t)), 0.0)
    };
    (grip, Some(at), away)
}

/// The player's arms, holding the gun `grip` places: a gloved hand at each
/// point it is held by, a forearm back from each to an elbow, and an upper
/// arm from there to its shoulder. `base` is where the guns' models start.
pub fn arms(h: &Hold, player: &Player, alpha: f32, shape: usize, grip: &Grip, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
    let (right_at, left_at, away) = hand_points(h, shape);
    let [rs, ls] = shoulders(player, alpha);
    let (yaw, fwd) = (player.yaw, player.forward());
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let up = right.cross(fwd).normalize_or(Vec3::Y);
    // The gun's own back axis, which is the way a wrist leaves a hand that
    // is gripping it.
    let back = (grip.at(Vec3::new(16.0, 0.0, 17.0)) - grip.at(Vec3::new(16.0, 0.0, 16.0))).normalize_or(-fwd);
    let mut one = |hand_grid: Vec3, shoulder: Vec3, side: f32, drop: f32| {
        let mut hand = grip.at(hand_grid);
        if drop > 0.0 {
            // Off the bottom of the frame for a fresh magazine.
            hand += (-up * 0.32 - fwd * 0.05 + right * 0.04 * side) * drop;
        }
        let wrist = hand + back * 0.075 - up * 0.01;
        let pole = right * (0.55 * side) - up + fwd * -0.2;
        let (s, e) = elbow(shoulder, wrist, viewmodel::UPPER_M, viewmodel::FORE_M, pole);
        let bone = |a: Vec3, b: Vec3| Quat::from_rotation_arc(Vec3::NEG_Z, (b - a).normalize_or(Vec3::NEG_Z));
        out.extend(placed(base + viewmodel::UPPER_ARM, models, s, 0.0, bone(s, e), [1.0; 3]));
        out.extend(placed(base + viewmodel::FOREARM, models, e, 0.0, bone(e, wrist), [1.0; 3]));
        out.extend(grip.instance(base + viewmodel::HAND, models, hand, Quat::IDENTITY));
    };
    one(right_at, rs, 1.0, 0.0);
    if let Some(l) = left_at {
        one(l, ls, -1.0, away);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The elbow keeps both bones their length, bends toward the pole, and
    /// a hand out of reach brings the shoulder along rather than
    /// stretching the arm.
    #[test]
    fn the_elbow_keeps_the_bones_their_length() {
        let (u, f) = (viewmodel::UPPER_M, viewmodel::FORE_M);
        for hand in [Vec3::new(0.1, -0.1, -0.35), Vec3::new(0.2, 0.05, -0.5), Vec3::new(0.3, -0.2, -1.4)] {
            let (s, e) = elbow(Vec3::ZERO, hand, u, f, Vec3::NEG_Y);
            assert!(((e - s).length() - u).abs() < 1e-3, "upper arm {}", (e - s).length());
            assert!(((hand - e).length() - f).abs() < 2e-2, "forearm {} to {hand}", (hand - e).length());
            let mid = (s + hand) * 0.5;
            assert!(e.y <= mid.y + 1e-3, "the elbow went up, toward {e} from {mid}");
        }
        let (s, _) = elbow(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.4), u, f, Vec3::NEG_Y);
        assert!(s.z < -0.5, "the shoulder stayed put for a hand 1.4 m out: {s}");
    }
}
