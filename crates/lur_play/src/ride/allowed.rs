//! The ways of playing a world by name, and which of them a world allows.
//! Here because riding asks; the modes themselves are in modes.rs.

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
    /// Guns in hand: the shooter's rules (shooter/, combat/).
    Shooter,
    /// Laps of a circuit against bots (race/), where world.json has a `race`.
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
