//! The ways of playing a world, and which of them a world allows.
//!
//! A world lists its modes in world.json (`"modes": ["walk", "bike", ...]`);
//! a world that lists none allows them all. Walking is always allowed, since
//! every other mode starts and ends on foot. Movement modes (bike, glide,
//! climb, rope) live in ride.rs; screenshot mode is an activity layered over
//! walking (screenshot.rs). The camera (src/camera) is
//! the game's own mode, kept by Game rather than as an activity, since its film,
//! tasks and scrapbook outlive it.

use crate::world::material::Mat;
use crate::world_parts::Bodies;
pub use crate::ride::allowed::{Allowed, ModeId};

/// The keys pressed since the last tick, besides moving (`MoveInput`).
#[derive(Default)]
pub struct Actions {
    pub dig: bool,
    pub place: bool,
    /// E in screenshot mode: tilt the camera clockwise.
    pub tilt_right: bool,
    /// Q in screenshot mode: tilt the camera anticlockwise.
    pub tilt_left: bool,
    pub toggle_fly: bool,
    pub select: Option<usize>,
    pub brush_delta: i32,
    /// Get on or off the mountain bike.
    pub bike_toggle: bool,
    /// Get into or out of the kayak.
    pub kayak_toggle: bool,
    /// U: get into or out of the world's vehicle.
    pub vehicle_toggle: bool,
    /// Launch, open or fold the wings.
    pub glide: bool,
    /// First person or chase camera while riding.
    pub cam_toggle: bool,
    /// Screenshot mode on or off.
    pub screenshot_toggle: bool,
    /// Save a screenshot of the view (screenshot mode, or F12 at any time).
    /// With a camera photo waiting, keep that instead.
    pub screenshot_take: bool,
    /// Take the camera out or put it away.
    pub photography: bool,
    /// Middle click: the camera back on autofocus.
    pub autofocus: bool,
    /// Open or close the logbook and scrapbook.
    pub logbook: bool,
    /// Load a new roll of film.
    pub reload: bool,
    /// Tab: the next frame shape (landscape, portrait, square).
    pub frame: bool,
    /// Esc while the camera has something to back out of.
    pub back: bool,
    /// Enter: go on with whatever is waiting. A finished match takes it as
    /// "play again" (shooter/round.rs).
    pub accept: bool,
}

/// An input a game takes for a use of its own. The fields of `Actions` are
/// named for exploring (dig, place, the bike's key), and a game that fires
/// with the dig button used to read `dig` and say so in a comment. A game
/// now lists what it takes (`Activity::controls`) and takes each through
/// `Actions::take`, `pick` and `wheel`, so the list the help screen shows is
/// the list the game reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// The left button or the right trigger, held.
    Fire,
    /// The right button or the left trigger, held.
    AltFire,
    /// A digit: `Actions::pick`.
    Pick,
    /// The wheel: `Actions::wheel`.
    Wheel,
    /// The film-loading key.
    Reload,
    /// The bike's key, in a game with no bike: an order to whoever is led.
    Order,
    /// Backspace: start over. The window does the starting over
    /// (`Activity::restart`); listing it is what turns the key on.
    Restart,
    /// Tab: a sheet of numbers over the game (the camera's frame key).
    Sheet,
    /// Not a key of the game's own, only a line for the help screen under
    /// this heading ("JUMP TWICE").
    Note(&'static str),
}

/// One line of a game's controls: what it takes and what that does, in the
/// help screen's capitals.
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    pub input: Input,
    pub does: &'static str,
}

/// A game's controls: the title of its box on the help screen and its lines.
#[derive(Clone, Debug)]
pub struct Controls {
    pub title: &'static str,
    pub rows: Vec<Binding>,
}

impl Controls {
    pub fn takes(&self, input: Input) -> bool {
        self.rows.iter().any(|b| b.input == input)
    }
}

