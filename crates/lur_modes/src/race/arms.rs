//! Weapons and items in a race.
//!
//! The weapons are the shooter's, flown by the shooter's own code: the race
//! owns a `Combat`, hands it a `Hitbox` per kart each step, fires into it,
//! and turns the `Hit`s it gives back into what happens to a kart (`Harm`):
//! a hit of 20 or more spins the kart, a lighter one slows it and builds
//! toward a spin, and a blast's push knocks it sideways. The fire modes are
//! taken from the shooter's weapons and retuned for karts (`fires`): a kart
//! does 30 m/s and the shooter's rocket flies at 30.
//!
//! - Machine gun: the minigun's left button, along the kart's nose, bending
//!   onto a kart near its line (aiming from a kart is hard).
//! - Rocket: the launcher's guided right button, after where you look (held
//!   level, so it flies on over the road), or after a kart you hold near the
//!   middle of the view. It doesn't go off in the air over the course, only
//!   on what it hits or once it is past the course's edge.
//! - Goo: the goo gun's grown glob, dropped behind; it goes off under the
//!   next kart and spins it.
//! - Block: the bore's blocks of spoil, in its kart's colour, dropped behind in a row of three
//!   across the kart. A kart that runs into one, landed or still falling,
//!   breaks it, takes 12 hull, loses 7.5% of its speed and is held to 60% of
//!   its top speed for three quarters of a second: half of `ItemRules`'
//!   block numbers, so clipping two costs the whole. The rest of the row
//!   goes 0.05 s after one of it is hit.
//! - Disc: the skipjack's disc, up the road; it bounces at the edge of the
//!   track, wall or none, and is held over the road on the hills. A disc
//!   takes 15 hull (`ItemRules::hull_disc`) and never spins a kart.
//! - Gravity well, ripple and slipstream rail: `traps.rs`. With nothing
//!   carried, the item button is a ram dash, sideways or forward
//!   (`Race::ram_dash` in fight.rs).
//!
//! Items stand on the road in rows across it (`ItemBox`), each a pickup you
//! can see before you reach it, drawn as the shooter's ammunition for it:
//! steer for the one you want. What each box holds is drawn from the race's
//! pool (`Pool`), a shuffled deck holding every item a set number of times,
//! so nothing comes up in streaks and nothing is missing for long. A box is
//! filled for the next kart to reach it, from the first few cards of the
//! pool, weighted by that kart's place (`Item::odds`): the leader takes the
//! weak cards and leaves the strong ones near the front for the karts
//! behind. The boxes of a row hold different items where they can. A box no
//! kart can see for a second puts its card back at the front and is filled
//! again for whoever reaches it next (`Arms::boxes_taken`), so a box the
//! leader drove past is not left as it was for the last kart; a box a kart
//! can see never changes. A kart already carrying something drives through
//! an item without taking it; a wrench mends a damaged kart at once.
//!
//! Hits take hull points (`Harm::damage`, out of `HULL`): 25 for a rocket,
//! 15 for a disc, about one a round of the gun. The hull lost costs speed on
//! a curve (`ItemRules::speed_lost`): little while the hull is over half,
//! clearly more once it is under a quarter. A kart whose hull runs out is
//! wrecked (`Harm::wreck`): a long spin, then patched up to half. Karts
//! behind the leader mend slowly, more the further back (`Race::regen`).
//! The numbers are the race game's (`ItemRules`, `library/games/race.json`).
//! `KART_ARMS=all` hands every kart every weapon, refilled, for tuning,
//! `KART_ARMS=well` (or any item's name) every kart that item, and
//! `KART_ARMS=off` races with no boxes, for timing the karts.
//! `KART_WEAR=1` to `3` draws every kart battered to that stage.

use crate::world::material::Mat;
use crate::brain::avatar::{ARMOUR_M, CROSS_M, PAD_M};
use crate::combat::{Combat, Hit, Hitbox, Scene};
pub use crate::defs::kart::{ItemRules, HULL};
use crate::library::{FireDef, Library};
use crate::vehicle::bot::Track;
use crate::vehicle::draw::KART_BLOCKS;
use crate::world::fields::ItemRow;
pub use super::traps::{Rail, Ripple, Well};
use glam::{Vec2, Vec3};

