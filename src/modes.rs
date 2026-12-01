//! The ways of playing a world, and which of them a world allows.
//!
//! A world lists its modes in world.json (`"modes": ["walk", "bike", ...]`);
//! a world that lists none allows them all. Walking is always allowed, since
//! every other mode starts and ends on foot. Movement modes (bike, glide,
//! climb, rope) live in ride.rs; screenshot mode is an activity layered over
//! walking (screenshot.rs). The camera (src/camera) is
//! the game's own mode, kept by Game rather than as an activity, since its film,
//! tasks and scrapbook outlive it.

/// One way of playing. `NAMES` gives each its world.json name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModeId {
    Walk,
    Bike,
    Glide,
    Climb,
    Rope,
    Kayak,
    /// Four wheels (ride/drive.rs): only where the world lists `vehicles`.
    Drive,
    Screenshot,
    Camera,
    /// Guns in hand: the shooter's rules (src/shooter.rs, src/combat).
    Shooter,
    /// Laps of a circuit against bots (src/race.rs), where world.json has a `race`.
    Race,
}

pub const ALL: [ModeId; 11] = [
    ModeId::Walk,
    ModeId::Bike,
    ModeId::Glide,
    ModeId::Climb,
    ModeId::Rope,
    ModeId::Kayak,
    ModeId::Drive,
    ModeId::Screenshot,
    ModeId::Camera,
    ModeId::Shooter,
    ModeId::Race,
];

impl ModeId {
    pub fn name(self) -> &'static str {
        match self {
            ModeId::Walk => "walk",
            ModeId::Bike => "bike",
            ModeId::Glide => "glide",
            ModeId::Climb => "climb",
            ModeId::Rope => "rope",
            ModeId::Kayak => "kayak",
            ModeId::Drive => "drive",
            ModeId::Screenshot => "screenshot",
            ModeId::Camera => "camera",
            ModeId::Shooter => "shooter",
            ModeId::Race => "race",
        }
    }

    pub fn parse(s: &str) -> Option<ModeId> {
        ALL.into_iter().find(|m| m.name() == s)
    }
}

/// The set of modes a world allows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Allowed(u32);

impl Default for Allowed {
    fn default() -> Self {
        Allowed::all()
    }
}

impl Allowed {
    pub fn all() -> Self {
        Allowed(u32::MAX)
    }

    /// From a world's list; unknown names go to `unknown`. Walking is added.
    pub fn from_names(names: &[String], mut unknown: impl FnMut(&str)) -> Self {
        let mut bits = 1 << ModeId::Walk as u32;
        for n in names {
            match ModeId::parse(n) {
                Some(m) => bits |= 1 << m as u32,
                None => unknown(n),
            }
        }
        Allowed(bits)
    }

    /// The same set less one mode: what the launch screen's switches do.
    pub fn without(self, m: ModeId) -> Self {
        Allowed(self.0 & !(1 << m as u32))
    }

    pub fn has(self, m: ModeId) -> bool {
        self.0 & (1 << m as u32) != 0
    }
}

/// What an activity may read and set during its tick. The player is handed
/// over whole, because an activity may move them (a respawn) and push them
/// (a rocket jump); the creatures likewise, because a shot may hurt one.
pub struct ActivityCtx<'a> {
    pub player: &'a mut crate::player::Player,
    pub store: &'a crate::world::store::Store,
    pub ents: &'a mut crate::entities::Entities,
    pub models: &'a [crate::models::Model],
    /// The sea level, the world's water and whether the ground is drawn
    /// sloped: what `Player::update` needs, so an activity can move a body
    /// of its own through the same code the player goes through (src/brain).
    pub sea: f32,
    pub land: Option<&'a crate::world::fields::World>,
    pub slopes: bool,
    /// Set to save a screenshot of this frame (the window or headless code takes it).
    pub screenshot_request: &'a mut bool,
    /// Voxels an activity wants changed, applied by `Game` after the tick.
    ///
    /// An activity is handed the store to read and not to write, because the
    /// store, the streamer and the chunks the mesher is rebuilding are one
    /// thing and `Game` owns all of it. A weapon that digs a tunnel or lays
    /// a glob of sludge pushes its changes here instead, and they land
    /// together at the end of the tick. Nothing an activity writes this tick
    /// can be read back this tick, which is why anything that places voxels
    /// keeps its own account of what it put where.
    pub edits: &'a mut Vec<([i32; 3], u8)>,
}