impl Actions {
    /// Take a button or key a game has listed: true if it was down or
    /// pressed this frame, and it is cleared so that exploring's use of the
    /// same key does not also happen.
    pub fn take(&mut self, input: Input) -> bool {
        match input {
            Input::Fire => std::mem::take(&mut self.dig),
            Input::AltFire => std::mem::take(&mut self.place),
            Input::Reload => std::mem::take(&mut self.reload),
            Input::Order => std::mem::take(&mut self.bike_toggle),
            Input::Sheet => std::mem::take(&mut self.frame),
            Input::Pick | Input::Wheel | Input::Restart | Input::Note(_) => false,
        }
    }

    /// The digit pressed this frame, counted from 0, taken.
    pub fn pick(&mut self) -> Option<usize> {
        self.select.take()
    }

    /// The wheel's turn this frame (up is positive), taken.
    pub fn wheel(&mut self) -> i32 {
        std::mem::take(&mut self.brush_delta)
    }
}

/// Somebody else playing the same game on the same screen: a second
/// person in a race or a match, with their own body, ride, keys and view.
///
/// The first person is `Game`'s own player and ride, as they are when
/// exploring, which only ever has the one. Seat 0 is always theirs; seat
/// `i` (1 and up) is `guests[i - 1]`. A mode that takes guests treats every
/// seat alike: whatever it keeps for "the player" it keeps once per seat,
/// and the per-view hooks of `Activity` (camera, HUD, the gun in hand, the
/// juice) are asked once for each seat.
pub struct Seat {
    pub player: crate::player::Player,
    pub ride: crate::ride::Ride,
    /// This frame's movement and keys, filled in by whoever reads the
    /// seat's controller (nobody yet: a guest stands still unless a
    /// headless run drives it).
    pub input: crate::player::MoveInput,
    pub actions: Actions,
    /// The seat's own announcements and effects (juice/), which follow its
    /// view and what happens to it.
    pub juice: crate::juice::Juice,
    /// A line for the corner of the seat's view, and seconds it has left.
    pub message: Option<(String, f32)>,
}

impl Seat {
    /// A guest standing at `pos`, facing `yaw`.
    pub fn new(pos: glam::Vec3, yaw: f32) -> Seat {
        Seat {
            player: crate::player::Player::new(pos, yaw),
            ride: crate::ride::Ride::default(),
            input: crate::player::MoveInput::default(),
            actions: Actions::default(),
            juice: crate::juice::Juice::default(),
            message: None,
        }
    }
}

/// What an activity may read and set during its tick. The player is handed
/// over whole, because an activity may move them (a respawn) and push them
/// (a rocket jump); the creatures likewise, because a shot may hurt one.
pub struct ActivityCtx<'a> {
    /// Seat 0's body.
    pub player: &'a mut crate::player::Player,
    /// Seat 0's ride: what they are on or in. A guest's is in its `Seat`.
    pub ride: &'a mut crate::ride::Ride,
    /// Seats 1 and up (`Seat`), empty when one person is playing.
    pub guests: &'a mut [Seat],
    pub store: &'a crate::world::store::Store,
    pub ents: &'a mut crate::entities::Entities,
    pub models: &'a [crate::models::Model],
    /// The sea level, the world's water and whether the ground is drawn
    /// sloped: what `Player::update` needs, so an activity can move a body
    /// of its own through the same code the player goes through (brain/).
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
    pub edits: &'a mut Vec<([i32; 3], Mat)>,
    /// The polish a race lays on its racing line, for the renderer.
    pub polish: &'a mut crate::world::polish::Marks,
    /// The save folder every world's own sits in: records, ghosts and
    /// trophies are kept there, for all the worlds together.
    pub saves: &'a std::path::Path,
}

impl ActivityCtx<'_> {
    /// How many people are playing.
    pub fn seats(&self) -> usize {
        1 + self.guests.len()
    }
}