/// How a pickup of an item is drawn standing on the road (fight.rs
/// `instances`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Look {
    /// The shooter's ammunition of this name, at `PICKUP_SIZE`, over a ring
    /// of the item's colour so a row reads from afar.
    Ammo(&'static str),
    /// One of the avatar's lit models (`brain::avatar`) in the item's
    /// colour, at this size, one at each of these heights.
    Lit(usize, f32, &'static [f32]),
    /// A little shape of blocks in the item's colour over a ring: each
    /// block's place along the shape, its height and its size.
    Blocks(&'static [(f32, f32, f32)]),
}

/// Everything the race knows about one item apart from what using it does
/// (fight.rs `use_item`) and when a rival uses it (`bot_wants`). `items!`
/// below holds a row for every item.
pub(super) struct Row {
    /// Its name in a track's pickup rows, `KART_ARMS` and `KART_RULES`.
    pub key: &'static str,
    /// Its name on the HUD.
    pub name: &'static str,
    /// Its colour on the HUD and its box.
    pub colour: [f32; 4],
    /// How often a pickup comes up as this when the next kart to reach it
    /// leads the race, and when it is last: shares out of 100. A kart
    /// between the two gets odds between them. Never 0, so nothing is sure.
    odds: (f32, f32),
    /// Uses a pickup gives: rounds of the gun, or how many of the rest.
    uses: fn(&ItemRules) -> u32,
    /// Fired again while the button is held.
    pub held: bool,
    /// Whether a kart carries it in a slot until it is used. One that is
    /// not carried works at once on the kart that drives through it.
    pub carried: bool,
    /// For a weapon, its fire mode: the shooter's, retuned for karts. The
    /// items that have one are `Item::WEAPONS`, in the table's order.
    fire: Option<fn(&Library, &ItemRules) -> FireDef>,
    /// For a weapon whose shell and blast count as one blow
    /// (`Harm::hull_of`), the hull points that blow takes.
    pub blow: Option<fn(&ItemRules) -> f32>,
    /// Left on the road behind the kart unless it is thrown ahead: a rival
    /// chasing the leader keeps it until nobody is close behind.
    pub drops: bool,
    /// Fired up the road at a kart ahead: a rival puts its shield up when a
    /// kart close behind carries one.
    pub fired_ahead: bool,
    pub look: Look,
}

/// The items: each a variant of `Item` and its row of the table, so an item
/// cannot be added without one, nor a row without every field.
macro_rules! items {
    ($($(#[$doc:meta])* $item:ident { $($field:ident: $value:expr),* $(,)? })*) => {
        /// What a kart can hold.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum Item {
            $($(#[$doc])* $item,)*
        }

        impl Item {
            /// Every item, in the table's order (which `Tally`'s arrays keep).
            pub const ALL: [Item; ITEMS] = [$(Item::$item,)*];
        }

        const ITEMS: usize = [$(Item::$item,)*].len();
        static ROWS: [Row; ITEMS] = [$(Row { $($field: $value,)* },)*];
    };
}

/// One use a pickup: the uses of most items.
const ONCE: fn(&ItemRules) -> u32 = |_| 1;
/// A lit model drawn once, at the pickup's own height.
const LEVEL: &[f32] = &[0.0];

items! {
    Gun {
        key: "gun", name: "GUN", colour: [1.0, 0.8, 0.35, 1.0],
        odds: (14.0, 10.0), uses: |r| r.gun_rounds, held: true, carried: true,
        fire: Some(gun_fire), blow: None, drops: false, fired_ahead: true,
        look: Look::Ammo("bullets"),
    }
    Rocket {
        key: "rocket", name: "ROCKET", colour: [1.0, 0.36, 0.3, 1.0],
        odds: (9.0, 18.0), uses: ONCE, held: false, carried: true,
        fire: Some(rocket_fire), blow: Some(|r| r.hull_rocket), drops: false, fired_ahead: true,
        look: Look::Ammo("rockets"),
    }
    Goo {
        key: "goo", name: "GOO", colour: [0.6, 0.92, 0.25, 1.0],
        odds: (14.0, 5.0), uses: ONCE, held: false, carried: true,
        fire: Some(goo_fire), blow: Some(|r| r.hull_goo), drops: true, fired_ahead: false,
        look: Look::Ammo("goo"),
    }
    Block {
        key: "block", name: "BLOCK", colour: [0.75, 0.75, 0.78, 1.0],
        odds: (14.0, 4.0), uses: |r| r.blocks, held: false, carried: true,
        fire: Some(block_fire), blow: None, drops: true, fired_ahead: false,
        look: Look::Ammo("bore"),
    }
    Disc {
        key: "disc", name: "DISC", colour: [0.6, 0.85, 1.0, 1.0],
        odds: (14.0, 10.0), uses: |r| r.discs, held: false, carried: true,
        fire: Some(disc_fire), blow: None, drops: false, fired_ahead: true,
        look: Look::Ammo("discs"),
    }
    Boost {
        key: "boost", name: "BOOST", colour: [1.0, 0.6, 0.15, 1.0],
        odds: (9.0, 18.0), uses: ONCE, held: false, carried: true,
        fire: None, blow: None, drops: false, fired_ahead: false,
        look: Look::Lit(PAD_M, 1.3, LEVEL),
    }
    Shield {
        key: "shield", name: "SHIELD", colour: [0.45, 0.65, 1.0, 1.0],
        odds: (11.0, 12.0), uses: ONCE, held: false, carried: true,
        fire: None, blow: None, drops: false, fired_ahead: false,
        look: Look::Lit(ARMOUR_M, 0.9, LEVEL),
    }
    Overdrive {
        key: "overdrive", name: "OVERDRIVE", colour: [1.0, 0.95, 0.4, 1.0],
        odds: (5.0, 18.0), uses: ONCE, held: false, carried: true,
        fire: None, blow: None, drops: false, fired_ahead: false,
        // Three of the boost's diamonds stacked.
        look: Look::Lit(PAD_M, 1.3, &[-0.15, 0.3, 0.75]),
    }
    /// Not carried: taken, it mends `ItemRules::repair` of a kart's damage at once.
    Repair {
        key: "repair", name: "REPAIR", colour: [0.4, 1.0, 0.5, 1.0],
        // Rare in the lead, so damage stays on the leader; a kart
        // behind mends anyway (`Race::regen`) and drives through a
        // wrench when it has nothing to mend.
        odds: (3.0, 8.0), uses: ONCE, held: false, carried: false,
        fire: None, blow: None, drops: false, fired_ahead: false,
        look: Look::Lit(CROSS_M, 0.9, LEVEL),
    }
    /// A gravity well, lobbed ahead or dropped behind (`traps.rs`).
    Well {
        key: "well", name: "GRAVITY WELL", colour: [0.7, 0.4, 1.0, 1.0],
        odds: (8.0, 10.0), uses: ONCE, held: false, carried: true,
        fire: None, blow: None, drops: true, fired_ahead: false,
        look: Look::Lit(PAD_M, 1.0, LEVEL),
    }
    /// A crest of raised road run up the lane (`traps.rs`).
    Ripple {
        key: "ripple", name: "RIPPLE", colour: [0.35, 0.8, 0.9, 1.0],
        odds: (8.0, 10.0), uses: ONCE, held: false, carried: true,
        fire: None, blow: None, drops: false, fired_ahead: false,
        // A breaking wave: low at the back, tall at the crest.
        look: Look::Blocks(&[(-0.6, 0.0, 0.32), (-0.2, 0.05, 0.42), (0.2, 0.2, 0.55), (0.45, 0.55, 0.4)]),
    }
    /// A glowing rail along the racing line, ahead and behind the kart, that
    /// speeds, mends and armours whoever rides it (`traps.rs`).
    Rail {
        key: "rail", name: "RAIL", colour: [1.0, 0.45, 0.8, 1.0],
        odds: (4.0, 16.0), uses: ONCE, held: false, carried: true,
        fire: None, blow: None, drops: false, fired_ahead: false,
        // An engine with a cab and two cars behind it.
        look: Look::Blocks(&[(0.55, 0.0, 0.45), (0.55, 0.32, 0.3), (0.0, 0.0, 0.4), (-0.5, 0.0, 0.4)]),
    }
}

/// How many items are weapons.
const N_WEAPONS: usize = {
    let (mut n, mut i) = (0, 0);
    while i < ITEMS {
        if ROWS[i].fire.is_some() {
            n += 1;
        }
        i += 1;
    }
    n
};

impl Item {
    /// The weapons, in the order the digits pick them with `KART_ARMS=all`:
    /// the items whose row has a fire mode, in the table's order.
    pub const WEAPONS: [Item; N_WEAPONS] = {
        let mut out = [Item::ALL[0]; N_WEAPONS];
        let (mut n, mut i) = (0, 0);
        while i < ITEMS {
            if ROWS[i].fire.is_some() {
                out[n] = Item::ALL[i];
                n += 1;
            }
            i += 1;
        }
        out
    };

    /// Its row of the table.
    pub(super) fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }

    /// The item a track's pickup row names (`gun`, `rocket`, ...).
    pub fn named(name: &str) -> Option<Item> {
        Item::ALL.into_iter().find(|i| i.key() == name)
    }

    /// The name `named` knows it by.
    pub fn key(self) -> &'static str {
        self.row().key
    }

    /// `Row::odds`, or `KART_RULES`' odds for it where that gives them.
    fn odds(self) -> (f32, f32) {
        super::tally::odds(self).unwrap_or(self.row().odds)
    }

    /// How readily a box filled for a kart `back` of the way down the field
    /// (0 leading, 1 last) takes this item from the front of the pool.
    fn odds_at(self, back: f32) -> f32 {
        let (lead, last) = self.odds();
        lead + (last - lead) * back.clamp(0.0, 1.0)
    }

    /// Cards of this item in one deck of the pool: its odds midway down the
    /// field, a card for every `DECK_SHARE`, at least one.
    fn cards(self) -> usize {
        ((self.odds_at(0.5) / DECK_SHARE).round() as usize).max(1)
    }

    /// Its name on the HUD.
    pub fn name(self) -> &'static str {
        self.row().name
    }

    /// Its colour on the HUD and its box.
    pub fn colour(self) -> [f32; 4] {
        self.row().colour
    }

    /// Which of `Arms::fires` it fires, for a weapon.
    fn fire(self) -> Option<usize> {
        Item::WEAPONS.iter().position(|&w| w == self)
    }

    /// Fired again while the button is held.
    pub fn held(self) -> bool {
        self.row().held
    }

    /// Uses a pickup gives: rounds of the gun, or how many of the rest.
    pub fn uses(self, rules: &ItemRules) -> u32 {
        (self.row().uses)(rules).max(1)
    }
}

/// What a kart is carrying: an item and its uses left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Empty,
    Have(Item, u32),
}

/// What has been done to one kart, and what it has on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Harm {
    /// Seconds left spun out, and seconds before it can be spun again.
    pub spin: f32,
    pub immune: f32,
    /// Light hits lately: enough of them spin the kart.
    pub heat: f32,
    /// Seconds left of the shield, and of overdrive.
    pub shield: f32,
    pub over: f32,
    /// Seconds left held slow after running into a block.
    pub slowed: f32,
    /// Hull points the kart has lost to hits, 0 to `HULL`.
    pub damage: f32,
    /// Seconds left wrecked (spinning, and taking no more damage), and
    /// seconds since the kart last took damage.
    pub wreck: f32,
    pub since_hit: f32,
    /// Seconds until a battered kart next crackles (fight.rs `sputter`),
    /// and seconds left in which a rocket's or goo's blow has landed, so its
    /// shell and its blast take hull once between them.
    pub arc: f32,
    pub blow: f32,
    /// Seconds left of the kart blinking after it took damage, and of its
    /// shield flaring after the shield turned a hit.
    pub blink: f32,
    pub turned: f32,
    /// The ram dash: seconds before it can be used again, seconds left of the
    /// one under way, and the way it went (level).
    pub dash_cd: f32,
    pub dashing: f32,
    pub dash_way: Vec3,
}

/// A block breaks when a kart's nose comes within this many metres of it,
/// before the kart's body can meet its voxels.
const BLOCK_REACH: f32 = 1.6;
const BLOCK_AHEAD: f32 = 2.0;
/// Blocks dropped at once, in a row across the kart, this many metres apart.
pub const BLOCK_ROW: usize = 3;
pub const BLOCK_GAP: f32 = 1.6;
/// The share of `ItemRules`' block numbers (speed lost, seconds held slow,
/// damage) one block of a row costs.
pub const BLOCK_SHARE: f32 = 0.5;
/// Blocks of one kart that land within this many seconds and metres of a
/// row's first block are that row.
const ROW_SECS: f32 = 0.6;
const ROW_REACH: f32 = BLOCK_GAP * 2.0 + 1.0;
/// Seconds after one block of a row is hit that the rest of it goes.
const ROW_GOES: f32 = 0.05;
/// Seconds a kart blinks after taking damage, and flashes a second while it
/// does; seconds a shield flares after turning a hit.
const BLINK_SECS: f32 = 0.5;
const BLINK_HZ: f32 = 12.0;
pub const TURNED_SECS: f32 = 0.35;
/// Seconds in which a rocket's or goo's shell and blast count as one blow.
const BLOW_SECS: f32 = 0.3;

impl Harm {
    /// Seconds pass.
    pub fn cool(&mut self, r: &ItemRules, dt: f32) {
        self.spin = (self.spin - dt).max(0.0);
        self.immune = (self.immune - dt).max(0.0);
        self.heat = (self.heat - r.heat_cool * dt).max(0.0);
        self.shield = (self.shield - dt).max(0.0);
        self.over = (self.over - dt).max(0.0);
        self.slowed = (self.slowed - dt).max(0.0);
        self.blink = (self.blink - dt).max(0.0);
        self.turned = (self.turned - dt).max(0.0);
        self.dash_cd = (self.dash_cd - dt).max(0.0);
        self.dashing = (self.dashing - dt).max(0.0);
        self.since_hit += dt;
        self.blow = (self.blow - dt).max(0.0);
        if self.wreck > 0.0 {
            self.wreck = (self.wreck - dt).max(0.0);
            if self.wreck <= 0.0 {
                self.damage = self.damage.min(HULL - r.wreck_mend);
            }
        }
    }

    /// Spin out, unless just spun or protected. True if it did.
    pub fn spin_out(&mut self, r: &ItemRules) -> bool {
        if self.immune > 0.0 || self.over > 0.0 {
            return false;
        }
        if self.shield > 0.0 {
            self.turned = TURNED_SECS;
            return false;
        }
        self.spin = r.spin_s;
        self.immune = r.spin_s + r.spin_grace_s;
        self.heat = 0.0;
        true
    }

    /// A disc's blow: `hull_disc` (times `more`) and a light hit's
    /// slowing, but no spin unless it wrecks the kart, and nothing toward one.
    pub fn graze(&mut self, r: &ItemRules, more: f32) -> (bool, f32, Vec3) {
        if self.shield > 0.0 || self.over > 0.0 {
            self.shielded();
            return (false, 0.0, Vec3::ZERO);
        }
        if self.hurt(r, r.hull_disc * more) {
            return (true, 0.0, Vec3::ZERO);
        }
        (false, r.slow_per_hit, Vec3::ZERO)
    }

    /// `points` of hull taken (or, below 0, given back). A kart being
    /// wrecked takes no more. True if this wrecked it.
    pub fn hurt(&mut self, r: &ItemRules, points: f32) -> bool {
        if points > 0.0 && self.wreck > 0.0 {
            return false;
        }
        self.damage = (self.damage + points).clamp(0.0, HULL);
        if points > 0.0 {
            self.blink = BLINK_SECS;
            self.since_hit = 0.0;
            if self.damage >= HULL {
                self.wreck = r.wreck_s;
                self.spin = r.wreck_s;
                self.immune = r.wreck_s + r.spin_grace_s;
                self.heat = 0.0;
                return true;
            }
        }
        false
    }

