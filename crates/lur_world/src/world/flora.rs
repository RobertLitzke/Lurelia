//! Plant growth forms and placement rules: the verbs that library plants and
//! biome entries choose from. A growth form turns a plant's parameters into a
//! tree the generator can draw; a placement rule decides where in its biome a
//! plant or a natural feature (a boulder, a fallen log) appears.

use crate::world::fields::Water;
use crate::world::material::Mat;
use super::canopy::Blob;
use super::fields::{World, CELL};
use super::gen::{Tree, TreeKind};
use super::noise::{fbm2, hash2, hash32, unit, Rng};
use crate::util::{bilinear, lerp_range, name_key};
use super::season::{Leaf, Turn};
use crate::library::{Library, MorphPick, Op, Placement, PlantDef, Worn};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// A "branching" tree's dome when its library entry gives none: most of the
/// way to one full crown over the limbs (2026-11-08; 0 was separate clumps,
/// which read as too fragmented).
pub const DOME: f32 = 0.8;
/// Trunks of 0.25 m radius and up drawn a quarter thicker, but none past
/// 0.9 m unless the library already asked for more (the great oaks).
fn thicker(r: f32) -> f32 {
    if r >= 0.25 {
        (r * 1.25).min(r.max(0.9))
    } else {
        r
    }
}

crate::util::named! {
    /// The growth form a library plant names (`form`): the verb that draws it.
    pub enum Form {
        Broad = "broad",
        Birch = "birch",
        Conifer = "conifer",
        Columnar = "columnar",
        Spiral = "spiral",
        Shrub = "shrub",
        Snag = "snag",
        Umbrella = "umbrella",
        Weeping = "weeping",
        Sapling = "sapling",
        Branching = "branching",
        Herb = "herb",
        Vine = "vine",
        Crust = "crust",
        Canes = "canes",
        Cactus = "cactus",
        Kelp = "kelp",
        Pads = "pads",
        Bamboo = "bamboo",
        Gnarled = "gnarled",
        Mangrove = "mangrove",
        // Coral and sponges (`coral`, docs/UNDERWATER.md): water plants like
        // kelp, but their height is their own, not a share of the water.
        CoralBranch = "coral_branch",
        CoralAntler = "coral_antler",
        CoralTable = "coral_table",
        CoralMound = "coral_mound",
        CoralPlate = "coral_plate",
        CoralFinger = "coral_finger",
        SeaFan = "sea_fan",
        Sponge = "sponge",
    }
}

impl Form {
    /// The coral forms: grown on the bed under water (`water_depth`) at their
    /// own size, unlike kelp, which reaches up a share of the water over it.
    pub fn is_coral(self) -> bool {
        matches!(
            self,
            Form::CoralBranch | Form::CoralAntler | Form::CoralTable | Form::CoralMound | Form::CoralPlate | Form::CoralFinger | Form::SeaFan | Form::Sponge
        )
    }
}

crate::util::named! {
    /// How a biome places a plant or a feature (`placement.verb`).
    pub enum PlaceVerb {
        Scatter = "scatter",
        Clustered = "clustered",
        Edge = "edge",
        Riparian = "riparian",
        Gradient = "gradient",
        Ring = "ring",
        Lone = "lone",
    }
}

/// Which of a biome's plants, features or collectibles a seed is for. `mul`
/// keeps the uses of this apart from each other. A world on the first seed
/// scheme (`v1`, WorldDef::seeds_v1) keys by the index, as it was laid out
/// with; every other world keys by the name, so adding a plant to a biome
/// leaves the rest of them where they stood.
fn use_key(v1: bool, ui: usize, name: &str, mul: u32) -> u32 {
    let k = if v1 { ui as u32 } else { name_key(name) };
    k.wrapping_mul(mul)
}

/// Which patch of ground (x, z) falls in, for patches about `blob_m` across:
/// the nearest of one jittered point per cell, so the edges are irregular
/// rather than a grid. The hash of the patch, never 0.
///
/// A plant's coat is drawn per patch, not per plant: a cluster of wisteria is
/// one colour and the next along is another, and a meadow's grasses lie in
/// blobs instead of speckling three greens over each other.
pub fn blob(x: f32, z: f32, blob_m: f32, seed: u32) -> u32 {
    let m = blob_m.max(1.0);
    let (cx, cz) = ((x / m).floor() as i32, (z / m).floor() as i32);
    let mut best = (f32::INFINITY, 1u32);
    for dz in -1..=1 {
        for dx in -1..=1 {
            let (gx, gz) = (cx + dx, cz + dz);
            let h = hash2(gx, gz, seed);
            let (px, pz) = ((gx as f32 + unit(h)) * m, (gz as f32 + unit(hash32(h ^ 0x5bd1))) * m);
            let d = (px - x) * (px - x) + (pz - z) * (pz - z);
            if d < best.0 {
                best = (d, h | 1);
            }
        }
    }
    best.1
}

/// The coat plant `pi` wears at (x, z), and the materials that go with it.
/// `pick` is the biome's `morph`, which stands in for the plant's own
/// weights where it has one.
pub fn coat_at(lib: &Library, pi: usize, pick: Option<&MorphPick>, x: f32, z: f32, seed: u32) -> Worn {
    let coats = lib.plant_coats(pi);
    if coats.is_empty() {
        return Worn::default();
    }
    let shares: Vec<f32> = match pick {
        None => coats.iter().map(|c| c.share).collect(),
        Some(MorphPick::One(n)) => coats.iter().map(|c| if &c.name == n { 1.0 } else { 0.0 }).collect(),
        Some(MorphPick::Weights(w)) => coats.iter().map(|c| w.get(&c.name).copied().unwrap_or(0.0).max(0.0)).collect(),
    };
    let h = blob(x, z, lib.plants[pi].morph_blob_m, seed ^ (pi as u32).wrapping_mul(0x9e37_79b9));
    // Both draws come from the patch, so its shade is as steady as its colour.
    let Some((which, at)) = crate::variety::pick_coat(&shares, unit(h), unit(hash32(h ^ 0x5d1e)), |i| coats[i].shades) else {
        return Worn::default();
    };
    let shades = coats[which].shades.max(1);
    let k = if shades <= 1 { 0 } else { (at * (shades - 1) as f32).round() as u32 };
    lib.worn(pi, which, k)
}

/// Grow one plant at `base` (ground point) from its library entry.
///
/// A plant is always grown in full summer leaf and in flower, whatever the
/// year is doing: the season is put on afterwards, by `dress`, because the
/// world turns while the plants stay where they were grown.
pub fn grow(lib: &Library, p: &PlantDef, base: Vec3, seed: u32, worn: Worn) -> Tree {
    let mut rng = Rng::walker(seed);
    let mut rnd = || rng.unit();
    // Each colour slot in the coat this one is wearing, or the plant's own.
    let slot = |name: &str, own: Option<&String>| worn.get(name).or_else(|| own.and_then(|m| lib.material(m)));
    let bark = slot("bark", Some(&p.bark)).unwrap_or(super::material::BARK);
    let mut leaf = slot("leaf", p.leaf.as_ref()).unwrap_or(0);
    // A draw for a plant that turns in autumn, as there always was: taking
    // it out would reshape every such tree.
    if p.autumn.is_some() {
        rnd();
    }
    // The colour it will wear in autumn, kept rather than used: `dress` puts
    // it on when the year reaches this tree.
    let autumn = p.autumn.as_ref().and_then(|_| slot("autumn", p.autumn.as_ref())).unwrap_or(0);
    let height = lerp_range(p.height, rnd());
    // Herbs (ferns, fireweed) are drawn as sprites from one marker voxel of the
    // leaf material (gen.rs draw_tree, mesh/sprites.rs Rule::Herb): no trunk.
    let trunk_r = if matches!(p.form, Form::Herb | Form::Kelp) { 0.0 } else { thicker(lerp_range(p.trunk_radius, rnd())) };
    let crown = lerp_range(p.crown_radius, rnd());
    let mut blobs: Vec<Blob> = Vec::new();
    let mut branches: Vec<(Vec3, Vec3, f32)> = Vec::new();
    // Grown in flower whatever the season; `dress` takes the blossom off
    // again outside the plant's own flowering season (`flower_seasons`).
    let flower = slot("flower", p.flower.as_ref());
    let stems = p.stems.unwrap_or([10.0, 16.0]);
    let (kind, trunk_h, canopy_lo) = match p.form {
        // A palm (`palm`) whatever its form: old builds, which know no
        // `palm`, draw its form instead (an umbrella).
        _ if p.palm.is_some() => {
            let pd = p.palm.as_ref().unwrap();
            let rachis = pd.rachis.as_ref().and_then(|m| lib.material(m)).unwrap_or(bark);
            palm(pd, &mut rnd, base, height, trunk_r, crown, bark, rachis, &mut blobs, &mut branches)
        }
        Form::Canes if p.paddles.is_some() => paddles(p.paddles.as_ref().unwrap(), p, &mut rnd, base, height, trunk_r, crown, flower, &mut blobs, &mut branches),
        Form::Canes => {
            // Ocotillo: long whip-like canes fanning up and out from one root
            // crown, curving outward toward their tips, each tipped with a
            // narrow flame of flowers (`flower`).
            //
            // With `canopy: "tufts"` it is a thorny shrub instead (sea
            // buckthorn): stiff canes rising nearly upright and arching out
            // near the top, set with short spurs, small tufts of leaf on the
            // upper half and berries (`flower`) crowded along the stems.
            let n = lerp_range(stems, rnd()).round().max(3.0) as usize;
            // A shrub's canes may be thinner than a voxel: they are drawn as
            // tubes along their own lines (mesh/lean.rs).
            let thin = p.canopy == Some(Canopy::Tufts);
            let r = trunk_r.max(if thin { 0.05 } else { 0.1 });
            let a0 = rnd() * TAU;
            if thin {
                let lean = p.cane_lean.unwrap_or(0.3);
                // Leaf tufts, spurs and berries are a buckthorn's; a shrub
                // lower than one shrinks them with it.
                let sz = (height / 2.2).clamp(0.45, 1.0);
                let spurs = p.cane_spurs.unwrap_or(0.4);
                // A tuft smaller than this meshes to nothing.
                const LEAF_MIN: f32 = 0.22;
                let leafy = p.cane_leaves.unwrap_or(1.0);
                for k in 0..n {
                    let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.9;
                    let horiz = Vec3::new(az.cos(), 0.0, az.sin());
                    let side = Vec3::new(-horiz.z, 0.0, horiz.x);
                    let tilt0 = 0.1 + rnd() * lean;
                    // Arching: the bend grows toward the tip.
                    let bend = match p.cane_bend {
                        Some(b) => b * (0.5 + rnd()),
                        None => 0.04 + rnd() * 0.07,
                    };
                    let len = height * (0.65 + 0.35 * rnd());
                    let segs = 7;
                    // Feet spread through the clump, so the canes stand apart.
                    let mut at = base + horiz * crown * (0.15 + 0.45 * rnd()) + Vec3::Y * 0.1;
                    for s in 0..segs {
                        let tilt = tilt0 + bend * (s * s) as f32 * 0.25;
                        let d = (Vec3::Y * tilt.cos() + horiz * tilt.sin()) * (len / segs as f32);
                        let end = at + d;
                        let rs = r * (1.0 - 0.45 * s as f32 / segs as f32);
                        branches.push((at, end, rs));
                        let up = s as f32 / segs as f32;
                        if s >= 2 {
                            // A spur off to one side, angled up.
                            if rnd() < spurs {
                                let sg = if rnd() < 0.5 { -1.0 } else { 1.0 };
                                let from = at.lerp(end, rnd());
                                let tip = from + (side * sg * 0.8 + horiz * 0.4 + Vec3::Y * 0.9).normalize() * (0.35 + 0.45 * rnd()) * sz;
                                branches.push((from, tip, rs * 0.7));
                                if up > 0.4 && rnd() < leafy {
                                    blobs.push(Blob::ball(tip, ((0.2 + 0.1 * rnd()) * sz).max(LEAF_MIN)));
                                }
                            }
                            // Berries packed round the stem.
                            if flower.is_some() && !p.flower_tips {
                                let berries = 2 + (rnd() * 3.0) as usize;
                                for _ in 0..berries {
                                    let a = rnd() * TAU;
                                    let c = at.lerp(end, rnd()) + (side * a.cos() + horiz * a.sin()) * (rs + 0.14 * sz);
                                    blobs.push(Blob::ball(c, (0.14 + 0.04 * rnd()) * sz.max(0.8)).of(flower.unwrap()));
                                }
                            }
                        }
                        if up > 0.45 && rnd() < leafy {
                            blobs.push(Blob::ball(end, ((0.22 + 0.12 * rnd()) * sz).max(LEAF_MIN)));
                        }
                        at = end;
                    }
                    // An umbel (papyrus): a mop of thin rays out of the tip,
                    // arching out and over, drawn as sticks.
                    if let Some(len) = p.cane_umbel {
                        let rays = 9;
                        let a1 = rnd() * TAU;
                        for j in 0..rays {
                            let az = a1 + j as f32 * TAU / rays as f32;
                            let o = Vec3::new(az.cos(), 0.0, az.sin());
                            let up = 0.35 + 0.5 * rnd();
                            let mid = at + (o * 0.7 + Vec3::Y * up).normalize() * len * 0.55;
                            let tip = mid + (o - Vec3::Y * 0.35).normalize() * len * 0.5;
                            branches.push((at, mid, 0.03));
                            branches.push((mid, tip, 0.03));
                        }
                    }
                    // Flowers in a cluster at the tip.
                    if let (Some(fl), true) = (flower, p.flower_tips) {
                        let r = (0.24 + 0.1 * rnd()) * sz.max(0.7);
                        // Flowers drawn as sprites (rabbitbrush) grow from the
                        // marker voxels touching the cane, and a ball under a
                        // voxel across often rasterizes to none at all.
                        let r = if crate::mesh::sprites::marker(fl) { r.max(0.34) } else { r };
                        blobs.push(Blob::ball(at, r).of(fl));
                    }
                }
                (TreeKind::Broad, 0.3, 0.0)
            } else {
                for k in 0..n {
                    let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.9;
                    // Inner canes nearly upright, outer ones leaning well out;
                    // `spread` lays them over (an agave's rosette at 1).
                    let tilt0 = match p.cane_lean {
                        Some(l) => rnd() * l + p.spread.clamp(0.0, 1.0) * 0.75,
                        None => 0.12 + rnd() * 0.42 + p.spread.clamp(0.0, 1.0) * 0.75,
                    };
                    let bend = if p.cane_lean.is_some() { 0.005 + rnd() * 0.02 } else { 0.02 + rnd() * 0.06 };
                    let len = height * (0.7 + 0.3 * rnd());
                    let horiz = Vec3::new(az.cos(), 0.0, az.sin());
                    let segs = 6;
                    let mut at = base + horiz * 0.12 + Vec3::Y * 0.15;
                    for s in 0..segs {
                        let tilt = tilt0 + bend * s as f32;
                        let d = (Vec3::Y * tilt.cos() + horiz * tilt.sin()) * (len / segs as f32);
                        let end = at + d;
                        // Thinner toward the tip.
                        branches.push((at, end, r * (1.0 - 0.25 * s as f32 / segs as f32)));
                        at = end;
                    }
                    if let Some(fl) = flower {
                        let up = Vec3::Y * 0.9 + horiz * 0.1;
                        if crate::mesh::sprites::marker(fl) {
                            // Flowers drawn as sprites (ocotillo) grow from
                            // the marker voxels touching the cane tip: one
                            // ball round it, big enough to rasterize.
                            blobs.push(Blob::ball(at + up * 0.05, 0.34));
                        } else {
                            blobs.push(Blob::ball(at + up * 0.12, 0.17));
                            blobs.push(Blob::ball(at + up * 0.4, 0.13));
                        }
                    }
                }
                if let Some(fl) = flower {
                    leaf = fl;
                }
                (TreeKind::Broad, 0.3, 0.0)
            }
        }
        Form::Bamboo => {
            // A bamboo clump: `stems` culms from a patch `crown_radius` m
            // across. Each culm is one dead straight vertical stalk of even
            // thickness from the ground to near its top, then a short nod;
            // sprays of leaves stand out from it on the upper part.
            // `trunk_radius` is a culm's radius (keep it 0.12 or more so a
            // culm is at least a voxel wide), `crown_base` where the leaves
            // start (share of the height, default 0.55).
            let n = lerp_range(stems, rnd()).round().max(1.0) as usize;
            let r = trunk_r.max(0.12);
            let leaf_from = p.crown_base.unwrap_or(0.55);
            let lean_az = rnd() * TAU;
            let mut feet: Vec<Vec3> = Vec::new();
            for _ in 0..n {
                // Feet at least two culms apart, so stalks never merge.
                let mut foot = base;
                for _ in 0..6 {
                    let ra = rnd() * TAU;
                    let rr = crown * 0.5 * rnd().sqrt();
                    foot = base + Vec3::new(ra.cos() * rr, 0.0, ra.sin() * rr);
                    if feet.iter().all(|f| f.distance(foot) > r * 4.0) {
                        break;
                    }
                }
                feet.push(foot);
                let h = height * (0.65 + 0.35 * rnd());
                let stalk = h * 0.88;
                let top = foot + Vec3::Y * stalk;
                branches.push((foot, top, r));
                // The nod: the last stretch leans over a little, thinner.
                let az = lean_az + (rnd() - 0.5) * 1.2;
                let horiz = Vec3::new(az.cos(), 0.0, az.sin());
                let tip = top + (Vec3::Y * 0.9 + horiz * 0.45).normalize() * (h - stalk);
                branches.push((top, tip, r * 0.8));
                if leaf == 0 {
                    continue;
                }
                // Sprays every metre and a half up the leafy part, turning
                // round the stalk, held clear of it.
                let mut y = h * leaf_from;
                let mut a = rnd() * TAU;
                while y < stalk {
                    a += 2.2 + 0.6 * rnd();
                    let side = Vec3::new(a.cos(), 0.0, a.sin());
                    let lr = 0.3 + 0.2 * rnd();
                    blobs.push(Blob::ball(foot + Vec3::Y * y + side * (lr + r + 0.3), lr));
                    y += 1.3 + 0.5 * rnd();
                }
                blobs.push(Blob::ball(tip + Vec3::Y * 0.1, 0.35 + 0.15 * rnd()));
            }
            (TreeKind::Broad, 0.2, height * leaf_from)
        }
        Form::Pads => {
            // Prickly pear: a low sprawl of flat jointed pads, each growing
            // from the rim of the one below at a new angle, fruit or
            // flowers (`flower`) on the top pads' rims.
            let n = lerp_range(stems, rnd()).round().max(1.0) as usize;
            let r = trunk_r.max(0.13);
            let pad = (height / 3.0).clamp(0.25, 0.5);
            for _ in 0..n {
                let mut az = rnd() * TAU;
                let mut at = base + Vec3::new(az.cos(), 0.0, az.sin()) * (rnd() * crown * 0.6) + Vec3::Y * 0.1;
                let joints = 2 + (rnd() * 2.5) as usize;
                for j in 0..joints {
                    az += (rnd() - 0.5) * 1.6;
                    let tilt = 0.3 + rnd() * 0.6;
                    let d = (Vec3::Y * tilt.cos() + Vec3::new(az.cos(), 0.0, az.sin()) * tilt.sin()) * pad;
                    let end = at + d;
                    // A pad is wide one way and thin the other: two capsules
                    // side by side across it.
                    let side = Vec3::new(-az.sin(), 0.0, az.cos()) * r * 0.6;
                    branches.push((at + side, end + side, r));
                    branches.push((at - side, end - side, r));
                    let bloom = rnd() < 0.7;
                    if j + 1 == joints && flower.is_some() && bloom {
                        blobs.push(Blob::ball(end + Vec3::Y * 0.12, 0.13));
                    }
                    at = end;
                }
            }
            if let Some(fl) = flower {
                leaf = fl;
            } else {
                leaf = 0;
            }
            (TreeKind::Broad, 0.2, 0.0)
        }
        Form::Cactus => {
            // Saguaro: a thick column with a rounded top and a few arms that
            // leave it level, then turn up. Young ones have no arms.
            let r = trunk_r;
            let top = base + Vec3::Y * (height - r * 0.6);
            branches.push((base + Vec3::Y * (height * 0.55), top, r * 0.78));
            // Arms come with age (height): none under 5 m, then one to five.
            let n = if height < 5.0 { 0 } else { (1 + (rnd() * (height - 4.0) / 1.5) as usize).min(5) };
            let a0 = rnd() * TAU;
            for k in 0..n {
                let az = a0 + k as f32 * TAU / n.max(1) as f32 + (rnd() - 0.5) * 0.8;
                let horiz = Vec3::new(az.cos(), 0.0, az.sin());
                let y0 = height * (0.32 + 0.28 * rnd());
                let ar = r * (0.62 + 0.12 * rnd());
                let start = base + Vec3::Y * y0;
                let elbow = start + horiz * (r + 0.35 + 0.4 * rnd()) + Vec3::Y * 0.25;
                let up = (height - y0) * (0.35 + 0.45 * rnd()) + 0.8;
                let tip = elbow + Vec3::Y * up + horiz * 0.1;
                branches.push((start, elbow, ar));
                branches.push((elbow, tip, ar));
                if flower.is_some() {
                    blobs.push(Blob::ball(tip + Vec3::Y * ar, 0.28));
                }
            }
            if let Some(fl) = flower {
                blobs.push(Blob::ball(top + Vec3::Y * r * 0.7, 0.32));
                leaf = fl;
            } else {
                leaf = 0;
            }
            (TreeKind::Broad, height * 0.9, height)
        }
        f if f.is_coral() => coral(f, &mut rnd, base, height, trunk_r, crown, p.stems, flower, &mut blobs, &mut branches),
        Form::Kelp => {
            // Kelp is loose in the water and rides the tide, so it is not
            // voxels: one marker voxel on the bed (the float, or the blade
            // for kelp with none: matlib `Kelp`), which the sprite pass
            // draws as stipes reaching up to the surface and streaming
            // along it (mesh/sprites.rs `Herb::Kelp`, foliage.wgsl). Divers
            // and big swimmers pass through it.
            // Its height is still the stipe's reach (the water over it, set at
            // placement), so the catalogue and the gazetteer can find it.
            leaf = flower.unwrap_or(leaf);
            (TreeKind::Broad, height, 0.0)
        }
        Form::Gnarled => {
            // A desert juniper: a short trunk leaning off true, splitting low
            // (0.4 to 1.2 m) into two to four limbs. Each limb is a chain of
            // kinked segments that wanders out and up, and ends in a flattened
            // clump of foliage; one limb is often bare, long dead. `lean` is the
            // trunk's largest lean (radians), `spread` how far the limbs reach.
            let lean_az = rnd() * TAU;
            let lean_dir = Vec3::new(lean_az.cos(), 0.0, lean_az.sin());
            let lean = p.lean * (0.4 + 0.6 * rnd());
            let split = 0.4 + 0.8 * rnd();
            let trunk_top = base + Vec3::Y * (split + 0.1) + lean_dir * lean.tan() * split;
            let r0 = trunk_r.max(0.14);
            branches.push((base, trunk_top, r0));
            let n = 2 + (rnd() * 2.99) as usize;
            let reach = 1.0 + p.spread.clamp(0.0, 1.0);
            let a0 = rnd() * TAU;
            let mut dead = rnd() < 0.35;
            for k in 0..n {
                // Limbs fan out round the trunk, favouring the lean.
                let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.9;
                let mut horiz = (Vec3::new(az.cos(), 0.0, az.sin()) + lean_dir * 0.5).normalize();
                let mut tilt: f32 = 0.35 + 0.35 * rnd();
                let segs = 2 + (rnd() < 0.6) as usize;
                let total = (height - split) * (0.75 + 0.3 * rnd());
                let mut at = trunk_top;
                let mut r = r0 * (0.78 - 0.08 * k as f32).max(0.5);
                for s in 0..segs {
                    // Each joint kinks: the limb turns sideways and changes
                    // how steeply it climbs, so it never runs straight.
                    let twist = (rnd() - 0.5) * 1.3;
                    horiz = Vec3::new(horiz.x * twist.cos() - horiz.z * twist.sin(), 0.0, horiz.x * twist.sin() + horiz.z * twist.cos());
                    tilt = (tilt + (rnd() - 0.45) * 0.5).clamp(0.2, 0.95);
                    let len = total / segs as f32 * (0.8 + 0.4 * rnd());
                    let d = Vec3::Y * tilt.cos() * 0.9 + horiz * tilt.sin() * reach * 0.55;
                    let end = at + d.normalize() * len;
                    branches.push((at, end, r.max(0.1)));
                    // A short side twig off the middle joint.
                    if s == 0 && segs > 2 && rnd() < 0.6 {
                        let side = Vec3::new(-horiz.z, 0.0, horiz.x) * if rnd() < 0.5 { 1.0 } else { -1.0 };
                        let tip = end + (side * 0.8 + Vec3::Y * 0.6) * (0.5 + 0.4 * rnd());
                        branches.push((end, tip, (r * 0.6).max(0.08)));
                        if leaf != 0 {
                            blobs.push(Blob::ball(tip + Vec3::Y * 0.15, crown * 0.45 * (0.8 + 0.3 * rnd())));
                        }
                    }
                    at = end;
                    r *= 0.72;
                }
                if dead {
                    // One bare silver limb, no foliage.
                    dead = false;
                    continue;
                }
                // The clump: a broad, flat pad of foliage on the limb's end,
                // with a smaller one beside it.
                blobs.push(Blob::ball(at + Vec3::Y * 0.2, crown * (0.6 + 0.3 * rnd())));
                let off = Vec3::new(rnd() - 0.5, 0.0, rnd() - 0.5) * crown * 0.9;
                blobs.push(Blob::ball(at + off - Vec3::Y * 0.15, crown * (0.4 + 0.2 * rnd())));
            }
            (TreeKind::Broad, split + 0.1, split)
        }
        Form::Mangrove => {
            // Red mangrove: the trunk stands on a ring of arching prop roots
            // a metre or two up, so the water runs under the tree; each root
            // bows out and down into the mud. A low, wide crown of short
            // limbs, and a few drop roots hanging straight from it. `stems`
            // is the number of prop roots.
            let n = lerp_range(p.stems.unwrap_or([5.0, 8.0]), rnd()).round().max(3.0) as usize;
            let root_h = 1.3 + 0.2 * height;
            let reach = crown * 0.95;
            let rr = (trunk_r * 0.45).max(0.13);
            let s = base + Vec3::Y * root_h;
            let a0 = rnd() * TAU;
            for k in 0..n {
                let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.4;
                let horiz = Vec3::new(az.cos(), 0.0, az.sin());
                let out = reach * (0.7 + 0.3 * rnd());
                let a = s + horiz * out * 0.3 + Vec3::Y * 0.25;
                let b = s + horiz * out * 0.65 + Vec3::Y * 0.05;
                let c = base + horiz * out * 0.9 + Vec3::Y * root_h * 0.35;
                let d = base + horiz * out - Vec3::Y * 0.4;
                branches.push((s, a, rr));
                branches.push((a, b, rr));
                branches.push((b, c, rr * 0.95));
                branches.push((c, d, rr * 0.9));
            }
            // The trunk still runs down to the mud (a tree's culling box
            // starts at its foot), thin under the roots.
            let trunk_h = height * 0.55 + root_h * 0.5;
            let top = base + Vec3::Y * trunk_h;
            let limbs = 4 + (rnd() * 2.0) as usize;
            let b0 = rnd() * TAU;
            for k in 0..limbs {
                let az = b0 + k as f32 * TAU / limbs as f32 + (rnd() - 0.5) * 0.6;
                let horiz = Vec3::new(az.cos(), 0.0, az.sin());
                let end = top + horiz * crown * (0.55 + 0.25 * rnd()) + Vec3::Y * height * (0.12 + 0.12 * rnd());
                branches.push((top, end, (trunk_r * 0.5).max(0.13)));
                blobs.push(Blob::ball(end + Vec3::Y * 0.3, crown * (0.42 + 0.12 * rnd())));
                if rnd() < 0.4 {
                    // A drop root from the limb straight down to the mud.
                    let foot = Vec3::new(end.x, base.y - 0.4, end.z);
                    branches.push((end - Vec3::Y * 0.3, foot, 0.13));
                }
            }
            blobs.push(Blob::ball(top + Vec3::Y * height * 0.25, crown * 0.55));
            (TreeKind::Broad, trunk_h, trunk_h)
        }
        Form::Branching => {
            // A trunk shedding limbs that fork again, each clothed in leaves,
            // under a crown of lobes. `curve` and `canopy` (canopy.rs) decide
            // the shape of a limb and how the foliage over it is massed, so
            // species differ by more than their numbers.
            // With `boughs` the leaves come first and the wood grows to them.
            if let Some(n) = p.boughs {
                boughs(p, n, &mut rnd, base, height, trunk_r, crown, &mut blobs, &mut branches)
            } else {
                branching(p, &mut rnd, base, height, trunk_r, crown, flower, &mut blobs, &mut branches)
            }
        }
        Form::Conifer | Form::Columnar | Form::Sapling => {
            // Whorls of branches up a leader, each clothed in needles, over a
            // core of needles round the trunk itself (canopy.rs shapes, the
            // same ones the broadleaves use).
            conifer(p, &mut rnd, base, height, trunk_r, crown, &mut blobs, &mut branches)
        }
        Form::Birch => {
            let trunk_h = height * 0.7;
            for i in 0..3 {
                let y = trunk_h - crown + i as f32 * crown * 0.7;
                let off = Vec3::new(rnd() - 0.5, 0.0, rnd() - 0.5) * 0.8;
                blobs.push(Blob::ball(base + Vec3::new(0.0, y, 0.0) + off, crown * (1.0 - i as f32 * 0.17) + rnd() * 0.3));
            }
            (TreeKind::Birch, trunk_h, trunk_h - crown * 2.0)
        }
        Form::Spiral => {
            // Leaf blobs wound up the trunk in a helix, tighter toward the top.
            let trunk_h = height * 0.92;
            let turns = 1.6 + rnd() * 0.8;
            let n = 7;
            let a0 = rnd() * TAU;
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                let a = a0 + t * turns * TAU;
                let r = crown * (1.0 - t * 0.7);
                let c = base + Vec3::new(a.cos() * r, height * (0.3 + 0.62 * t), a.sin() * r);
                blobs.push(Blob::ball(c, 0.7 + crown * 0.35 * (1.0 - t * 0.5)));
            }
            (TreeKind::Broad, trunk_h, height * 0.22)
        }
        Form::Shrub => {
            let n = 2 + (rnd() * 3.0) as usize;
            for _ in 0..n {
                let a = rnd() * TAU;
                let d = rnd() * crown * 0.6;
                blobs.push(Blob::ball(
                    base + Vec3::new(a.cos() * d, crown * 0.55 + rnd() * height * 0.3, a.sin() * d),
                    crown * (0.55 + rnd() * 0.35),
                ));
            }
            (TreeKind::Broad, 0.3, 0.0)
        }
        Form::Herb => (TreeKind::Broad, 0.0, 0.0),
        Form::Snag => {
            // Dead: bare branch stubs, no leaves; none on a stump (crown 0).
            let n = if crown > 0.0 { 2 + (rnd() * 3.0) as usize } else { 0 };
            for _ in 0..n {
                let a = rnd() * TAU;
                let y = height * (0.45 + rnd() * 0.45);
                let tip = base + Vec3::new(a.cos() * crown * 0.6, y + 0.6, a.sin() * crown * 0.6);
                blobs.push(Blob::ball(tip, 0.0));
                // A broken limb out of the trunk to it, rising, and a short
                // dead twig off its upper side.
                let from = base + Vec3::Y * (y - 0.3);
                let rs = (trunk_r * 0.35).max(0.06);
                branches.push((from, tip, rs));
                let mid = from.lerp(tip, 0.6);
                branches.push((mid, mid + (tip - from).normalize_or_zero() * 0.3 + Vec3::Y * (0.4 + 0.3 * crown), rs * 0.6));
            }
            leaf = 0;
            (TreeKind::Broad, height, height)
        }
        Form::Umbrella => {
            let trunk_h = height - crown * 0.4;
            // The cap sits down on the trunk top rather than over it: a
            // squashed ball reaches only `crown * squash` below its middle,
            // and a flat crown centred above the trunk leaves the leaves
            // hanging clear of the wood.
            blobs.push(Blob::ball(base + Vec3::new(0.0, trunk_h - crown * 0.2, 0.0), crown));
            for k in 0..4 {
                let a = rnd() * TAU + k as f32;
                blobs.push(Blob::ball(base + Vec3::new(a.cos() * crown * 0.7, trunk_h - crown * 0.3, a.sin() * crown * 0.7), crown * 0.6));
            }
            // With `stems`, the trunk splits into that many limbs rising out
            // under the flat crown, each forking once (an acacia); without,
            // it runs straight up into the cap (a palm, a stone pine).
            match p.stems {
                Some(st) => {
                    let n = lerp_range(st, rnd()).round().max(2.0) as usize;
                    let fork = trunk_h * 0.45;
                    let at = base + Vec3::Y * fork;
                    let a0 = rnd() * TAU;
                    for k in 0..n {
                        let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.8;
                        let out = Vec3::new(az.cos(), 0.0, az.sin());
                        let elbow = base + out * crown * (0.3 + 0.1 * rnd()) + Vec3::Y * (fork + (trunk_h - fork) * 0.6);
                        let end = base + out * crown * (0.65 + 0.2 * rnd()) + Vec3::Y * (trunk_h - crown * 0.15);
                        branches.push((at, elbow, trunk_r * 0.6));
                        branches.push((elbow, end, trunk_r * 0.4));
                        for sg in [-1.0f32, 1.0] {
                            let side = (out + Vec3::new(-out.z, 0.0, out.x) * sg * 0.7).normalize();
                            let tip = base + side * crown * (0.55 + 0.25 * rnd()) + Vec3::Y * (trunk_h - crown * 0.1);
                            branches.push((elbow, tip, (trunk_r * 0.22).max(0.06)));
                        }
                    }
                    (TreeKind::Broad, fork + 0.4, trunk_h - crown * 0.5)
                }
                None => (TreeKind::Broad, trunk_h, trunk_h - crown * 0.5),
            }
        }
        Form::Weeping => {
            let trunk_h = height * 0.6;
            let top = base + Vec3::new(0.0, trunk_h + 0.6, 0.0);
            blobs.push(Blob::ball(top, crown * 0.8));
            let n = 6;
            let a0 = rnd() * TAU;
            let trunk_top = base + Vec3::Y * trunk_h;
            for k in 0..n {
                let a = a0 + k as f32 * TAU / n as f32;
                let c = top + Vec3::new(a.cos() * crown * 0.85, -crown * (0.6 + rnd() * 0.5), a.sin() * crown * 0.85);
                blobs.push(Blob::ball(c, crown * 0.5));
                // A limb arching up and out from the trunk top, then whips
                // hanging from its end down through the curtain of leaves:
                // what a willow is in winter.
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-out.z, 0.0, out.x);
                let rise = trunk_top + out * crown * 0.3 + Vec3::Y * crown * 0.35;
                let arch = trunk_top + out * crown * 0.55 + Vec3::Y * crown * 0.25;
                branches.push((trunk_top, rise, trunk_r * 0.45));
                branches.push((rise, arch, trunk_r * 0.3));
                // The whips lean out as they fall, through the curtain and
                // ending inside it: hung plumb they would be voxel columns,
                // not tubes, and read as planks.
                for o in [-1.0f32, 0.0, 1.0] {
                    let from = arch + side * o * crown * 0.15;
                    let to = Vec3::new(from.x, c.y - crown * 0.15, from.z) + out * crown * 0.2 + side * o * crown * 0.06;
                    if o != 0.0 {
                        branches.push((arch, from, 0.06));
                    }
                    branches.push((from, to, 0.05));
                }
            }
            (TreeKind::Broad, trunk_h, 1.0)
        }
        _ => {
            // broad
            let trunk_h = (height - crown * 1.6).max(1.5);
            let top = base + Vec3::new(0.0, trunk_h + crown * 0.5, 0.0);
            blobs.push(Blob::ball(top, crown));
            let n = 3 + (rnd() * 2.0) as usize;
            let a0 = rnd() * TAU;
            for i in 0..n {
                let a = a0 + i as f32 * TAU / n as f32 + rnd() * 0.6;
                let d = crown * (0.6 + 0.4 * rnd());
                let c = top + Vec3::new(a.cos() * d, -crown * 0.3 + crown * 0.6 * rnd(), a.sin() * d);
                blobs.push(Blob::ball(c, crown * (0.6 + 0.35 * rnd())));
            }
            (TreeKind::Broad, trunk_h, trunk_h - 1.2)
        }
    };
    let squash = p.squash;
    // Each shape measures its own reach (canopy.rs), so a sleeve along a
    // limb and a plate on its side are boxed as tightly as a ball. Conifers
    // go through this too since 2026-11-14: their crown is blobs now, not one
    // cone whose bounds had to be guessed from its radius.
    let radius = blobs
        .iter()
        .map(|b| b.reach(base, squash, 1.35).0)
        .chain(branches.iter().map(|(_, e, r)| Vec3::new(e.x - base.x, 0.0, e.z - base.z).length() + r))
        .fold(1.0, f32::max);
    let top = blobs.iter().map(|b| b.reach(base, squash, 1.35).1).fold(trunk_h, f32::max);
    let plant = lib.plant(&p.name).map_or(crate::world::gen::NO_PLANT, |i| i as u16);
    let flare = p.buttress * (0.8 + 0.4 * rnd());
    let mut t = Tree {
        pos: base,
        kind,
        trunk_h,
        trunk_r,
        blobs,
        canopy_lo: canopy_lo.max(0.0),
        top,
        radius: radius.max(trunk_r + flare * if flare >= super::stamp::PLANK_FLARE { super::stamp::PLANK_REACH } else { 1.0 } + 0.3),
        leaf,
        bark,
        seed,
        squash,
        branches,
        plant,
        flare,
        autumn,
        flower: flower.unwrap_or(0),
        sticks: p.thin_limbs.unwrap_or(0.0),
        taper: p.trunk_taper.unwrap_or(TRUNK_TAPER).clamp(0.0, 0.85),
        tube_limbs: p.tube_limbs,
        blob_ids: Vec::new(),
        tufts: Vec::new(),
    };
    if p.sprite_crown && trunk_r > 0.0 && matches!(kind, TreeKind::Broad | TreeKind::Pine) && p.palm.is_none() {
        sprite_crown(&mut t, p, height, crown);
    }
    t
}

