//! How things are for the player now. The ride fills in what it knows, then
//! the game mode does, and the juice layer follows it (juice/).

use glam::Vec3;

/// How things are now, for the effects that follow a quantity rather than
/// mark an event. The ride fills in the first part each step and the
/// activity the rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feel {
    pub on_foot: bool,
    /// Metres a second.
    pub speed: f32,
    /// The boost's glow, 0 to 1.
    pub boost: f32,
    /// How close a flyer is to something at speed, 0 to 1. It falls as they
    /// slow down as well as when they leave it, so it is for easing only: an
    /// effect set off by its fall goes off at the end of every sprint.
    pub close: f32,
    /// What the ride's knocks have left shaking.
    pub shake: f32,
    /// How far a slipstream has charged, 0 to 1.
    pub draft: f32,
    /// A kart's drift: 0 not drifting, a quarter on starting one and a
    /// quarter more each tier, 1 at the third; and which way it turns, 1
    /// right and -1 left.
    pub drift: f32,
    pub drift_dir: f32,
    /// What is coming for the player: where it is, and how near, 0 to 1.
    pub threat: Option<(Vec3, f32)>,
    /// How near death the player is: 0 until they are badly hurt, then up
    /// to 1.
    pub hurt: f32,
    /// How hard pressed they are, 0 to 1, how many have hold of them, and
    /// whether they are somewhere nothing can come.
    pub danger: f32,
    pub held: u32,
    pub safe: bool,
}