    /// The hull points a hit by `item` takes, before `ItemRules::hull_ahead`:
    /// a rocket's or goo's first blow its whole `hull_rocket` or `hull_goo`
    /// and the rest of it (its shell then its blast, or the other way
    /// about) nothing; anything else its shooter damage. Starts the blow's
    /// window, unless a shield or overdrive will turn it.
    pub fn hull_of(&mut self, r: &ItemRules, h: &Hit, item: Item) -> f32 {
        let Some(whole) = item.row().blow else {
            return h.damage * r.per_point();
        };
        let whole = whole(r);
        if self.blow > 0.0 {
            return 0.0;
        }
        if self.shield <= 0.0 && self.over <= 0.0 {
            self.blow = BLOW_SECS;
        }
        whole
    }

    /// The hull points the kart has left.
    pub fn hull(&self) -> f32 {
        HULL - self.damage
    }

    /// How battered the kart is drawn, 0 to 3: a quarter of its hull gone
    /// for each, and all of it while wrecked.
    pub fn wear(&self) -> u8 {
        if self.wreck > 0.0 {
            return 3;
        }
        ((self.damage / (HULL * 0.25)).floor() as u8).min(3)
    }

    /// A hit the shield turned: it flares.
    fn shielded(&mut self) {
        if self.shield > 0.0 {
            self.turned = TURNED_SECS;
        }
    }

    /// How chrome the kart is drawn, 0 to 1: all of it in overdrive, going
    /// back to paint over its last 0.6 s.
    pub fn chrome(&self) -> f32 {
        (self.over / 0.6).min(1.0)
    }

    /// Whether the kart is drawn lit up this frame: it flashes while it
    /// blinks.
    pub fn flashing(&self) -> bool {
        self.blink > 0.0 && (self.blink * BLINK_HZ).fract() >= 0.5
    }

    /// What one hit does, taking `points` of hull (`hull_of`): (spun, speed
    /// to take off m/s, knock m/s). The shield and overdrive turn all of it.
    pub fn take(&mut self, r: &ItemRules, h: &Hit, points: f32) -> (bool, f32, Vec3) {
        if self.shield > 0.0 || self.over > 0.0 {
            self.shielded();
            return (false, 0.0, Vec3::ZERO);
        }
        let flat = Vec3::new(h.push.x, 0.0, h.push.z);
        let knock = flat.clamp_length_max(r.knock_max);
        if self.hurt(r, points) {
            return (true, 0.0, knock);
        }
        if h.damage >= r.spin_at {
            return (self.spin_out(r), 0.0, knock);
        }
        self.heat += h.damage;
        if self.heat >= r.heat_spin {
            return (self.spin_out(r), 0.0, knock);
        }
        (false, r.slow_per_hit, knock)
    }
}

/// One pickup of a row across the road: where it stands, what it is,
/// whether the track names it (so it is never drawn), and seconds until a
/// taken one is back.
#[derive(Clone, Debug)]
pub struct ItemBox {
    pub at: Vec3,
    pub item: Item,
    fixed: bool,
    pub back: f32,
    /// Which row across the road it is one of.
    row: usize,
    /// Seconds since any kart could last see it, and whether it has gone
    /// back to the pool and been filled again since then.
    unseen: f32,
    redrawn: bool,
}

/// Shares of `Item::odds` (out of 100) a card of the pool stands for: about
/// 30 cards a deck.
const DECK_SHARE: f32 = 3.5;
/// A box is filled from this many cards at the front of the pool.
const WINDOW: usize = 5;
/// A box nobody has seen for this long goes back to the pool, seconds.
const PURGE_S: f32 = 1.0;
/// A kart sees a box within this many metres of it whichever way it faces,
/// and ahead of it out to `VIEW_FAR`, within `VIEW_HALF` radians of its nose.
const VIEW_NEAR: f32 = 25.0;
const VIEW_FAR: f32 = 170.0;
const VIEW_HALF: f32 = 1.2;

/// The race's pool of items: shuffled decks, drawn from the front, a new
/// deck put on the back whenever fewer than a box looks at are left.
#[derive(Clone, Debug, Default)]
struct Pool {
    cards: std::collections::VecDeque<Item>,
}

/// Whether a kart at `pose` can see a box at `at`; `back` looks behind it.
fn sees(pose: &Pose, at: Vec3, back: bool) -> bool {
    let to = at - pose.pos;
    let d = to.length();
    if d < VIEW_NEAR {
        return true;
    }
    if d > VIEW_FAR {
        return false;
    }
    let fwd = Vec2::new(pose.fwd.x, pose.fwd.z).normalize_or_zero();
    if fwd == Vec2::ZERO {
        return true;
    }
    let way = Vec2::new(to.x, to.z).normalize_or_zero();
    let cos = fwd.dot(way) * if back { -1.0 } else { 1.0 };
    cos > VIEW_HALF.cos()
}

/// A kart within this many metres of a box takes it.
const BOX_REACH: f32 = 1.6 * KART_SIZE;
/// The karts are drawn this much bigger than their physics (vehicle/draw.rs
/// `KART_SIZE`), and are as much bigger to hit and to reach a box with.
pub const KART_SIZE: f32 = crate::vehicle::draw::KART_SIZE;

/// Where a kart is, for the weapons: its middle, its nose, and whether it
/// is in the race to be hit (not carried round out of sight).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub pos: Vec3,
    pub fwd: Vec3,
    /// Its up: off world up on a banked wall, a loop or a corkscrew. Zero
    /// where nobody set it, read as world up.
    pub up: Vec3,
    pub on: bool,
    /// Its velocity, m/s: how fast a kart behind is closing (behind.rs).
    pub vel: Vec3,
}

impl Pose {
    /// Its up, world up where none was set.
    pub fn up(&self) -> Vec3 {
        self.up.try_normalize().unwrap_or(Vec3::Y)
    }
}

struct Shot {
    by: usize,
    fire: usize,
    eye: Vec3,
    muzzle: Vec3,
    dir: Vec3,
    /// Added to what it is thrown with: goo or a block thrown ahead goes
    /// with the kart's speed and more, or the kart runs into it at once.
    carry: Vec3,
}

/// A block of spoil lying on the road: its middle, its voxels, and how long
/// it has lain.
struct Block {
    at: Vec3,
    voxels: Vec<[i32; 3]>,
    age: f32,
    /// The kart that dropped it, and the row it was dropped in.
    by: usize,
    row: u32,
}

/// The rest of a row of blocks, to go in `t` seconds: the blocks of `row`
/// (None for a block hit in the air, whose row is not known yet), and any of
/// `by`'s blocks landing or falling within `ROW_REACH` of `at`.
struct Doom {
    by: usize,
    row: Option<u32>,
    at: Vec3,
    t: f32,
}

/// Seconds a block lies before it goes on its own.
const BLOCK_LIFE: f32 = 30.0;
/// Metres past the road's outermost points that still count as over the
/// course, for a rocket's fuse (`Arms::step`).
const COURSE_MARGIN: f32 = 20.0;
/// Seconds a rocket flies on after it leaves the course's box.
const ROCKET_OUT_S: f32 = 1.0;
/// Metres over the road a rocket or gun round flies while it is over it
/// (`ride_road`): the middle of a kart's hitbox. A disc flies lower.
const RIDE_H: f32 = 0.8;
const DISC_H: f32 = 0.5;
/// How far off its riding height a shell can be and still be held to it,
/// metres: further is a shell on a deck over or under this stretch.
const RIDE_REACH: f32 = 3.0;

/// Hold the shells over the road, before they fly a step of `dt`: rockets
/// and gun rounds `RIDE_H` over it while they are over it, discs `DISC_H`
/// always (`Arms::discs` keeps them on it). The height is the road's own
/// surface, read from the voxels under the shell and along the way it will
/// fly this step, so banking, a skewed lip and a jump's ramp ahead are all
/// cleared, not only the centreline's height. A shell keeps its speed and
/// flies level; past the road's edge it carries on as it was going. Goo
/// and blocks are thrown and dropped to land, so they are left alone.
fn ride_road(shells: &mut [crate::combat::shot::Shell], store: &crate::world::store::Store, track: &Track, disc: Option<usize>, dt: f32) {
    for s in shells.iter_mut().filter(|s| !s.stuck && s.goo_r == 0.0 && s.spoil == 0.0) {
        let is_disc = Some(s.look) == disc;
        let lift = if is_disc { DISC_H } else { RIDE_H };
        let pl = track.place(s.pos, None);
        let on = |p: &crate::vehicle::bot::Place| p.off.abs() <= track.width_at(p.s) * 0.5 + 0.5;
        if !is_disc && !on(&pl) {
            continue;
        }
        let Some(centre) = track.height_at(pl.s) else { continue };
        // The road's top here and along this step's flight, from a little
        // over the centreline's height, so a wall or lamp head is not read
        // as road and a deck overhead is out of reach.
        let flat = Vec3::new(s.vel.x, 0.0, s.vel.z);
        let mut top: Option<f32> = None;
        for k in 0..4 {
            let q = s.pos + flat * dt * (k as f32 * 0.5);
            let pq = track.place(q, Some(pl));
            if !on(&pq) {
                continue;
            }
            let c = track.height_at(pq.s).unwrap_or(centre);
            if let Some(t) = ground_top(store, q.x, q.z, c) {
                top = Some(top.map_or(t, |m: f32| m.max(t)));
            }
        }
        let want = top.unwrap_or(centre) + lift;
        if !is_disc && (s.pos.y - want).abs() > RIDE_REACH {
            continue;
        }
        let speed = s.vel.length();
        s.pos.y = want;
        s.vel = flat.normalize_or_zero() * speed;
    }
}

/// The top of the solid ground at (x, z) near the road height `road`,
/// metres: the first solid voxel going down from `RIDE_REACH` over it (a
/// jump's lip is within that) to as far under it. Passable voxels are not
/// ground.
pub(super) fn ground_top(store: &crate::world::store::Store, x: f32, z: f32, road: f32) -> Option<f32> {
    let v = crate::world::gen::VOXEL;
    let (vx, vz) = ((x / v).floor() as i32, (z / v).floor() as i32);
    let (hi, lo) = (((road + RIDE_REACH) / v).floor() as i32, ((road - RIDE_REACH) / v).floor() as i32);
    (lo..=hi).rev().find(|&vy| store.solid(vx, vy, vz)).map(|vy| (vy + 1) as f32 * v)
}