/// A way of playing layered over the walking game: screenshot mode now, a race or
/// a shooter later. It may freeze the world, take the camera, use some
/// actions itself and draw its own HUD. The game runs at most one; to add
/// one, implement this and `Bodies` and add a ModeId. `Game` holds it as a
/// `Box<dyn Activity>` and asks it everything through these hooks.
///
/// The hooks that take a `seat` are asked once per person playing, for
/// their own view (`Seat`); `player` beside one is that seat's body. The
/// rest are asked once, for everybody.
pub trait Activity: Bodies + Send {
    fn id(&self) -> ModeId;
    /// The activity as itself, for the few places that are about one game
    /// and say so (the sound of a match, the headless tools): `active.rs`.
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
    /// What its weapons did this tick, for `Game`'s sounds and effects,
    /// taken once. `eye` is seat 0's; a burst near enough to it to be felt
    /// goes into `felt` for that seat's juice.
    fn cues(&mut self, _eye: glam::Vec3, _felt: &mut Vec<crate::juice::Moment>) -> Vec<crate::combat::Cue> {
        Vec::new()
    }
    /// Bursts lighting the place for a moment, for `Game`'s lamps: where,
    /// how far, the colour and the strength.
    fn flashes(&self) -> Vec<(glam::Vec3, f32, [f32; 3], f32)> {
        Vec::new()
    }
    /// Calls `f` with each car the activity drives itself (a race's rivals)
    /// and its number, which follows the seats'. `Game` gives them lights,
    /// drift smoke and animals to run into, as it does the seats' own.
    fn vehicles(&self, _f: &mut dyn FnMut(usize, &crate::vehicle::Vehicle)) {}
    /// Car `who` (a seat's or one of `vehicles`) is shielded, and sends
    /// what it runs into flying as if it weighed nothing.
    fn vehicle_shielded(&self, _who: usize) -> bool {
        false
    }
    /// One of `vehicles` ran into something weighing `bulk`; whether it
    /// felt it. The seats' cars are `Game`'s to brush.
    fn vehicle_brush(&mut self, _who: usize, _bulk: f32) -> bool {
        false
    }
    /// A seat's car bowled an animal over at `at`.
    fn vehicle_bowled(&mut self, _seat: usize, _at: glam::Vec3) {}
    /// The way of playing as far as juice goes. `None` leaves the juice on
    /// whatever it was: screenshot mode looks at what it was opened on.
    fn juice_context(&self) -> Option<crate::juice::Context> {
        Some(crate::juice::Context::Explore)
    }
    /// Kept, rather than dropped, while something else has the activity
    /// slot: a look through screenshot mode should not cost the player
    /// their score or their place in a race.
    fn keeps_when_parked(&self) -> bool {
        false
    }
    /// What to tell the player when `wants_world_clean` undid something.
    fn mended_note(&self) -> Option<&'static str> {
        None
    }
    /// Start over from the beginning, if it can: a race back on its grid.
    fn restart(&mut self) {}
    /// The inputs it takes for itself and what each does: its box on the
    /// help screen. `Input::Restart` in the list is what makes Backspace
    /// start it over.
    fn controls(&self) -> Option<Controls> {
        None
    }
    /// Once a frame, before the frame's fixed steps: take the actions it
    /// uses out of `actions`, and do whatever is only for the view. A key
    /// press arrives once a frame and a frame may hold no fixed step or
    /// several, so a press taken in `step` would be lost or doubled; a held
    /// key is read here and kept for the steps. `input` and `actions` are
    /// seat 0's; a guest's are in its `Seat` in `cx.guests`.
    fn frame(&mut self, _cx: &mut ActivityCtx, _input: &crate::player::MoveInput, _actions: &mut Actions, _dt: f32) {}
    /// One fixed step of `world::clock::STEP`, on the same clock as the player's
    /// body and the world's moving parts, and run while the activity pauses
    /// the world too. `input` is seat 0's, as in `frame`.
    fn step(&mut self, _cx: ActivityCtx, _input: &crate::player::MoveInput) {}
    /// The same fixed step once the seats' bodies and rides have moved,
    /// for an activity that goes by where they got to (a race). Not run
    /// while the world is paused.
    fn after_bodies(&mut self, _cx: ActivityCtx) {}
    /// The seats' rides are the activity's while it runs: it puts them in
    /// its cars. Out of one, `Game` gives each ride back to itself.
    fn holds_rides(&self) -> bool {
        false
    }
    /// The world stops while it runs, and actions it didn't take are dropped.
    fn pauses_world(&self) -> bool {
        false
    }
    /// The camera for a seat's view, when it takes the view over.
    fn camera(&self, _seat: usize, _player: &crate::player::Player) -> Option<crate::rig::Camera> {
        None
    }
    /// The activity moves the guests' bodies itself (`ActivityCtx::guests`),
    /// so `Game` leaves them alone: the arena, where each guest plays one
    /// of its fighters.
    fn drives_guests(&self) -> bool {
        false
    }
    /// A seat's field of view as a multiple of the normal one.
    fn zoom(&self, _seat: usize) -> f32 {
        1.0
    }
    /// A seat's HUD, `w` by `h` pixels of its own view; `fov` is the
    /// vertical field of view in radians, and `pops` how the seat's juice
    /// layer has its parts moving.
    fn hud(&self, _seat: usize, _hud: &mut lur_ui::hud::Hud, _pops: &crate::juice::Pops, _w: f32, _h: f32, _s: f32, _fov: f32) {}
    /// What happened to a seat since last asked, for its juice layer (juice/).
    fn moments(&mut self, _seat: usize) -> Vec<crate::juice::Moment> {
        Vec::new()
    }
    /// Add to how things feel now for a seat: its ride has filled in its part.
    fn feel(&self, _seat: usize, _feel: &mut crate::juice::Feel) {}
    /// Where the sea stands, a share of the way from high water down to
    /// low, if this takes the tide from the clock (a race's `tide`).
    fn tide(&self) -> Option<f32> {
        None
    }
    /// The sky and the hour, if this holds them instead of the clock and the
    /// weather's own drift (a cup's sky by the lap, race/sky.rs).
    fn sky_hold(&self) -> Option<SkyHold> {
        None
    }
    /// Places in the world to mark on a seat's HUD through walls: a dropped
    /// flag, a teammate carrying one. `Game` projects them, because it has
    /// the camera and the activity does not (`draw_marks`).
    fn marks(&self, _seat: usize, _player: &crate::player::Player) -> Vec<Mark> {
        Vec::new()
    }
    /// Lines to draw into the world in a seat's view this frame (tracers,
    /// gates, sight lines).
    fn overlay(&self, _seat: usize, _player: &crate::player::Player, _out: &mut lur_scene::overlay::Overlay) {}
    /// Models to draw in a seat's view this frame, as `(index, instance)`.
    /// `base` is where this activity's own models start in `models`
    /// (Game::add_ride_models appends them). The other seats' bodies are
    /// among them; the seat's own is not, since its view is from inside it.
    /// A gun in the player's hands is drawn this way too (`held_instances`)
    /// rather than on the HUD, so it takes the light of the room it is in.
    fn instances(&self, _seat: usize, _player: &crate::player::Player, _alpha: f32, _base: usize, _models: &[crate::models::Model], _out: &mut Vec<(usize, crate::models::Instance)>) {}
    /// What is held in a seat's camera frame, placed by its eye. `Game`
    /// moves it with the view when the juice layer moves that.
    fn held_instances(&self, _seat: usize, _player: &crate::player::Player, _alpha: f32, _base: usize, _models: &[crate::models::Model], _out: &mut Vec<(usize, crate::models::Instance)>) {}
    /// The same while parked behind screenshot mode: what stands in the world
    /// (bots, pickups, flags), without anything held in the camera's frame.
    fn parked_instances(&self, _seat: usize, _player: &crate::player::Player, _alpha: f32, _base: usize, _models: &[crate::models::Model], _out: &mut Vec<(usize, crate::models::Instance)>) {}
    /// A line for the corner of a seat's view, taken once (a weapon's name,
    /// a death).
    fn note(&mut self, _seat: usize) -> Option<String> {
        None
    }
    /// A screenshot of the view was just saved.
    fn shutter(&mut self) {}
    /// The activity has started over and wants the damage done to the world
    /// during the last go undone (a new match in an arena). Taken once.
    fn wants_world_clean(&mut self) -> bool {
        false
    }

    /// Leaving: put back what it changed. Guests leave with the mode.
    fn exit(&mut self, _player: &mut crate::player::Player) {}

    /// Something the app has to act on, each given once: a trophy won, the
    /// next event of a series asked for, or the series left (`Outcome`).
    /// Asked until it answers `None`.
    fn outcome(&mut self) -> Option<crate::cup::Outcome> {
        None
    }
}

