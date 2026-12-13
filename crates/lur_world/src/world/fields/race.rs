//! Racing: a circuit's centreline with its ribbons, zones and furniture, and
//! the `race` block of world.json.

use super::*;

/// A racing circuit's centreline, a point a metre or so apart, closed, in
/// the direction a race runs; and how wide the road is. A circuit stamped
/// from a world's `track.json` (`chronicle/race_track.rs`) also carries the
/// width at each point and its race furniture; one laid by the `circuit`
/// event has none of those.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Circuit {
    pub name: String,
    pub points: Vec<glam::Vec2>,
    /// The road's height at each point, metres.
    pub heights: Vec<f32>,
    /// The widest the road gets.
    pub width: f32,
    /// The road's width at each point (empty: `width` all round).
    pub widths: Vec<f32>,
    /// Rows of pickups the track places (empty: the race places its own).
    pub items: Vec<ItemRow>,
    /// Boost pads on the road.
    pub pads: Vec<Pad>,
    /// Lap distances a lap must pass, in order (empty: none).
    pub checkpoints: Vec<f32>,
    /// The jumps: (from, to) round the lap, from the foot of each ramp to
    /// past where a kart at full speed comes down. A driver takes these
    /// flat out, where any other crest it would ease over.
    pub jumps: Vec<(f32, f32)>,
    /// The gantry over the line, if it has one: how far its beam stands
    /// clear above the road, metres. The race hangs its countdown lights on
    /// the beam.
    pub gate: Option<f32>,
    /// Stretches where the race changes how a kart drives (wind, gravity,
    /// a flood that rises lap by lap): track.json `zones`.
    pub zones: Vec<Zone>,
    /// Props a kart smashes through: track.json `smash`.
    pub smash: Vec<Smash>,
    /// The wall's height beside the road at each point (empty: none
    /// anywhere): a kart behind one is out of bounds.
    pub walls: Vec<f32>,
    /// Road that leaves the ground and goes round in three dimensions (a
    /// loop, a corkscrew): track.json `ribbons`.
    pub ribbons: Vec<Ribbon>,
}

/// A ribbon of road a kart rides held to it (vehicle `Rail`): from the
/// line at lap distance `from`, round a curve with its own roll, back onto
/// the line at `to`. `pts` is the middle of its surface a little apart, and
/// `ups` its up there (square to the way along); `half` is half its width.
#[derive(Deserialize, Clone, Debug, Default, serde::Serialize)]
pub struct Ribbon {
    pub from: f32,
    pub to: f32,
    pub half: f32,
    /// How far apart its points are along it, metres (0: work it out).
    #[serde(default)]
    pub step: f32,
    /// `[x, y, z, up x, up y, up z]` along it.
    pub pts: Vec<[f32; 6]>,
}

impl Ribbon {
    /// How far apart its points are, metres.
    pub fn step(&self) -> f32 {
        let n = self.pts.len();
        if self.step > 0.0 {
            return self.step;
        }
        if n < 2 {
            return 1.0;
        }
        let len: f32 = self.pts.windows(2).map(|w| glam::Vec3::new(w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]).length()).sum();
        len / (n - 1) as f32
    }

    /// Its length, metres.
    pub fn length(&self) -> f32 {
        self.step() * (self.pts.len().max(1) - 1) as f32
    }

    /// The surface's middle, the way along, and up, `u` metres along it.
    pub fn frame(&self, u: f32) -> (glam::Vec3, glam::Vec3, glam::Vec3) {
        let n = self.pts.len();
        let p = |k: usize| glam::Vec3::new(self.pts[k][0], self.pts[k][1], self.pts[k][2]);
        let up = |k: usize| glam::Vec3::new(self.pts[k][3], self.pts[k][4], self.pts[k][5]);
        if n < 2 {
            return (if n == 1 { p(0) } else { glam::Vec3::ZERO }, glam::Vec3::NEG_Z, glam::Vec3::Y);
        }
        let f = (u / self.step()).clamp(0.0, (n - 1) as f32);
        let i = (f as usize).min(n - 2);
        let t = f - i as f32;
        let at = p(i).lerp(p(i + 1), t);
        let a = if i > 0 { p(i + 1) - p(i - 1) } else { p(1) - p(0) };
        let b = if i + 2 < n { p(i + 2) - p(i) } else { p(n - 1) - p(n - 2) };
        let along = a.normalize_or(glam::Vec3::NEG_Z).lerp(b.normalize_or(glam::Vec3::NEG_Z), t).normalize_or(glam::Vec3::NEG_Z);
        let u0 = up(i).lerp(up(i + 1), t);
        // Square to the way along, whatever the rounding.
        let upv = (u0 - along * u0.dot(along)).normalize_or(glam::Vec3::Y);
        (at, along, upv)
    }
}