pub struct Arms {
    pub combat: Combat,
    fires: Vec<FireDef>,
    pending: Vec<Shot>,
    pub hits: Vec<Hit>,
    pub poses: Vec<Pose>,
    /// Where each kart's guided shells steer: (eye, way), by kart.
    pub aims: Vec<Option<(Vec3, Vec3)>>,
    blocks: Vec<Block>,
    /// Rows whose rest goes shortly, the last row number given out, and the
    /// karts a block in the air struck since they were last checked.
    dooms: Vec<Doom>,
    rows: u32,
    struck: Vec<(usize, usize)>,
    block_look: Option<usize>,
    /// Voxels of broken and old blocks, to clear at the next step.
    clear: Vec<([i32; 3], Mat)>,
    pub boxes: Vec<ItemBox>,
    pool: Pool,
    /// Whether each kart's driver is looking behind (the boxes back there
    /// are seen), by kart.
    pub look_back: Vec<bool>,
    /// How far each kart reaches for a pickup, as a share of `BOX_REACH`
    /// (race/drivers.rs `Perk::pickup`); 1 for a kart not in it.
    pub reach: Vec<f32>,
    disc_look: Option<usize>,
    seed: u32,
    /// `KART_ARMS=all`: every kart has every weapon, refilled.
    pub all: bool,
    /// `KART_ARMS=<item>` (`well`, `rail`...): every kart has that item,
    /// refilled, for trying one out.
    pub only: Option<Item>,
    pub rules: ItemRules,
    /// Gravity wells, ripples and slipstream rails out on the course.
    pub wells: Vec<Well>,
    pub ripples: Vec<Ripple>,
    pub rails: Vec<Rail>,
    /// A run's player deck (run.rs): which boxes the player is the next
    /// kart to reach (set each step by fight.rs), the card each box holds
    /// where it was filled from the deck, and the cards taken this step,
    /// by kart.
    pub deck: Option<super::run::Deck>,
    pub deck_next: Vec<bool>,
    box_cards: Vec<Option<super::run::Card>>,
    taken_cards: Vec<(usize, super::run::Card)>,
}

impl Arms {
    pub fn new(lib: &Library, track: &Track, rows: &[ItemRow], rules: ItemRules) -> Arms {
        let all = lur_base::knob::KART_ARMS.is("all");
        // KART_ARMS=off races with no boxes: a clean race, for timing.
        let boxes = if lur_base::knob::KART_ARMS.is("off") {
            Vec::new()
        } else {
            place_boxes(track, rows)
        };
        // Each kart's blocks in its own colour, so you can see whose they are
        // and tell them from the road and the goo.
        let mats = KART_BLOCKS.iter().map(|n| lib.material(n).unwrap_or(crate::world::material::STONE)).collect();
        Arms::with(fires(lib, &rules), boxes, mats, all, rules)
    }

    /// These weapons and boxes as a new race has them: nothing fired or
    /// lying on the road, and every box standing (`deal` rolls them).
    pub fn fresh(&self) -> Arms {
        let boxes = self.boxes.iter().map(|b| ItemBox { back: 0.0, unseen: 0.0, redrawn: false, ..b.clone() }).collect();
        Arms::with(self.fires.clone(), boxes, self.combat.spoil_by.clone(), self.all, self.rules.clone())
    }

    fn with(fires: Vec<FireDef>, boxes: Vec<ItemBox>, block_mats: Vec<Mat>, all: bool, rules: ItemRules) -> Arms {
        let mut combat = Combat::new(0x6b61_7274);
        combat.spoil_by = block_mats;
        Arms {
            combat,
            fires,
            pending: Vec::new(),
            hits: Vec::new(),
            poses: Vec::new(),
            aims: Vec::new(),
            blocks: Vec::new(),
            dooms: Vec::new(),
            rows: 0,
            struck: Vec::new(),
            block_look: crate::combat::viewmodel::shell_of("block"),
            clear: Vec::new(),
            boxes,
            pool: Pool::default(),
            look_back: Vec::new(),
            reach: Vec::new(),
            disc_look: crate::combat::viewmodel::shell_of("disc"),
            seed: 0x51ed,
            all,
            only: lur_base::knob::KART_ARMS.get().and_then(Item::named),
            rules,
            wells: Vec::new(),
            ripples: Vec::new(),
            rails: Vec::new(),
            deck: None,
            deck_next: Vec::new(),
            box_cards: Vec::new(),
            taken_cards: Vec::new(),
        }
    }

    /// Fill every pickup for a new race from a new pool, every draw
    /// following from `seed`. Nobody has earned a place yet, so at middling
    /// odds.
    pub fn deal(&mut self, seed: u32) {
        self.seed = crate::world::noise::hash32(seed);
        self.pool = Pool::default();
        for i in 0..self.boxes.len() {
            self.fill(i, 0.5);
        }
    }

    /// Whether a hit came from a disc (its shell's look).
    pub fn is_disc(&self, h: &Hit) -> bool {
        h.look.is_some() && h.look == self.disc_look
    }

    /// The fire mode `item` shoots, if it is a weapon.
    pub fn fire_of(&self, item: Item) -> Option<&FireDef> {
        item.fire().and_then(|i| self.fires.get(i))
    }

    /// Seconds between shots of a held weapon.
    pub fn gap(&self, item: Item) -> f32 {
        self.fire_of(item).map_or(0.5, |f| 60.0 / f.rpm.max(1.0))
    }

    /// Fire `item` from kart `by` at the next step.
    pub fn shoot(&mut self, by: usize, item: Item, eye: Vec3, muzzle: Vec3, dir: Vec3) {
        self.throw(by, item, eye, muzzle, dir, Vec3::ZERO);
    }

    /// `shoot`, the shell given `carry` on top of its own speed.
    pub fn throw(&mut self, by: usize, item: Item, eye: Vec3, muzzle: Vec3, dir: Vec3, carry: Vec3) {
        if let Some(fire) = item.fire() {
            self.pending.push(Shot { by, fire, eye, muzzle, dir, carry });
        }
    }

    /// The next random number, 0 up to 65535.
    fn random(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.seed >> 16
    }

    /// A weapon at random, evenly (`KART_ARMS=all`).
    pub fn roll_weapon(&mut self) -> Item {
        Item::WEAPONS[self.random() as usize % Item::WEAPONS.len()]
    }

    /// A deck of every item, `Item::cards` of each, shuffled onto the back
    /// of the pool.
    fn new_deck(&mut self) {
        let mut deck: Vec<Item> = Item::ALL.iter().flat_map(|&i| std::iter::repeat_n(i, i.cards())).collect();
        for k in (1..deck.len()).rev() {
            let j = self.random() as usize % (k + 1);
            deck.swap(k, j);
        }
        self.pool.cards.extend(deck);
    }

    /// A card from the pool for a kart `back` of the way down the field,
    /// with no box of its own: a screen's second item (race/drivers.rs).
    pub fn draw_extra(&mut self, back: f32) -> Item {
        self.draw(back, &[])
    }

    /// A card for a kart `back` of the way down the field: one of the first
    /// `WINDOW` of the pool, weighted by `Item::odds_at`, and not one of
    /// `avoid` unless every card there is.
    fn draw(&mut self, back: f32, avoid: &[Item]) -> Item {
        while self.pool.cards.len() < WINDOW {
            self.new_deck();
        }
        let roll = self.random() as f32 / 65536.0;
        let cards = &self.pool.cards;
        let weight = |i: Item, any: bool| if any || !avoid.contains(&i) { i.odds_at(back) } else { 0.0 };
        let any = (0..WINDOW).all(|k| avoid.contains(&cards[k]));
        let total: f32 = (0..WINDOW).map(|k| weight(cards[k], any)).sum();
        let mut at = roll * total;
        let mut pick = 0;
        for k in 0..WINDOW {
            let w = weight(cards[k], any);
            if w <= 0.0 {
                continue;
            }
            pick = k;
            at -= w;
            if at < 0.0 {
                break;
            }
        }
        self.pool.cards.remove(pick).unwrap_or(Item::Gun)
    }

    /// Fill pickup `i` from the pool for a kart `back` of the way down the
    /// field, unlike the boxes standing beside it in its row, unless the
    /// track names it.
    fn fill(&mut self, i: usize, back: f32) {
        if self.boxes[i].fixed {
            return;
        }
        let row = self.boxes[i].row;
        let avoid: Vec<Item> = self.boxes.iter().enumerate().filter(|&(j, b)| j != i && b.row == row && b.back <= 0.0).map(|(_, b)| b.item).collect();
        if self.box_cards.len() < self.boxes.len() {
            self.box_cards.resize(self.boxes.len(), None);
        }
        // The player's next box, in a run with a deck: its next card.
        if self.deck_next.get(i) == Some(&true) {
            if let Some(c) = self.deck.as_mut().and_then(|d| d.draw(&avoid)) {
                self.boxes[i].item = c.item;
                self.box_cards[i] = Some(c);
                return;
            }
        }
        self.box_cards[i] = None;
        self.boxes[i].item = self.draw(back, &avoid);
    }

    /// A run's deck shows in the boxes the player is the next kart to
    /// reach (`deck_next`): a standing box that just became one of those
    /// gives its pool item back and takes a card, and one the player is no
    /// longer next for (passed, or a rival got between) gives its card back
    /// to the deck and is filled from the pool for `back(i)`, so a rival
    /// never takes the player's card.
    pub fn settle_deck(&mut self, back: impl Fn(usize) -> f32) {
        if self.deck.is_none() {
            return;
        }
        if self.box_cards.len() < self.boxes.len() {
            self.box_cards.resize(self.boxes.len(), None);
        }
        for i in 0..self.boxes.len() {
            if self.boxes[i].fixed || self.boxes[i].back > 0.0 {
                continue;
            }
            let want = self.deck_next.get(i) == Some(&true);
            let has = self.box_cards[i].is_some();
            if want != has {
                self.unfill(i);
                self.fill(i, back(i));
            }
        }
    }

