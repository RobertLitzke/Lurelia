//! The light of the cave the camera is in (library/caves/ `light`,
//! docs/CAVES.md): the rock's own fill, its fog, how wet it is. Eased in
//! over a second or so as the camera goes in through a mouth, as an eye
//! takes to the dark, and out again as it comes back to the day. A jump
//! (a teleport, a headless shot's first frame) takes the new light at once,
//! so a shot is the same however it got there.

use crate::world::fields::World;
use glam::{Vec2, Vec3};

/// The fill a cave's `level` 1 stands for: about what the open sky gives a
/// face in the shade at midday, in the scene shader's linear units. The
/// fill's colour is a hue only, its brightest channel 1.
const FILL_REF: f32 = 0.35;

/// Seconds to go most of the way between outside and in.
const EASE_S: f32 = 1.2;

/// Metres moved in one step that count as a jump rather than a walk.
const JUMP_M: f32 = 12.0;

#[derive(Default)]
pub struct CaveLight {
    /// What the shader is given now (`Globals::cave`).
    now: [[f32; 4]; 3],
    last_eye: Option<Vec3>,
}

impl CaveLight {
    /// The light at `eye` (atlas metres) in `w`, whose corner is given:
    /// None outside every cave of a kind.
    pub fn at(w: Option<(&World, Vec2)>, eye: Vec3) -> Option<[[f32; 4]; 3]> {
        let (w, corner) = w?;
        let p = Vec3::new(eye.x - corner.x, eye.y, eye.z - corner.y);
        // Only under the land: a camera in a skylight's shaft or out of a
        // mouth is in the day.
        if w.f.height(p.x, p.z) < p.y + 1.5 {
            return None;
        }
        let l = &crate::world::cave::def_at(w, p)?.light;
        let lin = |v: u8| (v as f32 / 255.0).powf(2.2);
        let fill = l.fill.map(lin);
        let top = fill[0].max(fill[1]).max(fill[2]).max(1e-3);
        let fill = fill.map(|c| c / top);
        let fog = l.fog.map(lin);
        let k = l.level.clamp(0.0, 1.0) * FILL_REF;
        Some([
            [fill[0] * k, fill[1] * k, fill[2] * k, 1.0],
            [fog[0], fog[1], fog[2], l.fog_density.max(0.0)],
            [l.floor_lift.max(0.05), l.wet.clamp(0.0, 1.0), 0.55, l.exposure.clamp(0.25, 4.0)],
        ])
    }

    /// Move toward the light at `eye` over `dt` seconds.
    pub fn step(&mut self, w: Option<(&World, Vec2)>, eye: Vec3, dt: f32) {
        let target = Self::at(w, eye);
        let jump = self.last_eye.is_none_or(|l| l.distance(eye) > JUMP_M);
        self.last_eye = Some(eye);
        let mut want = self.now;
        match target {
            Some(t) => want = t,
            // Outside: the colours stay as they were and only the share
            // goes, so the light fades out rather than changing colour.
            None => want[0][3] = 0.0,
        }
        if jump {
            self.now = want;
            return;
        }
        // Coming in from the day: this cave's colours at once, and only how
        // much of them eases in.
        if self.now[0][3] < 0.01 && target.is_some() {
            let share = self.now[0][3];
            self.now = want;
            self.now[0][3] = share;
        }
        let t = 1.0 - (-dt * 3.0 / EASE_S).exp();
        for (a, b) in self.now.iter_mut().zip(want.iter()) {
            for (x, y) in a.iter_mut().zip(b.iter()) {
                *x += (y - *x) * t;
            }
        }
        if self.now[0][3] < 0.002 && target.is_none() {
            self.now[0][3] = 0.0;
        }
    }

    /// Whether it has been stepped at all: a frame drawn before the first
    /// step (a headless shot) asks `at` instead.
    pub fn stepped(&self) -> bool {
        self.last_eye.is_some()
    }

    pub fn uniform(&self) -> [[f32; 4]; 3] {
        self.now
    }
}

/// How far the lantern reaches, metres, and where it is held: over the
/// player's feet at about hip height, so it lights the floor ahead and the
/// walls round them, with the brightest of it in the first two or three
/// metres (common.wgsl `lantern_light`).
const LANTERN_REACH: f32 = 8.0;
const LANTERN_HELD: f32 = 1.1;
/// A warm oil flame, in linear light, times its strength.
const LANTERN: [f32; 3] = [1.0, 0.62, 0.3];
const LANTERN_STRENGTH: f32 = 1.2;

/// The lantern uniform (`FrameParams::lantern`) for a player standing at
/// `feet`: as bright as it is dark there, which is how far into a cave of
/// a kind the camera is (`cave`, 0 to 1) or how far the sun is under the
/// horizon (`sun_y`, the sun direction's height). By day in the open it is
/// out, so it never washes a sunlit field.
pub fn lantern(feet: Vec3, cave: f32, sun_y: f32) -> [[f32; 4]; 2] {
    let night = 1.0 - smooth(-0.12, 0.06, sun_y);
    let dark = cave.max(night * 0.8).clamp(0.0, 1.0);
    if dark < 0.01 {
        return [[0.0; 4]; 2];
    }
    let at = feet + Vec3::Y * LANTERN_HELD;
    let k = LANTERN_STRENGTH * dark;
    [[at.x, at.y, at.z, LANTERN_REACH], [LANTERN[0] * k, LANTERN[1] * k, LANTERN[2] * k, 0.0]]
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The skylights and shafts nearest `eye` (atlas metres) in `w`, for the
/// scene shader (`FrameParams::openings`): every tube that runs up and down
/// and comes out at the land's surface, as its mouth (on the land) and its
/// foot (the bottom of the shaft), nearest first, within `OPENING_REACH`.
pub fn openings(w: Option<(&World, Vec2)>, eye: Vec3) -> [[f32; 4]; 2 * crate::render::OPENINGS] {
    let mut out = [[0.0; 4]; 2 * crate::render::OPENINGS];
    let Some((w, corner)) = w else { return out };
    let p = Vec3::new(eye.x - corner.x, eye.y, eye.z - corner.y);
    let mut found: Vec<(f32, [f32; 4], f32)> = w
        .tubes
        .iter()
        .filter(|t| crate::world::cave::upright(t))
        .filter_map(|t| {
            let (top, foot) = if t.a.y > t.b.y { (t.a, t.b) } else { (t.b, t.a) };
            let land = w.f.height(top.x, top.z);
            (top.y >= land - 1.0).then_some(())?;
            let d = Vec2::new(top.x - p.x, top.z - p.z).length();
            // The shaft's foot is where it comes through the roof of the
            // passage it falls into, not the passage's middle: the rock
            // between is all the sun has to get past.
            let roof = w
                .tubes
                .iter()
                .filter(|o| !crate::world::cave::upright(o))
                .map(|o| (lur_base::util::seg_near3(o.a, o.b, foot).0, o.r))
                .filter(|(c, r)| c.distance(foot) < r + t.r)
                .map(|(c, r)| c.y + r * 0.85)
                .fold(foot.y, f32::max)
                .min(land - 0.5);
            (d < OPENING_REACH).then(|| (d, [top.x + corner.x, top.z + corner.y, t.r, land], roof))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (i, (_, o, foot)) in found.into_iter().take(crate::render::OPENINGS).enumerate() {
        out[2 * i] = o;
        out[2 * i + 1] = [foot, 0.0, 0.0, 0.0];
    }
    out
}

/// How far from the camera a skylight is still told to the shader, metres.
const OPENING_REACH: f32 = 160.0;