/// A young tree drawn as sprites at full detail (plant `sprite_crown`): a
/// thin stem leaning a little in two pieces, and `tufts`, single leaf voxels
/// the sprite pass turns into a cluster of leaf cards (a broadleaf, at the
/// end of a twig) or a whorl of needle sprays (a conifer, beside the stem,
/// as far out from it as the whorl reaches). The blobs and the trunk `grow`
/// already made are kept as they are: past full detail they are the far
/// stand-in (stamp.rs `sapling`). Its own random stream, so the stand-in is
/// the tree it always was.
fn sprite_crown(t: &mut Tree, p: &PlantDef, height: f32, crown: f32) {
    use crate::world::gen::VOXEL;
    let mut rng = Rng::walker(t.seed ^ 0x7475_6674);
    let mut rnd = || rng.unit();
    let base = t.pos;
    // One piece, leaning 7 to 11 degrees: a stem nearer plumb than about 6
    // degrees is left as square voxels (gen/threads.rs), and a sapling
    // leans toward the light anyway. Two pieces met in a knot of voxels the
    // thread could not draw, which stood out as a square block.
    let a0 = rnd() * TAU;
    let l0 = 0.12 + 0.07 * rnd();
    let top_h = height * 0.97;
    let p2 = base + Vec3::new(a0.cos() * l0.tan(), 1.0, a0.sin() * l0.tan()) * top_h;
    let stem_at = |y: f32| -> Vec3 { base.lerp(p2, ((y - base.y) / top_h).clamp(0.0, 1.0)) };
    let r_stem = (t.trunk_r * 0.5).clamp(0.03, 0.045);
    let mut branches = vec![(base, p2, r_stem)];
    // Tufts never touch, not even at a corner (the sprite pass knows one by
    // its having no leaf voxel round it), and stand clear of the stem.
    let cell = |q: Vec3| (q / VOXEL).floor();
    let mut tufts: Vec<Vec3> = Vec::new();
    let put = |q: Vec3, tufts: &mut Vec<Vec3>, clear_of_stem: bool| -> bool {
        let c = cell(q);
        // Apart, not even touching at a corner: the sprite pass takes a
        // leaf voxel for a tuft only with no other leaf round it
        // (`tuft_wood`).
        if tufts.iter().any(|&o| (cell(o) - c).abs().max_element() < 2.0) {
            return false;
        }
        let mid = (c + 0.5) * VOXEL;
        if clear_of_stem && super::gen::seg_dist2(mid, base, p2) < 0.2 * 0.2 {
            return false;
        }
        tufts.push(q);
        true
    };
    if t.kind == TreeKind::Pine {
        // Whorls up the stem. Each tuft stands on the low-x, low-z side of
        // the stem, so the whorl's root (the stem voxel) is never behind it
        // in the chunk, where a sprite cannot be placed, and says how far
        // the whorl's sprays reach by how far out it stands: two voxels for
        // the shortest, 2.2 voxels long, and a voxel and a half more for
        // each voxel further (mesh/sprites.rs, the Branches rule). Two
        // voxels out on alternate sides, one whorl's tuft never touches the
        // next's.
        let rmax = if p.form == Form::Columnar { crown * 0.62 } else { crown };
        // Clear of the ground by two voxels, or the sprite pass takes the
        // tuft for a leaf lying on it (`tuft_wood`).
        let lo = (height * p.crown_base.unwrap_or(0.2)).max(0.6);
        let span = (top_h - 0.25 - lo).max(0.4);
        let n = p.whorls.map_or(span / 0.45, |w| lerp_range(w, rnd())).round().clamp(2.0, 9.0) as usize;
        let taper = p.taper.unwrap_or(CONIFER_TAPER).clamp(0.35, 2.0);
        for i in 0..n {
            let f = (i as f32 + 0.5) / n as f32;
            let y = base.y + lo + span * f;
            let r = (rmax * (1.0 - f).powf(taper) * (0.85 + 0.3 * rnd())).max(0.35);
            let len = (1.1 * r / VOXEL).clamp(2.2, 7.5);
            let d = (2.0 + (len - 2.2) / 1.5) * VOXEL;
            let th = if i % 2 == 0 { 0.2 * rnd() } else { 1.37 + 0.2 * rnd() };
            put(stem_at(y) + Vec3::new(-th.cos() * d, 0.0, -th.sin() * d), &mut tufts, true);
        }
    } else {
        // Twigs out of the upper half of the stem, rising, each ending in a
        // tuft, the widest a little under the middle of the crown.
        // Each twig leaves the stem from a voxel row of its own: two out of
        // one stem voxel make a knot the stem's tube cannot cover
        // (mesh/lean.rs takes only voxels with at most three neighbours),
        // which draws as a cube of bark.
        let y0 = height * (0.35 + 0.12 * rnd());
        let rows = (((top_h - 0.3 - y0) / VOXEL) as usize).max(1);
        let n = (6 + (rnd() * 3.0) as usize).min(rows);
        let h0 = rnd() * TAU;
        for k in 0..n {
            let row = (k * rows + rows / 2) / n;
            let f = (row as f32 + 0.5) / rows as f32;
            let y = base.y + y0 + row as f32 * VOXEL;
            let a = h0 + k as f32 * 2.4 + (rnd() - 0.5) * 0.5;
            let rise = 0.25 + 0.5 * rnd();
            let dir = Vec3::new(a.cos() * rise.cos(), rise.sin(), a.sin() * rise.cos());
            let prof = (1.0 - (f - 0.35).abs() * 1.1).max(0.4);
            let reach = (crown * (0.75 + 0.35 * rnd()) * prof).max(0.45);
            let from = stem_at(y);
            let end = from + dir * reach;
            if put(end, &mut tufts, true) {
                branches.push((from, end - dir * 0.18, 0.025));
                // A long twig carries a second tuft partway along it.
                if reach > 0.6 {
                    put(from + dir * reach * 0.5 + Vec3::Y * 0.15, &mut tufts, true);
                }
            }
        }
    }
    // The leader's tuft, on the stem's tip: it takes the stem's last voxel
    // (tufts are drawn first), so it always stands on the stem.
    put(p2 + Vec3::Y * 0.1, &mut tufts, false);
    let reach = tufts.iter().map(|q| Vec3::new(q.x - base.x, 0.0, q.z - base.z).length() + 1.0).fold(t.radius, f32::max);
    let top = tufts.iter().map(|q| q.y - base.y + 0.9).fold(t.top, f32::max);
    t.branches = branches;
    t.tufts = tufts;
    t.radius = reach;
    t.top = top;
    t.sticks = r_stem + 0.01;
    t.tube_limbs = true;
}

crate::util::named! {
    /// A palm's leaf (plant `palm.leaf`).
    pub enum Frond {
        /// Feather fronds, leaflets either side of the stalk (coconut, acai).
        Pinnate = "pinnate",
        /// A fan blade on the end of a long bare stalk (buriti, cabbage palm).
        Palmate = "palmate",
    }
}

crate::util::named! {
    /// How a paddle plant's bracts stand (plant `paddles.bracts`).
    pub enum Bracts {
        Upright = "upright",
        /// Hanging from a stalk bent over at the top (lobster claw).
        Hanging = "hanging",
    }
}

/// The level unit vector at heading `a` radians.
fn heading(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

/// A palm (plant `palm`): a trunk that leans a little at its foot and curves
/// part of the way back to upright, under a knob of leaf bases and a crown of
/// fronds. The fronds wind round the crown on the golden angle; the youngest
/// stand up out of the middle and the oldest spread level, and each bends
/// down toward its tip, the old ones most (`droop`). A pinnate frond is a
/// stalk (`rachis`) with a strip of leaflets along all but its foot; a
/// palmate one a long, stiffer stalk ending in a fan of segments whose outer
/// halves hang. A few dead fronds hang under the head against the trunk.
///
/// Fronds and fans are `Rib` shapes (canopy.rs), drawn solid: a leaf strip
/// is about 0.6 m thick so that the leaf mesher's 0.5 m cells (mesh.rs
/// BLOCK_MIN) keep it, which is about the depth of a frond's hanging
/// leaflets anyway.
#[allow(clippy::too_many_arguments)]
fn palm(
    pd: &crate::library::PalmDef,
    rnd: &mut dyn FnMut() -> f32,
    base: Vec3,
    height: f32,
    trunk_r: f32,
    crown: f32,
    bark: Mat,
    rachis: Mat,
    blobs: &mut Vec<Blob>,
    branches: &mut Vec<(Vec3, Vec3, f32)>,
) -> (TreeKind, f32, f32) {
    let fan = pd.leaf == Some(Frond::Palmate);
    let lens = pd.frond_length.unwrap_or([crown * 1.2, crown * 1.6]);
    let mean = 0.5 * (lens[0] + lens[1]);
    let droop = pd.droop.unwrap_or(0.5).clamp(0.0, 1.5);
    let fan_share = pd.fan.unwrap_or(0.4).clamp(0.15, 0.8);
    // The young fronds stand about half their length over the trunk's top.
    let th = (height - mean * 0.5).max(height * 0.5);
    let lean = pd.lean.unwrap_or(0.06) * (0.3 + 0.7 * rnd());
    let ldir = heading(rnd() * TAU);
    let off = lean.tan() * th;
    // Leaning from the foot, its slope at the top a third of that at the foot.
    let axis = |s: f32| base + Vec3::Y * (th * s) + ldir * (off * (s - s * s / 3.0));
    let r = trunk_r.max(0.12);
    let segs = 7;
    for i in 0..segs {
        let (s0, s1) = (i as f32 / segs as f32, (i + 1) as f32 / segs as f32);
        // A swollen foot, and a little thinner up the trunk.
        let ri = r * (1.0 - 0.1 * s0) * if i == 0 { 1.12 } else { 1.0 };
        branches.push((axis(s0.max(0.02)), axis(s1), ri));
    }
    let top = axis(1.0);
    let up = (axis(1.0) - axis(0.95)).normalize_or_zero();
    // The knob of leaf bases the fronds leave from.
    blobs.push(Blob::rib(top - up * 0.7, r * 1.3, up * 1.0, 0.0).of(rachis));
    let n = lerp_range(pd.fronds.unwrap_or([14.0, 20.0]), rnd()).round().max(3.0) as usize;
    let a0 = rnd() * TAU;
    for k in 0..n {
        let age = k as f32 / (n - 1) as f32;
        let out = heading(a0 + k as f32 * 2.399_963 + (rnd() - 0.5) * 0.3);
        // The spear in the middle is not yet full length.
        let len = lerp_range(lens, rnd()) * if k == 0 { 0.7 } else { 1.0 };
        let e0 = 1.3 - 1.2 * age.powf(0.8) + (rnd() - 0.5) * 0.15;
        let bend = droop * (0.5 + 1.1 * age) * (0.85 + 0.3 * rnd());
        let mut at = top + out * (r * 0.5) + up * (0.3 - 0.7 * age);
        let stalk = if fan { len * (1.0 - fan_share) } else { len };
        let pieces = if fan { 3 } else { 5 };
        let mut dir = Vec3::Y;
        for i in 0..pieces {
            let sm = (i as f32 + 0.5) / pieces as f32;
            // A fan's stalk is stiff; a feather frond curls over to its tip.
            let e = if fan { e0 - bend * 0.3 * sm } else { e0 - bend * 1.6 * sm.powf(1.5) };
            dir = Vec3::Y * e.sin() + out * e.cos();
            let span = dir * (stalk / pieces as f32);
            blobs.push(Blob::rib(at, 0.06, span, 0.0).of(rachis));
            if !fan && sm > 0.15 {
                // Leaflets either side, longest a third of the way out.
                let w = len * 0.17 * (std::f32::consts::PI * (0.12 + 0.88 * sm).powf(0.7)).sin().max(0.3);
                blobs.push(Blob::rib(at, 0.31, span, w));
            }
            at += span;
        }
        if fan {
            // The fan: segments radiating round the stalk's end, a little
            // cupped up, their outer halves hanging.
            let rad = len * fan_share;
            let side = Vec3::new(-dir.z, 0.0, dir.x).try_normalize().unwrap_or(Vec3::X);
            let m = 6;
            let spread = 1.3 + 0.3 * rnd();
            // The middle of the fan, where the segments are still joined.
            blobs.push(Blob::rib(at, 0.3, dir * rad * 0.3, rad * 0.3));
            for j in 0..m {
                let phi = -spread + 2.0 * spread * j as f32 / (m - 1) as f32;
                let d0 = (dir * phi.cos() + side * phi.sin() + Vec3::Y * 0.2).normalize();
                blobs.push(Blob::rib(at, 0.3, d0 * rad * 0.5, rad * 0.12));
                let d1 = (d0 - Vec3::Y * (0.8 + droop)).normalize();
                blobs.push(Blob::rib(at + d0 * rad * 0.5, 0.28, d1 * rad * 0.6, rad * 0.08));
            }
        }
    }
    // Dead fronds hanging against the trunk under the head.
    let nd = lerp_range(pd.dead.unwrap_or([1.0, 4.0]), rnd()).round().max(0.0) as usize;
    for _ in 0..nd {
        let out = heading(rnd() * TAU);
        let from = top + out * (r * 0.7) - up * (0.5 + 0.5 * rnd());
        let len = lerp_range(lens, rnd()) * 0.6;
        let elbow = from + (out * 0.8 - Vec3::Y * 0.5).normalize() * 0.6;
        blobs.push(Blob::rib(from, 0.06, elbow - from, 0.0).of(bark));
        let hang = (out * 0.25 - Vec3::Y).normalize() * (len - 0.6).max(0.5);
        blobs.push(Blob::rib(elbow, 0.1, hang, if fan { -len * 0.13 } else { len * 0.06 }).of(bark));
    }
    (TreeKind::Broad, 0.8, th - mean * 0.3)
}

/// A clump of upright stalks carrying paddle leaves (plant `paddles`):
/// heliconia, banana, bird of paradise. Each stalk (a cane: `stems`,
/// `cane_lean`, `trunk_radius`) stands nearly upright with its leaves in two
/// ranks up its upper half, alternating side to side, each on a petiole
/// going up and out and then a long oval blade held out at an angle, steep
/// on the young leaf at the top and leaning out on the old ones below. Some
/// older blades are split from edge to midrib, drawn in pieces. With a
/// `flower`, most stalks end in a zig-zag column of boat-shaped bracts,
/// standing up or hanging (`bracts`).
///
/// The blades are `Rib` shapes one voxel thick; give the leaf material
/// `"foliage": false`, or the leaf mesher's 0.5 m cells swallow them.
#[allow(clippy::too_many_arguments)]
fn paddles(
    pd: &crate::library::PaddleDef,
    p: &PlantDef,
    rnd: &mut dyn FnMut() -> f32,
    base: Vec3,
    height: f32,
    trunk_r: f32,
    crown: f32,
    flower: Option<Mat>,
    blobs: &mut Vec<Blob>,
    branches: &mut Vec<(Vec3, Vec3, f32)>,
) -> (TreeKind, f32, f32) {
    let n = lerp_range(p.stems.unwrap_or([3.0, 6.0]), rnd()).round().max(1.0) as usize;
    let r = trunk_r.max(0.04);
    let lean = p.cane_lean.unwrap_or(0.15);
    let lengths = pd.length.unwrap_or([0.9, 1.6]);
    let width = pd.width.unwrap_or(0.28);
    let pet = pd.petiole.unwrap_or(0.35);
    let torn = pd.torn.unwrap_or(0.35);
    let hanging = pd.bracts == Some(Bracts::Hanging);
    let a0 = rnd() * TAU;
    for k in 0..n {
        let out = heading(a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.9);
        let foot = base + out * crown * (0.1 + 0.35 * rnd()) + Vec3::Y * 0.05;
        let tilt = rnd() * lean;
        let dir = Vec3::Y * tilt.cos() + out * tilt.sin();
        let blade = lerp_range(lengths, rnd());
        // Tall enough that the top leaves reach about the plant's height.
        let stalk = (height * (0.8 + 0.2 * rnd()) - blade * 0.8).max(height * 0.3);
        let top = foot + dir * stalk;
        branches.push((foot, foot + dir * stalk * 0.5, r));
        branches.push((foot + dir * stalk * 0.5, top, r * 0.8));
        let m = lerp_range(pd.leaves.unwrap_or([2.0, 4.0]), rnd()).round().max(1.0) as usize;
        let rank = rnd() * TAU;
        for j in 0..m {
            // 1 for the young leaf at the top, less for the older ones below.
            let young = (j + 1) as f32 / m as f32;
            let at = foot + dir * stalk * (0.45 + 0.55 * young);
            let lo = heading(rank + j as f32 * std::f32::consts::PI + (rnd() - 0.5) * 0.7);
            let len = blade * (0.75 + 0.25 * young) * (0.9 + 0.2 * rnd());
            let stem_end = at + (Vec3::Y * 0.85 + lo * 0.55).normalize() * len * pet;
            branches.push((at, stem_end, r * 0.6));
            let e = 0.3 + 0.9 * young + (rnd() - 0.5) * 0.25;
            let ld = Vec3::Y * e.sin() + lo * e.cos();
            let half = len * width * 0.5;
            if young < 0.99 && rnd() < torn {
                // Split from edge to midrib: in pieces that meet at their
                // points on the midrib.
                let bits = 2 + (rnd() * 2.0) as usize;
                for q in 0..bits {
                    let c = stem_end + ld * (len * q as f32 / bits as f32);
                    blobs.push(Blob::rib(c, 0.05, ld * (len / bits as f32 * 1.15), -half * (1.1 - 0.1 * q as f32)));
                }
            } else {
                blobs.push(Blob::rib(stem_end, 0.05, ld * len, -half));
            }
        }
        let Some(fl) = flower else { continue };
        if rnd() > 0.7 {
            continue;
        }
        // The bracts: a zig-zag column, each bract a boat opening upward,
        // on alternate sides, smaller toward the end of the column.
        let nb = lerp_range(pd.bract_count.unwrap_or([5.0, 8.0]), rnd()).round().max(2.0) as usize;
        let side = heading(rank + std::f32::consts::FRAC_PI_2);
        let (start, axis) = if hanging {
            let bend = top + (dir * 0.5 + out * 0.6).normalize() * 0.35;
            branches.push((top, bend, r * 0.6));
            (bend, -Vec3::Y)
        } else {
            (top, dir)
        };
        let step = 0.16;
        let mut prev = start;
        for i in 0..nb {
            let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
            let node = start + axis * (step * (i as f32 + 0.5)) + side * (sg * 0.05);
            branches.push((prev, node, r * 0.5));
            prev = node;
            let size = 0.38 * (1.0 - 0.4 * i as f32 / nb as f32);
            let open = if hanging { Vec3::Y * 0.7 } else { axis * 0.7 };
            blobs.push(Blob::rib(node, 0.06, (side * sg + open).normalize() * size, -0.08).of(fl));
        }
    }
    (TreeKind::Broad, 0.3, 0.0)
}

/// How much of its radius a trunk loses from its foot to the crown, unless
/// the plant says (`trunk_taper`).
pub const TRUNK_TAPER: f32 = 0.3;

crate::util::named! {
    /// What is left of a dead tree (plant `skeleton`).
    pub enum Skeleton {
        /// Still standing, its top gone, a few bare limb stubs.
        Standing = "standing",
        /// Snapped a few metres up.
        Broken = "broken",
        Stump = "stump",
        /// Fallen, lying along the ground.
        Log = "log",
    }
}

crate::util::named! {
    /// The shape a branching plant's limb takes (`curve`).
    pub enum Curve {
        Straight = "straight",
        /// Bows out and levels off: the default.
        Arch = "arch",
        Sweep = "sweep",
        Droop = "droop",
        Kinked = "kinked",
    }
}

crate::util::named! {
    /// How a branching plant's foliage is massed (`canopy`).
    pub enum Canopy {
        /// One lobe over each big limb: the default.
        Lobes = "lobes",
        Layers = "layers",
        Tufts = "tufts",
        Cloud = "cloud",
        Vase = "vase",
    }
}

crate::util::named! {
    /// How a conifer's whorl branches sit (`sweep`).
    pub enum Sweep {
        /// A fir: the default.
        Level = "level",
        Droop = "droop",
        Up = "up",
        Ragged = "ragged",
    }
}

/// A conifer: a leader with whorls of branches up it, each whorl clothed in
/// needles, over a core of needles round the trunk.
///
/// Until 2026-11-14 this was one cone â€” a radius function of height, scalloped
/// into tiers and wobbled by noise â€” which read as a smooth green tent with a
/// fringe of needle cards and nothing in between, and whose thin waists fell
/// under one leaf cell and let the bark show through (see GUIDE "Tree crowns").
/// Built from `canopy.rs` shapes instead, a conifer gets the ragged edge, the
/// broad lumps and the per-level skin damping every other crown has, and its
/// depth comes from its own branches rather than from a wobble.
///
/// Three parts, outermost last so each covers the one inside it:
/// the **core**, sleeves up the leader that clothe the trunk and close the
/// gaps between whorls; a **tier** dome per whorl, wide and shallow; and a
/// **branch** per whorl arm with a sleeve of needles along its outer half.
fn conifer(p: &PlantDef, rnd: &mut dyn FnMut() -> f32, base: Vec3, height: f32, trunk_r: f32, crown: f32, blobs: &mut Vec<Blob>, branches: &mut Vec<(Vec3, Vec3, f32)>) -> (TreeKind, f32, f32) {
    // A columnar species (a fir) is narrow for its height; a conifer proper
    // (a pine) spreads to its full crown radius. The old cone only ever
    // reached this radius at the very foot of the crown, the tier scallop
    // taking a third off everywhere else, so the authored numbers are for a
    // tree narrower than they say; the whorls reach it honestly, and 0.6 left
    // every fir a pencil.
    let rmax = if p.form == Form::Columnar { crown * 0.62 } else { crown };
    // Drawn only when the plant asks for it, so one that doesn't keeps its shape.
    let vary = p.crown_base_vary.map_or(0.0, |v| v * (2.0 * rnd() - 1.0));
    let lo = (height * (p.crown_base.unwrap_or(0.2) + vary).clamp(0.05, 0.85)).max(0.4);
    let sweep = p.sweep.unwrap_or(Sweep::Level);
    let whorls = p.whorls.map(|w| lerp_range(w, rnd()));
    let open = p.open.unwrap_or(0.0).clamp(0.0, 1.0);
    if open > 0.0 {
        let trunk_h = open_crown(rnd, base, height, rmax, lo, p.taper.unwrap_or(CONIFER_TAPER), whorls, open, blobs);
        // Drawn as a broadleaf: the trunk should show in the gaps between
        // the tiers, and a `Pine` has its trunk clothed in needles all the
        // way up the crown (stamp.rs).
        return (TreeKind::Broad, trunk_h, lo);
    }
    let trunk_h = conifer_crown(rnd, base, height, trunk_r, rmax, lo, p.taper.unwrap_or(CONIFER_TAPER), sweep, whorls, blobs, branches);
    (TreeKind::Pine, trunk_h, lo)
}

/// An open conifer (`open` > 0), an old ponderosa: a tall bare trunk and
/// over it a stack of rounded pucks of needles centred on the trunk, small at
/// the bottom, widening to the crown's full radius about two fifths of the way
/// up and drawing in again to a small blunt top, with a gap between each puck
/// and the next (`open` is the share of each puck's slot left empty). No limbs
/// and no needle core: the stack reads as layered tiers at any range and costs
/// one clump per tier.
#[allow(clippy::too_many_arguments)]
fn open_crown(
    rnd: &mut dyn FnMut() -> f32,
    base: Vec3,
    height: f32,
    rmax: f32,
    lo: f32,
    taper: f32,
    whorls: Option<f32>,
    open: f32,
    blobs: &mut Vec<Blob>,
) -> f32 {
    let span = (height - lo).max(0.5);
    let taper = taper.clamp(0.35, 2.0);
    let n = (whorls.unwrap_or(span / 2.0).round() as usize).clamp(2, 14);
    let slot = span / n as f32;
    // Half the puck's thickness, never under one leaf cell (0.5 m) so a puck
    // stays solid instead of a sheet of single voxels.
    let half = (slot * (1.0 - open.min(0.8)) * 0.5).max(0.5);
    // The widest tier sits about two fifths up: f^0.756 is a half there.
    const PEAK_K: f32 = 0.756;
    let floor = ARM_NEEDLE * 1.3;
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let prof = (std::f32::consts::PI * f.powf(PEAK_K)).sin().max(0.0).powf(taper);
        let r = (rmax * prof * (0.9 + 0.2 * rnd())).max(floor);
        // A little off the axis, so the stack is not a lathe-turned spindle.
        let a = rnd() * TAU;
        let off = Vec3::new(a.cos(), 0.0, a.sin()) * r * 0.08 * rnd();
        let c = base + Vec3::Y * (lo + slot * (i as f32 + 0.5)) + off;
        blobs.push(Blob::plate(c, r, Vec3::Y, (half / r).min(0.9)));
    }
    // The trunk stops inside the puck under the top one, which is too thin
    // to hide a trunk's end.
    lo + slot * (n as f32 - 1.5).max(0.5)
}

