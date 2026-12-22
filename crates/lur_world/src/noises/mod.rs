//! The sounds the game posts, as plain data: what happened, where and how
//! loud. Nothing here makes a sound. The code that plays them is in sound/,
//! which takes the posted ones once a frame (`take_noises`).

pub mod cry;

pub use cry::Cry;

use crate::library::{FireDef, FireKind, SplashLook};
use glam::Vec3;
use serde::Deserialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// What the ground under the listener is, for what a raindrop sounds like
/// landing on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Ground {
    /// Earth, sand, snow, mud: a dull pat.
    #[default]
    Soft,
    Grass,
    /// Leaves overhead or underfoot.
    Leaves,
    /// Rock, paving, a roof: bright and short.
    Stone,
    /// Standing in it: drops plink.
    Water,
}

impl Ground {
    pub fn name(self) -> &'static str {
        match self {
            Ground::Soft => "soft",
            Ground::Grass => "grass",
            Ground::Leaves => "leaves",
            Ground::Stone => "stone",
            Ground::Water => "water",
        }
    }
}

/// What a gun sounds like, worked out from what its fire mode does
/// (`Report::of`), so a new weapon in the library sounds like something the
/// day it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Report {
    /// A light hitscan gun: the sidearm.
    Pistol,
    /// Hitscan at a cadence too fast to hear one round from the next.
    Minigun,
    /// One heavy hitscan round.
    Sniper,
    /// A close swing with a burst on the end of it: the digger.
    Swing,
    /// A rocket leaving the tube.
    Rocket,
    /// A lob: a grenade or a cluster leaving a short barrel.
    Lob,
    /// A handful of pellets: the scrap gun, the minigun's flak.
    Scatter,
    /// A spinning disc that comes off walls.
    Disc,
    /// A glob of sludge.
    Goo,
    /// A heavy slug: the bore's thrown spoil.
    Slug,
    /// A bolt off a compressed-air tube that stays where it lands
    /// (`lodge_s`): the harpoon gun. A hiss and a thump, the bolt's ring.
    Twang,
    /// A bolt called back out of the wall (`recall`): a whirr.
    Reel,
    /// Held beams: a pulse of light, and the bore's cutting head.
    Pulse,
    Bore,
    /// A held stream of burning fuel: a roar, not a tone.
    Flame,
}

impl Report {
    pub fn of(f: &FireDef) -> Report {
        let goo = f.goo_r > 0.0 || f.splash.as_ref().is_some_and(|s| s.look == SplashLook::Goo);
        let splash = f.splash.as_ref().map_or(0.0, |s| s.radius);
        if f.recall.is_some() {
            return Report::Reel;
        }
        match f.kind {
            FireKind::Shell if f.lodge_s > 0.0 => Report::Twang,
            FireKind::Beam if f.bore_r > 0.0 => Report::Bore,
            FireKind::Beam if f.billow > 0.0 => Report::Flame,
            FireKind::Beam => Report::Pulse,
            FireKind::Hitscan if f.range < 6.0 => Report::Swing,
            FireKind::Hitscan if f.rpm >= 1000.0 => Report::Minigun,
            // Buckshot before the heavy round: nine pellets add up to a
            // rifle's worth and must not sound like one.
            FireKind::Hitscan if f.pellets > 1 => Report::Scatter,
            FireKind::Hitscan if f.damage * f.pellets.max(1) as f32 >= 40.0 => Report::Sniper,
            FireKind::Hitscan => Report::Pistol,
            FireKind::Shell if goo => Report::Goo,
            // A bolt fast enough to need no lob cracks like the rifle it
            // stands in for.
            FireKind::Shell if f.speed >= 150.0 && splash <= 0.0 => Report::Sniper,
            FireKind::Shell if splash >= 4.0 => Report::Rocket,
            FireKind::Shell if f.bounces >= 2 => Report::Disc,
            FireKind::Shell if f.pellets > 1 => Report::Scatter,
            FireKind::Shell if f.gravity >= 8.0 => Report::Lob,
            FireKind::Shell => Report::Slug,
        }
    }
}

