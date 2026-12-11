//! What a race goes by: the numbers its items use, and the blocks karts drop.
//! The items themselves are in race/arms.rs.

/// The numbers the items and weapons go by, from the race game's `items`
/// block (`library/games/race.json`, src/games.rs). Anything the block
/// leaves out is the value here, which the file restates.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ItemRules {
    /// Seconds a taken pickup takes to come back.
    pub pickup_back_s: f32,
    /// What one pickup gives: rounds of the gun, blocks, discs. The rest
    /// are one use each.
    pub gun_rounds: u32,
    pub blocks: u32,
    pub discs: u32,
    /// A hit of this much of the shooter's damage spins a kart, and so do
    /// light hits adding up to `heat_spin`, which cool at `heat_cool` a
    /// second. A light hit takes `slow_per_hit` m/s off.
    pub spin_at: f32,
    pub heat_spin: f32,
    pub heat_cool: f32,
    pub slow_per_hit: f32,
    /// Seconds a spin lasts, the seconds after it before another can, and
    /// the share of its speed a spun kart keeps.
    pub spin_s: f32,
    pub spin_grace_s: f32,
    pub spin_keep: f32,
    /// The most a blast's push knocks a kart, m/s.
    pub knock_max: f32,
    /// A kart that runs over a block keeps this share of its speed, and is
    /// thrown up at this many m/s: a rattle and a bounce, not a stop. For
    /// `block_slow_s` after, it is held to `block_slow_top` of its top speed.
    /// These (and `block_damage`) are a whole row's worth: a block is
    /// dropped as a row of three across the kart, and each block costs half
    /// of the speed lost, the seconds held slow and the damage
    /// (`race::arms::BLOCK_SHARE`), so a kart that clips two takes it all.
    pub block_keep: f32,
    pub block_hop: f32,
    pub block_slow_s: f32,
    pub block_slow_top: f32,
    /// Seconds of shield (it turns every hit, and animals don't slow the
    /// kart), of overdrive, of the BOOST
    /// item and of a boost pad. Overdrive raises top speed by
    /// `overdrive_top` and pushes toward it at `overdrive_push` m/s².
    pub shield_s: f32,
    pub overdrive_s: f32,
    pub overdrive_top: f32,
    pub overdrive_push: f32,
    pub boost_s: f32,
    pub pad_s: f32,
    /// A pad's kick as a multiple of a full drift's (the BOOST item's is
    /// 1.5, `ITEM_KICK` in lur_modes race/mod.rs).
    pub pad_kick: f32,
    /// The small boost on Shift with nothing carried: seconds of it, and
    /// seconds to refill.
    pub small_boost_s: f32,
    pub small_boost_refill_s: f32,
    /// Damage as older builds count it, a share of a kart's speed: kept so
    /// race.json still reads. This build counts hull points (`hull_*`) and
    /// uses only `damage_max`, the share of top speed, power and drive
    /// force a kart has lost by the time its hull is gone.
    pub damage_max: f32,
    pub rocket_damage: f32,
    pub block_damage: f32,
    pub disc_damage: f32,
    pub repair: f32,
    /// Hull points, out of `HULL`, each hit takes: a rocket (its shell and
    /// blast count once between them), goo the same way, a whole row of
    /// blocks, a disc, a ram dash that lands. Other hits (the gun's rounds)
    /// take their shooter damage against a rocket's 96. A wrench
    /// gives back `hull_repair`, a rail `hull_rail` a second. None of these
    /// are in race.json, whose older readers refuse a key they don't know.
    pub hull_rocket: f32,
    pub hull_goo: f32,
    pub hull_block: f32,
    pub hull_disc: f32,
    pub hull_ram: f32,
    pub hull_repair: f32,
    pub hull_rail: f32,
    /// How the speed lost grows with the hull lost: `damage_max` times
    /// (lost / HULL) to this power, so a scratched kart is barely slower
    /// and one nearly wrecked is a good deal slower.
    pub hull_curve: f32,
    /// A hit on a kart further round the race than the hitter's does this
    /// much of itself (shown as the plain number all the same).
    pub hull_ahead: f32,
    /// A kart behind the leader mends this many points a second at
    /// `regen_gap_s` or more behind it, less the closer it is, and none in
    /// the lead; not for `regen_wait_s` after taking a hit.
    pub regen_max: f32,
    pub regen_gap_s: f32,
    pub regen_wait_s: f32,
    /// A kart whose hull runs out is wrecked: it spins for `wreck_s`, keeps
    /// `wreck_keep` of its speed, and comes out patched up to `wreck_mend`
    /// hull points.
    pub wreck_s: f32,
    pub wreck_keep: f32,
    pub wreck_mend: f32,
    /// The mending dash, the other button with nothing carried: the hull
    /// points it gives back, on the ram dash's cooldown.
    pub mend: f32,
    /// The shooter's weapons retuned for karts (`fires`): the gun's reach
    /// and spread, the rocket's speed, fuse and blast push, the disc's speed.
    pub gun_range: f32,
    pub gun_spread_deg: f32,
    pub rocket_speed: f32,
    pub rocket_fuse_s: f32,
    pub rocket_push: f32,
    pub disc_speed: f32,
    /// The goo glob's radius, metres: a kart that comes this near it sets it
    /// off. Not in race.json, whose older readers refuse a key they don't know.
    pub goo_r: f32,
    /// The gravity well: seconds after it lands before it pulls, seconds it
    /// pulls for, how far it reaches, metres, and its pull at the middle,
    /// m/s² (a kart's tyres hold about 22 sideways, so it drags a kart off
    /// its line rather than stopping it).
    pub well_arm_s: f32,
    pub well_s: f32,
    pub well_radius: f32,
    pub well_pull: f32,
    /// The terrain ripple: how fast its crest runs up the road, m/s, how
    /// far it goes, metres, and how hard it throws a kart up, m/s.
    pub ripple_speed: f32,
    pub ripple_range: f32,
    pub ripple_lift: f32,
    /// The slipstream rail: seconds it lasts, metres of it ahead of its kart
    /// and behind (the wake karts behind can ride), and how far off the line
    /// a kart can be and still be on it. Riding it raises top speed by
    /// `rail_top`, pushing toward it at `rail_push` m/s², breaks blocks
    /// without harm and mends `rail_heal` of damage a second.
    pub rail_s: f32,
    pub rail_ahead: f32,
    pub rail_behind: f32,
    pub rail_half: f32,
    pub rail_top: f32,
    pub rail_push: f32,
    pub rail_heal: f32,
    /// The ram dash, what a kart carrying nothing has on the item button:
    /// seconds between uses, its kick sideways and its lunge forward, m/s,
    /// and for `dash_s` after, a kart it meets is shoved `dash_shove` m/s
    /// the way it was going.
    pub dash_cool: f32,
    pub dash_side: f32,
    pub dash_lunge: f32,
    pub dash_s: f32,
    pub dash_shove: f32,
    /// The slipstream (race/feel.rs): how far behind a kart it reaches,
    /// metres, pushing in full up to `draft_full` behind and easing off to
    /// `draft_edge` of that at `draft_back`. Behind a kart that is itself
    /// in a slipstream or on a rail it reaches `chain_side` metres either
    /// side of the line and pushes `chain_push` times as hard. Pulled out
    /// of one, a kart keeps its push for `sling_s`, fading to nothing.
    /// Not in race.json: a key an older build doesn't know stops it
    /// reading the file.
    pub draft_back: f32,
    pub draft_full: f32,
    pub draft_edge: f32,
    pub chain_side: f32,
    pub chain_push: f32,
    pub sling_s: f32,
}