/// The conifer geometry itself, without a library entry: the worlds that
/// generate their own trees (`gen.rs`, the noise islands) build the same shape
/// through this. Returns the trunk's clear length.
#[allow(clippy::too_many_arguments)]
pub fn conifer_crown(
    rnd: &mut dyn FnMut() -> f32,
    base: Vec3,
    height: f32,
    trunk_r: f32,
    rmax: f32,
    lo: f32,
    taper: f32,
    sweep: Sweep,
    whorls: Option<f32>,
    blobs: &mut Vec<Blob>,
    branches: &mut Vec<(Vec3, Vec3, f32)>,
) -> f32 {
    let span = (height - lo).max(0.5);
    // How fast the cone narrows: under 1 swells out low and tapers late (a
    // spruce), over 1 is a straight-sided spire.
    let taper = taper.clamp(0.35, 2.0);
    // The cone's profile: how far a whorl at crown fraction `f` reaches.
    let cone = |f: f32| rmax * (1.0 - f).clamp(0.0, 1.0).powf(taper);
    // Needles wanted round the trunk: enough that a leaf cell of them stands
    // outside the wood at full detail, or the mesher finds no leaf surface
    // there and the bark shows through (gen.rs draws the guarantee; this is
    // the same number, so the shape agrees with it).
    // The floors below are absolute sizes in metres, set by what the leaf
    // cells can mesh, and a sapling is smaller than all of them: capped
    // against the crown's own radius so a small tree is a small cone instead
    // of one solid lump of minimums.
    let floor = |m: f32| m.min(rmax * 0.55);
    let clothe = trunk_r + conifer_clothe(trunk_r);
    // So the trunk stops where the cone narrows past what can clothe it, and
    // above that the crown is needles alone and free to taper to a point. A
    // conifer's leader really does run to the tip, but at 25 cm voxels it
    // would be a 19 cm rod needing a 70 cm skirt of needles the whole way,
    // which is what turned the first attempt at this into a cylinder.
    let ft = if rmax > clothe { 1.0 - (clothe / rmax).powf(1.0 / taper) } else { 0.0 };
    let trunk_h = (lo + span * ft).clamp(lo + 0.4, height * 0.95);
    // Whorls roughly every metre and a quarter, which is a few years' growth,
    // within whatever the species asks for.
    let n = (whorls.unwrap_or(span / 1.25).round() as usize).clamp(3, 14);
    // The needle core up the leader: it closes the gaps between whorls and
    // keeps the crown one connected mass. It follows the cone, with a floor of
    // the clothing radius while there is trunk inside it.
    // Enough segments that the core steps down smoothly instead of standing
    // in two or three flat-sided storeys. It runs the whole way to the tip: a
    // sleeve is a capsule, so its top is already a rounded cap and the tree
    // needs no separate apex clump â€” one that did not quite reach the core
    // below it left a feathery spire floating over a gap.
    let segs = n.clamp(4, 9);
    for s in 0..segs {
        let (t0, t1) = (s as f32 / segs as f32, (s + 1) as f32 / segs as f32);
        let tm = (t0 + t1) * 0.5;
        // Above the trunk the floor draws in toward the tip. Held flat it is
        // the whole of a small tree â€” a 3 m sapling came out a box with a flat
        // top â€” and on a big one it is the pipe the tip must not become.
        let r = (cone(tm) * 0.80).max(if tm < ft { clothe } else { floor(TIP_NEEDLE) * (1.0 - tm * 0.55) });
        let a = base + Vec3::Y * (lo + span * t0);
        blobs.push(Blob::sleeve(a, r, Vec3::Y * span * (t1 - t0)));
    }
    const PHI: f32 = 2.399_963;
    let mut az = rnd() * TAU;
    for i in 0..n {
        // Whorls bunched toward the tip, the way a conifer's internodes
        // shorten as it slows: evenly spaced, the top ones stood too far
        // apart for their own width and the crown thinned to a thread.
        let f = 1.0 - (1.0 - i as f32 / n as f32).powf(1.25);
        let rad = cone(f).max(floor(MIN_NEEDLE)) * (0.96 + 0.08 * rnd());
        let y = lo + span * f;
        let hub = base + Vec3::Y * y;
        // The tier: wide and shallow, domed over and flatter underneath, so a
        // whorl reads as a plate of needles rather than a ball.
        blobs.push(Blob::dome(hub - Vec3::Y * rad * 0.06, (rad * 0.92).max(floor(TIP_NEEDLE)), 0.26 + 0.08 * rnd()));
        // Whether this whorl's arms carry wood. A limb thinner than a voxel
        // is rasterised as the whole chain of voxels its centre line crosses,
        // with a margin (gen.rs), so it comes out fatter than the radius it
        // asked for; where the arm is too short for a sleeve that allows for
        // that, the needles go on alone rather than leaving bare orange stubs
        // out at the tier edges. The top of a conifer is short dense branches,
        // not bare wood, so nothing is lost by it.
        let woody = rad >= 0.9;
        let arms = 4 + (rnd() < 0.5) as usize;
        for _ in 0..arms {
            az += PHI;
            let out = Vec3::new(az.cos(), 0.0, az.sin());
            // How the arm sits: a fir holds its branches out level, a spruce
            // lets them fall, a young pine throws them up, and "ragged" mixes
            // the three down one tree (a wind-beaten hemlock).
            let rise = match sweep {
                Sweep::Droop => -0.34 - 0.18 * rnd(),
                Sweep::Up => 0.20 + 0.18 * rnd(),
                Sweep::Ragged => (rnd() - 0.45) * 0.8,
                // Level, and a touch lower on the long low arms.
                Sweep::Level => -0.05 - 0.12 * (1.0 - f) * rnd(),
            };
            let len = rad * (0.86 + 0.14 * rnd());
            let tip = hub + out * len + Vec3::Y * len * rise;
            // The wood stops well inside the needles that clothe it.
            if woody {
                branches.push((hub, hub.lerp(tip, 0.62), (trunk_r * 0.26).clamp(0.05, 0.14)));
            }
            let sleeve = if woody { (rad * 0.32).max(floor(ARM_NEEDLE)) } else { (rad * 0.44).max(floor(MIN_NEEDLE)) };
            blobs.push(Blob::sleeve(hub.lerp(tip, 0.22), sleeve, (tip - hub) * 0.86));
        }
    }
    trunk_h
}

/// How far a conifer's needles have to stand outside its trunk, at full
/// detail, for the trunk to be covered at all.
///
/// Leaves are meshed in cells of 2x2x2 voxels and a cell is leaves only when
/// five of its eight are (`mesh.rs` `BLOCK_MIN`), so it is not enough for the
/// needles to reach one cell past the bark: there has to be room for a whole
/// cell that holds no bark, and a cell is 50 cm across with its corners 35 cm
/// from its middle. Under about 0.7 m of needles every cell round the trunk
/// is part bark, none of them is leaves, and the wood shows through a crown
/// that looks solid â€” which is exactly what it did at 0.5.
pub const CONIFER_CLOTHE: f32 = 0.75;

/// How far the needles have to stand outside a trunk of radius `trunk_r`,
/// which is `CONIFER_CLOTHE` only once the trunk is thick enough to need it.
///
/// The margin is there so a leaf cell can fall clear of the bark, so what it
/// really depends on is how many voxels of bark there are: a sapling's stem is
/// one voxel across and the cells beside it are already all leaves, while a
/// redwood's fills cells three deep. Charging every conifer the full 0.75 m
/// made the saplings â€” whole trees barely a metre wide â€” into flat-topped
/// slabs of needles.
pub fn conifer_clothe(trunk_r: f32) -> f32 {
    CONIFER_CLOTHE.min(2.5 * trunk_r + 0.12)
}

/// The narrowest any piece of a conifer's needle mass is allowed to get: a
/// clump is drawn solid only to about two thirds of its radius, so below this
/// a piece is under two voxels through and comes apart into specks.
///
/// It is deliberately not large enough to guarantee a full leaf cell. Holding
/// every clump to that (0.7) made the top of each tree a flat-sided pipe of
/// needles as tall as the crown is thin â€” a 25 m fir tapers to well under a
/// metre across, and at 25 cm voxels nothing can be both that narrow and that
/// solid. The tip is allowed to go thin and lean on its leaf cards for the
/// outline; what must never fail is the needles round the *trunk*, which is
/// `CONIFER_CLOTHE` and is enforced in `gen.rs` as well.
const MIN_NEEDLE: f32 = 0.4;

/// The narrowest the needle core up the leader gets, at the very tip. Wide
/// enough to stay one solid thread of voxels that the mesher can still find
/// leaf cells in, narrow enough that a tall fir ends in a taper rather than a
/// flat-sided pipe.
const TIP_NEEDLE: f32 = 0.5;

/// The narrowest a whorl arm's needle sleeve gets. A limb thinner than a
/// voxel is rasterised as every voxel its centre line crosses, with a margin
/// (`gen.rs`), so the wood is fatter than the radius it asked for: a sleeve
/// that only just covered the nominal limb left bare orange stubs out at the
/// tier edges all over the tree.
const ARM_NEEDLE: f32 = 0.62;

/// How fast a conifer's cone narrows by default. Near 1, which is a straight
/// cone: the silhouette at a few hundred metres is the whole of what a fir is
/// out there, and holding the crown wide to fatten its top (0.62) turned every
/// one of them into a knobbly column. The thin tip is carried by the leaf
/// cards instead.
pub const CONIFER_TAPER: f32 = 0.95;

/// How much of the parent's cross-section a child limb keeps: area is shared
/// out among the children to the power 1/2.3 (Leonardo's rule at 1/2, real
/// trees a little over it), so a limb never starts thicker than the wood that
/// feeds it and the trunk thins as it sheds limbs instead of pinching at one
/// fork.
fn share_r(parent_r: f32, share: f32) -> f32 {
    parent_r * share.clamp(0.02, 1.0).powf(1.0 / 2.3)
}

/// How far a curve turns a limb over its whole length, as (outward, upward)
/// radians. A limb is aimed half this much the other way before it is traced,
/// so the bow fits inside the crown the plant asked for instead of being added
/// to it â€” an arching limb used to end half as far out again as it was aimed.
fn bend(curve: Curve) -> glam::Vec2 {
    match curve {
        Curve::Arch => glam::Vec2::new(0.78, -0.16),
        Curve::Sweep => glam::Vec2::new(0.70, 0.76),
        Curve::Droop => glam::Vec2::new(0.40, -1.05),
        Curve::Kinked => glam::Vec2::new(0.28, 0.0),
        Curve::Straight => glam::Vec2::new(0.10, 0.0),
    }
}

/// Trace one limb as a chain of capsules along a curve, from `at` leaving
/// along `dir` and `len` m long, tapering from `r0` to `r1`. `out` is the
/// horizontal direction away from the trunk. Returns the path's points and
/// the direction it ends in, so foliage and the next fork can follow it.
#[allow(clippy::too_many_arguments)]
fn trace(branches: &mut Vec<(Vec3, Vec3, f32)>, curve: Curve, at: Vec3, dir: Vec3, out: Vec3, len: f32, r0: f32, r1: f32, segs: usize, rnd: &mut dyn FnMut() -> f32) -> (Vec<Vec3>, Vec3) {
    let mut d = dir.normalize_or_zero();
    if d == Vec3::ZERO {
        d = Vec3::Y;
    }
    let side = Vec3::new(-out.z, 0.0, out.x);
    let step = len / segs as f32;
    let mut p = at;
    let mut pts = vec![p];
    // How hard the limb turns per segment, and which way, by style.
    let wander = 0.1 + 0.12 * rnd();
    for s in 0..segs {
        let t = (s as f32 + 0.5) / segs as f32;
        let turn = match curve {
            // Bows outward over its whole length and levels off: the classic
            // spreading limb.
            Curve::Arch => out * (0.52 / segs as f32) * (1.0 + t) - Vec3::Y * (0.16 / segs as f32) * t * 2.0,
            // Out, then up: the S of a maple or an elm, tip lifted to the light.
            Curve::Sweep => out * (0.78 / segs as f32) * (1.4 - t) + Vec3::Y * (0.95 / segs as f32) * t * t * 1.6,
            // Over and down, a willow's or an old apple's bough.
            Curve::Droop => out * (0.40 / segs as f32) - Vec3::Y * (1.05 / segs as f32) * t * 1.8,
            // Kinks: no net bow, a new angle at every joint (juniper, hazel).
            Curve::Kinked => (side * if s % 2 == 0 { 1.0 } else { -1.0 } + out * 0.25) * (0.55 / segs as f32) * 2.0,
            Curve::Straight => out * (0.10 / segs as f32),
        };
        let jitter = (side * (rnd() - 0.5) + Vec3::Y * (rnd() - 0.5) * 0.6) * wander / segs as f32 * 2.0;
        d = (d + turn + jitter).normalize_or_zero();
        if d == Vec3::ZERO {
            d = Vec3::Y;
        }
        let end = p + d * step;
        let r = r0 + (r1 - r0) * t;
        branches.push((p, end, r.max(0.1)));
        p = end;
        pts.push(p);
    }
    (pts, d)
}

/// A point a fraction `f` along a traced path.
fn along(pts: &[Vec3], f: f32) -> Vec3 {
    if pts.len() < 2 {
        return pts.first().copied().unwrap_or(Vec3::ZERO);
    }
    let x = f.clamp(0.0, 1.0) * (pts.len() - 1) as f32;
    let i = (x.floor() as usize).min(pts.len() - 2);
    pts[i] + (pts[i + 1] - pts[i]) * (x - i as f32)
}

/// Build a branching tree: trunk, limbs and crown. Returns (kind, trunk
/// height, the height foliage starts at), as every growth form does.
#[allow(clippy::too_many_arguments)]
fn branching(
    p: &PlantDef,
    rnd: &mut dyn FnMut() -> f32,
    base: Vec3,
    height: f32,
    trunk_r: f32,
    crown: f32,
    flower: Option<Mat>,
    blobs: &mut Vec<Blob>,
    branches: &mut Vec<(Vec3, Vec3, f32)>,
) -> (TreeKind, f32, f32) {
    let spread = p.spread.clamp(0.0, 1.0);
    let curve = p.curve.unwrap_or(Curve::Arch);
    let canopy = p.canopy.unwrap_or(Canopy::Lobes);
    let fill = p.fill.unwrap_or(0.55).clamp(0.0, 1.0);
    // The leader: how much of the trunk carries on up through the crown
    // instead of being spent in the lowest fork. 0 gives an oak's open vase,
    // 1 a cottonwood's single spar with laterals all the way up.
    let leader = p.leader.unwrap_or(0.35).clamp(0.0, 1.0);
    // Several stems from one root (elder, hazel): they leave the ground
    // leaning and take the place of the first limbs.
    let basal = p.stems.filter(|_| p.form == Form::Branching).map(|s| lerp_range(s, rnd()).round().max(1.0) as usize).unwrap_or(1);
    // Tiers (`tier`): more limbs, from further down, reaching wider and
    // climbing less, each under a flatter pad (`crown_mass`). Lobes and vase
    // only; cloud and layers have their own massing.
    let tier = if matches!(canopy, Canopy::Lobes | Canopy::Vase) && basal == 1 { p.tier.unwrap_or(0.0).clamp(0.0, 1.0) } else { 0.0 };

    // The trunk's clear length. A wide crown forks lower; a multi-stemmed
    // plant has almost no trunk at all.
    let trunk_h = if basal > 1 { height * 0.1 + 0.25 } else { height * p.bole.map_or(0.46 - 0.12 * spread, |b| b.clamp(0.15, 0.85)) };
    let first_lo = if basal > 1 { trunk_h * 0.55 } else { trunk_h * (0.72 - 0.3 * tier) };

    // Where the first limbs leave: staggered up the top quarter of the trunk,
    // never all from one node. The node that pinched every old branching tree
    // was one point with three limbs radiating from it.
    let n_first = if basal > 1 {
        basal
    } else {
        3 + (rnd() < 0.35 + 0.5 * spread) as usize + (rnd() < spread * 0.5) as usize + (tier * 3.0).round() as usize
    };
    let depth = if height > 9.0 { 2 } else { 1 };
    let a0 = rnd() * TAU;
    // The golden angle, so limbs never line up two above two.
    const PHI: f32 = 2.399_963;
    let mut trunk_r_at = trunk_r * p.limb.unwrap_or(0.88);
    // Each first-order limb, as the twigs it ends in: a lobe of foliage is
    // then grown to cover those twigs, so the leaves always reach the ends of
    // the wood instead of leaving long bare limbs sticking out of the crown.
    let mut lobes: Vec<(Vec<Vec3>, Vec3)> = Vec::new();
    let mut twigs: Vec<Vec<Vec3>> = Vec::new();

    for k in 0..n_first {
        let f = k as f32 / n_first.max(1) as f32;
        let y = first_lo + (trunk_h - first_lo) * f + (rnd() - 0.5) * 0.2;
        let az = a0 + k as f32 * PHI + (rnd() - 0.5) * 0.5;
        let out = Vec3::new(az.cos(), 0.0, az.sin());
        let foot = base + Vec3::Y * y;
        // A limb is aimed by the box the crown is meant to fill: so far out
        // (`run`) and so far up (`rise`). The lowest limbs reach furthest out
        // and climb least, the top ones the other way about, and the two
        // together set the limb's length â€” a tall tree's crown then reaches
        // its height instead of spreading in a low flat plate.
        let deep = height - trunk_h;
        // The limb covers a little over half the crown's reach; the forks off
        // it and the lobe over them make up the rest.
        let run = crown * (0.30 + 0.20 * spread) * (1.2 - 0.4 * f) * (0.85 + 0.3 * rnd()) * (1.0 + 0.9 * tier);
        // Tiers flatten the low limbs most and the top ones hardly at all,
        // so a tiered crown still reaches the plant's height.
        let rise = deep * (0.38 + 0.30 * f) * (1.0 - 0.25 * spread) * (0.85 + 0.3 * rnd()) * (1.0 - 0.4 * tier * (1.0 - f));
        let aim = (Vec3::Y * rise + out * run).normalize();
        let b = bend(curve);
        let dir = (aim - out * b.x * 0.5 - Vec3::Y * b.y * 0.5).normalize();
        // Area conservation: this limb takes a share of the trunk and the
        // trunk goes on thinner. The share falls as the leader keeps more.
        let left = (n_first - k) as f32;
        let share = (1.0 - leader * 0.55) / left;
        let r = share_r(trunk_r_at, share.clamp(0.12, 0.85));
        trunk_r_at = share_r(trunk_r_at, (1.0 - share).clamp(0.2, 0.97));
        let len = (rise * rise + run * run).sqrt();
        let (pts, end_dir) = trace(branches, curve, foot, dir, out, len, r, r * 0.68, 4, rnd);
        let mut mine = Vec::new();
        fork(branches, curve, &pts, end_dir, out, len, r * 0.68, depth, rnd, &mut mine);
        lobes.push((mine.iter().map(|t: &Vec<Vec3>| *t.last().unwrap()).collect(), out));
        twigs.extend(mine);
    }
    // The leader above the last fork: a spar of what is left of the trunk,
    // with its own small limbs, for the trees that keep one (maples,
    // cottonwoods). Drawn as limbs, so the trunk's cylinder stops at the fork.
    if leader > 0.08 && basal == 1 {
        let foot = base + Vec3::Y * trunk_h;
        let len = height * 0.32 * leader + 0.6;
        let az = rnd() * TAU;
        let out = Vec3::new(az.cos(), 0.0, az.sin());
        let (pts, end_dir) = trace(branches, Curve::Straight, foot, Vec3::Y, out * 0.3, len, trunk_r_at, trunk_r_at * 0.6, 3, rnd);
        let mut mine = Vec::new();
        fork(branches, curve, &pts, end_dir, out, len * 0.8, trunk_r_at * 0.6, depth, rnd, &mut mine);
        lobes.push((mine.iter().map(|t: &Vec<Vec3>| *t.last().unwrap()).collect(), out));
        twigs.extend(mine);
    }

    crown_mass(canopy, blobs, &lobes, &twigs, crown, fill, spread, p.dome.unwrap_or(DOME).clamp(0.0, 1.0), tier, flower, rnd);
    let canopy_lo = lobes.iter().flat_map(|(tips, _)| tips.iter().map(|t| t.y)).fold(f32::MAX, f32::min).min(base.y + trunk_h) - base.y - crown * 0.4;
    (TreeKind::Broad, trunk_h, canopy_lo.max(0.0))
}

/// A giant's crown grown from its leaves inward (plant `boughs`): clumps of
/// leaf laid over a broad uneven dome, close enough to shut it, then limbs
/// grown out to them. A limb heads for the middle of the clumps it carries,
/// parts where they part, and thins by the share each side takes, so every
/// limb ends in leaves and no leaf hangs clear of the wood. Underneath the
/// dome is hollow and the limbs show, as under a real ceiba.
#[allow(clippy::too_many_arguments)]
fn boughs(p: &PlantDef, count: [f32; 2], rnd: &mut dyn FnMut() -> f32, base: Vec3, height: f32, trunk_r: f32, crown: f32, blobs: &mut Vec<Blob>, branches: &mut Vec<(Vec3, Vec3, f32)>) -> (TreeKind, f32, f32) {
    let n = lerp_range(count, rnd()).round().max(6.0) as usize;
    let trunk_h = height * p.bole.unwrap_or(0.3).clamp(0.15, 0.85);
    // Clumps wide enough to overlap their neighbours all over the dome.
    let clump = crown * (2.7 / n as f32).sqrt();
    let rise = 0.74;
    // The dome: its rim a little above the bole's top, its crest a clump's
    // height under the plant's. Lobed in plan, so no two crowns are round.
    let rim = trunk_h + (height - trunk_h) * 0.45;
    let up = height - rim - clump * rise;
    let (w1, w2) = (rnd() * TAU, rnd() * TAU);
    const PHI: f32 = 2.399_963;
    let a0 = rnd() * TAU;
    let mut pads: Vec<(Vec3, f32)> = Vec::with_capacity(n);
    for i in 0..n {
        // Even over the dome's surface, from the crest to just under the
        // rim, then each knocked off its place.
        let h = 1.0 - 1.08 * (i as f32 + 0.5) / n as f32;
        let ring = (1.0 - h * h).sqrt();
        let az = a0 + i as f32 * PHI + (rnd() - 0.5) * 0.35;
        let lobe = 1.0 + 0.10 * (2.0 * az + w1).cos() + 0.08 * (3.0 * az + w2).cos();
        let out = (crown - clump * 0.75) * ring * lobe * (0.90 + 0.16 * rnd());
        let r = clump * (0.84 + 0.36 * rnd());
        let y = rim + up * h * (0.90 + 0.12 * rnd());
        pads.push((base + Vec3::new(az.cos() * out, y, az.sin() * out), r));
    }
    for &(c, r) in &pads {
        blobs.push(Blob::dome(c, r, rise * (0.9 + 0.25 * rnd())));
    }

    // The bole's top, rounded over, with the limbs leaving round and below it.
    let top_r = trunk_r * (1.0 - p.trunk_taper.unwrap_or(TRUNK_TAPER).clamp(0.0, 0.85));
    branches.push((base + Vec3::Y * (trunk_h - top_r), base + Vec3::Y * (trunk_h - 0.1), top_r));
    // Each limb takes a slice of the crown, no two the same width.
    let limbs = 4 + (rnd() < 0.6) as usize + (rnd() < 0.35) as usize;
    let turn = rnd() * TAU;
    let cuts: Vec<f32> = (0..limbs).map(|k| (k as f32 + 0.55 * (rnd() - 0.5)) / limbs as f32).collect();
    let mut slices: Vec<Vec<(Vec3, f32)>> = vec![Vec::new(); limbs];
    for &pad in &pads {
        let d = pad.0 - base;
        let f = ((d.z.atan2(d.x) - turn) / TAU).rem_euclid(1.0);
        let k = cuts.iter().rposition(|&c| f >= c).unwrap_or(limbs - 1);
        slices[k].push(pad);
    }
    for (k, mine) in slices.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
        let mid = middle(mine);
        let out = Vec3::new(mid.x - base.x, 0.0, mid.z - base.z).normalize_or_zero();
        let foot = base + Vec3::Y * trunk_h * (0.80 + 0.18 * ((k * 2) % limbs) as f32 / limbs as f32);
        let r = share_r(trunk_r * p.limb.unwrap_or(0.88), mine.len() as f32 / n as f32);
        // Out of the bole low and wide, then up to the light.
        let dir = (out + Vec3::Y * (0.35 + 0.5 * rnd())).normalize();
        bough(branches, foot, dir, r, mine, rnd);
    }
    let lo = blobs.iter().map(|b| b.c.y - b.r * rise).fold(f32::MAX, f32::min) - base.y;
    (TreeKind::Broad, trunk_h, lo.max(0.0))
}

/// The middle of a set of leaf clumps.
fn middle(pads: &[(Vec3, f32)]) -> Vec3 {
    pads.iter().fold(Vec3::ZERO, |a, b| a + b.0) / pads.len().max(1) as f32
}

/// One limb of a `boughs` crown, `r` thick, leaving `at` along `dir` to carry
/// `pads`: on toward their middle, then parted between them.
fn bough(branches: &mut Vec<(Vec3, Vec3, f32)>, at: Vec3, dir: Vec3, r: f32, pads: &[(Vec3, f32)], rnd: &mut dyn FnMut() -> f32) {
    const TWIG: f32 = 0.13;
    let mid = middle(pads);
    let last = pads.len() == 1;
    // The last limb ends low in its clump; the others part short of the
    // middle of theirs, sooner the more they carry.
    let to = if last { mid - Vec3::Y * pads[0].1 * 0.15 } else { at.lerp(mid, 0.34 + 0.12 * rnd() + 0.5 / pads.len() as f32) };
    let len = at.distance(to);
    let end_r = if last { TWIG } else { (r * 0.86).max(TWIG) };
    let mut heading = dir;
    let mut tip = at;
    if len > 0.3 {
        // A curve that leaves the way its parent was going and comes round to
        // the clumps, with a slight kink at each joint.
        let aim = (to - at) / len;
        let arrive = (aim * 1.4 + (mid - to).normalize_or_zero() * 0.4 + Vec3::Y * 0.25).normalize();
        let (m0, m1) = (dir * len * 0.9, arrive * len * 0.9);
        let segs = (len / 2.6).ceil().clamp(2.0, 6.0) as usize;
        for k in 1..=segs {
            let t = k as f32 / segs as f32;
            let (t2, t3) = (t * t, t * t * t);
            let mut q = at * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + to * (3.0 * t2 - 2.0 * t3) + m1 * (t3 - t2);
            if k < segs {
                q += Vec3::new(rnd() - 0.5, (rnd() - 0.5) * 0.7, rnd() - 0.5) * (len / segs as f32) * 0.28;
            }
            branches.push((tip, q, r + (end_r - r) * (t - 0.5 / segs as f32)));
            heading = (q - tip).normalize_or_zero();
            tip = q;
        }
    }
    if last {
        // Two or three twigs spread under the clump.
        let (_, pr) = pads[0];
        let a0 = rnd() * TAU;
        for k in 0..2 + (rnd() < 0.5) as usize {
            let a = a0 + k as f32 * 2.3 + rnd() * 0.5;
            let from = at.lerp(tip, 0.72);
            branches.push((from, mid + Vec3::new(a.cos() * pr * 0.6, -pr * 0.05, a.sin() * pr * 0.6), TWIG));
        }
        return;
    }
    // Part between the two clumps that lie furthest apart as seen from here.
    let way: Vec<Vec3> = pads.iter().map(|q| (q.0 - tip).normalize_or_zero()).collect();
    let (mut a, mut b, mut apart) = (0, 1, f32::MAX);
    for i in 0..way.len() {
        for j in i + 1..way.len() {
            let d = way[i].dot(way[j]);
            if d < apart {
                (a, b, apart) = (i, j, d);
            }
        }
    }
    let (mut one, mut two) = (Vec::new(), Vec::new());
    for (i, &q) in pads.iter().enumerate() {
        let first = i == a || (i != b && way[i].dot(way[a]) > way[i].dot(way[b]));
        if first { &mut one } else { &mut two }.push(q);
    }
    for part in [one, two] {
        let share = part.len() as f32 / pads.len() as f32;
        let d = (heading * 0.8 + (middle(&part) - tip).normalize_or_zero()).normalize_or_zero();
        bough(branches, tip, d, share_r(end_r, share).max(TWIG), &part, rnd);
    }
}