/// A pickup, by what was in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Health,
    Armour,
    Ammo,
    Weapon,
    /// A power-up: the damage amp or haste.
    Power,
}

/// The juice layer's own sounds (juice/), by the names its recipes
/// (`library/juice/`) give them.
#[derive(serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Chime {
    /// A short click with a note in it: something charged a step.
    Tick,
    /// Air let go: a boost fired.
    Boost,
    /// A crack of air: a slipstream catching.
    Snap,
    /// Two notes up, and two down.
    Up,
    Down,
    /// Four notes up: something worth stopping for.
    Best,
    /// An engine missing.
    Sputter,
    /// A hard, low warning note.
    Warn,
    /// A struck glass ring.
    Ring,
    /// Something soft and heavy struck.
    Thud,
    /// A round turned by a plate, and one that went in clean.
    Plink,
    Snick,
    /// A heartbeat: two low beats.
    Heart,
    /// A match won, and one lost.
    Fanfare,
    Fall,
    /// A long low drop.
    Deep,
}

/// Where a kart's boost came from, for its sound (`Kind::Kick`): one family
/// of whooshes, each with a top of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kick {
    /// A drift let go.
    Drift,
    /// A boost pad.
    Pad,
    /// The BOOST item.
    Item,
    /// A clean landing.
    Landing,
    /// A rocket start.
    Rocket,
    /// BOUNTY ON THE LEADER paid out.
    Bounty,
}

impl Kick {
    pub const ALL: [Kick; 6] = [Kick::Drift, Kick::Pad, Kick::Item, Kick::Landing, Kick::Rocket, Kick::Bounty];
}

/// Something that happened, for the effects bus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Shot(Report),
    /// A kart's tyres squealing through a drift: held while posted
    /// (`Noise::key` says whose), its pitch a step up each tier.
    Squeal,
    /// The slipstream's wind on the player, held while posted: the open
    /// rush (false) and the narrow whistle it tightens into (true), mixed
    /// by how far it has charged.
    Wind(bool),
    /// A boost beginning, by where it came from.
    Kick(Kick),
    /// A beam being held; posted every step it is held, and the voice runs
    /// until the posts stop (`Noise::key` says whose).
    Beam(Report),
    /// A round striking the world, by what it struck.
    Impact(Ground),
    /// A rocket in flight: held like a beam for as long as it flies, posted
    /// from where it is each frame (`Noise::key` says which).
    Rush,
    /// Another car's engine (a race's rivals): held while posted, from where
    /// it is, pitched by its revs.
    Engine,
    /// A round passing close by: its line from the muzzle to where it
    /// stopped (`Noise::at` is the far end). `place` finds where it came
    /// nearest the ear. `crack` is a supersonic round, which snaps as well.
    Whizz {
        from: Vec3,
        crack: bool,
    },
    /// A round whining off something hard.
    Ricochet,
    /// A shell coming off a wall.
    Bounce,
    /// A burst, by its radius in metres.
    Burst(f32),
    /// A burst of sludge.
    Splat(f32),
    /// Thunder after a strike, by how far off it came down, metres. Posted
    /// from the strike; distance delays it and takes its top off.
    Thunder(f32),
    Sparks,
    /// The player's round landed: on the body, or in the head.
    Hit {
        head: bool,
    },
    /// The player killed someone.
    Kill,
    /// The player was hurt, by how much of their health (0 to 1).
    Hurt(f32),
    /// The player died.
    Death,
    /// A bot hit, and a bot down.
    Clank,
    /// Two karts slamming together, or a kart into an animal.
    Slam,
    Shutdown,
    Pickup(Pick),
    /// A bot picked something up, off to one side.
    Grab,
    /// A pad that was taken has come back, by what is on it.
    PadBack(Pick),
    /// The player's power-up has three seconds left, and has run out.
    PowerLow,
    PowerOut,
    /// The weapon changed, a reload began, a reload ended.
    Switch,
    ReloadOut,
    ReloadIn,
    Step(Ground),
    Jump,
    /// Landing, by how fast the fall was, m/s.
    Land(f32),
    /// Running into a tree trunk, by the speed into it, m/s.
    Thunk(f32),
    /// A town's (lur_play folk/): its church bell, struck once; a hammer on
    /// an anvil; and a few words from people talking, one of six.
    Bell,
    Anvil,
    Murmur(u32),
    /// A jump pad's launch and a teleporter's crossing.
    Pad,
    Teleport,
    /// The player coming back in a match.
    Respawn,
    /// A fighter's spawn coming: the rising hum under the ring on the floor
    /// (shooter/spawn.rs), posted from the spawn point, and the chord it
    /// resolves into as the fighter appears there.
    SpawnRise,
    SpawnArrive,
    /// A kart's wheels coming down after a flight, by how hard its springs
    /// were struck, m/s.
    Touchdown(f32),
    /// A spent casing striking the floor, by how fast, m/s.
    Clink(f32),
    /// A flag taken, lost, returned or brought home: ours (true) or theirs.
    FlagTaken(bool),
    FlagDropped,
    FlagReturned,
    FlagCaptured(bool),
    /// Digging and placing by hand.
    Dig(Ground),
    Place,
    /// A race's countdown: a beep for each second, and a higher, longer one
    /// for GO (true).
    Beep(bool),
    /// Across the line with a lap done: a chime, rising further when the
    /// lap ahead is the last (true).
    Lap(bool),
    /// Home: the race finished.
    Finish,
    /// A horde setting off somewhere out there: many voices at once. The
    /// player needs it to know which way one is coming from, so it is not a
    /// `Chime`.
    Horde,
    Chime(Chime),
    /// An animal's call (sound/call.rs), on the wildlife bus: what kind, the
    /// caller's size (1 as the kind is made), the seed that makes it this
    /// call, and the species (an index into `Entities::species`, or
    /// `u16::MAX` for none) for the debug list. Posting the same key and
    /// seed again moves the call rather than starting another.
    Call {
        cry: Cry,
        size: f32,
        seed: u32,
        who: u16,
    },
}