/// A way of playing layered over the walking game: screenshot mode now, a race or
/// a shooter later. It may freeze the world, take the camera, use some
/// actions itself and draw its own HUD. The game runs at most one; to add
/// one, implement this, add a ModeId, and start it from Game::tick.
pub trait Activity: Send {
    fn id(&self) -> ModeId;
    /// Once a frame, before the frame's fixed steps: take the actions it
    /// uses out of `actions`, and do whatever is only for the view. A key
    /// press arrives once a frame and a frame may hold no fixed step or
    /// several, so a press taken in `step` would be lost or doubled; a held
    /// key is read here and kept for the steps.
    fn frame(&mut self, _cx: &mut ActivityCtx, _input: &crate::player::MoveInput, _actions: &mut crate::game::Actions, _dt: f32) {}
    /// One fixed step of `game::STEP`, on the same clock as the player's
    /// body and the world's moving parts, and run while the activity pauses
    /// the world too.
    fn step(&mut self, _cx: ActivityCtx, _input: &crate::player::MoveInput) {}
    /// The world stops while it runs, and actions it didn't take are dropped.
    fn pauses_world(&self) -> bool {
        false
    }
    /// The camera, when it takes the view over.
    fn camera(&self, _player: &crate::player::Player) -> Option<crate::rig::Camera> {
        None
    }
    /// Field of view as a multiple of the normal one.
    fn zoom(&self) -> f32 {
        1.0
    }
    /// Its HUD; `fov` is the vertical field of view in radians, and `pops`
    /// how the juice layer has its parts moving.
    fn hud(&self, _hud: &mut crate::render::hud::Hud, _pops: &crate::juice::Pops, _w: f32, _h: f32, _s: f32, _fov: f32) {}
    /// What happened since last asked, for the juice layer (src/juice).
    fn moments(&mut self) -> Vec<crate::juice::Moment> {
        Vec::new()
    }
    /// Add to how things feel now: the ride has filled in its part.
    fn feel(&self, _feel: &mut crate::juice::Feel) {}
    /// Places in the world to mark on the HUD through walls: a dropped flag,
    /// a teammate carrying one. `Game` projects them, because it has the
    /// camera and the activity does not (`draw_marks`).
    fn marks(&self, _player: &crate::player::Player) -> Vec<Mark> {
        Vec::new()
    }
    /// Lines to draw into the world this frame (tracers, gates, sight lines).
    fn overlay(&self, _player: &crate::player::Player, _out: &mut crate::render::overlay::Overlay) {}
    /// Models to draw this frame, as `(index, instance)`. `base` is where
    /// this activity's own models start in `models` (Game::add_ride_models
    /// appends them). A gun in the player's hands is drawn this way too
    /// (`held_instances`) rather than on the HUD, so it takes the light of
    /// the room it is in.
    fn instances(&self, _player: &crate::player::Player, _alpha: f32, _base: usize, _models: &[crate::models::Model], _out: &mut Vec<(usize, crate::models::Instance)>) {}
    /// What is held in the camera's frame, placed by the player's eye. `Game`
    /// moves it with the view when the juice layer moves that.
    fn held_instances(&self, _player: &crate::player::Player, _alpha: f32, _base: usize, _models: &[crate::models::Model], _out: &mut Vec<(usize, crate::models::Instance)>) {}
    /// The same while parked behind screenshot mode: what stands in the world
    /// (bots, pickups, flags), without anything held in the camera's frame.
    fn parked_instances(&self, _player: &crate::player::Player, _alpha: f32, _base: usize, _models: &[crate::models::Model], _out: &mut Vec<(usize, crate::models::Instance)>) {}
    /// A line for the corner of the screen, taken once (a weapon's name, a
    /// death).
    fn note(&mut self) -> Option<String> {
        None
    }
    /// A screenshot of the view was just saved.
    fn shutter(&mut self) {}
    /// The shooter's rules, when this is one: how the headless tools read a
    /// match from outside without `Game` knowing what is running.
    fn shooter(&self) -> Option<&crate::shooter::Shooter> {
        None
    }
    /// The same, to change: `--no-player` has to take the player out of a
    /// headless match before it starts, and nothing else should.
    fn shooter_mut(&mut self) -> Option<&mut crate::shooter::Shooter> {
        None
    }
    /// Calls `f` with each car the activity drives itself (a race's rivals),
    /// for their lights and their drift smoke.
    fn each_race_kart(&self, _f: &mut dyn FnMut(usize, &crate::vehicle::Vehicle)) {}

    /// The race, when this is one: `Game` hands it the ride after each
    /// fixed step, which the activity's context does not carry.
    fn race_mut(&mut self) -> Option<&mut crate::race::Race> {
        None
    }
    /// Every body this activity moves itself (the bots), handed over whole
    /// so the world can carry one that is riding a platform. Whole, because
    /// a body is drawn interpolated from where it was: move it without its
    /// previous position and it is drawn trailing the lift it is standing
    /// on, and anything reading its speed thinks it sprinted.
    fn bodies(&mut self, _each: &mut dyn FnMut(&mut crate::player::Player)) {}
    /// The activity has started over and wants the damage done to the world
    /// during the last go undone (a new match in an arena). Taken once.
    fn wants_world_clean(&mut self) -> bool {
        false
    }

    /// Leaving: put back what it changed.
    fn exit(&mut self, _player: &mut crate::player::Player) {}
}