/// The sky an activity holds (`Activity::sky_hold`): `t` of the way from
/// `from`'s weather to `to`'s, and the hour on the reference clock the
/// launch screen's TIME uses, unwrapped (past 24 is the next day), or None
/// to leave the hour where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyHold {
    pub from: crate::world::weather::Kind,
    pub to: crate::world::weather::Kind,
    pub t: f32,
    pub hour: Option<f32>,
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
pub fn draw_marks(hud: &mut lur_ui::hud::Hud, marks: &[Mark], view_proj: glam::Mat4, w: f32, h: f32, s: f32) {
    let inset = 24.0 * s;
    for m in marks {
        let Some((x, y, edge)) = screen_spot(m.at, view_proj, w, h, inset) else { continue };
        let y = clear_of_corners(x, y, edge, w, h);
        let r = (5.0 * s).floor();
        let a = if edge { 0.7 } else { 0.9 };
        // A diamond of three bars, which reads at a glance and is not a
        // crosshair.
        let ink = [m.ink[0], m.ink[1], m.ink[2], m.ink[3] * a];
        hud.rect(x - r, y - 1.0 * s, r * 2.0, 2.0 * s, ink);
        hud.rect(x - 1.0 * s, y - r, 2.0 * s, r * 2.0, ink);
        hud.rect(x - r * 0.5, y - r * 0.5, r, r, [ink[0], ink[1], ink[2], ink[3] * 0.6]);
        let tw = lur_ui::hud::Hud::text_width(&m.label, s);
        // A label wider than the view starts at its left edge (the ceiling
        // must not pass the floor, or clamp panics).
        let lx = (x - tw * 0.5).clamp(2.0, (w - tw - 2.0).max(2.0));
        hud.label(lx + s, y + r + 2.0 * s + s, s, [0.0, 0.0, 0.0, 0.5 * a], &m.label);
        hud.label(lx, y + r + 2.0 * s, s, ink, &m.label);
    }
}