/// Fork the end of a limb into two or three, and again, down to the twigs,
/// which are collected in `twigs` for the foliage pass.
#[allow(clippy::too_many_arguments)]
fn fork(branches: &mut Vec<(Vec3, Vec3, f32)>, curve: Curve, pts: &[Vec3], dir: Vec3, out: Vec3, len: f32, r: f32, depth: u32, rnd: &mut dyn FnMut() -> f32, twigs: &mut Vec<Vec<Vec3>>) {
    let at = *pts.last().unwrap();
    if depth == 0 {
        twigs.push(pts.to_vec());
        return;
    }
    let n = 2 + (rnd() < 0.45) as usize;
    let a0 = rnd() * TAU;
    for k in 0..n {
        let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.7;
        // A child leans out from its parent, not from the trunk: the spread
        // of a crown comes from these, not from the first limbs' angle.
        let o = (Vec3::new(az.cos(), 0.0, az.sin()) * 0.75 + out * 0.5).normalize_or_zero();
        let o = if o == Vec3::ZERO { out } else { o };
        let tilt = 0.20 + 0.22 * rnd();
        let d = (dir * (1.0 - tilt) + o * tilt).normalize();
        let cr = share_r(r, 1.0 / n as f32);
        // Well under half the parent: the twigs stay inside the lobe of
        // foliage grown over them.
        let cl = len * (0.26 + 0.12 * rnd());
        let (cp, cd) = trace(branches, curve, at, d, o, cl, cr, cr * 0.6, 3, rnd);
        fork(branches, curve, &cp, cd, o, cl, cr * 0.6, depth - 1, rnd, twigs);
    }
}

/// Mass the foliage over the limbs in the named style. Each entry of `lobes`
/// is one first-order limb's twig tips with the way the limb heads; `twigs`
/// are all the terminal paths.
#[allow(clippy::too_many_arguments)]
fn crown_mass(style: Canopy, blobs: &mut Vec<Blob>, lobes: &[(Vec<Vec3>, Vec3)], twigs: &[Vec<Vec3>], crown: f32, fill: f32, spread: f32, dome: f32, tier: f32, flower: Option<Mat>, rnd: &mut dyn FnMut() -> f32) {
    // Leaves clothing the outer part of every twig, in every style: a limb
    // ends in foliage along it, not in one ball stuck on the tip.
    let sleeve_r = crown
        * match style {
            Canopy::Tufts => 0.19,
            Canopy::Layers => 0.16,
            _ => 0.17,
        };
    for pts in twigs {
        let a = along(pts, 0.45);
        let b = *pts.last().unwrap();
        let r = sleeve_r * (0.85 + 0.3 * rnd());
        if style == Canopy::Tufts {
            blobs.push(Blob::ball(b + Vec3::Y * r * 0.3, r * 1.2));
        } else {
            blobs.push(Blob::sleeve(a, r, b - a));
        }
    }
    // One lobe per limb: centred on its twigs and just big enough to cover
    // them, so no wood is left bare outside the leaves.
    let mut mass: Vec<(Vec3, f32, Vec3)> = Vec::new();
    for (tips, out) in lobes {
        if tips.is_empty() {
            continue;
        }
        let c = tips.iter().fold(Vec3::ZERO, |a, b| a + *b) / tips.len() as f32;
        let span = tips.iter().map(|t| t.distance(c)).fold(0.0f32, f32::max);
        let wide = if style == Canopy::Vase { 0.68 } else { 0.55 } + 0.12 * tier;
        let r = (span + sleeve_r * 0.9).clamp(crown * 0.3, crown * wide);
        mass.push((c, r, *out));
    }
    if mass.is_empty() {
        return;
    }
    let n = mass.len() as f32;
    let mid = mass.iter().fold(Vec3::ZERO, |a, b| a + b.0) / n;
    let rx = mass
        .iter()
        .map(|(c, r, _)| Vec3::new(c.x - mid.x, 0.0, c.z - mid.z).length() + r * 0.5)
        .fold(0.0f32, f32::max)
        .max(crown * 0.5);
    let top = mass.iter().map(|(c, r, _)| c.y + r * 0.4).fold(f32::MIN, f32::max);

    match style {
        // Flat tiers over the limbs: an elder's or a dogwood's layered crown,
        // a cypress's flat open top. A tier is a low dome over each lobe with
        // a plate knitting it to the next, not one disc across the whole
        // crown, which came out a hard mushroom cap.
        Canopy::Layers => {
            for (c, r, _) in &mass {
                blobs.push(Blob::dome(*c + Vec3::Y * r * 0.05, r * (1.05 + 0.15 * rnd()), 0.42 + 0.12 * rnd()));
            }
            for i in 0..mass.len() {
                if mass.len() < 2 || rnd() > 0.5 + 0.5 * fill {
                    continue;
                }
                let (a, ra, _) = mass[i];
                let (b, rb, _) = mass[(i + 1) % mass.len()];
                if a.distance(b) > (ra + rb) * 1.4 {
                    continue;
                }
                blobs.push(Blob::plate((a + b) * 0.5, (a.distance(b) * 0.45).max(crown * 0.3), Vec3::Y, 0.4 + 0.15 * rnd()));
            }
        }
        // Nothing over the twigs: an open, sparse crown.
        Canopy::Tufts => {}
        // One soft mass over the whole crown, few notches: the lobes with
        // every notch bridged, under a dome that sits on top of them. Centred
        // at the lobes' tops, so the crown stays hollow underneath and the
        // limbs show below it (a live oak's reaching boughs).
        Canopy::Cloud => {
            for (c, r, _) in &mass {
                blobs.push(Blob::dome(*c + Vec3::Y * r * 0.1, *r, 0.95));
            }
            for i in 0..mass.len() {
                let (a, _, _) = mass[i];
                let (b, _, _) = mass[(i + 1) % mass.len()];
                if mass.len() > 1 {
                    blobs.push(Blob::plate((a + b) * 0.5, (a.distance(b) * 0.5).max(crown * 0.35), Vec3::Y, 0.5));
                }
            }
            blobs.push(Blob::dome(Vec3::new(mid.x, top - crown * 0.15, mid.z), rx * (0.8 + 0.2 * dome), 0.7));
        }
        // Lobes over the limbs. "vase" stands them taller and pulls them in
        // over the trunk, for a beech's or an elm's upswept crown; the
        // default lets them lie out broad, an oak's or a maple's.
        _ => {
            let (rise, pull, bridge) = if style == Canopy::Vase { (1.25, -0.18, (fill * 0.5 + 0.5).min(1.0)) } else { (1.0, 0.08, fill) };
            // Tiered crowns: each lobe a flatter pad pushed out over its limb,
            // and most notches left open, so sky shows between the tiers.
            let (rise, pull, bridge) = (rise * (1.0 - 0.5 * tier), pull + 0.15 * tier, bridge * (1.0 - 0.7 * tier));
            for (c, r, out) in &mass {
                blobs.push(Blob::dome(*c + *out * r * pull + Vec3::Y * r * 0.12, *r, rise + 0.2 * rnd()));
            }
            let fill = bridge;
            // Infill: a plate bridging each neighbouring pair of lobes, some
            // of the time, part of the way. `fill` 0 leaves every notch open.
            for i in 0..mass.len() {
                if mass.len() < 2 || rnd() > fill {
                    continue;
                }
                let (a, ra, _) = mass[i];
                let (b, rb, _) = mass[(i + 1) % mass.len()];
                let gap = a.distance(b);
                if gap > (ra + rb) * 1.5 {
                    continue;
                }
                let c = (a + b) * 0.5 + Vec3::Y * crown * 0.08;
                blobs.push(Blob::plate(c, (gap * 0.45).clamp(crown * 0.25, crown * 0.7) * (0.7 + 0.35 * fill), Vec3::Y, 0.45 + 0.2 * rnd()));
            }
            // A broken crest: a few small domes riding over the top, where
            // `dome` asks for a fuller crown.
            let crest = (dome * (2.0 + 2.0 * spread) * (1.0 - tier)).round() as usize;
            for _ in 0..crest {
                let a = rnd() * TAU;
                let d = rx * 0.6 * rnd().sqrt();
                blobs.push(Blob::dome(
                    Vec3::new(mid.x + a.cos() * d, top - crown * (0.1 + 0.25 * rnd()), mid.z + a.sin() * d),
                    crown * (0.36 + 0.2 * rnd()),
                    0.85,
                ));
            }
        }
    }

    // Flower heads: flat corymbs lying on the sunlit top of the crown, in
    // their own colour over the green (elder, rowan, hawthorn).
    if let Some(fl) = flower {
        let heads = 6 + (rnd() * 7.0) as usize;
        for _ in 0..heads {
            let a = rnd() * TAU;
            let d = rx * (0.2 + 0.8 * rnd().sqrt());
            let y = top - crown * (0.22 - 0.2 * rnd());
            blobs.push(Blob::plate(Vec3::new(mid.x + a.cos() * d, y, mid.z + a.sin() * d), crown * (0.16 + 0.1 * rnd()), Vec3::Y, 0.3).of(fl));
        }
    }
}

/// A herb marker for a flower stalk (plant `stalk`) at the heart of the plant
/// standing at `base`: one voxel of `mat` that the sprite pass draws as the
/// stalk (mesh/sprites.rs `Herb::Stalk`). The marker climbs out of the
/// rosette's solid heart when it is drawn (gen.rs draw_tree).
fn stalk_marker(mat: Mat, base: Vec3, seed: u32) -> Tree {
    Tree {
        pos: base,
        kind: TreeKind::Broad,
        trunk_h: 0.0,
        trunk_r: 0.0,
        blobs: Vec::new(),
        canopy_lo: 0.0,
        top: 1.0,
        radius: 1.0,
        leaf: mat,
        bark: 0,
        seed,
        squash: 1.0,
        branches: Vec::new(),
        plant: crate::world::gen::NO_PLANT,
        flare: 0.0,
        autumn: 0,
        flower: 0,
        sticks: 0.0,
        taper: crate::world::flora::TRUNK_TAPER,
        tube_limbs: false,
        blob_ids: Vec::new(),
        tufts: Vec::new(),
    }
}

/// How much a placement rule wants a plant at `p` (0..1).
fn weight(w: &World, pl: &Placement, p: Vec2, biome: u8, seed: u32) -> f32 {
    let f = &w.f;
    let par = |k: &str, d: f32| pl.params.get(k).copied().unwrap_or(d);
    match pl.verb {
        PlaceVerb::Clustered => {
            let s = par("size", 40.0);
            let n = fbm2(p.x / s, p.y / s, 3, seed) * 0.5 + 0.5;
            super::noise::smoothstep(par("min", 0.45), par("max", 0.62), n)
        }
        PlaceVerb::Edge => {
            // Near where this biome meets another; with `field`, only one of
            // the biomes it names, comma-separated ("rib_dunes,rib_plain":
            // a beach's edge where the grass starts).
            let width = par("width", 14.0);
            let only = pl
                .field
                .as_deref()
                .map(|names| names.split(',').filter_map(|n| w.lib.biomes.iter().position(|b| b.name == n.trim())).collect::<Vec<_>>());
            let mut near = false;
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0;
                let q = p + Vec2::new(a.cos(), a.sin()) * width;
                let other = f.biome[f.idx(q.x, q.y)];
                if other != biome && only.as_ref().is_none_or(|o| o.contains(&(other as usize))) {
                    near = true;
                    break;
                }
            }
            if near {
                1.0
            } else {
                par("inner", 0.05)
            }
        }
        PlaceVerb::Riparian => {
            let d = f.river_dist[f.idx(p.x, p.y)];
            (-d / par("width", 12.0)).exp()
        }
        PlaceVerb::Gradient => {
            let i = f.idx(p.x, p.y);
            let v = match pl.field.as_deref() {
                Some("strange") => f.strange[i],
                Some("moist") => f.moist[i],
                Some("elev") => f.h[i] - f.sea,
                Some("slope") => f.slope[i],
                Some("coast") => f.coast_dist[i],
                _ => 1.0,
            };
            super::noise::smoothstep(par("min", 0.0), par("max", 1.0), v)
        }
        PlaceVerb::Ring => {
            let c = Vec2::new(par("x", 0.0), par("z", 0.0));
            let d = p.distance(c);
            (-((d - par("radius", 50.0)) / par("width", 10.0)).powi(2)).exp()
        }
        _ => 1.0,
    }
}

/// Every biome's plants, by their placement rules.
/// A plant the scan has decided on, waiting to be grown.
///
/// Growing one is pure -- the library, a spot and a seed in, a tree out --
/// and it is most of what this stage costs, so the growing is done after the
/// scan, in bands across the machine's cores. The scan itself has to stay in
/// one piece: every plant placed blocks the ground around it for the ones
/// after it (`taken`), so which plants there are depends on the order they
/// are decided in.
enum Sow {
    /// A library plant. `depth` is the water over it, for one that grows up
    /// to the surface. `size` scales it (placement v2's age classes: under 1
    /// young, over 1 old); `like` is a plant whose bark and leaves it wears
    /// (a generic sapling in its parent's colours).
    Plant { gi: usize, depth: Option<f32>, base: Vec3, seed: u32, worn: Worn, size: f32, like: Option<usize> },
    /// The flower stalk from the heart of a rosette.
    Stalk { mat: Mat, base: Vec3, seed: u32 },
}

/// `plant` at `size` (heights by it, the trunk by a little more and the
/// crown by a little less, as a tree thickens and spreads with age), in the
/// colours of `like` if given.
pub(super) fn aged(plant: &PlantDef, size: f32, like: Option<&PlantDef>) -> PlantDef {
    let mut g = plant.clone();
    // A dead tree's skeleton, measured from the living tree it was.
    if let (Some(k), Some(p)) = (plant.skeleton, like) {
        let ph = (p.height[0] + p.height[1]) * 0.5 * size;
        let tr = p.trunk_radius.map(|r| r * size.powf(1.3));
        let cr = (p.crown_radius[0] + p.crown_radius[1]) * 0.5 * size.powf(0.8);
        g.height = match k {
            Skeleton::Standing => [ph * 0.55, ph * 0.85],
            Skeleton::Broken => [(ph * 0.15).max(1.5), (ph * 0.35).max(2.5)],
            Skeleton::Stump => [(tr[0] * 2.0).clamp(0.35, 0.8), (tr[1] * 3.0).clamp(0.5, 1.3)],
            Skeleton::Log => [ph * 0.45, ph * 0.8],
        };
        g.trunk_radius = tr;
        g.crown_radius = match k {
            Skeleton::Standing => [cr * 0.3, cr * 0.5],
            Skeleton::Broken => [cr * 0.15, cr * 0.25],
            Skeleton::Stump | Skeleton::Log => [0.0, 0.0],
        };
        g.buttress = p.buttress * size;
        g.bark = p.bark.clone();
        g.leaf = None;
        g.autumn = None;
        g.flower = None;
        return g;
    }
    if size != 1.0 {
        g.height = g.height.map(|h| h * size);
        g.trunk_radius = g.trunk_radius.map(|r| r * size.powf(1.3));
        g.crown_radius = g.crown_radius.map(|r| r * size.powf(0.8));
        g.buttress *= size.powf(1.5);
    }
    if let Some(p) = like {
        g.bark = p.bark.clone();
        g.leaf = p.leaf.clone();
        g.autumn = p.autumn.clone();
        g.flower = None;
    }
    g
}

/// Grow what the scan decided on, in the order it decided.
fn grow_all(w: &World, sow: &[Sow]) -> Vec<super::gen::Tree> {
    let threads = crate::world::fields::build_threads();
    let per = sow.len().div_ceil(threads).max(1);
    let lib = &w.lib;
    let grown = |s: &Sow| match s {
        Sow::Stalk { mat, base, seed } => stalk_marker(*mat, *base, *seed),
        Sow::Plant { gi, depth, base, seed, worn, size, like } => {
            let plant = &lib.plants[*gi];
            if *size != 1.0 || like.is_some() {
                return grow(lib, &aged(plant, *size, like.map(|p| &lib.plants[p])), *base, *seed, *worn);
            }
            match depth {
                // Kelp's height is a share of the water over it: up to the
                // surface. Coral keeps its own.
                Some(d) if plant.form == Form::Kelp => {
                    let mut g = plant.clone();
                    g.height = [d * g.height[0], d * g.height[1]];
                    grow(lib, &g, *base, *seed, *worn)
                }
                // Coral stays under the water it grows in: on a shallow flat a
                // colony is as tall as the water allows, not taller.
                Some(d) if plant.form.is_coral() && plant.height[1] > d - 0.35 => {
                    let mut g = plant.clone();
                    let top = (d - 0.35).max(0.3);
                    g.height = [g.height[0].min(top), top];
                    g.crown_radius = g.crown_radius.map(|c| c * (top / plant.height[1]).clamp(0.5, 1.0));
                    grow(lib, &g, *base, *seed, *worn)
                }
                _ => grow(lib, plant, *base, *seed, *worn),
            }
        }
    };
    // A fallen log grows as a standing trunk and is then laid down.
    let one = |s: &Sow| {
        let t = grown(s);
        match s {
            Sow::Plant { gi, .. } if lib.plants[*gi].skeleton == Some(Skeleton::Log) => lay_down(w, t),
            _ => t,
        }
    };
    let mut bands: Vec<Vec<super::gen::Tree>> = Vec::new();
    std::thread::scope(|sc| {
        let mut handles = Vec::new();
        for band in sow.chunks(per) {
            let one = &one;
            handles.push(sc.spawn(move || band.iter().map(one).collect::<Vec<_>>()));
        }
        bands = handles.into_iter().map(|h| h.join().expect("a band of plants")).collect();
    });
    bands.into_iter().flatten().collect()
}

/// Water over a cell from a lake or cenote (not the sea's own level, which a
/// river's channel runs on at past its mouth, for the tide), metres.
fn inland_depth(w: &World, i: usize) -> Option<f32> {
    w.f.inland.get(&(i as u32)).filter(|wet| wet.level > w.f.sea).map(|wet| wet.level - w.f.h[i])
}

/// How far round a trunk the ground must be clear of other plants, metres.
fn clear_of(form: Form) -> f32 {
    match form {
        Form::Herb => 0.7,
        Form::Shrub => 0.8,
        _ => 1.6,
    }
}

/// Whether plant `plant` of biome `bi` may stand at `p` at all: in the
/// world, in its biome, on free ground with room overhead, not too steep, at
/// the water depth it takes. The cell's index and the water over it if so.
/// Pure: the same answer in either placement. With `any_biome` the spot may
/// lie in another biome (placement v2's border zones); the caller decides.
fn spot(w: &World, plant: &PlantDef, bi: usize, p: Vec2, taken: &[bool], room: &[f32], any_biome: bool) -> Option<(usize, f32)> {
    let size = w.f.size;
    if p.x < 2.0 || p.y < 2.0 || p.x > size - 2.0 || p.y > size - 2.0 {
        return None;
    }
    let i = w.f.idx(p.x, p.y);
    if (!any_biome && w.f.biome[i] as usize != bi) || taken[i] || room[i] < plant.height[1] + 1.0 {
        return None;
    }
    // A tree whose crown would stand round a high deck (a canopy platform, a
    // walkway) grows somewhere else: from the deck you would see nothing but
    // its leaves.
    if plant.height[1] > super::route::HIGH_DECK && plant.form != Form::Herb && !w.ribbons.is_empty() {
        let g = w.f.h[i];
        let crown = (g + plant.crown_base.unwrap_or(0.35) * plant.height[0] - 2.0, g + plant.height[1] + 2.0);
        if w.ribbons.deck_in(p, plant.crown_radius[1] + 1.5, g + super::route::HIGH_DECK, crown.0, crown.1) {
            return None;
        }
    }
    if w.f.slope[i] > plant.max_slope {
        return None;
    }
    // Beside a sheer drop the smoothed height is somewhere in the air between
    // the top and the foot: nothing grows there.
    if (w.f.height(p.x, p.y) - w.f.h[i]).abs() > 0.75 {
        return None;
    }
    // Land plants keep out of the sea; water plants grow only under their
    // depth of it. Under a lake or a cenote, its own surface; else the sea's.
    let depth = inland_depth(w, i).filter(|_| w.f.water[i] == Water::Open).unwrap_or(w.f.sea - w.f.h[i]);
    match (plant.water_depth, plant.standing_water) {
        (Some([lo, hi]), _) | (None, Some([lo, hi])) if depth < lo || depth > hi => return None,
        (None, None) if depth > -0.6 => return None,
        _ => {}
    }
    // A coral needs room under the surface for its smallest colony; on a flat
    // too shallow for it, something lower grows instead.
    if plant.form.is_coral() && depth - 0.35 < plant.height[0] * 0.75 {
        return None;
    }
    Some((i, depth))
}

/// Whether another plant's trunk stands within `clear` of `p`.
fn crowded(taken: &[bool], n: usize, p: Vec2, clear: f32) -> bool {
    let r = (clear / CELL) as i32;
    let (ix, iz) = ((p.x / CELL) as i32, (p.y / CELL) as i32);
    for dz in -r..=r {
        for dx in -r..=r {
            let (x, z) = (ix + dx, iz + dz);
            if x >= 0 && z >= 0 && (x as usize) < n && (z as usize) < n && taken[z as usize * n + x as usize] && (dx != 0 || dz != 0) {
                return true;
            }
        }
    }
    false
}

/// Sow plant `pi` (or now and then one of its rare morphs) at `p`, with a
/// flower stalk from the heart of some rosettes.
#[allow(clippy::too_many_arguments)]
fn sow_at(w: &World, sow: &mut Vec<Sow>, pi: usize, morphs: &[(usize, f32)], pick: Option<&MorphPick>, p: Vec2, depth: f32, h0: u32, seed: u32, size: f32) {
    let base = Vec3::new(p.x, w.f.height(p.x, p.y) - 0.1, p.y);
    let gi = crate::variety::pick(morphs, unit(hash32(h0 ^ 0x6d6f_7270))).unwrap_or(pi);
    let grown = &w.lib.plants[gi];
    // What this patch of ground is growing: one coat for the blob, so a
    // cluster is of one colour.
    let worn = coat_at(&w.lib, gi, pick, p.x, p.y, seed);
    sow.push(Sow::Plant {
        gi,
        depth: grown.water_depth.is_some().then_some(depth),
        base,
        seed: hash32(h0 ^ 0x1234_5678),
        worn,
        size,
        like: None,
    });
    if let Some((mat, share)) = &grown.stalk {
        if unit(hash32(h0 ^ 0x7374_616c)) < *share {
            if let Some(m) = worn.get("stalk").or_else(|| w.lib.material(mat)) {
                sow.push(Sow::Stalk {
                    mat: m,
                    base,
                    seed: hash32(h0 ^ 0x5157),
                });
            }
        }
    }
}

/// Whether this world places its plants by site (world.json `"plants":
/// "v2"`). `VG_PLANTS=v1` or `v2` overrides it, for comparing the two.
pub fn placement_v2(w: &World) -> bool {
    match lur_base::knob::VG_PLANTS.get() {
        Some("v2") => true,
        Some("v1") => false,
        _ => w.def.plants.as_deref() == Some("v2"),
    }
}

pub fn place_plants(w: &mut World) {
    let n = w.f.n;
    let mut taken = vec![false; n * n];
    // Structures and paths are off limits; mark footprints. So is the ground
    // under a deck that stands clear of it: a crown would come up through the
    // planks.
    // Water plants may grow in a lake or a cenote deeper than a couple of
    // metres; everything else keeps out of open water.
    // Under a high deck (a canopy walk) the ground still grows, but only
    // what stays under the planks: the room there, per cell, metres.
    let mut room = vec![f32::MAX; n * n];
    for i in 0..n * n {
        let deep_inland = w.f.water[i] == Water::Open && inland_depth(w, i).is_some_and(|d| d > 2.0);
        if w.f.occupied[i] || (w.f.water[i] != Water::None && !deep_inland) {
            taken[i] = true;
        }
        if w.ribbons.is_empty() {
            continue;
        }
        if let Some(y) = w.ribbons.deck_over(w.f.centre(i), 2.0) {
            let up = y - w.f.h[i];
            if up < super::route::HIGH_DECK {
                taken[i] = true;
            } else {
                room[i] = up;
            }
        }
    }
    let mut sow: Vec<Sow> = Vec::new();
    let mut vines = Vec::new();
    if placement_v2(w) && w.site.is_some() {
        let (counts, young, dead, filled) = place_by_site(w, &mut taken, &room, &mut sow, &mut vines);
        if filled > 0 {
            w.log.push(format!("plants v2: fill adds {filled} plant uses from the world's pool by habitat"));
        }
        let by: Vec<String> = LAYERS.iter().zip(counts).map(|(l, c)| format!("{c} {l}")).collect();
        w.log.push(format!("plants v2, by site, tallest first: {}, {young} saplings round their parents and {dead} dead trees", by.join(", ")));
    } else {
        place_by_list(w, &mut taken, &room, &mut sow, &mut vines);
    }
    dress_banks(w, &mut taken, &room, &mut sow);
    let mut trees = grow_all(w, &sow);
    trees.extend(place_growths(w));
    for (bi, ui, pi) in vines {
        if w.lib.plants[pi].form == Form::Crust {
            place_crusts(w, &mut trees, bi, ui, pi);
        } else {
            place_vines(w, &mut trees, bi, ui, pi);
        }
    }
    carried_vines(w, &mut trees);
    // Plants taking ruins in a wet, warm climate (overgrow.rs).
    if let Some(line) = super::overgrow::overgrow(w, &mut trees) {
        w.log.push(line);
    }
    w.trees = trees;
}

/// The plants of the world's turfed banks (`WorldDef::bank_dress`): reeds
/// and tall grass up the face, a willow or two at the lip. They come after
/// every biome's own plants, on the ground those left, so dressing the banks
/// moves nothing else. A bank is far steeper than the plants' `max_slope`,
/// which herbs and canes ignore here; a woody plant takes some more slope
/// than usual.
fn dress_banks(w: &mut World, taken: &mut [bool], room: &[f32], sow: &mut Vec<Sow>) {
    let Some(dress) = w.def.bank_dress.clone().filter(|d| !d.plants.is_empty()) else { return };
    let (turf, map) = super::gen::bank_map(w);
    if turf <= 0.0 {
        return;
    }
    for u in dress.plants.iter().filter(|u| w.lib.plant(&u.plant).is_none()) {
        w.warnings.push(format!("bank_dress: unknown plant {}", u.plant));
    }
    if let Some(m) = dress.foot.as_ref().filter(|m| w.lib.material(m).is_none()) {
        w.warnings.push(format!("bank_dress: unknown material {m}"));
    }
    let f = &w.f;
    let n = f.n;
    // The bank's cells, in order, with their height over the water.
    let mut cells: Vec<(usize, f32)> = map
        .iter()
        .filter_map(|(&k, &(d, level))| {
            let i = k as usize;
            let rise = f.h[i] - level;
            // The face, or the strip right by the water; the level meadow
            // behind the lip is the biome's.
            let face = (f.slope[i] > 0.45 && f.slope[i] < 3.2) || rise < 0.5;
            (d < 15.0 && face && rise > -0.4 && f.water[i] == Water::None && f.h[i] > f.sea + 0.3).then_some((i, rise))
        })
        .collect();
    cells.sort_unstable_by_key(|c| c.0);
    let mut count = 0usize;
    // Woody plants first: the rest fills in round them.
    let mut plants: Vec<_> = dress.plants.iter().filter_map(|u| w.lib.plant(&u.plant).map(|pi| (u, pi))).collect();
    plants.sort_by_key(|&(_, pi)| !woody(w.lib.plants[pi].form));
    for (u, pi) in plants {
        let plant = &w.lib.plants[pi];
        let morphs = w.lib.plant_morphs(pi);
        let seed = hash32(w.def.seed ^ name_key(&u.plant) ^ 0x6261_6e6b);
        let is_woody = woody(plant.form);
        for &(i, rise) in &cells {
            if taken[i] || rise < u.rise[0] || rise > u.rise[1] || room[i] < plant.height[1] + 1.0 {
                continue;
            }
            if is_woody && f.slope[i] > plant.max_slope + 0.5 {
                continue;
            }
            let (x, z) = ((i % n) as i32, (i / n) as i32);
            let h0 = hash2(x, z, seed);
            let p = Vec2::new((x as f32 + 0.25 + 0.5 * unit(h0)) * CELL, (z as f32 + 0.25 + 0.5 * unit(hash32(h0 ^ 1))) * CELL);
            // In patches, so the bank isn't one hedge.
            let patch = if is_woody { 0.5 } else { super::noise::smoothstep(0.42, 0.6, fbm2(p.x / 11.0, p.y / 11.0, 2, seed) * 0.5 + 0.5) };
            if unit(hash32(h0 ^ 2)) > u.density * patch * CELL * CELL {
                continue;
            }
            if (f.height(p.x, p.y) - f.h[i]).abs() > 1.2 || (is_woody && crowded(taken, n, p, clear_of(plant.form))) {
                continue;
            }
            taken[i] = true;
            sow_at(w, sow, pi, &morphs, None, p, -rise, h0, seed, 1.0);
            count += 1;
        }
    }
    w.log.push(format!("bank dressing: {count} plants on {} cells of turfed bank", cells.len()));
}

/// Placement v1: each present biome's plant list in order. Every plant
/// placed blocks the ground round it for the ones after, so whichever is
/// listed first takes a spot.
fn place_by_list(w: &World, taken: &mut [bool], room: &[f32], sow: &mut Vec<Sow>, vines: &mut Vec<(usize, usize, usize)>) {
    let n = w.f.n;
    let size = w.f.size;
    // Only the biomes some cell took: the library holds every world's, and
    // each plant entry walks the whole map.
    let mut present = vec![false; w.lib.biomes.len()];
    for &b in &w.f.biome {
        present[b as usize] = true;
    }
    for (bi, b) in w.lib.biomes.iter().enumerate() {
        if !present[bi] {
            continue;
        }
        for (ui, u) in b.plants.iter().enumerate() {
            let Some(pi) = w.lib.plant(&u.plant) else {
                continue;
            };
            let plant = &w.lib.plants[pi];
            let morphs = w.lib.plant_morphs(pi);
            if u.density <= 0.0 {
                continue;
            }
            // Vines and crusts need their hosts placed first.
            if plant.form == Form::Vine || plant.form == Form::Crust {
                vines.push((bi, ui, pi));
                continue;
            }
            let g = (1.0 / u.density).sqrt().max(0.8);
            let seed = hash32(w.def.seed ^ name_key(&w.lib.biomes[bi].name) ^ use_key(w.def.seeds_v1(), ui, &u.plant, 0x9e37_79b9));
            let spacing = pl_spacing(&u.placement);
            let mut lone: Vec<Vec2> = Vec::new();
            let cells = (size / g).ceil() as i32;
            let clear = clear_of(plant.form);
            for cz in 0..cells {
                for cx in 0..cells {
                    let h0 = hash2(cx, cz, seed);
                    let p = Vec2::new((cx as f32 + 0.15 + 0.7 * unit(h0)) * g, (cz as f32 + 0.15 + 0.7 * unit(hash32(h0 ^ 1))) * g);
                    let Some((i, depth)) = spot(w, plant, bi, p, taken, room, false) else {
                        continue;
                    };
                    if unit(hash32(h0 ^ 2)) > weight(w, &u.placement, p, bi as u8, seed) {
                        continue;
                    }
                    if let Some(sp) = spacing {
                        if lone.iter().any(|q| q.distance(p) < sp) {
                            continue;
                        }
                        lone.push(p);
                    }
                    // Keep trunks apart.
                    if crowded(taken, n, p, clear) {
                        continue;
                    }
                    taken[i] = true;
                    sow_at(w, sow, pi, &morphs, u.morph.as_ref(), p, depth, h0, seed, 1.0);
                }
            }
        }
    }
}