/// A place an activity wants marked on the HUD: where, in what colour, and
/// a word or two to go with it.
#[derive(Clone, Debug)]
pub struct Mark {
    pub at: glam::Vec3,
    pub ink: [f32; 4],
    pub label: String,
}

/// Draw `marks` over the view: a diamond on the point with its label under
/// it, or, for a point off the screen or behind the camera, the same pinned
/// to the edge of the screen in the direction it lies.
pub fn draw_marks(hud: &mut crate::render::hud::Hud, marks: &[Mark], view_proj: glam::Mat4, w: f32, h: f32, s: f32) {
    let inset = 24.0 * s;
    for m in marks {
        let Some((x, y, edge)) = screen_spot(m.at, view_proj, w, h, inset) else { continue };
        let r = (5.0 * s).floor();
        let a = if edge { 0.7 } else { 0.9 };
        // A diamond of three bars, which reads at a glance and is not a
        // crosshair.
        let ink = [m.ink[0], m.ink[1], m.ink[2], m.ink[3] * a];
        hud.rect(x - r, y - 1.0 * s, r * 2.0, 2.0 * s, ink);
        hud.rect(x - 1.0 * s, y - r, 2.0 * s, r * 2.0, ink);
        hud.rect(x - r * 0.5, y - r * 0.5, r, r, [ink[0], ink[1], ink[2], ink[3] * 0.6]);
        let tw = crate::render::hud::Hud::text_width(&m.label, s);
        let lx = (x - tw * 0.5).clamp(2.0, w - tw - 2.0);
        hud.label(lx + s, y + r + 2.0 * s + s, s, [0.0, 0.0, 0.0, 0.5 * a], &m.label);
        hud.label(lx, y + r + 2.0 * s, s, ink, &m.label);
    }
}

/// Where a point in the world falls on a `w` by `h` screen, and whether it
/// had to be pinned to the edge to be on it at all.
pub fn screen_spot(at: glam::Vec3, view_proj: glam::Mat4, w: f32, h: f32, inset: f32) -> Option<(f32, f32, bool)> {
    let c = view_proj * at.extend(1.0);
    if c.w.abs() < 1e-5 {
        return None;
    }
    let behind = c.w < 0.0;
    let (mut nx, mut ny) = (c.x / c.w, c.y / c.w);
    if behind {
        // Behind the camera the projection mirrors: turn it back round and
        // push it off the screen so it is pinned to the near edge.
        nx = -nx;
        ny = -ny;
        let k = 1.0 / nx.abs().max(ny.abs()).max(1e-3);
        nx *= k * 1.5;
        ny *= k * 1.5;
    }
    let (hx, hy) = (w * 0.5, h * 0.5);
    let (mut x, mut y) = (hx + nx * hx, hy - ny * hy);
    let off = behind || x < inset || x > w - inset || y < inset || y > h - inset;
    if off {
        // Along the line from the middle of the screen to the point, as far
        // as the inset edge.
        let (dx, dy) = (x - hx, y - hy);
        let k = ((hx - inset) / dx.abs().max(1e-3)).min((hy - inset) / dy.abs().max(1e-3));
        x = hx + dx * k;
        y = hy + dy * k;
    }
    Some((x, y, off))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_list_allows_walking_and_what_it_names() {
        let mut bad = Vec::new();
        let a = Allowed::from_names(&["bike".into(), "jetpack".into()], |n| bad.push(n.to_string()));
        assert!(a.has(ModeId::Walk) && a.has(ModeId::Bike));
        assert!(!a.has(ModeId::Glide) && !a.has(ModeId::Shooter));
        assert_eq!(bad, ["jetpack"]);
        assert!(Allowed::default().has(ModeId::Rope));
    }

    #[test]
    fn a_mark_ahead_is_on_the_screen_and_one_behind_is_pinned_to_an_edge() {
        let (w, h) = (1600.0, 900.0);
        let proj = glam::Mat4::perspective_infinite_reverse_rh(1.2, w / h, 0.05);
        let vp = proj * glam::Mat4::look_to_rh(glam::Vec3::ZERO, glam::Vec3::NEG_Z, glam::Vec3::Y);
        let (x, y, edge) = screen_spot(glam::Vec3::new(0.0, 0.0, -10.0), vp, w, h, 20.0).unwrap();
        assert!(!edge && (x - 800.0).abs() < 1.0 && (y - 450.0).abs() < 1.0, "straight ahead drew at {x},{y}");
        let (x, y, edge) = screen_spot(glam::Vec3::new(3.0, 0.0, 10.0), vp, w, h, 20.0).unwrap();
        assert!(edge, "a point behind was not pinned");
        assert!(x > 800.0, "behind and to the right was pinned to the left: {x}");
        assert!((20.0..=w - 20.0).contains(&x) && (20.0..=h - 20.0).contains(&y));
    }
}
