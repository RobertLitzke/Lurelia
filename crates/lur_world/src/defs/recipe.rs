//! A recipe: everything one effect does, as a library entry under
//! `library/juice/`. Every part is optional, and each belongs to one of the
//! kinds of effect the player can turn down (`Channel`). Code picks the
//! recipe and says how strongly to play it, in what colour and where.

use serde::Deserialize;

fn attack() -> f32 {
    0.04
}

/// Where an announcement goes.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lane {
    /// High on the screen: what the whole game is doing (GO, a lap).
    Banner,
    /// Under it: what just happened to the player.
    #[default]
    Callout,
}

/// A part of the activity's own HUD that an effect can move.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    Count,
    Place,
    Drift,
    /// The shooter's hit marker, which is hit feedback and not words.
    Cross,
}
pub const SLOTS: usize = 4;

/// How an announcement is set. The words come from the director.
#[derive(Deserialize, Debug, Clone)]
pub struct SayDef {
    #[serde(default)]
    pub lane: Lane,
    /// Its size, in the HUD's text units.
    #[serde(default = "SayDef::size")]
    pub size: f32,
    #[serde(default = "SayDef::hold")]
    pub hold_s: f32,
    /// The higher takes the lane from the lower.
    #[serde(default)]
    pub priority: u8,
    /// Dropped if it hasn't been shown within this many seconds.
    #[serde(default = "SayDef::expire")]
    pub expire_s: f32,
    /// How its letters look and move: a style in `library/lettering/`.
    #[serde(default)]
    pub style: String,
    /// Empties the callout lane as it goes up.
    #[serde(default)]
    pub clears: bool,
}

impl SayDef {
    fn size() -> f32 {
        1.6
    }
    fn hold() -> f32 {
        1.4
    }
    fn expire() -> f32 {
        2.5
    }
}

impl Default for SayDef {
    fn default() -> Self {
        SayDef { lane: Lane::Callout, size: Self::size(), hold_s: Self::hold(), priority: 0, expire_s: Self::expire(), style: String::new(), clears: false }
    }
}

/// Moves a part of the activity's HUD: it starts `scale` larger and `slide`
/// units away, and settles.
#[derive(Deserialize, Debug, Clone)]
pub struct PopDef {
    pub slot: Slot,
    #[serde(default)]
    pub scale: f32,
    #[serde(default)]
    pub slide: f32,
    pub secs: f32,
}

/// A colour at the edges of the screen. With `toward`, it gathers on the
/// side the effect came from.
#[derive(Deserialize, Debug, Clone)]
pub struct TintDef {
    pub alpha: f32,
    pub secs: f32,
    #[serde(default = "attack")]
    pub attack: f32,
    #[serde(default)]
    pub toward: bool,
    /// It runs round from the left edge, over the top, to the right.
    #[serde(default)]
    pub sweep: bool,
}

/// The camera: the field of view widened by a share (negative narrows it),
/// the view rolled, a shake, and the eye dropped `dip` metres and brought
/// back (a kart's landing). A build from before `dip` ignores it.
#[derive(Deserialize, Debug, Clone)]
pub struct ViewDef {
    #[serde(default)]
    pub fov: f32,
    #[serde(default)]
    pub roll_deg: f32,
    #[serde(default)]
    pub shake: f32,
    #[serde(default)]
    pub dip: f32,
    pub secs: f32,
    #[serde(default = "attack")]
    pub attack: f32,
}

/// The post effects: radial blur, streaks and colour fringes at the rim.
#[derive(Deserialize, Debug, Clone)]
pub struct RushDef {
    #[serde(default)]
    pub blur: f32,
    #[serde(default)]
    pub streaks: f32,
    #[serde(default)]
    pub fringe: f32,
    pub secs: f32,
    #[serde(default = "attack")]
    pub attack: f32,
}

/// A ring opening out from where it happened, `size` HUD units across.
#[derive(Deserialize, Debug, Clone)]
pub struct MarkDef {
    pub size: f32,
    pub secs: f32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ConfettiDef {
    pub count: u32,
    pub secs: f32,
}

/// Everything heard turned down by `depth`, 0 to 1.
#[derive(Deserialize, Debug, Clone)]
pub struct HushDef {
    pub depth: f32,
    pub secs: f32,
    #[serde(default = "attack")]
    pub attack: f32,
}

/// The world slowed to `scale` of its speed for `secs` of real time. Only
/// for a game that is already decided: it changes how hard a game is.
/// `race`: also in a race, and whether or not slow motion was asked for (a
/// photo finish, which slows every kart alike for a moment).
#[derive(Deserialize, Debug, Clone)]
pub struct SlowDef {
    pub scale: f32,
    pub secs: f32,
    #[serde(default)]
    pub race: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SoundDef {
    pub chime: crate::noises::Chime,
    #[serde(default = "crate::defaults::one")]
    pub gain: f32,
    #[serde(default = "crate::defaults::one")]
    pub pitch: f32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RecipeDef {
    pub name: String,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    #[serde(default)]
    #[allow(dead_code)] // for an author reading the library
    pub notes: String,
    /// Its colour, 0 to 255, for its tint, its ring and the HUD part it
    /// moves; the colour the director gives (a rival's) is used instead
    /// where there is one. Its words have their style's, or the director's.
    #[serde(default = "RecipeDef::white")]
    pub color: [u8; 3],
    pub say: Option<SayDef>,
    pub pop: Option<PopDef>,
    pub tint: Option<TintDef>,
    pub view: Option<ViewDef>,
    pub rush: Option<RushDef>,
    pub mark: Option<MarkDef>,
    pub confetti: Option<ConfettiDef>,
    pub hush: Option<HushDef>,
    pub slow: Option<SlowDef>,
    pub sound: Option<SoundDef>,
    /// The controller's rumble, 0 to 1.
    #[serde(default)]
    pub rumble: f32,
}

impl RecipeDef {
    fn white() -> [u8; 3] {
        [255, 255, 255]
    }

    /// How long its longest timed part lasts, leaving out the words, the
    /// tint and the slowing, which keep their own time.
    pub fn secs(&self) -> f32 {
        let s = [
            self.pop.as_ref().map(|x| x.secs),
            self.view.as_ref().map(|x| x.secs),
            self.rush.as_ref().map(|x| x.secs),
            self.mark.as_ref().map(|x| x.secs),
            self.confetti.as_ref().map(|x| x.secs),
            self.hush.as_ref().map(|x| x.secs),
        ];
        s.into_iter().flatten().fold(0.0, f32::max)
    }
}