impl Default for ItemRules {
    fn default() -> ItemRules {
        ItemRules {
            pickup_back_s: 2.4,
            gun_rounds: 45,
            blocks: 2,
            discs: 4,
            spin_at: 20.0,
            heat_spin: 50.0,
            heat_cool: 12.0,
            slow_per_hit: 0.38,
            spin_s: 0.9,
            spin_grace_s: 1.5,
            spin_keep: 0.5,
            knock_max: 6.0,
            block_keep: 0.8,
            block_hop: 1.2,
            block_slow_s: 1.5,
            block_slow_top: 0.6,
            shield_s: 11.0,
            overdrive_s: 4.5,
            overdrive_top: 1.06,
            overdrive_push: 8.0,
            boost_s: 1.8,
            pad_s: 2.88,
            pad_kick: 2.0,
            small_boost_s: 1.2,
            small_boost_refill_s: 8.0,
            damage_max: 0.15,
            rocket_damage: 0.02,
            block_damage: 0.03,
            disc_damage: 0.025,
            repair: 0.05,
            hull_rocket: 25.0,
            hull_goo: 15.0,
            hull_block: 24.0,
            hull_disc: 15.0,
            hull_ram: 8.0,
            hull_repair: 35.0,
            hull_rail: 6.0,
            hull_curve: 2.0,
            hull_ahead: 1.1,
            regen_max: 2.0,
            regen_gap_s: 8.0,
            regen_wait_s: 2.5,
            wreck_s: 1.6,
            wreck_keep: 0.3,
            wreck_mend: 50.0,
            mend: 8.0,
            gun_range: 250.0,
            gun_spread_deg: 2.0,
            rocket_speed: 55.0,
            rocket_fuse_s: 6.0,
            rocket_push: 6.0,
            disc_speed: 65.0,
            goo_r: 1.2,
            well_arm_s: 0.5,
            well_s: 4.0,
            well_radius: 18.0,
            well_pull: 50.0,
            ripple_speed: 65.0,
            ripple_range: 260.0,
            ripple_lift: 11.0,
            rail_s: 7.0,
            rail_ahead: 90.0,
            rail_behind: 60.0,
            rail_half: 1.6,
            rail_top: 1.22,
            rail_push: 8.0,
            rail_heal: 0.01,
            dash_cool: 5.0,
            dash_side: 9.0,
            dash_lunge: 6.0,
            dash_s: 0.35,
            dash_shove: 8.0,
            draft_back: 16.0,
            draft_full: 8.0,
            draft_edge: 0.25,
            chain_side: 3.0,
            chain_push: 1.25,
            sling_s: 0.75,
        }
    }
}

/// The hull points a kart starts a race with.
pub const HULL: f32 = 100.0;

impl ItemRules {
    /// The hull points a point of the shooter's damage takes: a rocket's hit
    /// and blast together come to about 96.
    pub fn per_point(&self) -> f32 {
        self.hull_rocket / 96.0
    }

    /// The share of its top speed, power and drive force a kart has lost
    /// with `lost` hull points gone.
    pub fn speed_lost(&self, lost: f32) -> f32 {
        self.damage_max * (lost / HULL).clamp(0.0, 1.0).powf(self.hull_curve)
    }
}

/// How many colours of kart there are.
pub const KARTS: usize = 8;

/// The material of the blocks each kart drops in a race, in its body colour
/// (`library/materials/`). Every world with a race reaches them
/// (`worldload::reach`).
pub const KART_BLOCKS: [&str; KARTS] = [
    "kart_block_red",
    "kart_block_blue",
    "kart_block_green",
    "kart_block_yellow",
    "kart_block_purple",
    "kart_block_orange",
    "kart_block_cyan",
    "kart_block_pink",
];