    /// The deck card box `i` held, taken by kart `k`: to the bottom of the
    /// deck, and kept for `card_of`.
    fn card_taken(&mut self, i: usize, k: usize) {
        if let Some(c) = self.box_cards.get_mut(i).and_then(Option::take) {
            if let Some(d) = &mut self.deck {
                d.put_bottom(c);
            }
            self.taken_cards.push((k, c));
        }
    }

    /// The deck card kart `k` took this step, if its box held one.
    pub fn card_of(&mut self, k: usize) -> Option<super::run::Card> {
        let i = self.taken_cards.iter().position(|(j, _)| *j == k)?;
        Some(self.taken_cards.swap_remove(i).1)
    }

    /// Put pickup `i`'s card back at the front of the pool.
    fn unfill(&mut self, i: usize) {
        if self.boxes[i].fixed {
            return;
        }
        match self.box_cards.get_mut(i).and_then(Option::take) {
            Some(c) => {
                if let Some(d) = &mut self.deck {
                    d.put_top(c);
                }
            }
            None => self.pool.cards.push_front(self.boxes[i].item),
        }
    }

    /// Seconds pass for the pickups; each kart (by pose) that takes one this
    /// step, and what. `wants` says whether a kart has a use for an item: a
    /// pickup a kart can't use stays standing for the next. One that comes
    /// back is filled for a kart `next(i)` of the way down the field, the
    /// place of the next kart to reach pickup `i`; so is one that no kart has
    /// seen for `PURGE_S`, once in each spell out of sight, after putting its
    /// card back.
    pub fn boxes_taken(&mut self, dt: f32, wants: impl Fn(usize, Item) -> bool, next: impl Fn(usize) -> f32) -> Vec<(usize, Item)> {
        let mut took: Vec<(usize, Item)> = Vec::new();
        let back = self.rules.pickup_back_s;
        for i in 0..self.boxes.len() {
            let at = self.boxes[i].at;
            let seen = self.poses.iter().enumerate().any(|(k, p)| sees(p, at, false) || (self.look_back.get(k).copied().unwrap_or(false) && sees(p, at, true)));
            let b = &mut self.boxes[i];
            if seen {
                b.unseen = 0.0;
                b.redrawn = false;
            } else {
                b.unseen += dt;
            }
            let was = self.boxes[i].back;
            self.boxes[i].back = (was - dt).max(0.0);
            if self.boxes[i].back > 0.0 {
                continue;
            }
            if was > 0.0 {
                self.fill(i, next(i));
            } else if !self.boxes[i].fixed && !self.boxes[i].redrawn && self.boxes[i].unseen >= PURGE_S {
                self.unfill(i);
                self.fill(i, next(i));
                self.boxes[i].redrawn = true;
            }
            let b = &mut self.boxes[i];
            let reach = &self.reach;
            let near = |k: usize, p: &Pose| p.on && Vec2::new(p.pos.x - b.at.x, p.pos.z - b.at.z).length() < BOX_REACH * reach.get(k).copied().unwrap_or(1.0) && (p.pos.y - b.at.y).abs() < 2.0;
            let taker = self.poses.iter().enumerate().position(|(k, p)| near(k, p) && !took.iter().any(|(j, _)| *j == k) && wants(k, b.item));
            if let Some(k) = taker {
                b.back = back;
                took.push((k, b.item));
                self.card_taken(i, k);
            }
        }
        took
    }

    /// Whether kart `k` at `pos` heading `fwd` has run into a block, which
    /// then breaks: checked a little ahead of the kart too, so the block is
    /// gone before the kart's body meets its voxels and stops dead. A block
    /// still falling counts as much as one lying on the road, so the kart
    /// right behind the one that dropped it is caught at once. One block
    /// per call; the rest of its row goes `ROW_GOES` later.
    pub fn run_into_block(&mut self, k: usize, pos: Vec3, fwd: Vec3) -> Option<usize> {
        // Struck in the air by the shell itself (`step`).
        if let Some(i) = self.struck.iter().position(|&(w, _)| w == k) {
            return Some(self.struck.swap_remove(i).1);
        }
        let ahead = pos + Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero() * BLOCK_AHEAD;
        let near = |at: Vec3, p: Vec3| Vec2::new(at.x - p.x, at.z - p.z).length() < BLOCK_REACH && (at.y - p.y).abs() < 1.2;
        // Somebody else's, still falling: it never lands. A kart's own
        // leave its tail behind it and are not in its way.
        let look = self.block_look;
        if let Some(i) = self.combat.shells.iter().position(|s| s.spoil > 0.0 && s.by != k && look == Some(s.look) && (near(s.pos, pos) || near(s.pos, ahead))) {
            let s = self.combat.shells.remove(i);
            self.dooms.push(Doom { by: s.by, row: None, at: s.pos, t: ROW_GOES });
            return Some(s.by);
        }
        let i = self.blocks.iter().position(|b| near(b.at, pos) || near(b.at, ahead))?;
        let b = self.blocks.swap_remove(i);
        self.dooms.push(Doom { by: b.by, row: Some(b.row), at: b.at, t: ROW_GOES });
        self.clear.extend(b.voxels.into_iter().map(|v| (v, crate::world::material::AIR)));
        Some(b.by)
    }

    /// The item a hit came from: by its shell's look, a gun's round having
    /// none; a burst, which has none either, is put down to `blast`, the
    /// last of a rocket and goo its kart used.
    pub fn item_of(&self, h: &Hit, blast: Item) -> Item {
        if let Some(i) = h.look.and_then(|l| self.fires.iter().position(|f| crate::combat::viewmodel::shell_look(f) == l)) {
            return Item::WEAPONS[i];
        }
        if h.blast {
            blast
        } else {
            Item::Gun
        }
    }

    /// One step of everything in the air (`Activity::step`): hitboxes from
    /// the karts, what was fired since, the flight, the discs kept on the
    /// road and bouncing at its edges, and what landed recorded.
    pub fn step(&mut self, store: &crate::world::store::Store, ents: &mut crate::entities::Entities, models: &[crate::models::Model], track: &Track, edits: &mut Vec<([i32; 3], Mat)>, dt: f32) {
        let boxes: Vec<Hitbox> = self
            .poses
            .iter()
            .map(|p| Hitbox {
                foot: p.pos - Vec3::Y * 0.25,
                height: 1.1 * KART_SIZE,
                half_w: KART_SIZE,
                alive: p.on,
                team: None,
            })
            .collect();
        self.combat.aims.clear();
        for (k, a) in self.aims.iter().enumerate() {
            if let Some((eye, way)) = a {
                self.combat.aims.push((k, *eye, *way));
            }
        }
        let shots = std::mem::take(&mut self.pending);
        // A rocket (the race's one guided shell) doesn't go off in the air
        // over the course: its fuse and range are held while it is inside
        // the course's box, and once out of it it goes off within
        // `ROCKET_OUT_S`. It still bursts on anything it hits.
        let (lo, hi) = track.points.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (lo, hi) = (lo - Vec2::splat(COURSE_MARGIN), hi + Vec2::splat(COURSE_MARGIN));
        for s in self.combat.shells.iter_mut().filter(|s| s.guide > 0.0 && !s.stuck) {
            let p = Vec2::new(s.pos.x, s.pos.z);
            if p.cmpge(lo).all() && p.cmple(hi).all() {
                s.fuse = s.fuse.max(ROCKET_OUT_S);
                s.flown = 0.0;
            } else {
                s.fuse = s.fuse.min(ROCKET_OUT_S);
            }
        }
        {
            let mut scene = Scene {
                store,
                ents,
                models,
                fighters: &boxes,
            };
            for s in shots {
                let f = &self.fires[s.fire];
                let before = self.combat.shells.len();
                self.combat.fire(&mut scene, s.eye, s.muzzle, s.dir, f, s.by, 1.0);
                for sh in &mut self.combat.shells[before..] {
                    sh.vel += s.carry;
                }
            }
            ride_road(&mut self.combat.shells, store, track, self.disc_look, dt);
            self.combat.step(&mut scene, dt);
        }
        self.discs(track);
        let r = &self.rules;
        self.wells.retain_mut(|w| w.step(store, r, dt));
        self.ripples.retain_mut(|p| p.step(store, track, r, dt));
        self.rails.retain_mut(|l| l.step(store, track, r, dt));
        // A block that meets a kart in the air is a block run into, not a
        // knock (`run_into_block` takes it from `struck`).
        let look = self.block_look;
        for h in self.combat.take_hits() {
            if look.is_some() && h.look == look {
                if h.who != h.by && !self.struck.iter().any(|&(w, _)| w == h.who) {
                    self.struck.push((h.who, h.by));
                    let at = self.poses.get(h.who).map_or(Vec3::ZERO, |p| p.pos);
                    self.dooms.push(Doom { by: h.by, row: None, at, t: ROW_GOES });
                }
            } else {
                self.hits.push(h);
            }
        }
        edits.append(&mut self.clear);
        // What landed, blocks of spoil kept track of. A new race wipes it all
        // with the rest of what the race did to the world (`Race::clean_world`).
        for (v, m) in self.combat.take_edits() {
            if self.combat.spoil_by.contains(&m) {
                let at = (Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32) + 0.5) * crate::world::gen::VOXEL;
                let by = self.combat.spoil_by.iter().position(|&x| x == m).unwrap_or(usize::MAX);
                if let Some(b) = self.blocks.iter_mut().find(|b| b.at.distance(at) < 1.0) {
                    b.voxels.push(v);
                } else {
                    // Landing beside a block of the same kart's that only
                    // just landed: the same row.
                    let row = match self.blocks.iter().find(|b| b.by == by && b.age < ROW_SECS && b.at.distance(at) < ROW_REACH) {
                        Some(b) => b.row,
                        None => {
                            self.rows += 1;
                            self.rows
                        }
                    };
                    self.blocks.push(Block { at, voxels: vec![v], age: 0.0, by, row });
                }
            }
            edits.push((v, m));
        }
        self.age_blocks(dt);
    }

    /// Seconds pass for the blocks lying on the road: old ones go, and so
    /// does the rest of a row one of which was hit `ROW_GOES` ago, falling
    /// or landed. Their voxels are cleared at the next step.
    fn age_blocks(&mut self, dt: f32) {
        let look = self.block_look;
        for b in &mut self.blocks {
            b.age += dt;
        }
        let mut due = Vec::new();
        self.dooms.retain_mut(|d| {
            d.t -= dt;
            if d.t <= 0.0 {
                due.push((d.by, d.row, d.at));
            }
            d.t > 0.0
        });
        let in_row = |by: usize, row: Option<u32>, at: Vec3, b: &Block| b.by == by && (Some(b.row) == row || (b.age < ROW_SECS + ROW_GOES && b.at.distance(at) < ROW_REACH));
        for &(by, _, at) in &due {
            self.combat.shells.retain(|s| !(s.spoil > 0.0 && s.by == by && look == Some(s.look) && s.pos.distance(at) < ROW_REACH));
        }
        let mut gone = Vec::new();
        self.blocks.retain(|b| {
            let old = b.age > BLOCK_LIFE || due.iter().any(|&(by, row, at)| in_row(by, row, at, b));
            if old {
                gone.extend(b.voxels.iter().map(|&v| (v, crate::world::material::AIR)));
            }
            !old
        });
        // Broken and old blocks go at the next step.
        self.clear.extend(gone);
    }

    /// The discs: bounced off the edge of the track (past the kerb) whether
    /// or not a wall stands there, each bounce counted as the shooter counts
    /// one off a wall. `ride_road` holds them over the road.
    fn discs(&mut self, track: &Track) {
        let Some(look) = self.disc_look else { return };
        for s in self.combat.shells.iter_mut().filter(|s| s.look == look && !s.stuck) {
            let pl = track.place(s.pos, None);
            let half = track.width_at(pl.s) * 0.5 + 1.0;
            if pl.off.abs() > half {
                let (_, d) = track.at(pl.s);
                // Right of the way round in (x, z), z south.
                let out = Vec3::new(-d.y, 0.0, d.x) * pl.off.signum();
                let v_out = s.vel.dot(out);
                if v_out > 0.0 {
                    s.vel = (s.vel - out * 2.0 * v_out) * s.keep;
                    s.bounced = true;
                    if s.bounces == 0 {
                        s.fuse = 0.0;
                    } else {
                        s.bounces -= 1;
                    }
                }
                s.pos -= out * (pl.off.abs() - half);
            }
        }
    }

    /// What lies on the road for a driver to steer round: blocks, and goo
    /// waiting to go off.
    pub fn hazards(&self) -> Vec<Vec3> {
        // A well on the ground, for a driver to give a wide berth.
        let wells = self.wells.iter().filter(|w| w.t.is_some()).map(|w| w.at);
        self.blocks.iter().map(|b| b.at).chain(self.combat.mines().map(|(p, _)| p)).chain(wells).collect()
    }
}