/// A sound posted by the game. `at` is where it happened, or None for a
/// sound at the ear (the HUD's tick when a round lands). `gain` is how loud
/// it is at a couple of metres, 1 being a sidearm round; `key` tells one
/// held beam from another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Noise {
    pub kind: Kind,
    pub at: Option<Vec3>,
    pub gain: f32,
    pub key: u32,
    /// Pitch against the recipe's, 1 as made: a moving source's Doppler
    /// shift.
    pub pitch: f32,
}

impl Noise {
    pub fn at(kind: Kind, at: Vec3, gain: f32) -> Noise {
        Noise {
            kind,
            at: Some(at),
            gain,
            key: 0,
            pitch: 1.0,
        }
    }

    pub fn ear(kind: Kind, gain: f32) -> Noise {
        Noise {
            kind,
            at: None,
            gain,
            key: 0,
            pitch: 1.0,
        }
    }

    /// A round fired from `at` by fire mode `f`.
    pub fn fire(at: Vec3, f: &FireDef) -> Noise {
        let r = Report::of(f);
        Noise::at(Kind::Shot(r), at, loudness(r))
    }

    /// A beam held at `at` by fighter `by`.
    pub fn beam(at: Vec3, f: &FireDef, by: usize) -> Noise {
        let r = Report::of(f);
        // The bore drones for as long as it is held, so it sits well under
        // a shot that is over in a moment: 5 dB under the arc gun.
        let gain = if r == Report::Bore { 0.45 } else { 0.8 };
        Noise {
            kind: Kind::Beam(r),
            at: Some(at),
            gain,
            key: by as u32 + 1,
            pitch: 1.0,
        }
    }