/// A stretch of road, `from` to `to` round the lap (it may wrap past the
/// line), where the race changes something (tools/course/FORMAT.md):
/// `wind` pushes karts toward `bearing` (degrees clockwise from north) at
/// `value` m/s², in gusts of `gust` seconds if given; `gravity` is `value`
/// times the kart's own; `flood` has water `laps[k]` metres deep over the
/// road on lap k + 1 (the box `area` it fills, in voxels); `wave` breaks
/// over the stretch every `every` seconds, shoving karts toward `bearing`
/// at `value` m/s²; `tide` holds the sea `laps[k]` of the way from high
/// water down to low on lap k + 1; `event` is a trackside burst (below).
/// `kind` is one of `ZoneKind`'s names, and a track file with any other
/// string fails to load (`race_track::load`).
#[derive(Deserialize, Clone, Debug, Default, serde::Serialize)]
pub struct Zone {
    pub from: f32,
    pub to: f32,
    pub kind: ZoneKind,
    #[serde(default)]
    pub value: f32,
    #[serde(default)]
    pub bearing: f32,
    #[serde(default)]
    pub gust: f32,
    #[serde(default)]
    pub laps: Vec<f32>,
    /// For a flood: the voxel boxes `[x0, y0, z0, x1, y1, z1]` (y the
    /// floor; the water stands from there up to the lap's depth over the
    /// road at `level`), and the road's height there.
    #[serde(default)]
    pub area: Vec<[i32; 6]>,
    #[serde(default)]
    pub level: f32,
    /// For a flood, the water it is made of (default `river_water`).
    #[serde(default)]
    pub mat: String,
    /// For a `herd`: the creature, `value` of them put down along the
    /// stretch as the race comes up to it each lap, `laps[k]` metres either
    /// side of the centreline on lap k + 1 (0: across the road itself; a
    /// negative value puts none down that lap).
    #[serde(default)]
    pub species: String,
    /// For a `thermal`: where it rises, `[x, z, radius, base]`, metres
    /// (`base` the height its dust starts from); `value` is its lift, m/s².
    #[serde(default)]
    pub at: Vec<f32>,
    /// For an `event` (a trackside burst at `from`): the effects it throws
    /// (`library/fx` names joined by `+`), metres off the centreline (`side`,
    /// right positive) and over the road (`level`), how close a kart sets it
    /// off (`reach`), and seconds it rests after (`rest`), or with `every`
    /// it goes off on a clock whether anyone is near or not. `value` is how
    /// much of each effect, `gust` the disc it starts in, metres.
    #[serde(default)]
    pub fx: String,
    #[serde(default)]
    pub side: f32,
    #[serde(default)]
    pub reach: f32,
    #[serde(default)]
    pub rest: f32,
    #[serde(default)]
    pub every: f32,
}

/// What a `Zone` does, read once from the track file's `kind` string. The
/// file keeps the string, so a build from before this enum reads the same
/// files; a string that names none of these fails the load, where it used to
/// make a zone that did nothing and said nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ZoneKind {
    /// The default only so that `Zone` can have one: a wind of no strength
    /// changes nothing.
    #[default]
    Wind,
    Gravity,
    Flood,
    Wave,
    Tide,
    Event,
    Herd,
    Glide,
    Thermal,
    /// A landing hill (track_file.py writes one for each `landing`): the
    /// race does nothing with it, and the track's stamping leaves its steep
    /// road out of the grade warning.
    Landing,
}