/// The race's fire modes, from the shooter's weapons, retuned for karts:
/// each weapon's `Row::fire`, in the order of `Item::WEAPONS`.
fn fires(lib: &Library, r: &ItemRules) -> Vec<FireDef> {
    Item::WEAPONS.iter().filter_map(|w| w.row().fire).map(|fire| fire(lib, r)).collect()
}

/// The fire mode of the shooter's weapon `name`: its left button's, or with
/// `alt` its right button's.
fn shooter_fire(lib: &Library, name: &str, alt: bool) -> FireDef {
    let w = lib.weapon(name).map(|i| &lib.weapons[i]);
    match (w, alt) {
        (Some(w), false) => w.fire.clone(),
        (Some(w), true) => w.alt.clone().unwrap_or_else(|| w.fire.clone()),
        (None, _) => panic!("the race's weapons come from the library's {name}, which is missing"),
    }
}

fn gun_fire(lib: &Library, r: &ItemRules) -> FireDef {
    let mut gun = shooter_fire(lib, "minigun", false);
    gun.spread_deg = r.gun_spread_deg;
    gun.range = r.gun_range;
    gun.falloff = 1.0;
    gun.spin_up = 0.0;
    gun
}

fn rocket_fire(lib: &Library, r: &ItemRules) -> FireDef {
    let mut rocket = shooter_fire(lib, "rocket_launcher", true);
    rocket.speed = r.rocket_speed;
    rocket.fuse_s = r.rocket_fuse_s;
    if let Some(sp) = &mut rocket.splash {
        sp.crater = 0.0;
        sp.self_damage = 0.0;
        sp.self_push = 0.0;
        sp.push = r.rocket_push;
    }
    rocket
}

fn goo_fire(lib: &Library, r: &ItemRules) -> FireDef {
    let mut goo = shooter_fire(lib, "goo_gun", true);
    goo.speed = 4.0;
    goo.charge_s = 0.0;
    // One glob: a kart that touches it sets all of it off, and it goes in a
    // puff, as in the shooter. Small enough that a kart's touch (its hitbox,
    // `Arms::step`) reaches it before its nose meets the sludge.
    goo.per_shot = 1;
    goo.goo_r = r.goo_r;
    goo.stick_s = 20.0;
    goo.fuse_s = 22.0;
    if let Some(sp) = &mut goo.splash {
        sp.self_damage = 0.0;
        sp.self_push = 0.0;
        // Reaching three globs out, so a kart that sets it off is a third
        // of the way out and takes a spin. Over the shooter's 3 m a wider
        // glob went off further from the kart, which then only slowed.
        sp.radius = sp.radius.max(r.goo_r * 3.0);
    }
    goo
}

fn block_fire(lib: &Library, _: &ItemRules) -> FireDef {
    let mut block = shooter_fire(lib, "bore", true);
    block.speed = 4.0;
    block.per_shot = 1;
    block.damage = 0.0;
    block
}

fn disc_fire(lib: &Library, r: &ItemRules) -> FireDef {
    let mut disc = shooter_fire(lib, "skipjack", false);
    disc.speed = r.disc_speed;
    disc.self_hit = 0.0;
    disc
}

/// The rows of boxes: where the track puts them (`rows`), each of the kinds
/// it names from the left and the rest random (`Arms::deal`); or,
/// for a track with no rows, on the straights, 80 m or more past the line,
/// at least 200 m apart, up to three a lap, each four across the road.
fn place_boxes(track: &Track, rows: &[ItemRow]) -> Vec<ItemBox> {
    let len = track.length;
    let rows: Vec<(f32, u32, Vec<Option<Item>>)> = if rows.is_empty() {
        let mut at: Vec<f32> = Vec::new();
        let mut s = 80.0;
        while s < len - 60.0 && at.len() < 3 {
            // A straight: the road barely bends for 30 m either side.
            let straight = (-6..=6).all(|k| track.curve_at(s + k as f32 * 5.0).abs() < 1.0 / 90.0);
            if straight && at.last().is_none_or(|&r| s - r >= 200.0) {
                at.push(s);
                s += 200.0;
            } else {
                s += 10.0;
            }
        }
        at.into_iter().map(|s| (s, 4, Vec::new())).collect()
    } else {
        rows.iter().map(|r| (r.s, r.across.clamp(1, 8), r.kinds.iter().map(|k| Item::named(k)).collect())).collect()
    };
    let mut out = Vec::new();
    for (row, (s, across, kinds)) in rows.into_iter().enumerate() {
        let (p, d) = track.at(s);
        let right = Vec2::new(-d.y, d.x);
        let y = track.height_at(s).unwrap_or(0.0) + 0.9;
        let width = track.width_at(s);
        for k in 0..across {
            // Spread over the middle of the road, clear of the kerbs.
            let off = (k as f32 - (across - 1) as f32 * 0.5) * (width * 0.8 / across as f32);
            let q = p + right * off;
            let named = kinds.get(k as usize).copied().flatten();
            out.push(ItemBox {
                at: Vec3::new(q.x, y, q.y),
                item: named.unwrap_or(Item::Gun),
                fixed: named.is_some(),
                back: 0.0,
                row,
                unseen: 0.0,
                redrawn: false,
            });
        }
    }
    out
}