/// Whether placement v2 shares the ground near biome borders (P5);
/// `VG_BORDER=0` keeps each biome's plants inside it, for comparing.
fn border_zones_on() -> bool {
    lur_base::knob::VG_BORDER.get().map_or(true, |v| v.trim() != "0")
}

/// A biome that keeps a hard edge: its ground neither spills over its edge
/// nor is spilled into (`fringe` 0: a field, a garden, a town, a reef), or
/// one that grows no plants of its own.
fn hard_edge(w: &World, b: usize) -> bool {
    w.biome_mats.get(b).is_none_or(|m| m.fringe <= 0.0) || w.lib.biomes.get(b).is_none_or(|d| d.plants.is_empty())
}

/// A plant of biome `bi`'s share of the 1 m cell `i` at `p` (v2): across a
/// zone `site::BORDER_M` either side of a border with its neighbour the two
/// biomes' plants share the ground, each fading linearly from all of it
/// deep inside its own biome, through half at the line, to none that far
/// into the other. With zones off, or at a hard edge, it is 1 in its own
/// biome and 0 elsewhere.
fn zone_share(w: &World, site: &super::site::Site, i: usize, p: Vec2, bi: usize) -> f32 {
    use super::site::BORDER_M;
    let here = w.f.biome[i] as usize;
    let k = site.idx(p.x, p.y);
    // The site's 4 m cell may be counted in the other biome when the plant
    // stands at its very edge: count that as on the line.
    let border = if site.biome[k] as usize == here { site.border[k] as f32 } else { 0.0 };
    let reach = (border / BORDER_M).min(1.0);
    if here == bi {
        let other = if site.biome[k] as usize == here { site.other[k] as usize } else { site.biome[k] as usize };
        if other == bi || site.border[k] == 255 || hard_edge(w, bi) || hard_edge(w, other) || !border_zones_on() {
            return 1.0;
        }
        0.5 + 0.5 * reach
    } else {
        let next = if site.biome[k] as usize == here { site.other[k] as usize } else { site.biome[k] as usize };
        if next != bi || hard_edge(w, bi) || hard_edge(w, here) || !border_zones_on() {
            return 0.0;
        }
        0.5 - 0.5 * reach
    }
}

/// Plants by height, tallest first: canopy, sub-canopy, shrub, herb.
pub fn layer_of(plant: &PlantDef) -> usize {
    let h = (plant.height[0] + plant.height[1]) * 0.5;
    if h >= 8.0 {
        0
    } else if h >= 3.0 {
        1
    } else if h >= 0.8 {
        2
    } else {
        3
    }
}

pub const LAYERS: [&str; 4] = ["canopy", "sub-canopy", "shrub", "herb"];

/// The least a plant's mean suitability over its biome counts as (v2): one
/// that suits its biome worse than this thins out rather than filling the
/// ground it doesn't suit.
const MEAN_FLOOR: f32 = 0.2;

/// Edge of a cell of the shade map placement v2 keeps, metres.
const SHADE_CELL: f32 = 2.0;

/// How dark a plant's crown is, 0 to 1, from its form and how open it grows.
fn crown_dark(plant: &PlantDef) -> f32 {
    let d = match plant.form {
        Form::Conifer | Form::Spiral | Form::Columnar | Form::Mangrove => 0.75,
        Form::Broad | Form::Branching | Form::Gnarled | Form::Weeping | Form::Bamboo => 0.6,
        Form::Birch | Form::Umbrella => 0.4,
        Form::Shrub | Form::Canes | Form::Sapling | Form::Pads => 0.45,
        Form::Cactus | Form::Snag => 0.1,
        _ => 0.0,
    };
    d * (1.0 - 0.6 * plant.open.unwrap_or(0.0)) * (0.7 + 0.3 * plant.fill.unwrap_or(0.55))
}

/// Darken the shade map under a plant at `p`: its crown's disc, pushed away
/// from the noon sun by its height (`away` is the shift per metre of height).
fn stamp_crown(shade: &mut [f32], ns: usize, p: Vec2, plant: &PlantDef, away: Vec2, size: f32) {
    let dark = crown_dark(plant);
    if dark <= 0.0 {
        return;
    }
    let h = (plant.height[0] + plant.height[1]) * 0.5 * size;
    let r = ((plant.crown_radius[0] + plant.crown_radius[1]) * 0.5 * size.powf(0.8)).max(1.0);
    let c = p + away * (h * 0.6);
    let reach = r * 1.1;
    let lo = |v: f32| ((v - reach) / SHADE_CELL).floor().max(0.0) as usize;
    let hi = |v: f32| (((v + reach) / SHADE_CELL).ceil().max(0.0) as usize).min(ns - 1);
    for z in lo(c.y)..=hi(c.y) {
        for x in lo(c.x)..=hi(c.x) {
            let q = Vec2::new((x as f32 + 0.5) * SHADE_CELL, (z as f32 + 0.5) * SHADE_CELL);
            let f = 1.0 - super::noise::smoothstep(r * 0.6, reach, q.distance(c));
            if f > 0.0 {
                let k = z * ns + x;
                shade[k] = 1.0 - (1.0 - shade[k]) * (1.0 - dark * f);
            }
        }
    }
}

/// The shade map at a world point, read bilinearly.
fn shade_at(shade: &[f32], ns: usize, p: Vec2) -> f32 {
    bilinear(shade, ns, p.x / SHADE_CELL - 0.5, p.y / SHADE_CELL - 0.5)
}

/// Placement v2: by the ground each plant
/// suits. Biomes still say which plants may grow where. The plants go in by
/// layer, tallest first; in a layer each plant bids for spots on its own
/// grid at its density over its mean suitability in its biome, keeping a
/// spot with chance verb weight times site suitability (`Site::suits`), so
/// a plant keeps about its density there but moves to its best ground; the
/// bids are taken in a lottery where
/// the better suited plant tends to come first. Each layer then darkens the
/// shade map under its crowns, which the next layer's `shade` reads. With
/// stand structure (P6) the trees take an age, the canopy has gaps, and
/// saplings come up round their parents, and some trees stand or lie dead
/// (`skeleton`). Returns how many plants went in each layer, how many
/// saplings, how many dead trees and how many fill uses joined.
fn place_by_site(w: &World, taken: &mut [bool], room: &[f32], sow: &mut Vec<Sow>, vines: &mut Vec<(usize, usize, usize)>) -> ([usize; 4], usize, usize, usize) {
    use super::site::SiteChan;
    let site = w.site.as_ref().expect("placement v2 needs the site fields");
    let n = w.f.n;
    let size = w.f.size;
    struct Entry<'a> {
        bi: usize,
        pi: usize,
        u: &'a crate::library::PlantUse,
        seed: u32,
        g: f32,
        spacing: Option<f32>,
        morphs: Vec<(usize, f32)>,
        layer: usize,
        /// Joined by fill: kept by its realms' share of each spot too.
        fill: bool,
    }
    let mut present = vec![false; w.lib.biomes.len()];
    for &b in &w.f.biome {
        present[b as usize] = true;
    }
    let stands = stands_on();
    // Fill: plants from the world's pool joining biomes whose habitat suits
    // them (`WorldDef::fill`). Held here so the entries can borrow them.
    let fill = fill_uses(w, site, &present);
    let mut entries = Vec::new();
    // Each biome's trees that leave a skeleton when they die, weighted by
    // their density: the generic snags, stumps and logs its list names are
    // drawn as the dead of these (stand structure).
    let mut dead_of: Vec<Vec<(usize, f32)>> = vec![Vec::new(); w.lib.biomes.len()];
    for (bi, b) in w.lib.biomes.iter().enumerate() {
        if !present[bi] {
            continue;
        }
        if stands {
            dead_of[bi] = b
                .plants
                .iter()
                .filter(|u| u.density > 0.0)
                .filter_map(|u| w.lib.plant(&u.plant).map(|i| (i, u.density)))
                .filter(|&(i, _)| can_die(w.lib.plants[i].form) && w.lib.plants[i].height[1] >= DEAD_TALL)
                .collect();
        }
        for (ui, u) in b.plants.iter().enumerate() {
            let Some(pi) = w.lib.plant(&u.plant) else {
                continue;
            };
            let plant = &w.lib.plants[pi];
            if u.density <= 0.0 {
                continue;
            }
            if plant.form == Form::Vine || plant.form == Form::Crust {
                vines.push((bi, ui, pi));
                continue;
            }
            entries.push(Entry {
                bi,
                pi,
                u,
                seed: hash32(w.def.seed ^ name_key(&b.name) ^ use_key(w.def.seeds_v1(), ui, &u.plant, 0x9e37_79b9)),
                g: (1.0 / u.density).sqrt().max(0.8),
                spacing: pl_spacing(&u.placement),
                morphs: w.lib.plant_morphs(pi),
                layer: layer_of(plant),
                fill: false,
            });
        }
    }
    for (bi, u) in &fill {
        let Some(pi) = w.lib.plant(&u.plant) else { continue };
        entries.push(Entry {
            bi: *bi,
            pi,
            u,
            seed: hash32(w.def.seed ^ name_key(&w.lib.biomes[*bi].name) ^ name_key(&u.plant) ^ 0x6669_6c6c),
            g: (1.0 / u.density).sqrt().max(0.8),
            spacing: None,
            morphs: w.lib.plant_morphs(pi),
            layer: layer_of(&w.lib.plants[pi]),
            fill: true,
        });
    }
    // The shade map starts as the land's own.
    let ns = (size / SHADE_CELL).ceil() as usize;
    let mut shade: Vec<f32> = (0..ns * ns)
        .map(|k| site.value(SiteChan::Shade, ((k % ns) as f32 + 0.5) * SHADE_CELL, ((k / ns) as f32 + 0.5) * SHADE_CELL))
        .collect();
    let noon = super::site::sun_path(w).dir(12.0);
    let away = -Vec2::new(noon.x, noon.z) / noon.y.max(0.2);
    struct Bid {
        key: f32,
        p: Vec2,
        entry: u32,
        i: u32,
        depth: f32,
        h0: u32,
        /// Grown there and died (`skeleton`).
        dead: bool,
    }
    // Each biome's site cells, to measure how well a plant suits its biome
    // on the whole.
    let mut cells_of: Vec<Vec<u32>> = vec![Vec::new(); w.lib.biomes.len()];
    for (k, &b) in site.biome.iter().enumerate() {
        if !site.water[k] {
            cells_of[b as usize].push(k as u32);
        }
    }
    let zones = border_zones_on();
    let skeletons: Vec<Option<usize>> = Skeleton::ALL.iter().map(|k| w.lib.plants.iter().position(|p| p.skeleton == Some(*k))).collect();
    let mut young = 0usize;
    let mut dead = 0usize;
    let mut counts = [0usize; 4];
    for (layer, count) in counts.iter_mut().enumerate() {
        // Each plant's bids read only what the layers above left, so they
        // are made side by side; the sort below fixes their order.
        let layer_entries: Vec<usize> = entries.iter().enumerate().filter(|(_, en)| en.layer == layer).map(|(e, _)| e).collect();
        let (taken_now, shade_now) = (&*taken, &shade);
        let bid_entry = |e: usize| -> Vec<Bid> {
            let en = &entries[e];
            let (taken, shade) = (taken_now, shade_now);
            let mut bids = Vec::new();
            let plant = &w.lib.plants[en.pi];
            // The plant keeps about its density in its biome but moves to the
            // ground there it suits best: it bids on a grid denser by its mean
            // suitability over the biome (shaded as the layers above left
            // it) and keeps each spot by its suitability there. The mean is
            // floored, so a plant that suits nowhere stays thin.
            let mean = match plant.site.as_ref() {
                Some(prefs) if !cells_of[en.bi].is_empty() => {
                    let cs = &cells_of[en.bi];
                    let step = (cs.len() / 4000).max(1);
                    let (mut sum, mut cnt) = (0.0f32, 0usize);
                    for &k in cs.iter().step_by(step) {
                        let q = Vec2::new(((k as usize % site.n) as f32 + 0.5) * super::survey::CELL_M, ((k as usize / site.n) as f32 + 0.5) * super::survey::CELL_M);
                        sum += site.suits(prefs, q.x, q.y, shade_at(shade, ns, q));
                        cnt += 1;
                    }
                    (sum / cnt as f32).max(MEAN_FLOOR)
                }
                _ => 1.0,
            };
            let g = (en.g * mean.sqrt()).max(0.8);
            let cells = (size / g).ceil() as i32;
            for cz in 0..cells {
                for cx in 0..cells {
                    let h0 = hash2(cx, cz, en.seed);
                    let p = Vec2::new((cx as f32 + 0.15 + 0.7 * unit(h0)) * g, (cz as f32 + 0.15 + 0.7 * unit(hash32(h0 ^ 1))) * g);
                    let Some((i, depth)) = spot(w, plant, en.bi, p, taken, room, zones) else {
                        continue;
                    };
                    // Its share of the spot by where it stands in a border
                    // zone: all of it deep in its own biome, half at the line,
                    // none 15 m into the neighbour's.
                    let share = zone_share(w, site, i, p, en.bi);
                    if share <= 0.0 {
                        continue;
                    }
                    // Suitability only where the verb's weight alone would
                    // keep the spot: it costs a read of every field.
                    let roll = unit(hash32(h0 ^ 2));
                    let wt = weight(w, &en.u.placement, p, en.bi as u8, en.seed);
                    if roll > wt * share {
                        continue;
                    }
                    // Gaps where the canopy fell (stand structure): most
                    // of the trees that stood there are gone, some lie or
                    // stand dead; elsewhere a few have died where they
                    // stood.
                    let mortal = stands && layer <= 1 && can_die(plant.form) && plant.height[1] >= DEAD_TALL;
                    let fell = mortal && layer == 0 && roll > wt * canopy_at(p, w.def.seed) * share;
                    let dead = mortal && unit(hash32(h0 ^ 5)) < if fell { GAP_DEAD } else { DEAD };
                    if fell && !dead {
                        continue;
                    }
                    let mut suit = plant.site.as_ref().map_or(1.0, |s| site.suits(s, p.x, p.y, shade_at(shade, ns, p)));
                    // Fill keeps to its realms: a dinosaur plant only where
                    // the dinosaur realm comes through.
                    if en.fill {
                        suit *= site.realms.share(p.x, p.y, &realms_of(&plant.realms));
                    }
                    if roll > wt * suit * share {
                        continue;
                    }
                    // An exponential race: the better suited bid tends to
                    // come first, the worse now and then.
                    let key = -unit(hash32(h0 ^ 3)).max(1e-9).ln() / suit.max(1e-4);
                    bids.push(Bid { key, p, entry: e as u32, i: i as u32, depth, h0, dead });
                }
            }
            bids
        };
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut parts: Vec<(usize, Vec<Bid>)> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..crate::world::fields::build_threads().min(layer_entries.len().max(1)))
                .map(|_| {
                    sc.spawn(|| {
                        let mut out = Vec::new();
                        loop {
                            let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(&e) = layer_entries.get(k) else { break };
                            out.push((e, bid_entry(e)));
                        }
                        out
                    })
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().expect("a plant's bids")).collect()
        });
        parts.sort_by_key(|p| p.0);
        let mut bids: Vec<Bid> = parts.into_iter().flat_map(|p| p.1).collect();
        bids.sort_unstable_by(|a, b| a.key.total_cmp(&b.key).then(a.entry.cmp(&b.entry)).then(a.h0.cmp(&b.h0)));
        let mut lone: Vec<Vec<Vec2>> = (0..entries.len()).map(|_| Vec::new()).collect();
        // What went in: where, the plant, its biome, its age's size, its
        // hash and its entry's seed.
        let mut placed: Vec<(Vec2, usize, usize, f32, u32, u32)> = Vec::new();
        for b in &bids {
            let en = &entries[b.entry as usize];
            let plant = &w.lib.plants[en.pi];
            if taken[b.i as usize] {
                continue;
            }
            if let Some(sp) = en.spacing {
                let l = &mut lone[b.entry as usize];
                if l.iter().any(|q| q.distance(b.p) < sp) {
                    continue;
                }
                l.push(b.p);
            }
            if crowded(taken, n, b.p, clear_of(plant.form)) {
                continue;
            }
            taken[b.i as usize] = true;
            let size = if stands && layer <= 1 && woody(plant.form) { age_size(b.h0, plant, room[b.i as usize]) } else { 1.0 };
            if b.dead {
                let fell = layer == 0 && canopy_at(b.p, w.def.seed) < 0.5;
                if let Some(gi) = skeletons[skeleton_kind(b.h0, fell) as usize] {
                    sow.push(Sow::Plant {
                        gi,
                        depth: None,
                        base: Vec3::new(b.p.x, w.f.height(b.p.x, b.p.y) - 0.1, b.p.y),
                        seed: hash32(b.h0 ^ 0x1234_5678),
                        worn: coat_at(&w.lib, en.pi, None, b.p.x, b.p.y, en.seed),
                        size,
                        like: Some(en.pi),
                    });
                    dead += 1;
                    continue;
                }
            }
            // A generic snag, stump or log in a wood: one of its own trees,
            // dead.
            let pool = &dead_of[en.bi];
            if plant.skeleton.is_some() && !pool.is_empty() {
                let total: f32 = pool.iter().map(|q| q.1).sum();
                let mut r = unit(hash32(b.h0 ^ 0x6465_6164)) * total;
                let parent = pool.iter().find(|q| {
                    r -= q.1;
                    r <= 0.0
                });
                let parent = parent.unwrap_or(&pool[pool.len() - 1]).0;
                let size = age_size(b.h0, &w.lib.plants[parent], room[b.i as usize]);
                sow.push(Sow::Plant {
                    gi: en.pi,
                    depth: None,
                    base: Vec3::new(b.p.x, w.f.height(b.p.x, b.p.y) - 0.1, b.p.y),
                    seed: hash32(b.h0 ^ 0x1234_5678),
                    worn: coat_at(&w.lib, parent, None, b.p.x, b.p.y, en.seed),
                    size,
                    like: Some(parent),
                });
                placed.push((b.p, en.pi, en.bi, 0.0, b.h0, en.seed));
                continue;
            }
            sow_at(w, sow, en.pi, &en.morphs, en.u.morph.as_ref(), b.p, b.depth, b.h0, en.seed, size);
            placed.push((b.p, en.pi, en.bi, size, b.h0, en.seed));
        }
        *count = placed.len();
        for &(p, pi, _, size, _, _) in &placed {
            stamp_crown(&mut shade, ns, p, &w.lib.plants[pi], away, size);
        }
        if stands && layer <= 1 {
            young += recruit(w, site, taken, room, sow, &mut shade, ns, away, &placed, zones);
        }
    }
    (counts, young, dead, fill.len())
}

/// Habitats people keep: what grows only in these (crops, orchard trees,
/// garden roses) is planted, and fill leaves it out of wild biomes.
const TENDED: [&str; 3] = ["field_crop", "garden", "settlement"];

/// A species' realms (`realms` on a plant or creature): `real` where it
/// names none.
pub fn realms_of(list: &[String]) -> Vec<String> {
    if list.is_empty() {
        vec!["real".to_string()]
    } else {
        list.to_vec()
    }
}

/// The realms a biome's life comes from in this world: the world's mix and
/// every overlay painted on any of its cells (`Site::realms`).
pub fn realms_of_biome(site: &super::site::Site, bi: usize) -> Vec<String> {
    site.realms.present_in(site.biome.iter().enumerate().filter(|(_, &b)| b as usize == bi).map(|(k, _)| k))
}

/// How well a pool plant must suit a biome's habitat on the whole to join
/// it as fill.
const FILL_SUIT: f32 = 0.5;

/// Fill (`WorldDef::fill`, 0 by default; `VG_FILL` overrides it): for each
/// biome here with a habitat, first each realm's cast for that habitat
/// (`RealmDef::habitats`) where the realm comes through, then plants from
/// the world's pool (every plant some biome here
/// lists, with a site block, on land, and neither vine, crust nor dead
/// tree) that its list lacks and that suit its habitat (`HabitatDef::suits`
/// at least `FILL_SUIT`) join it, scattered. Only in layers the biome
/// already fills: a grassland that lists no trees takes none. Each layer's
/// fill is at most `fill` times what the biome lists in that layer, drawn
/// as if from the world's mix for the layer: each plant weighs how common
/// it already is (its listed density times the area of each biome listing
/// it), times how well it suits for a newcomer, and the part that falls to
/// the biome's own plants is not added. So fill keeps the world's mix: a
/// plant listed thinly in one small biome stays scarce, and a layer of the
/// world's common plants takes little.
/// Placement v2 then puts them on the ground they suit, as it does the
/// listed plants.
fn fill_uses(w: &World, site: &super::site::Site, present: &[bool]) -> Vec<(usize, crate::library::PlantUse)> {
    // `VG_FILL=0.2` overrides the world's setting, for trying it.
    let share = lur_base::knob::VG_FILL.parse::<f32>().or(w.def.fill).unwrap_or(0.0).clamp(0.0, 1.0);
    if share <= 0.0 {
        return Vec::new();
    }
    let lib = &w.lib;
    let usable = |pi: usize| {
        let p = &lib.plants[pi];
        p.site.is_some() && p.skeleton.is_none() && p.water_depth.is_none() && !matches!(p.form, Form::Vine | Form::Crust)
    };
    let mut pool: Vec<usize> = Vec::new();
    for b in lib.biomes.iter().enumerate().filter(|(bi, _)| present[*bi]).map(|(_, b)| b) {
        for u in b.plants.iter().filter(|u| u.density > 0.0) {
            if let Some(pi) = lib.plant(&u.plant).filter(|&pi| usable(pi)) {
                pool.push(pi);
            }
        }
    }
    pool.sort_unstable();
    pool.dedup();
    // How common each plant already is here: its listed density times the
    // cells of each biome listing it.
    let mut area = vec![0f32; lib.biomes.len()];
    for &b in &w.f.biome {
        if let Some(a) = area.get_mut(b as usize) {
            *a += 1.0;
        }
    }
    let mut abundance = vec![0f32; lib.plants.len()];
    for (bi, b) in lib.biomes.iter().enumerate().filter(|(bi, _)| present[*bi]) {
        for u in b.plants.iter().filter(|u| u.density > 0.0) {
            if let Some(pi) = lib.plant(&u.plant) {
                abundance[pi] += u.density * area[bi];
            }
        }
    }
    // Planted: listed only in fields, gardens and towns here. A crop stays
    // where people grow it rather than running wild over the plain.
    let tended = |bi: usize| lib.habitat_of(bi).is_some_and(|h| TENDED.contains(&h.name.as_str()));
    let planted: Vec<usize> = pool
        .iter()
        .copied()
        .filter(|&pi| {
            lib.biomes
                .iter()
                .enumerate()
                .filter(|(bi, b)| present[*bi] && b.plants.iter().any(|u| u.density > 0.0 && lib.plant(&u.plant) == Some(pi)))
                .all(|(bi, _)| tended(bi))
        })
        .collect();
    let mut out = Vec::new();
    for (bi, b) in lib.biomes.iter().enumerate().filter(|(bi, _)| present[*bi]) {
        let Some(h) = lib.habitat_of(bi) else { continue };
        // The realms this biome's life comes from (`realms_of_biome`): a
        // newcomer must belong to one of them, and placement keeps it to
        // the cells where its realm comes through.
        let here = realms_of_biome(site, bi);
        let mut listed: Vec<usize> = b.plants.iter().filter(|u| u.density > 0.0).filter_map(|u| lib.plant(&u.plant)).collect();
        // Each realm's own cast for this habitat (`RealmDef::habitats`),
        // as written.
        for r in lib.realms.iter().filter(|r| here.contains(&r.name)) {
            for u in r.habitats.get(&h.name).map_or(&[][..], |c| &c.plants[..]) {
                let Some(pi) = lib.plant(&u.plant) else { continue };
                if u.density > 0.0 && usable(pi) && !listed.contains(&pi) {
                    listed.push(pi);
                    out.push((bi, u.clone()));
                }
            }
        }
        for layer in 0..LAYERS.len() {
            let have: f32 = b
                .plants
                .iter()
                .filter(|u| u.density > 0.0)
                .filter_map(|u| lib.plant(&u.plant).filter(|&pi| usable(pi) && layer_of(&lib.plants[pi]) == layer).map(|_| u.density))
                .sum();
            if have <= 0.0 {
                continue;
            }
            let newcomers: Vec<(usize, f32)> = pool
                .iter()
                .filter(|&&pi| !listed.contains(&pi) && layer_of(&lib.plants[pi]) == layer)
                .filter(|&&pi| tended(bi) || !planted.contains(&pi))
                .filter(|&&pi| realms_of(&lib.plants[pi].realms).iter().any(|r| here.contains(r)))
                .map(|&pi| (pi, lib.plants[pi].site.as_ref().map_or(0.0, |s| h.suits(s))))
                .filter(|&(_, s)| s >= FILL_SUIT)
                .map(|(pi, s)| (pi, s * abundance[pi]))
                .filter(|&(_, s)| s > 0.0)
                .collect();
            // The share is drawn as if from the world's whole mix for this
            // layer, the biome's own plants included: what falls to them is
            // already here and adds nothing. A layer of the world's common
            // plants takes little, and a lone newcomer takes no more than
            // its own abundance earns it.
            let held: f32 = b
                .plants
                .iter()
                .filter(|u| u.density > 0.0)
                .filter_map(|u| lib.plant(&u.plant))
                .filter(|&pi| usable(pi) && layer_of(&lib.plants[pi]) == layer)
                .map(|pi| abundance[pi])
                .sum();
            let total: f32 = newcomers.iter().map(|n| n.1).sum::<f32>() + held;
            for (pi, s) in newcomers {
                out.push((
                    bi,
                    crate::library::PlantUse {
                        plant: lib.plants[pi].name.clone(),
                        density: share * have * s / total,
                        placement: Default::default(),
                        morph: None,
                    },
                ));
            }
        }
    }
    out
}

/// The share of a wood's trees that stand or lie dead, and of those that
/// stood where the canopy has since fallen (`canopy_at`).
const DEAD: f32 = 0.05;
const GAP_DEAD: f32 = 0.35;

/// The least grown height, metres, of a tree whose dead are drawn: a
/// listed sapling or a shrubby tree dies without leaving a snag to see.
const DEAD_TALL: f32 = 5.0;

/// Forms whose dead placement v2 draws as their skeleton: the trees that
/// raise saplings (`sapling_for`).
fn can_die(form: Form) -> bool {
    sapling_for(form).is_some()
}

/// What is left of a dead tree, from its hash: about a third standing, a
/// quarter snapped, a sixth stumps, the rest fallen; in a gap where the
/// canopy came down, half of them fallen.
fn skeleton_kind(h0: u32, fell: bool) -> Skeleton {
    let u = unit(hash32(h0 ^ 0x736b_656c));
    let (standing, broken, stump) = if fell { (0.2, 0.4, 0.5) } else { (0.3, 0.55, 0.7) };
    if u < standing {
        Skeleton::Standing
    } else if u < broken {
        Skeleton::Broken
    } else if u < stump {
        Skeleton::Stump
    } else {
        Skeleton::Log
    }
}

/// The longest a fallen log is drawn, metres: a giant's whole length would
/// run through its neighbours.
const LOG_MAX: f32 = 28.0;

/// Lay a grown `log` (a snag's straight trunk) along the ground from its
/// foot, the way it fell, with its top end thinner and a limb or two
/// snapped short and standing up off it.
fn lay_down(w: &World, mut t: super::gen::Tree) -> super::gen::Tree {
    let a0 = unit(hash32(t.seed ^ 0x6c6f_6721)) * TAU;
    let dir = Vec3::new(a0.cos(), 0.0, a0.sin());
    let side = Vec3::new(-dir.z, 0.0, dir.x);
    let len = t.trunk_h.min(LOG_MAX);
    let r = t.trunk_r.max(0.12);
    let at = |d: f32| {
        let q = t.pos + dir * d;
        Vec3::new(q.x, w.f.height(q.x, q.z) + r * 0.75, q.z)
    };
    let (a, m, b) = (at(0.0), at(len * 0.55), at(len));
    let mut branches = vec![(a, m, r), (m, b, r * 0.7)];
    let n = (unit(hash32(t.seed ^ 0x6c69_6d62)) * 3.0) as u32;
    for k in 0..n {
        let hk = hash32(t.seed ^ k.wrapping_mul(0x9e37_79b9) ^ 0x7374_7562);
        let d = len * (0.45 + 0.45 * unit(hk));
        let from = at(d);
        let lr = (r * 0.3).max(0.06);
        let s = if unit(hash32(hk ^ 1)) < 0.5 { -1.0 } else { 1.0 };
        let to = from + (side * s * 0.6 + Vec3::Y * 0.8 + dir * 0.2).normalize() * (0.6 + 1.2 * unit(hash32(hk ^ 2))) * (1.0 + r);
        branches.push((from, to, lr));
    }
    let top = branches.iter().map(|(p, q, rr)| p.y.max(q.y) + rr).fold(0.0f32, f32::max) - t.pos.y;
    t.branches = branches;
    t.blobs.clear();
    t.trunk_h = 0.05;
    t.canopy_lo = 0.0;
    t.top = top.max(0.5);
    t.radius = len + r + 0.5;
    t.flare = 0.0;
    t
}

/// Whether placement v2 gives its woods stand structure (P6): age classes,
/// saplings round their parents, gaps in the canopy. `VG_STANDS=0` leaves
/// them out, for comparing.
fn stands_on() -> bool {
    lur_base::knob::VG_STANDS.get().map_or(true, |v| v.trim() != "0")
}

/// Forms that grow as trees, with an age to them.
fn woody(form: Form) -> bool {
    matches!(
        form,
        Form::Broad | Form::Branching | Form::Birch | Form::Weeping | Form::Gnarled | Form::Umbrella | Form::Conifer | Form::Spiral | Form::Columnar | Form::Mangrove
    )
}

/// The generic young plant a tree's seedlings grow as: one shape for every
/// conifer, one for every broadleaf, each worn in its parent's colours.
fn sapling_for(form: Form) -> Option<&'static str> {
    match form {
        Form::Conifer | Form::Spiral | Form::Columnar => Some("sapling_conifer"),
        Form::Broad | Form::Branching | Form::Birch | Form::Weeping | Form::Gnarled | Form::Umbrella => Some("sapling_broadleaf"),
        _ => None,
    }
}