/// How high off the bottom a mark pinned to the edge stays where it would
/// sit in a bottom corner: clear of the health and ammunition readouts there.
const CORNER_CLEAR: f32 = 0.2;
const CORNER_W: f32 = 0.3;

/// A mark's height on the screen, lifted out of the bottom corners if it was
/// pinned to the edge there. One on the screen where it really is stays put:
/// that is where the thing is.
fn clear_of_corners(x: f32, y: f32, edge: bool, w: f32, h: f32) -> f32 {
    let corner = x < w * CORNER_W || x > w * (1.0 - CORNER_W);
    if edge && corner {
        y.min(h * (1.0 - CORNER_CLEAR))
    } else {
        y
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

    /// A mark pinned to the bottom edge in a corner is lifted clear of the
    /// readouts there; one in the middle, or on screen where it is, is not.
    #[test]
    fn pinned_marks_keep_out_of_the_bottom_corners() {
        let (w, h) = (1600.0, 900.0);
        assert_eq!(clear_of_corners(1550.0, 876.0, true, w, h), h * (1.0 - CORNER_CLEAR));
        assert_eq!(clear_of_corners(40.0, 876.0, true, w, h), h * (1.0 - CORNER_CLEAR));
        assert_eq!(clear_of_corners(800.0, 876.0, true, w, h), 876.0);
        assert_eq!(clear_of_corners(1550.0, 876.0, false, w, h), 876.0);
        assert_eq!(clear_of_corners(1550.0, 300.0, true, w, h), 300.0);
    }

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