/// Kart `me` aims at the kart nearest the line `dir` from `from`, within
/// `cone` radians and `range` metres: the way to it, or None.
pub fn assist(poses: &[Pose], me: usize, from: Vec3, dir: Vec3, cone: f32, range: f32) -> Option<(usize, Vec3)> {
    poses
        .iter()
        .enumerate()
        .filter(|&(k, p)| k != me && p.on)
        .filter_map(|(k, p)| {
            let to = p.pos + Vec3::Y * 0.3 - from;
            let d = to.length();
            let way = to / d.max(1e-3);
            (d < range && way.dot(dir) > cone.cos()).then_some((k, way, way.dot(dir)))
        })
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(k, w, _)| (k, w))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On Ribstrand (banked, with jumps), a disc and a rocket fired along
    /// the road from all round the lap, on the line and off to each side,
    /// fly on over it for a second and a half without striking it: they
    /// ride over the road's own surface, ramps and banking included.
    #[test]
    #[ignore = "streams Ribstrand in: cargo test --release shells_clear_the_road -- --ignored --nocapture"]
    fn shells_clear_the_road() {
        let (store, track) = crate::vehicle::course::open("ribstrand");
        let disc = crate::combat::viewmodel::shell_of("disc");
        let shell = |pos: Vec3, vel: Vec3, look: usize| crate::combat::shot::Shell {
            pos,
            prev: pos,
            vel,
            gravity: 0.0,
            bounces: 0,
            keep: 0.0,
            self_hit: 0.0,
            bounced: false,
            fuse: f32::MAX,
            flown: 0.0,
            damage: 0.0,
            splash: None,
            tint: [1.0; 3],
            look,
            spin: 0.0,
            stick_s: 0.0,
            guide: 0.0,
            stuck: false,
            goo_r: 0.0,
            spoil: 0.0,
            lodge: 0.0,
            head_mult: 1.0,
            head: false,
            wake_m: 0.0,
            wake_push: 0.0,
            waked: 0,
            cell: [0; 3],
            face: Vec3::ZERO,
            fresh: false,
            back: false,
            pad: 0.0,
            cluster: None,
            by: 0,
        };
        let dt = 1.0 / 60.0;
        let (mut flights, mut struck) = (0, Vec::new());
        let mut s0 = 0.0;
        while s0 < track.length {
            let (c, d) = track.at(s0);
            let right = Vec2::new(-d.y, d.x);
            let Some(h) = track.height_at(s0) else {
                s0 += 10.0;
                continue;
            };
            for off in [-3.0, 0.0, 3.0] {
                for (look, speed) in [(disc.unwrap_or(usize::MAX), 40.0), (usize::MAX - 1, 55.0)] {
                    let at = c + right * off;
                    let mut sh = [shell(Vec3::new(at.x, h + 0.8, at.y), Vec3::new(d.x, 0.0, d.y) * speed, look)];
                    flights += 1;
                    for _ in 0..90 {
                        ride_road(&mut sh, &store, &track, disc, dt);
                        let s = &mut sh[0];
                        let step = s.vel * dt;
                        let len = step.length();
                        let pl = track.place(s.pos, None);
                        if pl.off.abs() > track.width_at(pl.s) * 0.5 {
                            // Run off the road on a bend: what it meets
                            // there is not the road.
                            break;
                        }
                        if let Some(hit) = store.ray(s.pos, step / len, len, |m| m != crate::world::material::AIR && !crate::world::store::passable(m)) {
                            struck.push((s0, off, Some(look) == disc, pl.s, pl.off, s.pos.y - track.height_at(pl.s).unwrap_or(0.0), hit.normal));
                            break;
                        }
                        s.pos += step;
                    }
                }
            }
            s0 += 10.0;
        }
        println!("{flights} flights, {} struck", struck.len());
        for (s0, off, is_disc, at, across, up, n) in struck.iter().take(20) {
            println!(
                "  {} from {s0:.0} m, {off:+} m across: struck at {at:.0} m, {across:+.1} m across, {up:.2} m over the line, face {n:?}",
                if *is_disc { "disc" } else { "rocket" }
            );
        }
        assert!(struck.is_empty(), "{} of {flights} flights struck the road", struck.len());
    }

    fn r() -> ItemRules {
        ItemRules::default()
    }

    /// The hull a hit of this much shooter damage takes.
    fn pts(damage: f32) -> f32 {
        damage * r().per_point()
    }

    fn hit(damage: f32, push: Vec3) -> Hit {
        Hit {
            who: 1,
            by: 2,
            damage,
            push,
            fling: push,
            head: false,
            blast: false,
            risky: false,
            look: None,
        }
    }

    /// A heavy hit spins a kart; another straight after doesn't; a shield
    /// turns every hit for all of its time, then is gone.
    #[test]
    fn heavy_hits_spin_once_and_shields_last() {
        let mut h = Harm::default();
        assert!(h.take(&r(), &hit(42.0, Vec3::ZERO), pts(42.0)).0);
        assert!(!h.take(&r(), &hit(42.0, Vec3::ZERO), pts(42.0)).0, "spun again inside the grace");
        let mut s = Harm {
            shield: r().shield_s,
            ..Default::default()
        };
        for _ in 0..3 {
            assert!(!s.take(&r(), &hit(42.0, Vec3::ZERO), pts(42.0)).0);
        }
        assert_eq!(s.damage, 0.0, "the shield let damage through");
        s.cool(&r(), r().shield_s + 0.1);
        assert!(s.take(&r(), &hit(42.0, Vec3::ZERO), pts(42.0)).0, "the shield outlasted its time");
    }

    /// Damage makes a kart blink for a moment, on and off; a hit the shield
    /// turns flares it and does not blink the kart.
    #[test]
    fn damage_blinks_and_a_turned_hit_flares() {
        let mut h = Harm::default();
        h.take(&r(), &hit(5.0, Vec3::ZERO), pts(5.0));
        let lit: Vec<bool> = (0..12)
            .map(|_| {
                h.cool(&r(), 1.0 / 60.0);
                h.flashing()
            })
            .collect();
        assert!(lit.contains(&true) && lit.contains(&false), "no blink: {lit:?}");
        h.cool(&r(), BLINK_SECS);
        assert!(!h.flashing(), "still blinking");
        let mut s = Harm {
            shield: r().shield_s,
            ..Default::default()
        };
        s.take(&r(), &hit(5.0, Vec3::ZERO), pts(5.0));
        assert!(s.turned > 0.0 && s.blink == 0.0);
    }

    /// A block breaks while the kart's nose is still a couple of metres
    /// short of it, so the kart never meets its voxels and stops dead.
    #[test]
    fn a_block_breaks_before_the_kart_reaches_it() {
        let (lib, _) = crate::library::Library::load(&crate::library::data_root());
        let pts: Vec<Vec2> = (0..400).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 400.0) * 60.0).collect();
        let mut arms = Arms::new(&lib, &Track::new(pts, 12.0), &[], r());
        let at = Vec3::new(10.0, 0.5, 0.0);
        let fwd = Vec3::X;
        arms.blocks.push(Block { at, voxels: Vec::new(), age: 0.0, by: 1, row: 1 });
        assert!(arms.run_into_block(0, at - fwd * 5.0, fwd).is_none(), "broke from 5 m back");
        assert!(arms.run_into_block(0, at - fwd * 3.0, fwd).is_some(), "still there 3 m short");
        assert!(arms.blocks.is_empty());
    }

    /// One block of a row hit, the other two go 0.05 s later, and not
    /// before; another kart's row beside it stays.
    #[test]
    fn a_row_goes_just_after_one_of_it_is_hit() {
        let (lib, _) = crate::library::Library::load(&crate::library::data_root());
        let pts: Vec<Vec2> = (0..400).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 400.0) * 60.0).collect();
        let mut arms = Arms::new(&lib, &Track::new(pts, 12.0), &[], r());
        for i in 0..BLOCK_ROW {
            let at = Vec3::new(10.0, 0.5, (i as f32 - 1.0) * BLOCK_GAP);
            arms.blocks.push(Block { at, voxels: Vec::new(), age: 3.0, by: 1, row: 7 });
            arms.blocks.push(Block { at: at + Vec3::X * 2.0, voxels: Vec::new(), age: 3.0, by: 2, row: 8 });
        }
        assert!(arms.run_into_block(0, Vec3::new(9.0, 0.5, 0.0), Vec3::X).is_some());
        assert_eq!(arms.blocks.len(), 5);
        arms.age_blocks(0.03);
        assert_eq!(arms.blocks.len(), 5, "the row went before 0.05 s");
        arms.age_blocks(0.03);
        assert_eq!(arms.blocks.len(), 3, "the row outlasted 0.05 s");
        assert!(arms.blocks.iter().all(|b| b.by == 2), "another kart's row went with it");
    }

    #[test]
    fn a_disc_never_spins_a_kart() {
        let mut h = Harm::default();
        for _ in 0..6 {
            assert!(!h.graze(&r(), 1.0).0);
        }
        assert!((h.damage - 6.0 * r().hull_disc).abs() < 1e-4, "{}", h.damage);
        assert!(h.graze(&r(), 1.0).0, "a disc that wrecks a kart spins it");
        let mut one = Harm::default();
        one.graze(&r(), 1.0);
        assert!((one.damage - r().hull_disc).abs() < 1e-6);
        assert_eq!(one.heat, 0.0, "a disc builds nothing toward a spin");
    }

    /// A rocket's hit and blast take 25 hull. Enough hits wreck the kart:
    /// a spin, no more damage while it lasts, then patched up to half.
    #[test]
    fn damage_adds_up_to_a_wreck() {
        let mut h = Harm::default();
        h.take(&r(), &hit(30.4, Vec3::ZERO), pts(30.4));
        h.take(&r(), &hit(65.6, Vec3::ZERO), pts(65.6));
        assert!((h.damage - 25.0).abs() < 1e-3, "{}", h.damage);
        h.hurt(&r(), -r().hull_repair);
        assert_eq!(h.damage, 0.0);
        for _ in 0..3 {
            h.take(&r(), &hit(96.0, Vec3::ZERO), pts(96.0));
        }
        assert!(h.wreck <= 0.0 && h.wear() == 3, "{} {}", h.damage, h.wear());
        assert!(h.take(&r(), &hit(96.0, Vec3::ZERO), pts(96.0)).0, "the last hit didn't wreck it");
        assert_eq!(h.hull(), 0.0);
        assert!(h.wreck > 0.0 && h.spin > 0.0);
        assert!(!h.hurt(&r(), 10.0), "wrecked twice");
        for _ in 0..200 {
            h.cool(&r(), 0.01);
        }
        assert_eq!(h.hull(), r().wreck_mend);
        assert_eq!(h.wear(), 2);
    }

    /// A rocket's shell and blast take its hull once between them, in
    /// either order; a second rocket after the window takes it again. The
    /// gun's rounds go by their damage.
    #[test]
    fn a_rocket_is_one_blow() {
        let r = r();
        let mut h = Harm::default();
        let shell = h.hull_of(&r, &hit(30.4, Vec3::ZERO), Item::Rocket);
        let blast = h.hull_of(&r, &hit(65.6, Vec3::ZERO), Item::Rocket);
        assert_eq!((shell, blast), (r.hull_rocket, 0.0));
        h.cool(&r, 0.5);
        assert_eq!(h.hull_of(&r, &hit(65.6, Vec3::ZERO), Item::Rocket), r.hull_rocket);
        assert!((h.hull_of(&r, &hit(3.85, Vec3::ZERO), Item::Gun) - 1.0).abs() < 0.01);
        let mut s = Harm { shield: 5.0, ..Default::default() };
        s.hull_of(&r, &hit(30.4, Vec3::ZERO), Item::Rocket);
        assert_eq!(s.blow, 0.0, "a turned rocket held the window open");
    }

    /// The hull lost costs little speed until it is half gone, and
    /// `damage_max` once it is all gone.
    #[test]
    fn speed_lost_curves() {
        let r = r();
        assert_eq!(r.speed_lost(0.0), 0.0);
        assert!(r.speed_lost(25.0) < r.damage_max * 0.1);
        assert!(r.speed_lost(50.0) < r.damage_max * 0.3);
        assert!(r.speed_lost(80.0) > r.damage_max * 0.6);
        assert!((r.speed_lost(HULL) - r.damage_max).abs() < 1e-6);
    }

    fn spot(x: f32, row: usize, fixed: bool) -> ItemBox {
        ItemBox {
            at: Vec3::new(x, 0.0, 0.0),
            item: Item::Goo,
            fixed,
            back: 0.0,
            row,
            unseen: 0.0,
            redrawn: false,
        }
    }

    fn bare(boxes: Vec<ItemBox>) -> Arms {
        let (lib, _) = Library::load(&crate::library::data_root());
        Arms::with(fires(&lib, &r()), boxes, Vec::new(), false, r())
    }

    /// Any item can come up for any place, and when the leader and the last
    /// kart draw from one pool turn about, the last kart gets more of the
    /// good items.
    #[test]
    fn karts_further_back_get_better_items() {
        let mut arms = bare(Vec::new());
        arms.seed = 77;
        let (mut lead, mut last) = ([0; Item::ALL.len()], [0; Item::ALL.len()]);
        for _ in 0..1000 {
            for (back, n) in [(0.0, &mut lead), (1.0, &mut last)] {
                let item = arms.draw(back, &[]);
                n[Item::ALL.iter().position(|&i| i == item).unwrap()] += 1;
            }
        }
        let good = |n: &[i32]| -> i32 { Item::ALL.iter().zip(n).filter(|(i, _)| matches!(i, Item::Rocket | Item::Boost | Item::Overdrive)).map(|(_, c)| c).sum() };
        for n in [&lead, &last] {
            assert!(n.iter().all(|&c| c > 0), "an item never comes up: {n:?}");
        }
        assert!(good(&lead) * 3 < good(&last) * 2, "lead {} good, last {}", good(&lead), good(&last));
    }

    /// Every item comes up in every deck of the pool, and never more often
    /// than its cards.
    #[test]
    fn the_pool_deals_every_item_each_deck() {
        let mut arms = bare(Vec::new());
        let deck: usize = Item::ALL.iter().map(|i| i.cards()).sum();
        assert!((25..=45).contains(&deck), "a deck of {deck}");
        let drawn: Vec<Item> = (0..deck).map(|_| arms.draw(0.5, &[])).collect();
        for i in Item::ALL {
            let n = drawn.iter().filter(|&&d| d == i).count();
            // The first deck can lend a few of the window to the second.
            assert!(n + WINDOW >= i.cards() && n <= i.cards() + WINDOW, "{i:?} came up {n} times of {}", i.cards());
        }
    }

    /// The boxes of one row hold different items.
    #[test]
    fn a_row_holds_different_items() {
        let mut arms = bare((0..4).map(|k| spot(k as f32, 0, false)).collect());
        for seed in 0..50 {
            arms.deal(seed);
            let items: Vec<Item> = arms.boxes.iter().map(|b| b.item).collect();
            for (a, x) in items.iter().enumerate() {
                assert!(!items[a + 1..].contains(x), "seed {seed}: {items:?}");
            }
        }
    }

    /// A box nobody can see goes back to the pool and is filled again for
    /// the kart coming, once; a box a kart can see never changes.
    #[test]
    fn a_box_out_of_sight_is_filled_again_and_one_in_sight_is_not() {
        let mut arms = bare(vec![spot(0.0, 0, false), spot(1000.0, 1, false)]);
        arms.deal(5);
        // A kart just short of the first box, looking at it.
        arms.poses = vec![Pose { pos: Vec3::new(-50.0, 0.0, 0.0), fwd: Vec3::X, on: true, ..Default::default() }];
        let asked = std::cell::RefCell::new(Vec::new());
        let held = arms.boxes[0].item;
        for _ in 0..30 {
            arms.boxes_taken(0.1, |_, _| false, |i| {
                asked.borrow_mut().push(i);
                1.0
            });
        }
        assert_eq!(arms.boxes[0].item, held, "a box in sight changed");
        assert_eq!(*asked.borrow(), vec![1], "the far box was filled again {} times", asked.borrow().len());
        // Turned away: the first box goes back too.
        arms.poses[0].fwd = Vec3::NEG_X;
        arms.poses[0].pos = Vec3::new(-100.0, 0.0, 0.0);
        for _ in 0..30 {
            arms.boxes_taken(0.1, |_, _| false, |i| {
                asked.borrow_mut().push(i);
                1.0
            });
        }
        assert_eq!(*asked.borrow(), vec![1, 0]);
    }

    /// A taken pickup is filled when it comes back, for the kart it is told
    /// is next, and not before; one the track names stays as it is.
    #[test]
    fn a_pickup_is_rolled_as_it_comes_back() {
        let mut arms = bare(vec![spot(0.0, 0, false), spot(100.0, 1, true)]);
        let asked = std::cell::RefCell::new(Vec::new());
        let mut seen = Vec::new();
        for _ in 0..200 {
            arms.poses = vec![
                Pose { on: true, ..Default::default() },
                Pose {
                    pos: Vec3::new(100.0, 0.0, 0.0),
                    on: true,
                    ..Default::default()
                },
            ];
            let next = |i: usize| {
                asked.borrow_mut().push(i);
                1.0
            };
            let took = arms.boxes_taken(0.1, |_, _| true, next);
            assert_eq!(took.len(), 2);
            assert_eq!(took[1].1, Item::Goo, "the named pickup was rolled");
            seen.push(took[0].1);
            assert_eq!(asked.borrow().len(), 2 * (seen.len() - 1), "rolled while standing");
            // Nobody near until just before they are back.
            arms.poses.clear();
            arms.boxes_taken(r().pickup_back_s - 0.05, |_, _| true, |_| panic!("rolled before it was back"));
        }
        assert!(seen.iter().any(|i| *i != seen[0]), "always the same item");
    }

    /// Light hits slow a kart, and enough of them close together spin it.
    #[test]
    fn a_burst_of_light_hits_spins() {
        let mut h = Harm::default();
        let mut spun = false;
        for _ in 0..20 {
            let (s, slow, _) = h.take(&r(), &hit(3.85, Vec3::ZERO), pts(3.85));
            spun |= s;
            if !s {
                assert!(slow > 0.0);
            }
            h.cool(&r(), 1.0 / 18.0);
        }
        assert!(spun, "twenty rounds in a second didn't spin it");
        // Spread out, they never do.
        let mut h = Harm::default();
        for _ in 0..40 {
            assert!(!h.take(&r(), &hit(3.85, Vec3::ZERO), pts(3.85)).0);
            h.cool(&r(), 0.5);
        }
    }

    /// A blast's push is flattened and capped.
    #[test]
    fn a_knock_is_flat_and_capped() {
        let mut h = Harm::default();
        let (_, _, k) = h.take(&r(), &hit(5.0, Vec3::new(30.0, 20.0, 0.0)), pts(5.0));
        assert_eq!(k.y, 0.0);
        assert!((k.length() - r().knock_max).abs() < 1e-4);
    }

    /// A kart off to one side is not aimed at; one near the line is.
    #[test]
    fn assist_picks_the_kart_near_the_line() {
        let poses = [
            Pose {
                pos: Vec3::ZERO,
                on: true,
                ..Default::default()
            },
            Pose {
                pos: Vec3::new(1.0, 0.0, -20.0),
                on: true,
                ..Default::default()
            },
            Pose {
                pos: Vec3::new(15.0, 0.0, -20.0),
                on: true,
                ..Default::default()
            },
        ];
        let got = assist(&poses, 0, Vec3::ZERO, Vec3::NEG_Z, 8f32.to_radians(), 40.0);
        assert_eq!(got.map(|g| g.0), Some(1));
    }

    /// Every item has its row, in `Item::ALL`'s order, and is found again by
    /// the name data files use, which is also the name serde reads. The
    /// lists are written out here as they were before the table, so a row
    /// moved, renamed or given a fire mode by mistake fails.
    #[test]
    fn every_item_has_its_row() {
        use Item::*;
        let all = [Gun, Rocket, Goo, Block, Disc, Boost, Shield, Overdrive, Repair, Well, Ripple, Rail];
        let keys = ["gun", "rocket", "goo", "block", "disc", "boost", "shield", "overdrive", "repair", "well", "ripple", "rail"];
        assert_eq!(Item::ALL, all);
        assert_eq!(Item::WEAPONS, [Gun, Rocket, Goo, Block, Disc]);
        assert_eq!(ROWS.len(), Item::ALL.len());
        for (n, i) in Item::ALL.into_iter().enumerate() {
            assert_eq!(i as usize, n, "{i:?} is out of place");
            assert!(std::ptr::eq(i.row(), &ROWS[n]));
            assert_eq!(i.key(), keys[n]);
            assert_eq!(Item::named(i.key()), Some(i));
            assert_eq!(serde_json::from_value::<Item>(serde_json::json!(i.key())).ok(), Some(i), "serde reads {i:?} by another name");
            assert_eq!(i.fire().is_some(), Item::WEAPONS.contains(&i));
            let (lead, last) = i.row().odds;
            assert!(lead > 0.0 && last > 0.0, "{i:?} can never come up");
            assert_eq!(i.held(), i == Gun);
            assert_eq!(i.row().carried, i != Repair);
        }
        assert_eq!(Item::named("GUN"), None);
        assert_eq!(Item::named("gravity well"), None);
    }

    /// The shooter's weapons are all there to take the race's from, and the
    /// rocket outruns a boosting kart.
    #[test]
    fn the_race_fires_come_from_the_library() {
        let (lib, _) = Library::load(&crate::library::data_root());
        let f = fires(&lib, &r());
        assert_eq!(f.len(), Item::WEAPONS.len());
        assert!(f[1].guide > 0.0, "the rocket isn't guided");
        assert!(f[1].speed > 40.0);
        assert!(f[2].goo_r > 0.0, "the goo lays no sludge");
        assert!(f[3].spoil_r > 0.0, "the block lays no spoil");
        assert!(f[4].bounces > 0, "the disc doesn't bounce");
    }
}