/// A tree's size for its age, from its hash: about a quarter young (0.6 to
/// 0.75 of its grown size), over half grown (0.9 to 1.05), a fifth old (1.04
/// to 1.15) where the room over it allows.
fn age_size(h0: u32, plant: &PlantDef, room: f32) -> f32 {
    let (u, v) = (unit(hash32(h0 ^ 0x6167_6531)), unit(hash32(h0 ^ 0x6167_6532)));
    let s = if u < 0.25 {
        0.6 + 0.15 * v
    } else if u < 0.8 {
        0.9 + 0.15 * v
    } else {
        1.04 + 0.11 * v
    };
    if s > 1.0 && room < plant.height[1] * s + 1.0 {
        1.0
    } else {
        s
    }
}

/// How much of the canopy stands at `p`: patches 30 to 60 m across where
/// trees have fallen and not yet come back, about a tenth of a wood.
fn canopy_at(p: Vec2, seed: u32) -> f32 {
    let n = fbm2(p.x / 45.0, p.y / 45.0, 3, seed ^ 0x6761_7073) * 0.5 + 0.5;
    1.0 - 0.85 * super::noise::smoothstep(0.6, 0.72, n)
}

/// The most saplings a young-to-grown tree, and an old one, raises.
const RECRUITS: (f32, f32) = (3.0, 4.0);

/// Saplings round the trees just placed (`placed`, as `place_by_site` keeps
/// it): each raises a few within one to two and a half crowns of its trunk,
/// where the ground suits its kind (its site block, shade aside) and its
/// neighbour's border zone allows; more come up where light gets through.
/// Each is its kind's generic sapling (`sapling_for`) in the parent's
/// colours. Returns how many.
#[allow(clippy::too_many_arguments)]
fn recruit(
    w: &World,
    site: &super::site::Site,
    taken: &mut [bool],
    room: &[f32],
    sow: &mut Vec<Sow>,
    shade: &mut [f32],
    ns: usize,
    away: Vec2,
    placed: &[(Vec2, usize, usize, f32, u32, u32)],
    zones: bool,
) -> usize {
    let n = w.f.n;
    let mut got = 0;
    for &(p, pi, bi, size, h0, seed) in placed {
        let parent = &w.lib.plants[pi];
        let Some(yi) = sapling_for(parent.form).and_then(|name| w.lib.plant(name)) else { continue };
        let young = &w.lib.plants[yi];
        let prefs = parent.site.as_ref().map(|s| crate::library::SitePrefs { shade: None, ..s.clone() });
        let most = if size > 1.0 { RECRUITS.1 } else { RECRUITS.0 };
        let count = (unit(hash32(h0 ^ 0x7365_6564)) * most) as u32;
        let crown = (parent.crown_radius[0] + parent.crown_radius[1]) * 0.5 * size.powf(0.8);
        for j in 0..count {
            let hj = hash32(h0 ^ 0x7361_706c ^ j.wrapping_mul(0x9e37_79b9));
            let a = unit(hj) * TAU;
            let q = p + Vec2::new(a.cos(), a.sin()) * crown * (1.0 + 1.5 * unit(hash32(hj ^ 1)));
            let Some((i, _)) = spot(w, young, bi, q, taken, room, zones) else { continue };
            let share = zone_share(w, site, i, q, bi);
            let suit = prefs.as_ref().map_or(1.0, |s| site.suits(s, q.x, q.y, 0.0));
            // Young trees stand shade that grown ones would not, but come
            // up best where light gets through.
            let light = 1.0 - 0.6 * shade_at(shade, ns, q);
            if unit(hash32(hj ^ 2)) > share * suit * light || crowded(taken, n, q, clear_of(young.form)) {
                continue;
            }
            taken[i] = true;
            sow.push(Sow::Plant {
                gi: yi,
                depth: None,
                base: Vec3::new(q.x, w.f.height(q.x, q.y) - 0.1, q.y),
                seed: hash32(hj ^ 0x1234_5678),
                worn: coat_at(&w.lib, pi, None, q.x, q.y, seed),
                size: 1.0,
                like: Some(pi),
            });
            stamp_crown(shade, ns, q, young, away, 1.0);
            got += 1;
        }
    }
    got
}

/// Plants the chronicle put at exact spots (tower ledges): trees grown where
/// asked, vines as a curtain hanging from the spot, across the way out.
fn place_growths(w: &World) -> Vec<super::gen::Tree> {
    use super::gen::{Tree, TreeKind};
    let mut out = Vec::new();
    for (k, g) in w.growths.iter().enumerate() {
        let Some(pi) = w.lib.plant(&g.plant) else {
            continue;
        };
        let p = &w.lib.plants[pi];
        let seed = g.seed.unwrap_or_else(|| hash32(w.def.seed ^ 0x6c65_6467 ^ (k as u32).wrapping_mul(0x9e37_79b9)));
        let mut rng = Rng::walker(seed);
        let mut rnd = || rng.unit();
        if p.form != Form::Vine {
            out.push(grow(&w.lib, p, g.at - Vec3::Y * 0.1, seed, coat_at(&w.lib, pi, None, g.at.x, g.at.z, w.def.seed)));
            continue;
        }
        let Some(leaf) = p.leaf.as_ref().and_then(|l| w.lib.material(l)) else {
            continue;
        };
        let width = p.crown_radius[0] + (p.crown_radius[1] - p.crown_radius[0]) * rnd();
        let side = Vec2::new(-g.out.y, g.out.x);
        let n = (width / 0.5).max(2.0) as i32;
        let mut strands = Vec::new();
        for j in 0..n {
            let off = (j as f32 / (n - 1).max(1) as f32 - 0.5) * width;
            let at = Vec2::new(g.at.x, g.at.z) + side * off + g.out * (0.25 + 0.3 * rnd());
            let len = (p.height[0] + (p.height[1] - p.height[0]) * rnd()) * (0.7 + 0.6 * rnd());
            let anchor = Vec2::new(g.at.x, g.at.z) + side * off;
            strands.extend(hang_from(w, anchor, at, g.out, g.at.y + 0.1, len).into_iter().map(|(c, l)| Blob::ball(c, l)));
        }
        if strands.is_empty() {
            continue;
        }
        let c = strands.iter().fold(Vec3::ZERO, |a, x| a + x.c) / strands.len() as f32;
        let bottom = strands.iter().map(|x| x.c.y - x.r).fold(f32::MAX, f32::min);
        let top = strands.iter().map(|x| x.c.y).fold(f32::MIN, f32::max);
        let radius = strands.iter().map(|x| Vec2::new(x.c.x - c.x, x.c.z - c.z).length()).fold(0.0, f32::max) + 0.6;
        out.push(Tree {
            pos: Vec3::new(c.x, bottom, c.z),
            kind: TreeKind::Vine,
            trunk_h: 0.0,
            trunk_r: 0.0,
            blobs: strands,
            canopy_lo: 0.0,
            top: top - bottom + 0.3,
            radius,
            leaf,
            bark: leaf,
            seed,
            squash: 1.0,
            branches: Vec::new(),
            plant: pi as u16,
            flare: 0.0,
            autumn: 0,
            flower: 0,
            sticks: 0.0,
            taper: crate::world::flora::TRUNK_TAPER,
            tube_limbs: false,
            blob_ids: Vec::new(),
            tufts: Vec::new(),
        });
    }
    out
}

/// Whether (x, z) is the top of a volumetric tower.
fn on_tower(w: &World, q: Vec2) -> bool {
    w.towers.iter().any(|t| t.under_at(q.x, q.y).is_some())
}

/// Rock at p: inside one of `towers`, or under the ground (a tower's foot,
/// not its top).
fn rock_at(w: &World, towers: &[&super::fields::Tower], p: Vec3) -> bool {
    if towers.iter().any(|t| t.inside(p)) {
        return true;
    }
    let ground = towers.iter().filter_map(|t| t.under_at(p.x, p.z)).fold(w.f.height(p.x, p.z), f32::min);
    p.y < ground
}

/// `down_face` from a lip: the strand starts with a stub at `anchor`, on the
/// rock top, so stamp::vine lays a run from there over the edge to where the
/// strand drops. Without it a strand pushed off a face that widens downward
/// starts in the air beside the lip with nothing above it. Where the face
/// falls away under the lip so far that the strand would first drop more
/// than 1.25 m from the anchor, nothing hangs: the run would be a bar in
/// the air (in Jadewater, about one strand in thirty).
fn hang_from(w: &World, anchor: Vec2, at: Vec2, out: Vec2, top: f32, len: f32) -> Vec<(Vec3, f32)> {
    let mut pieces = down_face(w, at, out, top, len);
    let Some(first) = pieces.first() else {
        return pieces;
    };
    if Vec2::new(first.0.x - anchor.x, first.0.z - anchor.y).length() > 1.25 {
        return Vec::new();
    }
    pieces.insert(0, (Vec3::new(anchor.x, top, anchor.y), 0.05));
    pieces
}

/// A vine strand hanging from `top` (y) at `at`, `len` m down a face whose
/// open side is `out`: half-metre lengths, each moved out just far enough to
/// clear the rock over its whole length, so the strand follows a cliff or a
/// tower's bulges down (draw_vine joins the pieces) instead of running into
/// the rock and showing again below. Short pieces keep it close to a face
/// that slopes outward. Stops a little above the ground, or where it would
/// have to stand more than 6 m off the face.
fn down_face(w: &World, at: Vec2, out: Vec2, top: f32, len: f32) -> Vec<(Vec3, f32)> {
    const STEP: f32 = 0.5;
    let mut pieces = Vec::new();
    // Only the towers the strand can touch: it stays within 6 m of `at`
    // (Jadewater has fifty towers and thousands of strands).
    let towers: Vec<&super::fields::Tower> = w.towers.iter().filter(|t| t.c.distance(at) < t.reach + 8.0).collect();
    let end = top - len;
    let mut y = top;
    let mut o: f32 = 0.0;
    while y > end + 0.05 {
        let seg = (y - end).min(STEP);
        // Out until clear; then back in toward the face while that stays clear.
        let clear = |o: f32| {
            let q = at + out * o;
            [0.0, seg * 0.5, seg].iter().all(|dy| !rock_at(w, &towers, Vec3::new(q.x, y - dy, q.y)))
        };
        while o < 6.0 && !clear(o) {
            o += 0.25;
        }
        if o >= 6.0 {
            break;
        }
        while o >= 0.25 && clear(o - 0.25) {
            o -= 0.25;
        }
        let q = at + out * o;
        let ground = w.f.height(q.x, q.y).min(towers.iter().filter_map(|t| t.under_at(q.x, q.y)).fold(f32::MAX, f32::min));
        if y - seg < ground + 0.3 && !towers.iter().any(|t| t.inside(Vec3::new(q.x, y - seg - 0.3, q.y))) {
            // The ground is close: the last piece reaches down to it.
            let last = (y - ground - 0.3).max(0.0);
            if last > 0.1 {
                pieces.push((Vec3::new(q.x, y, q.y), last.min(seg)));
            }
            break;
        }
        pieces.push((Vec3::new(q.x, y, q.y), seg));
        y -= STEP;
    }
    pieces
}

/// The record of one hang of vine: `strands` are (top, length), and `swags`
/// (one end, the other, sag) go in `branches`. The bounds cover both.
fn vine_tree(w: &World, pi: usize, pick: Option<&MorphPick>, seed: u32, strands: Vec<(Vec3, f32)>, swags: Vec<(Vec3, Vec3, f32)>, s: u32) -> Option<super::gen::Tree> {
    use super::gen::{Tree, TreeKind};
    let p = &w.lib.plants[pi];
    let plain = p.leaf.as_ref().and_then(|l| w.lib.material(l))?;
    // How heavy the swags are (plant `swag`): carried to the stamp in the
    // vine's `flare`, which a vine has no other use for.
    let heavy = p.swag.unwrap_or(1.0).clamp(0.25, 4.0);
    // A vine is one material all through, so its coat is drawn where it
    // hangs: a curtain of wisteria is violet or lilac or white, and the next
    // tree along carries another.
    let leaf_at = |x: f32, z: f32| coat_at(&w.lib, pi, pick, x, z, seed).get("leaf").unwrap_or(plain);
    // A vine turns with the year like any other leaf (world/season.rs). It
    // keeps hanging where it hangs in winter, wearing that colour: a creeper
    // stripped bare would leave nothing on the wall at all.
    let autumn = p.autumn.as_ref().and_then(|a| w.lib.material(a)).unwrap_or(0);
    if strands.is_empty() && swags.is_empty() {
        return None;
    }
    let mut pts: Vec<Vec3> = strands.iter().map(|x| x.0).collect();
    let mut lo = strands.iter().map(|x| x.0.y - x.1).fold(f32::MAX, f32::min);
    for &(a, b, sag) in &swags {
        pts.push(a);
        pts.push(b);
        // The low point, and the dangles hanging from the swag.
        lo = lo.min(a.y.min(b.y) - sag - 1.4);
    }
    let n = pts.len() as f32;
    let c = pts.iter().fold(Vec3::ZERO, |a, x| a + *x) / n;
    let leaf = leaf_at(c.x, c.z);
    let top = pts.iter().map(|x| x.y).fold(f32::MIN, f32::max);
    let radius = pts.iter().map(|x| Vec2::new(x.x - c.x, x.z - c.z).length()).fold(0.0, f32::max) + 1.0;
    Some(Tree {
        pos: Vec3::new(c.x, lo, c.z),
        kind: TreeKind::Vine,
        trunk_h: 0.0,
        trunk_r: 0.0,
        blobs: strands.into_iter().map(|(c, l)| Blob::ball(c, l)).collect(),
        canopy_lo: 0.0,
        top: top - lo + 0.3,
        radius,
        leaf,
        bark: leaf,
        seed: s,
        squash: 1.0,
        branches: swags,
        plant: pi as u16,
        flare: heavy,
        autumn,
        flower: 0,
        sticks: 0.0,
        taper: crate::world::flora::TRUNK_TAPER,
        tube_limbs: false,
        blob_ids: Vec::new(),
        tufts: Vec::new(),
    })
}

/// The vines trees carry of their own (`PlantDef::vines`), hung on every one
/// that is in leaf.
fn carried_vines(w: &World, trees: &mut Vec<super::gen::Tree>) {
    let mut add = Vec::new();
    for t in trees.iter() {
        let Some(p) = w.lib.plants.get(t.plant as usize) else { continue };
        if p.vines.is_empty() || t.leaf == 0 || t.trunk_h <= 0.0 {
            continue;
        }
        let share = (t.top / p.height[0]).min(1.0).powi(2);
        for (k, load) in p.vines.iter().enumerate() {
            let Some(pi) = w.lib.plant(&load.plant) else { continue };
            let s = hash32(t.seed ^ 0x6c69_616e ^ (k as u32).wrapping_mul(0x9e37_79b9));
            let (strands, loops) = hang_on(t, load, share, w.lib.plants[pi].height, &|x, z| w.f.height(x, z), &mut Rng::walker(s));
            add.extend(vine_tree(w, pi, None, s, strands, loops, s));
        }
    }
    trees.extend(add);
}

/// One vine's strands and loops on the tree `t`: strands off the underside of
/// its limbs and round the edge of its crown, one in three of those on the
/// limbs reaching nearly to the ground, and loops from limb to limb.
#[allow(clippy::type_complexity)]
fn hang_on(t: &super::gen::Tree, load: &crate::library::VineLoad, share: f32, long: [f32; 2], ground: &dyn Fn(f32, f32) -> f32, rng: &mut Rng) -> (Vec<(Vec3, f32)>, Vec<(Vec3, Vec3, f32)>) {
    let mut rnd = || rng.unit();
    let out = |q: Vec3| Vec2::new(q.x - t.pos.x, q.z - t.pos.z).length();
    // Limbs, not twigs, and clear of the bole.
    let limbs: Vec<&(Vec3, Vec3, f32)> = t.branches.iter().filter(|l| l.2 >= 0.18 && out((l.0 + l.1) * 0.5) > t.trunk_r * 1.6).collect();
    let leafy: Vec<&Blob> = t.blobs.iter().filter(|b| b.r > 0.5).collect();
    let on_limb = |rnd: &mut dyn FnMut() -> f32| {
        let l = limbs[(rnd() * limbs.len() as f32) as usize % limbs.len()];
        l.0.lerp(l.1, rnd()) - Vec3::Y * l.2 * 0.6
    };
    let mut strands = Vec::new();
    let n = (lerp_range(load.strands, rnd()) * share).round() as usize;
    for i in 0..n {
        let limb = i % 2 == 0 && !limbs.is_empty();
        let top = if limb || leafy.is_empty() {
            if limbs.is_empty() {
                break;
            }
            on_limb(&mut rnd)
        } else {
            // The outermost of three clumps, on the side away from the bole.
            let pick = |u: f32| leafy[(u * leafy.len() as f32) as usize % leafy.len()];
            let b = [pick(rnd()), pick(rnd()), pick(rnd())].into_iter().max_by(|a, b| out(a.c).total_cmp(&out(b.c))).unwrap();
            let a = (b.c.z - t.pos.z).atan2(b.c.x - t.pos.x) + (rnd() - 0.5) * 2.4;
            let q = 0.35 + 0.5 * rnd();
            b.c + Vec3::new(a.cos() * b.r * q, 0.1, a.sin() * b.r * q)
        };
        let room = top.y - ground(top.x, top.z) - 0.6;
        if room < 1.5 {
            continue;
        }
        let len = if limb && rnd() < 0.34 { room - 1.5 * rnd() } else { lerp_range(long, rnd()).min(room * (0.55 + 0.4 * rnd())) };
        strands.push((top, len.max(1.0)));
    }
    let mut loops = Vec::new();
    let want = (lerp_range(load.loops, rnd()) * share).round() as usize;
    for _ in 0..want * 12 {
        if loops.len() >= want || limbs.is_empty() {
            break;
        }
        let (a, b) = (on_limb(&mut rnd), on_limb(&mut rnd));
        let span = Vec2::new(b.x - a.x, b.z - a.z).length();
        if !(4.0..=13.0).contains(&span) || (a.y - b.y).abs() > span * 0.7 {
            continue;
        }
        let mid = (a + b) * 0.5;
        let sag = (span * (0.14 + 0.14 * rnd())).min(a.y.min(b.y) - ground(mid.x, mid.z) - 2.5);
        if sag > span * 0.08 {
            loops.push((a, b, sag));
        }
    }
    (strands, loops)
}

/// A vine plant's strands on its hosts in biome `bi`: hanging from the crowns
/// of broadleaf trees and swagged between neighbouring crowns, draping down
/// from the lip of cliffs, and hanging on the outer walls of structures. The
/// biome entry's `density` is the chance that a host carries one: each
/// broadleaf tree, each 3 m cell along a cliff top, and (scaled by
/// `wall_vine_share`) each structure.
fn place_vines(w: &World, trees: &mut Vec<super::gen::Tree>, bi: usize, ui: usize, pi: usize) {
    use super::gen::{Tree, TreeKind};
    let u = &w.lib.biomes[bi].plants[ui];
    let p = &w.lib.plants[pi];
    if p.leaf.as_ref().and_then(|l| w.lib.material(l)).is_none() {
        return;
    }
    let host = |h: &str| p.hosts.is_empty() || p.hosts.iter().any(|x| x == h);
    let seed = hash32(w.def.seed ^ name_key(&w.lib.biomes[bi].name) ^ use_key(w.def.seeds_v1(), ui, &u.plant, 0x85eb_ca6b) ^ 0x7669_6e65);
    // How heavy the swags are (plant `swag`).
    let heavy = p.swag.unwrap_or(1.0).clamp(0.25, 4.0);
    let f = &w.f;
    let make = |strands, swags, s| vine_tree(w, pi, u.morph.as_ref(), seed, strands, swags, s);
    let mut add = Vec::new();
    if host("tree") {
        // Broadleaf crowns by 8 m cell, for the swags between neighbours.
        let crown = |t: &Tree| (t.kind == TreeKind::Broad || t.kind == TreeKind::Birch) && t.leaf != 0 && t.top >= 4.0 && t.trunk_r >= 0.12;
        let cell = |v: f32| (v / 8.0).floor() as i32;
        let mut grid: std::collections::HashMap<(i32, i32), Vec<usize>> = std::collections::HashMap::new();
        for (k, t) in trees.iter().enumerate() {
            if crown(t) {
                grid.entry((cell(t.pos.x), cell(t.pos.z))).or_default().push(k);
            }
        }
        // The leafy blob of `t` reaching furthest along `d`, and a point low on
        // its rim there: where a swag leaves the crown.
        let rim = |t: &Tree, d: Vec2| -> Option<Vec3> {
            t.blobs
                .iter()
                .filter(|b| b.r > 0.5)
                .max_by(|a, b| {
                    let fa = Vec2::new(a.c.x - t.pos.x, a.c.z - t.pos.z).dot(d) + a.r;
                    let fb = Vec2::new(b.c.x - t.pos.x, b.c.z - t.pos.z).dot(d) + b.r;
                    fa.total_cmp(&fb)
                })
                .map(|b| b.c + Vec3::new(d.x, 0.0, d.y) * b.r * 0.7 - Vec3::Y * b.r * t.squash * 0.45)
        };
        let mut paired = std::collections::HashSet::new();
        for (k, t) in trees.iter().enumerate() {
            if !crown(t) {
                continue;
            }
            if f.biome[f.idx(t.pos.x, t.pos.z)] as usize != bi {
                continue;
            }
            let h = hash32(seed ^ (k as u32).wrapping_mul(0x9e37_79b9));
            if unit(h) >= u.density {
                continue;
            }
            let mut rng = Rng::walker(h);
            let mut rnd = || rng.unit();
            let leafy: Vec<(Vec3, f32)> = t.blobs.iter().filter(|b| b.r > 0.5).map(|b| (b.c, b.r)).collect();
            if leafy.is_empty() {
                continue;
            }
            // Strands from round the crown's edge and underside, longest at
            // the edge where nothing is below them.
            let n = 8 + (rnd() * 12.0) as usize;
            let mut strands = Vec::new();
            for _ in 0..n {
                let (c, r) = leafy[(rnd() * leafy.len() as f32) as usize % leafy.len()];
                let a = rnd() * TAU;
                let q = 0.6 + 0.45 * rnd().sqrt();
                let (x, z) = (c.x + a.cos() * r * q, c.z + a.sin() * r * q);
                let under = c.y - (1.0 - q * q).max(0.0).sqrt() * r * t.squash * 0.85;
                let ground = f.height(x, z);
                let room = under - ground - 0.5;
                if room < 1.0 {
                    continue;
                }
                let len = (p.height[0] + (p.height[1] - p.height[0]) * rnd()) * (0.5 + 0.5 * q);
                strands.push((Vec3::new(x, under + 0.4, z), len.min(room)));
            }
            // Swags: strands slung from this crown to one to three of its four
            // nearest neighbours whose crowns stand 1.5 to 8 m off, sagging in
            // a catenary.
            let mut swags = Vec::new();
            let mut near: Vec<(f32, usize)> = Vec::new();
            for gz in cell(t.pos.z) - 1..=cell(t.pos.z) + 1 {
                for gx in cell(t.pos.x) - 1..=cell(t.pos.x) + 1 {
                    for &j in grid.get(&(gx, gz)).map_or(&[][..], |v| &v[..]) {
                        let d = Vec2::new(trees[j].pos.x - t.pos.x, trees[j].pos.z - t.pos.z).length();
                        if j != k && d > 1.0 && d < 14.0 {
                            near.push((d, j));
                        }
                    }
                }
            }
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let want = ((1.0 + rnd() * 2.2) * heavy.min(2.0)) as usize;
            let mut hung = 0;
            for &(_, j) in near.iter().take(4) {
                if hung >= want {
                    break;
                }
                if !paired.insert((k.min(j), k.max(j))) {
                    continue;
                }
                let o = &trees[j];
                let d = Vec2::new(o.pos.x - t.pos.x, o.pos.z - t.pos.z).normalize();
                let (Some(a), Some(b)) = (rim(t, d), rim(o, -d)) else {
                    continue;
                };
                let span = Vec2::new(b.x - a.x, b.z - a.z).length();
                if !(1.5..=8.0).contains(&span) || (a.y - b.y).abs() > span * 0.8 {
                    continue;
                }
                // Sag: a fifth to a third of the span, kept clear of the ground
                // under the middle.
                let mid = (a + b) * 0.5;
                let room = a.y.min(b.y) - f.height(mid.x, mid.z) - 2.2;
                let sag = (span * (0.18 + 0.17 * rnd())).min(room);
                if sag < span * 0.08 {
                    continue;
                }
                swags.push((a, b, sag));
                hung += 1;
                // Often a second strand alongside, hung lower or higher.
                if rnd() < (0.5 * heavy).min(1.0) {
                    let off = Vec3::new(rnd() - 0.5, 0.0, rnd() - 0.5) * 0.8;
                    let sag2 = (sag * (0.6 + 0.8 * rnd())).min(room);
                    swags.push((a + off, b - off, sag2.max(span * 0.08)));
                }
            }
            if let Some(v) = make(strands, swags, h) {
                add.push(v);
            }
        }
    }
    if host("cliff") {
        let step = 3.0;
        let cells = (f.size / step) as i32;
        for cz in 1..cells - 1 {
            for cx in 1..cells - 1 {
                let h0 = hash2(cx, cz, seed);
                if unit(h0) >= u.density {
                    continue;
                }
                let q = Vec2::new((cx as f32 + unit(hash32(h0 ^ 1))) * step, (cz as f32 + unit(hash32(h0 ^ 2))) * step);
                let top = f.height(q.x, q.y);
                if top < f.sea + 1.0 || f.occupied[f.idx(q.x, q.y)] {
                    continue;
                }
                // The steepest way down within 3 m.
                let mut best = (0.0f32, Vec2::ZERO);
                for k in 0..8 {
                    let a = k as f32 * TAU / 8.0;
                    let d = Vec2::new(a.cos(), a.sin());
                    let drop = top - f.height(q.x + d.x * 3.0, q.y + d.y * 3.0);
                    if drop > best.0 {
                        best = (drop, d);
                    }
                }
                let (drop, d) = best;
                if drop < 3.0 {
                    continue;
                }
                let foot = q + d * 3.0;
                let in_biome = |v: Vec2| f.biome[f.idx(v.x, v.y)] as usize == bi;
                if !in_biome(q) && !in_biome(foot) {
                    continue;
                }
                // The lip: walk out until the ground falls away.
                let mut lip = q;
                for j in 1..=12 {
                    let v = q + d * (j as f32 * 0.25);
                    if f.height(v.x, v.y) < top - 0.6 {
                        break;
                    }
                    lip = v;
                }
                let mut rng = Rng::walker(h0);
                let mut rnd = || rng.unit();
                let width = p.crown_radius[0] + (p.crown_radius[1] - p.crown_radius[0]) * rnd();
                let side = Vec2::new(-d.y, d.x);
                let n = (width / 0.5).max(2.0) as i32;
                let mut strands = Vec::new();
                let towered = on_tower(w, q);
                for j in 0..n {
                    let off = (j as f32 / (n - 1).max(1) as f32 - 0.5) * width;
                    let at = lip + side * off + d * 0.2;
                    let lip_y = f.height(at.x - d.x * 0.2, at.y - d.y * 0.2);
                    // Down a tower's wall a curtain may run the whole way to the
                    // foot; on a plain cliff it stops above the ground.
                    let tall = if towered { 1.0 + 0.9 * rnd() } else { 1.0 };
                    let len = (p.height[0] + (p.height[1] - p.height[0]) * rnd()) * (0.6 + 0.4 * rnd()) * tall;
                    strands.extend(hang_from(w, lip + side * off - d * 0.3, at, d, lip_y + 0.15, len));
                }
                if let Some(v) = make(strands, Vec::new(), h0) {
                    add.push(v);
                }
            }
        }
    }
    if host("wall") {
        add.extend(wall_vines(w, bi, u.density, p, seed).into_iter().filter_map(|(s, h)| make(s, Vec::new(), h)));
    }
    trees.extend(add);
}

/// The side of a host that faces away from the midday sun, give or take,
/// which is the side moss and lichen grow on: `base` is the world's shadiest
/// compass facing (sunpath.rs `SunByFacing::shadiest`), north in every
/// northern world.
fn shaded_dir(r: f32, base: f32) -> Vec2 {
    let a = base + (r - 0.5) * 1.8;
    Vec2::new(a.cos(), a.sin())
}