    /// A hitscan round from `from` to `to`, for the whizz if it passes
    /// close to whoever is listening. Only a heavy round (the sniper's) is
    /// taken to be faster than sound.
    pub fn past(from: Vec3, to: Vec3, f: &FireDef) -> Noise {
        if f.kind != FireKind::Hitscan {
            return Noise::ear(Kind::Whizz { from, crack: false }, 0.0);
        }
        let crack = Report::of(f) == Report::Sniper;
        Noise::at(Kind::Whizz { from, crack }, to, if crack { 1.2 } else { 0.8 })
    }

    /// A car's engine at `at`, `rpm` 0 (idle) to 1; `key` tells the cars
    /// apart.
    pub fn engine(at: Vec3, rpm: f32, key: u32) -> Noise {
        Noise {
            kind: Kind::Engine,
            at: Some(at),
            gain: 0.7,
            key: 2000 + key,
            pitch: 0.6 + 0.9 * rpm.clamp(0.0, 1.0),
        }
    }

    /// An animal's call from `at`. `key` is the caller (nonzero), so a call
    /// posted again as it moves follows it; `boost` raises a marquee call,
    /// dB.
    pub fn call(at: Vec3, cry: Cry, size: f32, seed: u32, who: u16, key: u32, boost: f32) -> Noise {
        Noise {
            kind: Kind::Call { cry, size, seed, who },
            at: Some(at),
            gain: cry::gain_of(cry.spl(), boost),
            key,
            pitch: 1.0,
        }
    }

    /// A rocket at `at` flying at `vel`, heard from `ear`; `key` tells it
    /// from the other rockets in the air.
    pub fn rush(at: Vec3, vel: Vec3, ear: Vec3, key: u32) -> Noise {
        // Coming on, higher; going away, lower: c / (c + speed away).
        let away = vel.dot((at - ear).normalize_or_zero());
        let pitch = (343.0 / (343.0 + away)).clamp(0.6, 1.6);
        Noise {
            kind: Kind::Rush,
            at: Some(at),
            gain: 1.0,
            key: 1000 + key,
            pitch,
        }
    }
}

/// How loud a kind is posted by the game, for measuring one alone.
#[cfg(any(test, feature = "testing"))]
pub fn loudness_of(k: Kind) -> f32 {
    match k {
        Kind::Shot(r) => loudness(r),
        Kind::Burst(r) => 2.0 * (r / 3.0).clamp(0.4, 2.0).sqrt(),
        Kind::Slam => 1.7,
        _ => 1.0,
    }
}

/// How loud each gun is, relative to the sidearm.
fn loudness(r: Report) -> f32 {
    match r {
        Report::Pistol => 1.0,
        Report::Minigun => 0.8,
        Report::Sniper => 1.8,
        Report::Swing => 0.7,
        Report::Rocket => 1.4,
        Report::Lob => 0.8,
        Report::Scatter => 1.4,
        Report::Disc => 0.9,
        Report::Goo => 0.8,
        Report::Slug => 1.2,
        // Air, not powder: a rifle's reach is what it gave up.
        Report::Twang => 1.0,
        Report::Reel => 0.7,
        Report::Pulse | Report::Bore | Report::Flame => 0.8,
    }
}

/// Sounds posted and not yet taken (`emit`, `take_noises`). Nobody listens
/// in a headless match or a tournament, so posting is a no-op until a
/// `Sound` exists; and a game that never takes them keeps only the latest.
static NOISES: Mutex<Vec<Noise>> = Mutex::new(Vec::new());
static LISTENING: AtomicBool = AtomicBool::new(false);
const NOISES_KEPT: usize = 256;

/// Post a sound: anything in the game may, from anywhere, and it costs a
/// lock and a push. It is placed against the listener and played the next
/// time the window hands sound over.
pub fn emit(n: Noise) {
    if !LISTENING.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(mut q) = NOISES.lock() {
        if q.len() >= NOISES_KEPT {
            q.remove(0);
        }
        q.push(n);
    }
}

/// Start taking posted sounds without a device (`--sound-bake`).
pub fn listen() {
    LISTENING.store(true, Ordering::Relaxed);
}

/// Take every sound posted since the last call.
pub fn take_noises() -> Vec<Noise> {
    NOISES.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
}