impl ZoneKind {
    pub const ALL: [ZoneKind; 10] = [
        ZoneKind::Wind,
        ZoneKind::Gravity,
        ZoneKind::Flood,
        ZoneKind::Wave,
        ZoneKind::Tide,
        ZoneKind::Event,
        ZoneKind::Herd,
        ZoneKind::Glide,
        ZoneKind::Thermal,
        ZoneKind::Landing,
    ];

    /// The string a track file names it by.
    pub fn name(self) -> &'static str {
        match self {
            ZoneKind::Wind => "wind",
            ZoneKind::Gravity => "gravity",
            ZoneKind::Flood => "flood",
            ZoneKind::Wave => "wave",
            ZoneKind::Tide => "tide",
            ZoneKind::Event => "event",
            ZoneKind::Herd => "herd",
            ZoneKind::Glide => "glide",
            ZoneKind::Thermal => "thermal",
            ZoneKind::Landing => "landing",
        }
    }

    /// The kind a track file's string names, if it names one.
    pub fn parse(s: &str) -> Option<ZoneKind> {
        ZoneKind::ALL.into_iter().find(|k| k.name() == s)
    }
}

impl std::fmt::Display for ZoneKind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl serde::Serialize for ZoneKind {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for ZoneKind {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<ZoneKind, D::Error> {
        let s = String::deserialize(d)?;
        ZoneKind::parse(&s).ok_or_else(|| {
            let known: Vec<&str> = ZoneKind::ALL.iter().map(|k| k.name()).collect();
            serde::de::Error::custom(format!("unknown zone kind \"{s}\" (the kinds are {})", known.join(", ")))
        })
    }
}

impl Zone {
    /// Whether lap distance `s` is on it.
    pub fn on(&self, s: f32) -> bool {
        if self.from <= self.to {
            s >= self.from && s < self.to
        } else {
            s >= self.from || s < self.to
        }
    }
}

/// A prop beside or on the road that a kart smashes (track.json `smash`):
/// voxel boxes `[x0, y0, z0, x1, y1, z1]` (world voxels, ends exclusive) of
/// a passable copy of `mat`, gone once a kart drives into them, which costs
/// it `slow` of its speed (0.85 keeps 85%).
#[derive(Deserialize, Clone, Debug, serde::Serialize)]
pub struct Smash {
    pub boxes: Vec<[i32; 6]>,
    pub mat: String,
    #[serde(default = "smash_slow")]
    pub slow: f32,
}

fn smash_slow() -> f32 {
    0.88
}

/// A row of pickups across the road `s` metres round: `across` of them, of
/// `kinds` in order from the left (empty: the race's own cycle).
#[derive(Deserialize, Clone, Debug, serde::Serialize)]
pub struct ItemRow {
    pub s: f32,
    #[serde(default = "four")]
    pub across: u32,
    #[serde(default)]
    pub kinds: Vec<String>,
}

fn four() -> u32 {
    4
}

/// A boost pad `s` metres round, `len` long, its middle `side` of the way
/// from the centreline to the edge (-1 left, 1 right).
#[derive(Deserialize, Clone, Debug, serde::Serialize)]
pub struct Pad {
    pub s: f32,
    #[serde(default)]
    pub side: f32,
    #[serde(default = "pad_len")]
    pub len: f32,
}

fn pad_len() -> f32 {
    6.0
}

/// A race in this world (world.json `race`): laps of a circuit against
/// bots, everyone in the same vehicle.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RaceDef {
    /// The circuit's name: the `circuit` event's, or the track's.
    pub circuit: String,
    /// A track file in the world folder (`track.json`, written by
    /// `tools/course/track_file.py`), stamped after the chronicle.
    #[serde(default)]
    pub track: Option<String>,
    #[serde(default = "three")]
    pub laps: u32,
    /// Bots racing the player, 1 to 3.
    #[serde(default = "three")]
    pub rivals: u32,
    /// The library vehicle everyone drives.
    pub vehicle: String,
    /// The numbers the items and weapons go by (race/arms.rs `ItemRules`);
    /// the game's own (`library/games/race.json`) replace the map's.
    #[serde(default)]
    pub items: Option<crate::defs::kart::ItemRules>,
}

fn three() -> u32 {
    3
}