/// A crust plant's colonies on its hosts in biome `bi`: shelf fungus standing
/// out from tree trunks, and skins of moss or lichen on trunks and on steep
/// faces of bare ground. Each patch is (centre, the way it faces, radius) in
/// the record's `branches`, and `blobs` stays empty. The biome entry's
/// `density` is the chance a host carries a colony: each tree, and each 4 m
/// cell of steep ground. A skin (not a bracket) takes it through
/// world/moss.rs: scaled by how much moss the place grows, and on rock
/// weighted by how shaded the face is.
fn place_crusts(w: &World, trees: &mut Vec<super::gen::Tree>, bi: usize, ui: usize, pi: usize) {
    let u = &w.lib.biomes[bi].plants[ui];
    let p = &w.lib.plants[pi];
    let name = p.leaf.as_ref().unwrap_or(&p.bark);
    let Some(plain) = w.lib.material(name) else {
        return;
    };
    let slot = if p.leaf.is_some() { "leaf" } else { "bark" };
    let bracket = p.crust.as_deref() == Some("bracket");
    let shaded = p.shaded.unwrap_or(!bracket);
    let shady = crate::sunpath::facing_angle(crate::sunpath::SunByFacing::of(&super::site::sun_path(w)).shadiest());
    let host = |h: &str| p.hosts.is_empty() || p.hosts.iter().any(|x| x == h);
    let seed = hash32(w.def.seed ^ name_key(&w.lib.biomes[bi].name) ^ use_key(w.def.seeds_v1(), ui, &u.plant, 0x27d4_eb2d) ^ 0x6372_7573);
    let f = &w.f;
    let make = |pats: Vec<(Vec3, Vec3, f32)>, s: u32| -> Option<Tree> {
        if pats.is_empty() {
            return None;
        }
        let big = pats.iter().map(|x| x.2).fold(0.0, f32::max);
        let n = pats.len() as f32;
        let c = pats.iter().fold(Vec3::ZERO, |a, x| a + x.0) / n;
        let mat = coat_at(&w.lib, pi, u.morph.as_ref(), c.x, c.z, seed).get(slot).unwrap_or(plain);
        let lo = pats.iter().map(|x| x.0.y).fold(f32::MAX, f32::min) - big;
        let hi = pats.iter().map(|x| x.0.y).fold(f32::MIN, f32::max) + big;
        let radius = pats.iter().map(|x| Vec2::new(x.0.x - c.x, x.0.z - c.z).length()).fold(0.0, f32::max) + big + 0.3;
        Some(Tree {
            pos: Vec3::new(c.x, lo, c.z),
            kind: if bracket { TreeKind::Bracket } else { TreeKind::Crust },
            trunk_h: 0.0,
            trunk_r: 0.0,
            blobs: Vec::new(),
            canopy_lo: 0.0,
            top: hi - lo + 0.3,
            radius,
            leaf: mat,
            bark: mat,
            seed: s,
            squash: 1.0,
            branches: pats,
            plant: pi as u16,
            flare: 0.0,
            autumn: 0,
            flower: 0,
            sticks: 0.0,
            taper: crate::world::flora::TRUNK_TAPER,
            tube_limbs: false,
            blob_ids: Vec::new(),
            tufts: Vec::new(),
        })
    };
    let mut add = Vec::new();
    if host("tree") {
        for (k, t) in trees.iter().enumerate() {
            // Trunks only, and thick enough to carry anything.
            if matches!(t.kind, TreeKind::Vine | TreeKind::Crust | TreeKind::Bracket) || t.trunk_r < 0.1 || t.trunk_h < 1.5 {
                continue;
            }
            if f.biome[f.idx(t.pos.x, t.pos.z)] as usize != bi {
                continue;
            }
            let h = hash32(seed ^ (k as u32).wrapping_mul(0x9e37_79b9));
            let chance = if bracket { u.density } else { u.density * super::moss::scale(super::moss::amount(w, t.pos.x, t.pos.z)) };
            if unit(h) >= chance {
                continue;
            }
            let mut rng = Rng::walker(h);
            let mut rnd = || rng.unit();
            // The drawn trunk is never thinner than 0.19 m across the corner
            // and flares at the foot: sit the colony just clear of it.
            let skin = t.trunk_r.max(0.19) + 0.12;
            let lo = p.height[0].max(0.6);
            let hi = p.height[1].min(t.trunk_h - 0.3);
            if hi <= lo {
                continue;
            }
            let count = if bracket { 2 + (rnd() * 3.0) as usize } else { 2 + (rnd() * 3.0) as usize };
            // One side of the trunk per colony: brackets shelve up a single
            // face, and moss keeps to the one that faces away from the sun.
            let base = if shaded {
                shaded_dir(rnd(), shady)
            } else {
                let a = rnd() * TAU;
                Vec2::new(a.cos(), a.sin())
            };
            let spread = if bracket { 0.7 } else { 1.0 };
            // A patch wider than the trunk would sleeve right round it.
            let cap = skin * 1.1;
            let mut y = lo + (hi - lo) * 0.35 * rnd();
            let mut pats = Vec::new();
            for _ in 0..count {
                let a = base.y.atan2(base.x) + (rnd() - 0.5) * spread;
                let d = Vec2::new(a.cos(), a.sin());
                y += (hi - lo) * (0.12 + 0.3 * rnd());
                if y > hi {
                    break;
                }
                let r = (p.crown_radius[0] + (p.crown_radius[1] - p.crown_radius[0]) * rnd()).min(cap);
                let c = Vec3::new(t.pos.x + d.x * skin, t.pos.y + y, t.pos.z + d.y * skin);
                pats.push((c, Vec3::new(d.x, 0.0, d.y), r));
            }
            if let Some(c) = make(pats, h) {
                add.push(c);
            }
        }
    }
    if host("rock") {
        let step = 4.0;
        let cells = (f.size / step) as i32;
        for cz in 1..cells - 1 {
            for cx in 1..cells - 1 {
                let h0 = hash2(cx, cz, seed);
                // Skins can reach a cell up to twice the density's chance (the
                // shadiest faces in a mossy place); the face decides below.
                let most = if bracket { u.density } else { u.density * 2.0 };
                if unit(h0) >= most {
                    continue;
                }
                let q = Vec2::new((cx as f32 + unit(hash32(h0 ^ 1))) * step, (cz as f32 + unit(hash32(h0 ^ 2))) * step);
                let i = f.idx(q.x, q.y);
                // A water crust (plate coral) grows on faces under the
                // water, of the sea or of a lake or a cenote, whatever the
                // top of the face is (each patch checks its own depth
                // below); any other keeps to dry ground.
                let level = f.inland.get(&(i as u32)).map_or(f.sea, |w| w.level);
                let dry = f.h[i] >= level + 0.5;
                let wet_crust = p.water_depth.is_some();
                if f.biome[i] as usize != bi || f.occupied[i] || (!wet_crust && !dry) || f.slope[i] < 0.7 {
                    continue;
                }
                let top = f.height(q.x, q.y);
                // The steepest way down within 3 m is the way the face looks.
                let mut best = (0.0f32, Vec2::ZERO);
                for k in 0..8 {
                    let a = k as f32 * TAU / 8.0;
                    let d = Vec2::new(a.cos(), a.sin());
                    let drop = top - f.height(q.x + d.x * 3.0, q.y + d.y * 3.0);
                    if drop > best.0 {
                        best = (drop, d);
                    }
                }
                let (drop, d) = best;
                if drop < 1.5 {
                    continue;
                }
                // A skin's chance is the density scaled by how much moss the
                // place grows (world/moss.rs); moss keeps to the faces the sun
                // reaches least, likelier the shadier the face: 1.25 shade^2,
                // which over every facing keeps about the share the old
                // one-sided rule kept.
                if !bracket {
                    let mut chance = u.density * super::moss::scale(super::moss::amount(w, q.x, q.y));
                    if shaded {
                        let s = super::moss::shade(w, d);
                        chance *= 1.25 * s * s;
                    }
                    if unit(h0) >= chance.min(most) {
                        continue;
                    }
                }
                let mut rng = Rng::walker(h0);
                let mut rnd = || rng.unit();
                let n = 2 + (rnd() * 4.0) as usize;
                let side = Vec2::new(-d.y, d.x);
                let mut pats = Vec::new();
                for _ in 0..n {
                    let at = q + side * ((rnd() - 0.5) * 3.0);
                    let down = 0.4 + rnd() * (drop - 0.6).max(0.4);
                    let lip = f.height(at.x, at.y);
                    if let Some(&(c, _)) = down_face(w, at, d, lip - down, 0.3).first() {
                        if let Some([lo, hi]) = p.water_depth {
                            let under = level - c.y;
                            if under < lo || under > hi {
                                continue;
                            }
                        }
                        let r = p.crown_radius[0] + (p.crown_radius[1] - p.crown_radius[0]) * rnd();
                        pats.push((c, Vec3::new(d.x, 0.0, d.y), r));
                    }
                }
                if let Some(c) = make(pats, h0) {
                    add.push(c);
                }
            }
        }
    }
    // Ground: a cushion or rosette inlaid flush in level turf (moss campion,
    // edelweiss). `density` is the plants a square metre, as for any plant;
    // each 4 m cell gets that many patches, a patch recolouring the top voxel
    // facing up, and the site block (if any) weights where.
    if p.hosts.iter().any(|x| x == "ground") {
        let step = 4.0;
        let cells = (f.size / step) as i32;
        for cz in 1..cells - 1 {
            for cx in 1..cells - 1 {
                let h0 = hash2(cx, cz, seed ^ 0x6772_6f75);
                let want = (u.density * step * step).min(3.0);
                let mut rng = Rng::walker(h0);
                let mut rnd = || rng.unit();
                let n = want as usize + (rnd() < want.fract()) as usize;
                for _ in 0..n {
                    let q = Vec2::new((cx as f32 + rnd()) * step, (cz as f32 + rnd()) * step);
                    let i = f.idx(q.x, q.y);
                    let level = f.inland.get(&(i as u32)).map_or(f.sea, |w| w.level);
                    if f.biome[i] as usize != bi || f.occupied[i] || f.h[i] < level + 0.5 || f.slope[i] >= 0.7 {
                        continue;
                    }
                    if let (Some(prefs), Some(site)) = (p.site.as_ref(), w.site.as_ref()) {
                        if rnd() >= site.suits(prefs, q.x, q.y, 0.0) {
                            continue;
                        }
                    }
                    let r = p.crown_radius[0] + (p.crown_radius[1] - p.crown_radius[0]) * rnd();
                    let c = Vec3::new(q.x, f.height(q.x, q.y) - 0.1, q.y);
                    if let Some(t) = make(vec![(c, Vec3::Y, r)], hash32(h0 ^ rnd().to_bits())) {
                        add.push(t);
                    }
                }
            }
        }
    }
    trees.extend(add);
}

/// How readily vines take to a structure's walls, 0 to 1 (times the biome
/// entry's density): the structure's own `vines` if it sets one; otherwise
/// a ruin always takes them, rock, glass and anything else that doesn't
/// decay never does, and a building takes a quarter as much kept up, rising
/// to all of it as it falls down (`wear` 0 to 1).
pub fn wall_vine_share(def: &crate::library::StructureDef, wear: f32) -> f32 {
    if let Some(v) = def.vines {
        return v.clamp(0.0, 1.0);
    }
    if def.tagged(crate::library::Tag::Ruin) {
        return 1.0;
    }
    if !def.decays {
        return 0.0;
    }
    0.25 + 0.75 * wear.clamp(0.0, 1.0)
}

/// Vine curtains on the outer walls of the structures in biome `bi`. A
/// structure carries vines with chance `share * min(1, 0.5 + 4 * density)`;
/// then each patch of its walls (`crown_radius` wide) is covered with chance
/// `0.25 + 0.6 * share`. A strand either hangs from the top of what still stands or climbs
/// from the ground, `height` long, and comes down the wall in metre lengths,
/// each just outside the wall's face at its height. One curtain per patch:
/// (strands, seed).
fn wall_vines(w: &World, bi: usize, density: f32, p: &PlantDef, seed: u32) -> Vec<(Vec<(Vec3, f32)>, u32)> {
    use super::gen::{still_standing, structure_wear, VPM};
    use super::shape::{unrotate, CARVE};
    let f = &w.f;
    let mut out = Vec::new();
    for (k, pl) in w.placed.iter().enumerate() {
        let def = &w.lib.structures[pl.def];
        if def.base == Some(crate::library::Base::Sea) {
            continue;
        }
        let wear = structure_wear(w, pl);
        let share = wall_vine_share(def, wear);
        if share <= 0.0 {
            continue;
        }
        let (x0, z0, x1, z1) = pl.footprint(&w.shapes);
        let (cx, cz) = ((x0 + x1) as f32 * 0.5 / VPM, (z0 + z1) as f32 * 0.5 / VPM);
        if cx < 0.0 || cz < 0.0 || cx >= f.size || cz >= f.size || f.biome[f.idx(cx, cz)] as usize != bi {
            continue;
        }
        let h0 = hash32(seed ^ 0x7761_6c6c ^ (k as u32).wrapping_mul(0x9e37_79b9));
        if unit(h0) >= (0.5 + density * 4.0).min(1.0) * share {
            continue;
        }
        let cover = 0.25 + 0.6 * share;
        let s = &w.shapes[pl.shape];
        // A standing voxel at world column (wx, wz), structure height ly.
        let standing = |wx: i32, wz: i32, ly: i32| -> bool {
            if wx < x0 || wx >= x1 || wz < z0 || wz >= z1 || ly < 0 || ly >= s.top {
                return false;
            }
            let (lx, lz) = unrotate(wx - x0, wz - z0, s.size, pl.rot);
            let (m, _) = s.get(lx, ly, lz);
            if m == 0 || m == CARVE {
                return false;
            }
            wear <= 0.0 || still_standing(w, k, lx, ly, lz)
        };
        // The four sides: a start, the way along, the way in, the length.
        let (wd, dp) = (x1 - x0, z1 - z0);
        let sides = [
            ((x0, z0), (1, 0), (0, 1), wd, dp),
            ((x0, z1 - 1), (1, 0), (0, -1), wd, dp),
            ((x0, z0), (0, 1), (1, 0), dp, wd),
            ((x1 - 1, z0), (0, 1), (-1, 0), dp, wd),
        ];
        for (si, &((sx, sz), (ax, az), (ix, iz), len, depth)) in sides.iter().enumerate() {
            let hs = hash32(h0 ^ (si as u32 + 1).wrapping_mul(0x85eb_ca6b));
            let patch = ((p.crown_radius[0] + (p.crown_radius[1] - p.crown_radius[0]) * unit(hs)) * VPM).max(4.0) as i32;
            let reach = (depth / 2).min(24);
            // The first standing column in from the edge with any voxel in
            // heights lo..=hi: the wall's face there.
            let face = |t: i32, lo: i32, hi: i32| -> Option<i32> { (0..reach).find(|&j| (lo.max(0)..=hi).any(|ly| standing(sx + ax * t + ix * j, sz + az * t + iz * j, ly))) };
            let mut t = 0;
            while t < len {
                let pid = t / patch;
                let hp = hash32(hs ^ (pid as u32).wrapping_mul(0x9e37_79b9));
                let end = ((pid + 1) * patch).min(len);
                if unit(hp) >= cover {
                    t = end;
                    continue;
                }
                let mut rng = Rng::walker(hp);
                let mut rnd = || rng.unit();
                let mut strands = Vec::new();
                let mut tt = t + (rnd() * 2.0) as i32;
                while tt < end {
                    let this = tt;
                    tt += 2;
                    if rnd() < 0.2 {
                        continue;
                    }
                    // The wall's top here: the highest standing voxel in the
                    // first column in from the edge that is over 1.5 m high.
                    let mut top = None;
                    for j in 0..reach {
                        let (wx, wz) = (sx + ax * this + ix * j, sz + az * this + iz * j);
                        if let Some(ly) = (0..s.top).rev().find(|&ly| standing(wx, wz, ly)) {
                            if ly >= 6 {
                                top = Some(ly);
                                break;
                            }
                        }
                    }
                    let Some(top) = top else { continue };
                    let length = p.height[0] + (p.height[1] - p.height[0]) * rnd();
                    // Hanging from the top, or (two in five) climbing from the
                    // ground: start and end heights in voxels above the base.
                    let (from, to) = if rnd() < 0.4 {
                        (((length * (0.6 + 0.4 * rnd())) * VPM) as i32, 0)
                    } else {
                        (top + 1, top + 1 - (length * VPM) as i32)
                    };
                    let from = from.min(top + 1);
                    let to = to.max(0);
                    if from - to < 4 {
                        continue;
                    }
                    let mut y = from;
                    let mut col = None;
                    while y > to {
                        let piece = (y - to).min(4);
                        // Outside the face at this metre; an opening keeps the
                        // last place.
                        if let Some(j) = face(this, y - 4, y) {
                            col = Some(j - 1);
                        }
                        let Some(j) = col else { break };
                        let (wx, wz) = (sx + ax * this + ix * j, sz + az * this + iz * j);
                        let (x, z) = ((wx as f32 + 0.5) / VPM, (wz as f32 + 0.5) / VPM);
                        let ym = (pl.origin[1] + y) as f32 / VPM + 0.05;
                        if f.height(x, z) < f.sea || ym < f.height(x, z) + 0.2 {
                            break;
                        }
                        strands.push((Vec3::new(x, ym, z), piece as f32 / VPM));
                        y -= 4;
                    }
                }
                if !strands.is_empty() {
                    out.push((strands, hp));
                }
                t = end;
            }
        }
    }
    out
}

fn pl_spacing(p: &Placement) -> Option<f32> {
    if p.verb == PlaceVerb::Lone {
        Some(p.params.get("spacing").copied().unwrap_or(40.0))
    } else {
        p.params.get("spacing").copied()
    }
}

/// Natural features the chronicle placed (fallen blocks round a tower's
/// foot, scree, logs) sit on the ground as it stood when their event ran. An
/// event that came later and cut the ground away under them â€” a river
/// carving its gorge across a tower's rubble field â€” left them hanging in
/// the air over the water. Drop each one back onto the ground as it finally
/// stands, before anything is drawn from it.
///
/// Only free-standing natural shapes move. Anything that levels its own pad,
/// decays, or is meant to hang (`base` "sea" or "rim": landings, piers, the
/// Order's rope bridges) stays where its event put it.
pub fn reseat_features(w: &mut World) {
    let mut moved = 0;
    for k in 0..w.placed.len() {
        let def = &w.lib.structures[w.placed[k].def];
        if def.level || def.decays || def.base.is_some() {
            continue;
        }
        let (fw, fd) = super::shape::rotated_size(w.shapes[w.placed[k].shape].size, w.placed[k].rot);
        let [vx, gy, vz] = w.placed[k].origin;
        let mut lo = f32::MAX;
        for dz in 0..=fd / 4 {
            for dx in 0..=fw / 4 {
                lo = lo.min(w.f.height(vx as f32 * 0.25 + dx as f32, vz as f32 * 0.25 + dz as f32));
            }
        }
        // The same seat `place_features` gives a boulder: a quarter of a
        // metre into the ground under its lowest corner.
        let want = ((lo - 0.25) * 4.0).floor() as i32;
        if want < gy {
            w.placed[k].origin[1] = want;
            moved += 1;
        }
    }
    if moved > 0 {
        w.log.push(format!("gravity: {moved} natural features dropped onto ground that later events cut away"));
    }
}

/// Natural features (boulders, logs, outcrops) by the biomes' placement rules.
pub fn place_features(w: &mut World) {
    let size = w.f.size;
    let sea = w.f.sea;
    let mut shape_of: std::collections::HashMap<(usize, u8), (usize, [i32; 3])> = std::collections::HashMap::new();
    let mut adds = Vec::new();
    for (bi, b) in w.lib.biomes.iter().enumerate() {
        for (ui, u) in b.features.iter().enumerate() {
            let Some(si) = w.lib.structure(&u.structure) else {
                continue;
            };
            if u.density <= 0.0 {
                continue;
            }
            let g = (1.0 / u.density).sqrt().max(2.0);
            let seed = hash32(w.def.seed ^ 0xfeed ^ name_key(&w.lib.biomes[bi].name) ^ use_key(w.def.seeds_v1(), ui, &u.structure, 0x85eb_ca6b));
            let cells = (size / g).ceil() as i32;
            let spacing = pl_spacing(&u.placement);
            // `seat`: the most the ground may rise across the footprint, m.
            let seat = u.placement.params.get("seat").copied();
            let mut lone: Vec<Vec2> = Vec::new();
            // A `base: "sea"` feature (cypress knees, a floating mat) stands
            // in the shallows instead: from 0.2 to 2.5 m of water.
            let in_sea = w.lib.structures[si].base == Some(crate::library::Base::Sea);
            for cz in 0..cells {
                for cx in 0..cells {
                    let h0 = hash2(cx, cz, seed);
                    let p = Vec2::new((cx as f32 + 0.15 + 0.7 * unit(h0)) * g, (cz as f32 + 0.15 + 0.7 * unit(hash32(h0 ^ 1))) * g);
                    if p.x < 6.0 || p.y < 6.0 || p.x > size - 6.0 || p.y > size - 6.0 {
                        continue;
                    }
                    let i = w.f.idx(p.x, p.y);
                    let wet = sea - w.f.h[i];
                    let fits = if in_sea { (0.2..2.5).contains(&wet) } else { wet <= -0.3 };
                    if w.f.biome[i] as usize != bi || w.f.occupied[i] || w.f.water[i] != Water::None || !fits {
                        continue;
                    }
                    if !w.ribbons.is_empty() && w.ribbons.covers(p, 1.5) {
                        continue;
                    }
                    if unit(hash32(h0 ^ 2)) > weight(w, &u.placement, p, bi as u8, seed) {
                        continue;
                    }
                    if let Some(sp) = spacing {
                        if lone.iter().any(|q| q.distance(p) < sp) {
                            continue;
                        }
                        lone.push(p);
                    }
                    let along = u.placement.params.get("along").copied();
                    adds.push((si, p, unit(hash32(h0 ^ 3)) * 360.0, hash32(h0 ^ 4), seat, along));
                }
            }
        }
    }
    for (si, p, bearing, seed, seat, along) in adds {
        let sd = &w.lib.structures[si];
        // Logs and bone shards lie at any bearing; anything else turns by
        // quarters. A log-only feature is compiled once per 15-degree turn
        // within the quarter.
        let loose = !sd.level && !sd.decays && sd.base.is_none() && sd.ops.iter().all(|o| matches!(o, Op::Log { .. } | Op::Disc { .. }));
        let mut rot = (((bearing + 45.0) / 90.0) as u8) % 4;
        let mut turn = 0u8;
        if loose {
            let jitter = |spread: f32| (unit(hash32(seed ^ 0x51)) - 0.5) * 2.0 * spread + if seed & 0x100 != 0 { 180.0 } else { 0.0 };
            let contour = |dx: f32, dz: f32| dz.atan2(dx).to_degrees() + 90.0;
            let mut theta = bearing;
            if let Some(spread) = along {
                // Along the shore, as the tide leaves a log: across the line
                // to the sea, give or take `along` degrees.
                let i = |x: f32, z: f32| w.f.coast_dist[w.f.idx(x, z)];
                theta = contour(i(p.x + 4.0, p.y) - i(p.x - 4.0, p.y), i(p.x, p.y + 4.0) - i(p.x, p.y - 4.0)) + jitter(spread);
            } else if seat.is_some() {
                // Across the slope, not up it, so both ends stand at about
                // the same height.
                let dx = w.f.height(p.x + 3.0, p.y) - w.f.height(p.x - 3.0, p.y);
                let dz = w.f.height(p.x, p.y + 3.0) - w.f.height(p.x, p.y - 3.0);
                theta = contour(dx, dz) + jitter(12.0);
            }
            let steps = (theta.rem_euclid(360.0) / 15.0).round() as i32 % 24;
            rot = (steps / 6) as u8;
            turn = (steps % 6) as u8;
        } else if seat.is_some() {
            // Long axis (local X) along the contour, so both ends stand at
            // about the same height: across the slope, not up it.
            let dx = w.f.height(p.x + 3.0, p.y) - w.f.height(p.x - 3.0, p.y);
            let dz = w.f.height(p.x, p.y + 3.0) - w.f.height(p.x, p.y - 3.0);
            let along_z = dx.abs() > dz.abs();
            rot = (rot & 2) | along_z as u8;
        }
        let (sh, anchor) = *shape_of.entry((si, turn)).or_insert_with(|| {
            let sd = &w.lib.structures[si];
            let turned = if turn > 0 {
                super::shape::turn_logs(&sd.ops, sd.size, sd.anchor, turn as f32 * 15.0)
            } else {
                None
            };
            let (shape, anchor) = match turned {
                Some((ops, size, anchor)) => {
                    let resolve = |n: &str| w.lib.material(sd.slots.get(n).map(|s| s.as_str()).unwrap_or(n));
                    (super::shape::compile(&ops, size, &resolve), anchor)
                }
                None => (super::chronicle::compile_structure(&w.lib, si, &[]), sd.anchor),
            };
            w.shapes.push(shape);
            (w.shapes.len() - 1, anchor)
        });
        let size3 = w.shapes[sh].size;
        let (ax, az) = super::shape::rotate(anchor[0], anchor[2], size3, rot);
        let (fw, fd) = super::shape::rotated_size(size3, rot);
        let vx = (p.x * 4.0).floor() as i32 - ax;
        let vz = (p.y * 4.0).floor() as i32 - az;
        let mut lo = f32::MAX;
        for dz in 0..=fd / 4 {
            for dx in 0..=fw / 4 {
                lo = lo.min(w.f.height(vx as f32 * 0.25 + dx as f32, vz as f32 * 0.25 + dz as f32));
            }
        }
        // Nothing in the water or on top of a building.
        let mut wet = false;
        for dz in 0..=fd / 4 {
            for dx in 0..=fw / 4 {
                let i = w.f.idx(vx as f32 * 0.25 + dx as f32, vz as f32 * 0.25 + dz as f32);
                wet |= w.f.water[i] != Water::None || w.f.occupied[i];
            }
        }
        if wet {
            continue;
        }
        if let Some(relief) = seat {
            // Only where the ground under it is near level; otherwise one
            // side stands buried in the slope.
            let mut hi = f32::MIN;
            for dz in 0..=fd / 4 {
                for dx in 0..=fw / 4 {
                    hi = hi.max(w.f.height(vx as f32 * 0.25 + dx as f32, vz as f32 * 0.25 + dz as f32));
                }
            }
            if hi - lo > relief {
                continue;
            }
        }
        let gy = ((lo - 0.25) * 4.0).floor() as i32;
        for dz in 0..=fd / 4 {
            for dx in 0..=fw / 4 {
                let i = w.f.idx(vx as f32 * 0.25 + dx as f32, vz as f32 * 0.25 + dz as f32);
                w.f.occupied[i] = true;
            }
        }
        w.placed.push(super::fields::Placed {
            shape: sh,
            def: si,
            origin: [vx, gy, vz],
            rot,
            age: 0.0,
            cause: 0,
            seed,
        });
    }
}

/// Small finds on the ground, by the biomes' placement rules.
pub fn place_collectibles(w: &mut World) {
    let size = w.f.size;
    let sea = w.f.sea;
    let mut adds = Vec::new();
    for (bi, b) in w.lib.biomes.iter().enumerate() {
        for (ui, u) in b.collectibles.iter().enumerate() {
            if u.density <= 0.0 || w.lib.collectible(&u.item).is_none() {
                continue;
            }
            let g = (1.0 / u.density).sqrt().max(1.5);
            let seed = hash32(w.def.seed ^ 0xc011 ^ name_key(&w.lib.biomes[bi].name) ^ use_key(w.def.seeds_v1(), ui, &u.item, 0x27d4_eb2d));
            let cells = (size / g).ceil() as i32;
            for cz in 0..cells {
                for cx in 0..cells {
                    let h0 = hash2(cx, cz, seed);
                    let p = Vec2::new((cx as f32 + 0.1 + 0.8 * unit(h0)) * g, (cz as f32 + 0.1 + 0.8 * unit(hash32(h0 ^ 1))) * g);
                    if p.x < 2.0 || p.y < 2.0 || p.x > size - 2.0 || p.y > size - 2.0 {
                        continue;
                    }
                    let i = w.f.idx(p.x, p.y);
                    if w.f.biome[i] as usize != bi || w.f.water[i] == Water::Open || w.f.h[i] < sea + 0.2 {
                        continue;
                    }
                    if unit(hash32(h0 ^ 2)) > weight(w, &u.placement, p, bi as u8, seed) {
                        continue;
                    }
                    adds.push(super::fields::Item {
                        kind: u.item.clone(),
                        pos: Vec3::new(p.x, w.f.height(p.x, p.y), p.y),
                        size: 1.0,
                        cause: 0,
                        surface: true,
                    });
                }
            }
        }
    }
    w.items.extend(adds);
}

#[cfg(test)]
mod key_tests {
    use super::{name_key, use_key};

    /// A biome's plants are keyed by name, so adding one to the middle of a
    /// biome's list leaves the others where they stood. Under the first
    /// scheme they are keyed by their place in the list, which is what the
    /// worlds already made were laid out with.
    #[test]
    fn a_plants_key_follows_its_name_not_its_place() {
        let m = 0x9e37_79b9;
        assert_eq!(use_key(false, 0, "fir", m), use_key(false, 5, "fir", m), "the place in the list moved it");
        assert_ne!(use_key(false, 0, "fir", m), use_key(false, 0, "birch", m), "two plants shared a key");
        assert_ne!(use_key(true, 0, "fir", m), use_key(true, 5, "fir", m), "the first scheme counts places");
        assert_eq!(use_key(true, 3, "fir", m), use_key(true, 3, "birch", m), "and nothing else");
    }

    /// The multiplier keeps the uses of a key apart, so a plant and the
    /// structure next to it in the same biome do not land on one seed.
    #[test]
    fn the_multiplier_separates_the_uses() {
        assert_ne!(use_key(false, 0, "fir", 0x9e37_79b9), use_key(false, 0, "fir", 0x85eb_ca6b));
    }

    #[test]
    fn names_hash_apart() {
        assert_ne!(name_key("meadow"), name_key("moor"));
        assert_eq!(name_key("meadow"), name_key("meadow"));
    }
}

/// Put a grown tree into the clothes the year gives it (world/season.rs).
///
/// `grow` makes one plant, in summer leaf and in flower; this is what makes it
/// autumn, bare or out of bloom, and it runs on every tree on its way into a
/// column (`gen::trees_near`), so a column built now and the same column built
/// an hour later differ by exactly this.
///
/// Each tree asks the turn which season it is wearing, and the turn answers
/// from the tree's own seed, so a wood changes tree by tree over the first
/// half of a season rather than all at once.
pub fn dress(t: &mut Tree, lib: &Library, turn: Turn) {
    use crate::world::material::AIR;
    let s = turn.wears(t.seed);
    // Blossom: off unless this is one of the plant's flowering seasons. A
    // plant that names none flowers all year, which is most of them.
    if t.flower != AIR {
        let seasons = (t.plant as usize) < lib.plants.len() && !lib.plants[t.plant as usize].flower_seasons.is_empty();
        if seasons && !lib.plants[t.plant as usize].flower_seasons.iter().any(|x| x == s.name()) {
            let f = t.flower;
            t.retain_blobs(|b| b.mat != f);
        }
    }
    // Only a plant with an autumn colour has leaves to turn or lose.
    if t.autumn == AIR {
        return;
    }
    match s.leaf() {
        Leaf::Green | Leaf::Blossom => {}
        Leaf::Autumn => {
            let was = t.leaf;
            for b in t.blobs.iter_mut().filter(|b| b.mat == was) {
                b.mat = t.autumn;
            }
            t.leaf = t.autumn;
        }
        Leaf::Bare => {
            // Only a plant with wood to show stands bare. A vine or a herb
            // is all leaf, so stripping it would leave nothing hanging on the
            // wall at all; it wears its autumn colour through the winter
            // instead.
            if t.trunk_r <= 0.0 && t.branches.is_empty() {
                let was = t.leaf;
                for b in t.blobs.iter_mut().filter(|b| b.mat == was) {
                    b.mat = t.autumn;
                }
                t.leaf = t.autumn;
                return;
            }
            // The leaf blobs go and the limbs stay. A blob with a material of
            // its own that is not the leaf (a flower head) stays with them,
            // since nothing that is not a leaf falls.
            // A conifer's trunk stops where the cone narrows and the needles
            // carry on alone, but its top whorls still have wood: bare, they
            // hang over a gap. Run the trunk up to the highest of them.
            if t.kind == TreeKind::Pine {
                let top = t.branches.iter().map(|b| b.0.y - t.pos.y).fold(t.trunk_h, f32::max);
                t.trunk_h = top.min(t.top - 0.2).max(t.trunk_h);
            }
            let was = t.leaf;
            t.retain_blobs(|b| b.mat != AIR && b.mat != was);
            t.leaf = AIR;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A branching tree fills the box its library entry asks for: the crown
    /// reaches near the plant's height and about its crown radius out, and the
    /// trunk is clear below it.
    #[test]
    fn branching_trees_fill_their_box() {
        let (lib, errs) = Library::load(&crate::library::data_root());
        assert!(errs.is_empty(), "{errs:?}");
        for name in ["great_oak", "beech", "bigleaf_maple", "elder", "live_oak", "cottonwood"] {
            let p = &lib.plants[lib.plant(name).unwrap_or_else(|| panic!("no {name}"))];
            let (mut tops, mut rads) = (0.0f32, 0.0f32);
            for s in 0..24u32 {
                let t = grow(&lib, p, Vec3::ZERO, hash32(s.wrapping_mul(2654435761)), Worn::default());
                tops = tops.max(t.top);
                rads = rads.max(t.radius);
                println!(
                    "{name} seed {s}: trunk_h {:.1} top {:.1} radius {:.1} blobs {} limbs {}",
                    t.trunk_h,
                    t.top,
                    t.radius,
                    t.blobs.len(),
                    t.branches.len()
                );
            }
            assert!(tops >= p.height[1] * 0.8, "{name}: tallest crown {tops:.1} m under {:.1}", p.height[1] * 0.8);
            assert!(rads >= p.crown_radius[1] * 0.9, "{name}: widest crown {rads:.1} m under {:.1}", p.crown_radius[1] * 0.9);
            // And is not a pancake: a crown no more than about half as wide
            // again as its radius asks, however the limbs happen to fall.
            assert!(rads <= p.crown_radius[1] * 2.1, "{name}: widest crown {rads:.1} m over {:.1}", p.crown_radius[1] * 2.1);
        }
    }

    /// A crown grown from its leaves (`boughs`) is shut over the top, its
    /// limbs all join, and every clump has wood in it.
    #[test]
    fn a_bough_crown_is_full_and_joined() {
        let (lib, _) = Library::load(&crate::library::data_root());
        let p = &lib.plants[lib.plant("xt_ceiba").expect("no xt_ceiba")];
        for s in 0..24u32 {
            let t = grow(&lib, p, Vec3::ZERO, hash32(s.wrapping_mul(2654435761)), Worn::default());
            let (mut seen, mut shut) = (0, 0);
            let r = p.crown_radius[0] * 0.75;
            for i in -10..=10 {
                for j in -10..=10 {
                    let q = Vec2::new(i as f32, j as f32) * r / 10.0;
                    if q.length() > r {
                        continue;
                    }
                    seen += 1;
                    shut += t.blobs.iter().any(|b| Vec2::new(b.c.x, b.c.z).distance(q) < b.r * 0.9) as usize;
                }
            }
            assert!(shut * 100 >= seen * 93, "seed {s}: {shut} of {seen} shut");
            assert!(t.top >= p.height[0] * 0.9 && t.top <= p.height[1] * 1.15, "seed {s}: top {:.1}", t.top);
            assert!(t.radius <= p.crown_radius[1] * 1.5, "seed {s}: radius {:.1}", t.radius);
            for b in &t.blobs {
                assert!(t.branches.iter().any(|l| l.1.distance(b.c) < b.r * 0.7), "seed {s}: a clump with no wood");
            }
            for (i, l) in t.branches.iter().enumerate().skip(1) {
                let trunk = l.0.x.hypot(l.0.z) < t.trunk_r && l.0.y <= t.trunk_h;
                let joined = |m: &(Vec3, Vec3, f32)| {
                    let d = m.1 - m.0;
                    let k = ((l.0 - m.0).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    (m.0 + d * k).distance(l.0) < m.2 + l.2 + 0.6
                };
                assert!(trunk || t.branches[..i].iter().any(joined), "seed {s}: limb {i} hangs loose");
            }
        }
    }

    /// The ceiba's own vines: enough of them, every strand fixed to wood or
    /// leaves and clear of the ground, every loop slung between limbs.
    #[test]
    fn a_ceiba_carries_its_vines() {
        let (lib, _) = Library::load(&crate::library::data_root());
        let p = &lib.plants[lib.plant("xt_ceiba").expect("no xt_ceiba")];
        assert!(!p.vines.is_empty());
        for s in 0..24u32 {
            let t = grow(&lib, p, Vec3::ZERO, hash32(s.wrapping_mul(2654435761)), Worn::default());
            for load in &p.vines {
                let vine = &lib.plants[lib.plant(&load.plant).expect("no such vine")];
                assert_eq!(vine.form, Form::Vine);
                let (strands, loops) = hang_on(&t, load, 1.0, vine.height, &|_, _| 0.0, &mut Rng::walker(s));
                assert!(strands.len() as f32 >= load.strands[0] * 0.8, "seed {s}: {} strands", strands.len());
                assert!(loops.len() as f32 >= load.loops[0] * 0.5, "seed {s}: {} loops", loops.len());
                let held = |q: Vec3| {
                    t.blobs.iter().any(|b| b.c.distance(q) <= b.r)
                        || t.branches.iter().any(|l| {
                            let d = l.1 - l.0;
                            let k = ((q - l.0).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
                            (l.0 + d * k).distance(q) <= l.2 + 0.05
                        })
                };
                for &(top, len) in &strands {
                    assert!(held(top) && top.y - len >= 0.5, "seed {s}: a loose strand at {top}");
                }
                for &(a, b, sag) in &loops {
                    assert!(held(a) && held(b) && a.y.min(b.y) - sag > 2.0, "seed {s}: a loose loop");
                }
            }
        }
    }

    /// The year dresses a tree: an oak wears its autumn colour and then
    /// stands bare, keeping its trunk and limbs, while a fir never changes.
    /// And a wood turns tree by tree rather than all at once.
    #[test]
    fn the_year_dresses_a_tree() {
        use crate::world::season::{Season, Turn, STEPS};
        let _guard = crate::world::matlib::table_lock();
        let (lib, errs) = Library::load(&crate::library::data_root());
        assert!(errs.is_empty(), "{errs:?}");
        let grown = |name: &str, seed: u32| {
            let p = &lib.plants[lib.plant(name).unwrap_or_else(|| panic!("no {name}"))];
            grow(&lib, p, Vec3::ZERO, seed, Worn::default())
        };
        let oak = grown("oak", 7);
        assert!(oak.autumn != 0, "an oak has an autumn colour");
        let mut summer = oak.clone();
        dress(&mut summer, &lib, Turn::settled(Season::Summer, 0));
        assert_eq!(summer.leaf, oak.leaf, "summer leaves it alone");
        assert_eq!(summer.blobs.len(), oak.blobs.len());
        let mut autumn = oak.clone();
        dress(&mut autumn, &lib, Turn::settled(Season::Autumn, 0));
        assert_eq!(autumn.leaf, oak.autumn, "it wears its autumn colour");
        assert_eq!(autumn.blobs.len(), oak.blobs.len(), "and keeps every leaf");
        let mut winter = oak.clone();
        dress(&mut winter, &lib, Turn::settled(Season::Winter, 0));
        assert_eq!(winter.leaf, crate::world::material::AIR, "the leaves are gone");
        assert!(winter.blobs.iter().all(|b| b.mat != 0 && b.mat != oak.leaf), "no leaf clump left");
        assert_eq!(winter.branches.len(), oak.branches.len(), "the limbs stay");
        assert_eq!(winter.trunk_h, oak.trunk_h);
        // A conifer has no autumn colour, so nothing about it moves.
        let fir = grown("fir", 11);
        assert_eq!(fir.autumn, 0);
        for s in [Season::Autumn, Season::Winter] {
            let mut t = fir.clone();
            dress(&mut t, &lib, Turn::settled(s, 0));
            assert_eq!(t.leaf, fir.leaf, "a fir keeps its needles in {}", s.name());
            assert_eq!(t.blobs.len(), fir.blobs.len());
        }
        // Halfway through a turn, some of the wood has changed and some has not.
        let half = Turn {
            from: Season::Summer,
            to: Season::Autumn,
            step: STEPS / 2,
            snow: 0,
        };
        let mut turned = 0;
        for seed in 0..60u32 {
            let mut t = grown("oak", seed);
            let was = t.leaf;
            dress(&mut t, &lib, half);
            if t.leaf != was {
                turned += 1;
            }
        }
        assert!(turned > 10 && turned < 50, "{turned} of 60 oaks had turned");
    }

    /// A conifer's needle mass is one unbroken column from the foot of the
    /// crown to the tip, and it covers the wood all the way up.
    ///
    /// Both halves are bugs this cost a round each to find. A clump is drawn
    /// solid only to about two thirds of its radius, so pieces sized by eye
    /// kept falling under what the 2x2x2 leaf cells can mesh: once the top
    /// whorls thinned away and left the apex floating over a gap, and once the
    /// needles merely reached the bark instead of covering it and the trunk
    /// showed through a crown that looked solid. The clear leaf cell on top of
    /// this is `CONIFER_CLOTHE`, which `gen.rs` rasterises directly round the
    /// trunk because only it knows the voxel size.
    #[test]
    fn conifer_crowns_are_one_column_over_their_wood() {
        let (lib, errs) = Library::load(&crate::library::data_root());
        assert!(errs.is_empty(), "{errs:?}");
        // How far out from the axis the needles are solid at height `y`.
        let solid = |t: &crate::world::gen::Tree, y: f32| -> f32 {
            t.blobs
                .iter()
                .map(|b| {
                    let mut r = 0.0f32;
                    while r < 6.0 && b.dist(Vec3::new(r, y, 0.0), t.squash) < 0.68 {
                        r += 0.05;
                    }
                    r
                })
                .fold(0.0f32, f32::max)
        };
        for name in ["fir", "giant_fir", "pine", "sapling_fir", "karst_pine"] {
            let Some(pi) = lib.plant(name) else { continue };
            // A sprite-crowned sapling keeps this crown for past full detail,
            // where it is grown the same, but its tufts stand over it.
            let mut p = lib.plants[pi].clone();
            p.sprite_crown = false;
            let p = &p;
            for s in 0..16u32 {
                let t = grow(&lib, p, Vec3::ZERO, hash32(s.wrapping_mul(2654435761)), Worn::default());
                // Not every plant with a conifer's name has a conifer's form:
                // Jadewater's karst pine is a `branching` tree.
                if t.kind != TreeKind::Pine {
                    break;
                }
                // The top of the solid mass. Above it the crown is the ragged
                // band and the leaf cards, which is the tip and is meant to be
                // thin, so the column is checked up to here and no further.
                let mut solid_top = t.canopy_lo;
                let mut y = t.canopy_lo;
                while y <= t.top {
                    if solid(&t, y) > 0.0 {
                        solid_top = y;
                    }
                    y += 0.25;
                }
                // The thin tip is allowed, but only the tip: on a sapling the
                // ragged band is most of the tree, so the allowance is a flat
                // 0.9 m or a third of the crown, whichever is larger.
                let bare = (t.top - t.canopy_lo) * 0.35;
                assert!(
                    t.top - solid_top <= bare.max(0.9),
                    "{name} seed {s}: needles solid only to {solid_top:.1} m of a crown from {:.1} to {:.1}",
                    t.canopy_lo,
                    t.top
                );
                y = t.canopy_lo;
                while y <= solid_top {
                    let r = solid(&t, y);
                    // Unbroken: no height inside the crown with nothing on the
                    // axis and more needles above it â€” that is the apex left
                    // floating clear of the tree.
                    assert!(
                        r > 0.0,
                        "{name} seed {s}: the crown has a gap at {y:.1} m, under needles reaching {solid_top:.1} m \
                         (canopy_lo {:.1}, trunk_h {:.1}, top {:.1})",
                        t.canopy_lo,
                        t.trunk_h,
                        t.top
                    );
                    // And over the wood: where the trunk runs, the needles are
                    // solid past the bark, so gen.rs's cell of clothing has
                    // something to stand on rather than covering for a crown
                    // that is not there.
                    if y <= t.trunk_h {
                        let bark = (t.trunk_r * (1.0 - 0.3 * (y / t.trunk_h).max(0.0))).max(0.19);
                        assert!(r >= bark, "{name} seed {s}: needles solid to only {r:.2} m at {y:.1} m, inside the bark at {bark:.2} m",);
                    }
                    y += 0.25;
                }
            }
        }
    }

    /// A sprite-crowned sapling (`sprite_crown`) at full detail: every tuft
    /// it asks for is a lone leaf voxel in the chunk, and the sprite pass
    /// grows each one into its crown, a whorl of sprays for a conifer's (and
    /// the leader's cards) or a cluster of cards for a broadleaf's, all
    /// carried as far as stalks (`REACH`). A leaf lying on a log or rock
    /// beside it grows none.
    #[test]
    fn sprite_saplings_grow_a_crown_from_every_tuft() {
        use crate::mesh::sprites::{scatter, REACH};
        use crate::world::gen::{pidx, PAD3, M, MY};
        use crate::world::stamp::{Press, Stamp};
        let _guard = crate::world::matlib::table_lock();
        let (lib, errs) = Library::load(&crate::library::data_root());
        assert!(errs.is_empty(), "{errs:?}");
        crate::world::matlib::install(&lib);
        let vsize = crate::world::gen::VOXEL;
        let o = Vec3::new(-(M as f32), -(MY as f32), -(M as f32)) * vsize;
        let mut tried = 0;
        for p in lib.plants.iter().filter(|p| p.sprite_crown) {
            for s in 0..8u32 {
                let base = Vec3::new(3.0 + 0.37 * s as f32, 0.6, 4.6 - 0.29 * s as f32);
                let t = grow(&lib, p, base, hash32(s.wrapping_mul(2654435761) ^ 77), Worn::default());
                assert!(!t.tufts.is_empty(), "{} seed {s}: no tufts", p.name);
                let mut buf = vec![crate::world::material::AIR; PAD3];
                let v: &mut [Mat; PAD3] = buf.as_mut_slice().try_into().unwrap();
                // A floor of bark up to the sapling's foot, which rounds like
                // wood (a fallen log, rounded rock), and a leaf lying on it.
                let foot = ((base.y - o.y) / vsize) as usize;
                for y in 0..foot {
                    for z in 0..crate::world::gen::PAD {
                        for x in 0..crate::world::gen::PAD {
                            v[pidx(x, y, z)] = crate::world::material::BARK;
                        }
                    }
                }
                v[pidx(M + 31, foot, M + 2)] = t.leaf;
                t.press(&mut Press { v, o, vsize, leaf_seed: 1 });
                for q in &t.tufts {
                    let c = ((*q - o) / vsize).floor();
                    assert_eq!(v[pidx(c.x as usize, c.y as usize, c.z as usize)], t.leaf, "{} seed {s}: tuft at {q} not drawn", p.name);
                }
                let mut out = Vec::new();
                scatter(v, false, None, [0, 0, 0], vsize, false, &|_, _| -1.0e6, &|_, _| 0.5, &|_, _| None, &mut out);
                // Bit 24 is REACH on a card, billboard or spray (kinds 0 to
                // 2) and means something else on other kinds (litter's wet).
                let reach: Vec<_> = out.iter().filter(|q| q[3] & REACH != 0 && (q[1] >> 8 & 255) <= 2).collect();
                // Sprites are placed in sixteenths of a voxel from the chunk's
                // corner, x in the low ten bits and z in the next ten.
                let litter = reach.iter().filter(|q| (q[0] & 1023) as usize / 16 >= 30 && ((q[0] >> 10 & 1023) as usize / 16).abs_diff(2) <= 1).count();
                assert_eq!(litter, 0, "{} seed {s}: a leaf lying on the ground grew a crown", p.name);
                let per = reach.len() as f32 / t.tufts.len() as f32;
                eprintln!("{} seed {s}: {} tufts, {} sprites, {per:.1} each", p.name, t.tufts.len(), reach.len());
                let least = if t.kind == TreeKind::Pine { 8.0 } else { 5.0 };
                assert!(per >= least, "{} seed {s}: {} sprites over {} tufts, under {least} each", p.name, reach.len(), t.tufts.len());
                tried += 1;
            }
        }
        assert!(tried >= 40, "only {tried} saplings");
    }
}

#[cfg(test)]
mod coat_tests {
    use super::*;
    use crate::library::{data_root, Library, MorphPick};

    /// The library with one world's material ids, the way `worldload` builds
    /// it but without installing the table: a coat's material is generated,
    /// so it only has an id where a world reaches the plant it belongs to.
    fn lib(world: &str) -> Library {
        let root = data_root();
        let (mut lib, errors) = Library::load(&root);
        assert!(errors.is_empty(), "{errors:?}");
        let mut r = crate::worldload::reach(&root.join("library"), &crate::worldload::WorldFiles::read(world), &lib);
        lib.reach_coats(&mut r);
        assert!(lib.assign_ids(Some(r)).is_empty(), "every reached material got an id");
        lib
    }

    /// Every coat a plant declares gets a material, named for the plant so
    /// two plants sharing a base material do not share its coats.
    #[test]
    fn a_coat_gets_its_own_material() {
        let barrow = lib("windbarrow");
        let jade = lib("jadewater");
        let lib = barrow;
        // feather_tussock and sawgrass are both drawn in sawgrass_blades.
        assert!(lib.material("feather_tussock_leaf@sage").is_some());
        assert!(lib.material("sawgrass_leaf@sage").is_none());
        // Wisteria's violet comes in three shades, so three materials.
        for k in 0..3 {
            assert!(jade.material(&format!("wisteria_leaf@violet.{k}")).is_some(), "shade {k}");
        }
        assert!(jade.material("wisteria_leaf@violet.3").is_none());
        // The coat material keeps the base's pattern, repainted.
        let m = lib.materials.iter().find(|m| m.name == "feather_tussock_leaf@sage").unwrap();
        let base = lib.materials.iter().find(|m| m.name == "sawgrass_blades").unwrap();
        assert_eq!(m.texture.pattern, base.texture.pattern);
        assert_eq!(m.texture.base, [114.0, 130.0, 84.0], "painted what the coat asked");
        assert_ne!(m.texture.alt, base.texture.alt, "the pattern's second colour came along");
    }

    /// The coat is drawn per patch of ground, not per plant, and
    /// the whole point of the blob field.
    #[test]
    fn coats_lie_in_patches_and_keep_their_shares() {
        let lib = lib("windbarrow");
        let pi = lib.plant("feather_tussock").unwrap();
        let blob_m = lib.plants[pi].morph_blob_m;
        let coat = |x: f32, z: f32| coat_at(&lib, pi, None, x, z, 1234).get("leaf");
        // Neighbours a metre apart are nearly always the same colour; points
        // several patches apart often are not.
        let near = (0..400).filter(|k| {
            let (x, z) = ((*k % 20) as f32 * 37.0, (*k / 20) as f32 * 41.0);
            coat(x, z) == coat(x + 1.0, z + 1.0)
        });
        assert!(near.count() > 380, "a patch holds one colour");
        let far = (0..400).filter(|k| {
            let (x, z) = ((*k % 20) as f32 * 37.0, (*k / 20) as f32 * 41.0);
            coat(x, z) == coat(x + blob_m * 3.0, z)
        });
        let far = far.count();
        assert!((80..320).contains(&far), "patches further off differ: {far}/400");
        // Over a wide field the three coats come out near their weights
        // (5:3:2), which is what makes a rare coat rare.
        let mut seen: std::collections::HashMap<Option<Mat>, usize> = Default::default();
        for k in 0..10_000 {
            let (x, z) = ((k % 100) as f32 * 29.0, (k / 100) as f32 * 31.0);
            *seen.entry(coat(x, z)).or_default() += 1;
        }
        assert_eq!(seen.len(), 3, "all three coats turn up");
        let mut shares: Vec<f32> = seen.values().map(|n| *n as f32 / 10_000.0).collect();
        shares.sort_by(|a, b| b.partial_cmp(a).unwrap());
        for (got, want) in shares.iter().zip([0.5, 0.3, 0.2]) {
            assert!((got - want).abs() < 0.05, "{shares:?}");
        }
    }

    /// A biome's `morph` stands in for the plant's own weights.
    #[test]
    fn a_biome_can_ask_for_one_coat() {
        let lib = lib("windbarrow");
        let pi = lib.plant("feather_tussock").unwrap();
        let pick = MorphPick::One("silver".into());
        let want = lib.material("feather_tussock_leaf@silver");
        assert!(want.is_some());
        for k in 0..200 {
            let (x, z) = ((k % 20) as f32 * 53.0, (k / 20) as f32 * 59.0);
            assert_eq!(coat_at(&lib, pi, Some(&pick), x, z, 7).get("leaf"), want);
        }
    }
}

/// Coral and sponges (docs/UNDERWATER.md), grown from the same limbs and
/// blobs as the trees. Limbs wear the plant's `bark` (the skeleton's colour),
/// blobs its `leaf` (the living colony), and `flower` where it has one tips
/// the branches (the paler growing ends). `height` is how tall the colony
/// stands, `crown` how far it spreads, `trunk_r` how thick its limbs are.
#[allow(clippy::too_many_arguments)]
fn coral(
    form: Form,
    rnd: &mut dyn FnMut() -> f32,
    base: Vec3,
    height: f32,
    trunk_r: f32,
    crown: f32,
    stems: Option<[f32; 2]>,
    flower: Option<Mat>,
    blobs: &mut Vec<Blob>,
    branches: &mut Vec<(Vec3, Vec3, f32)>,
) -> (TreeKind, f32, f32) {
    let r0 = trunk_r.max(0.08);
    let tip = |blobs: &mut Vec<Blob>, at: Vec3, r: f32| {
        let mut b = Blob::ball(at, r);
        if let Some(m) = flower {
            b.mat = m;
        }
        blobs.push(b);
    };
    let count = |rnd: &mut dyn FnMut() -> f32, dflt: f32, min: f32| stems.map_or(dflt, |s| s[0] + (s[1] - s[0]) * rnd()).round().max(min) as usize;
    match form {
        // Staghorn: limbs forking up and out from one foot, each fork
        // shorter, the ends pale and blunt. A thicket of them is a field of
        // antlers.
        Form::CoralBranch => {
            fn fork(branches: &mut Vec<(Vec3, Vec3, f32)>, tips: &mut Vec<(Vec3, f32)>, at: Vec3, d: Vec3, len: f32, r: f32, depth: u32, rnd: &mut dyn FnMut() -> f32) {
                let end = at + (d + Vec3::Y * 0.15).normalize() * len * (0.8 + 0.35 * rnd());
                branches.push((at, end, r));
                if depth == 0 {
                    tips.push((end, r));
                    return;
                }
                let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
                let axis = glam::Quat::from_axis_angle(d.normalize_or(Vec3::Y), rnd() * TAU) * side;
                let spread = 0.45 + 0.3 * rnd();
                for s in [-1.0f32, 1.0] {
                    let nd = glam::Quat::from_axis_angle(axis, spread * s) * d;
                    fork(branches, tips, end, nd, len * 0.72, (r * 0.85).max(0.08), depth - 1, rnd);
                }
            }
            let n = count(rnd, 5.0, 2.0);
            let a0 = rnd() * TAU;
            let mut tips = Vec::new();
            for k in 0..n {
                let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.8;
                let tilt = 0.3 + 0.55 * rnd();
                let d = Vec3::Y * tilt.cos() + Vec3::new(az.cos(), 0.0, az.sin()) * tilt.sin() * (crown / height.max(0.3)).min(1.6);
                fork(branches, &mut tips, base + Vec3::Y * 0.05, d.normalize(), height * 0.5, r0, 2, rnd);
            }
            for (t, r) in tips {
                tip(blobs, t, r * 1.35);
            }
            (TreeKind::Broad, 0.1, 0.0)
        }
        // Elkhorn: a few thick limbs that flatten into broad palms facing up
        // and out, like antlers lying in the surge.
        Form::CoralAntler => {
            let n = count(rnd, 4.0, 2.0);
            let a0 = rnd() * TAU;
            for k in 0..n {
                let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.6;
                let out = Vec3::new(az.cos(), 0.0, az.sin());
                let mid = base + Vec3::Y * height * (0.35 + 0.15 * rnd()) + out * crown * 0.3;
                let end = mid + Vec3::Y * height * (0.3 + 0.2 * rnd()) + out * crown * (0.35 + 0.2 * rnd());
                branches.push((base + Vec3::Y * 0.1, mid, r0 * 1.2));
                branches.push((mid, end, r0));
                // The palm: a thick rounded sleeve along the limb's outer
                // half and a lobe at its end. (A flat plate at a voxel or two
                // thick drew as a board.)
                let w = crown * (0.2 + 0.06 * rnd());
                blobs.push(Blob::sleeve(mid.lerp(end, 0.3), w, end - mid.lerp(end, 0.3)));
                blobs.push(Blob::dome(end, w * 1.25, 0.6));
                // A shorter tine off the side of each limb.
                if rnd() < 0.7 {
                    let side = glam::Quat::from_rotation_y((rnd() - 0.5) * 1.6) * out;
                    let s = mid + side * crown * 0.35 + Vec3::Y * height * 0.2;
                    branches.push((mid, s, r0 * 0.8));
                    blobs.push(Blob::sleeve(mid.lerp(s, 0.4), w * 0.8, s - mid.lerp(s, 0.4)));
                }
            }
            (TreeKind::Broad, 0.1, 0.0)
        }
        // Table coral: a short stalk and a wide flat plate; now and then a
        // second, smaller tier.
        Form::CoralTable => {
            let stalk = height * (0.55 + 0.25 * rnd());
            let lean = Vec3::new(rnd() - 0.5, 0.0, rnd() - 0.5) * 0.4;
            let top = base + (Vec3::Y + lean).normalize() * stalk;
            branches.push((base, top, r0 * 1.4));
            let axis = (Vec3::Y + Vec3::new(rnd() - 0.5, 0.0, rnd() - 0.5) * 0.25).normalize();
            blobs.push(Blob::plate(top + Vec3::Y * 0.05, crown, axis, 0.09));
            if rnd() < 0.35 {
                let a = rnd() * TAU;
                let off = Vec3::new(a.cos(), 0.0, a.sin()) * crown * 0.7;
                let t2 = base + off * 0.6 + Vec3::Y * stalk * 0.55;
                branches.push((base, t2, r0));
                blobs.push(Blob::plate(t2, crown * 0.55, axis, 0.1));
            }
            (TreeKind::Broad, 0.1, 0.0)
        }
        // Brain and boulder coral: a dome sitting on the bed, now and then
        // with smaller domes grown against it.
        Form::CoralMound => {
            let rise = (0.65 + 0.35 * rnd()) * (height / crown.max(0.2)).clamp(0.5, 1.6);
            let c = base + Vec3::Y * crown * 0.08;
            blobs.push(Blob::dome(c, crown, rise));
            let extra = (rnd() * 3.2) as usize;
            for _ in 0..extra {
                let a = rnd() * TAU;
                let r = crown * (0.45 + 0.25 * rnd());
                let at = c + Vec3::new(a.cos(), 0.0, a.sin()) * (crown + r) * 0.65;
                blobs.push(Blob::dome(at, r, rise));
            }
            (TreeKind::Broad, 0.0, 0.0)
        }
        // Plate and lettuce coral: overlapping tilted plates in a whorl,
        // climbing a little toward the middle.
        Form::CoralPlate => {
            let n = count(rnd, 6.0, 3.0);
            let a0 = rnd() * TAU;
            for k in 0..n {
                let az = a0 + k as f32 * TAU / n as f32 + (rnd() - 0.5) * 0.7;
                let out = Vec3::new(az.cos(), 0.0, az.sin());
                let tilt = 0.35 + 0.45 * rnd();
                let axis = (Vec3::Y * tilt.cos() - out * tilt.sin()).normalize();
                let c = base + out * crown * (0.35 + 0.25 * rnd()) + Vec3::Y * height * (0.45 + 0.55 * (1.0 - k as f32 / n as f32) * rnd());
                blobs.push(Blob::plate(c, crown * (0.45 + 0.2 * rnd()), axis, 0.22));
            }
            (TreeKind::Broad, 0.0, 0.0)
        }
        // Finger coral: a low cushion bristling with short blunt fingers.
        Form::CoralFinger => {
            blobs.push(Blob::dome(base - Vec3::Y * 0.05, crown * 0.7, 0.35));
            let n = count(rnd, 9.0, 3.0);
            for _ in 0..n {
                let a = rnd() * TAU;
                let d = crown * 0.65 * rnd().sqrt();
                let foot = base + Vec3::new(a.cos() * d, crown * 0.15, a.sin() * d);
                let lean = Vec3::new(a.cos(), 0.0, a.sin()) * (d / crown.max(0.1)) * 0.35;
                let top = foot + (Vec3::Y + lean).normalize() * height * (0.55 + 0.45 * rnd());
                branches.push((foot, top, r0));
                tip(blobs, top, r0 * 1.2);
            }
            (TreeKind::Broad, 0.0, 0.0)
        }
        // A sea fan: a lattice of fine branches spread flat in one upright
        // plane across the surge. Fans on one reef face the same way, give
        // or take, since they all grow across the same swell.
        Form::SeaFan => {
            let face = 0.6 + (rnd() - 0.5) * 0.9;
            let across = Vec3::new(face.cos(), 0.0, face.sin());
            let normal = across.cross(Vec3::Y);
            #[allow(clippy::too_many_arguments)]
            fn fan(branches: &mut Vec<(Vec3, Vec3, f32)>, at: Vec3, d: Vec3, normal: Vec3, len: f32, r: f32, depth: u32, rnd: &mut dyn FnMut() -> f32) {
                let end = at + d * len * (0.8 + 0.3 * rnd());
                branches.push((at, end, r));
                if depth == 0 {
                    return;
                }
                let n = if depth > 2 { 2 } else { 2 + (rnd() < 0.4) as usize };
                for k in 0..n {
                    let s = if n == 2 { k as f32 * 2.0 - 1.0 } else { k as f32 - 1.0 };
                    let nd = glam::Quat::from_axis_angle(normal, s * (0.42 + 0.2 * rnd())) * d;
                    // Keep growing upward, not round and down.
                    let nd = if nd.y < 0.15 { (nd + Vec3::Y * 0.4).normalize() } else { nd };
                    fan(branches, end, nd, normal, len * 0.72, (r * 0.85).max(0.06), depth - 1, rnd);
                }
            }
            let stalk = base + Vec3::Y * height * 0.12;
            branches.push((base, stalk, r0 * 1.3));
            for s in [-1.0f32, 0.0, 1.0] {
                let d = (Vec3::Y + across * s * 0.9).normalize();
                fan(branches, stalk, d, normal, height * 0.38, r0, 3, rnd);
            }
            (TreeKind::Broad, 0.0, 0.0)
        }
        // Sponges: a cluster of upright tubes, fat and blunt; a single one
        // is a barrel. (Only a coral form is ever handed in, so the arm
        // that catches the rest is the sponge's.)
        _ => {
            let n = count(rnd, 4.0, 1.0);
            for k in 0..n {
                let a = rnd() * TAU;
                let d = if k == 0 { 0.0 } else { crown * (0.3 + 0.5 * rnd()) };
                let foot = base + Vec3::new(a.cos() * d, 0.0, a.sin() * d);
                let lean = Vec3::new(a.cos(), 0.0, a.sin()) * 0.25 * (d / crown.max(0.1));
                let top = foot + (Vec3::Y + lean).normalize() * height * (0.5 + 0.5 * rnd());
                let r = r0 * (0.8 + 0.4 * rnd());
                branches.push((foot, top, r));
                blobs.push(Blob::ball(top - Vec3::Y * r * 0.3, r * 1.15));
            }
            (TreeKind::Broad, 0.0, 0.0)
        }
    }
}
