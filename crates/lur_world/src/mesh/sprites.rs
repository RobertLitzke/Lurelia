//! Flat sprites beside blocks: grass tufts and wildflowers standing on grass,
//! and leaf clusters around the outside of canopies. They make the world look
//! alive without changing it: nothing here is stored in the voxels, physics never
//! sees a sprite, and digging or building simply remeshes them along with the
//! chunk. Which block grows what is the table in `rule`.
//!
//! A sprite is one packed record of four u32, kept in the chunk's quad
//! allocation after the six face groups (see `Mesh::sprites`):
//!   word0: x:10 z:10 y:11, sixteenths of a voxel in the chunk (y biased by +2)
//!   word1: tint material:8 kind:8 slot:16 (slot filled in at upload; the
//!          tint is an index into the chunk's palette, mesh.rs `Palette`)
//!   word2: angle:8 width:8 height:8 seed:8 (sizes in eighths of a voxel)
//!   word3: texture layer:8 face direction:3 (7 = up) plane:1 droop:6
//! Kind CARD stands upright on its point and turns by `angle`; a tuft is two
//! cards at right angles. Kind BILLBOARD is centred on its point, always faces
//! the camera and is rolled by `angle`. Kind SPRAY is a conifer branch: it grows
//! from its point out along the compass heading `angle`, drooping by `droop`
//! (1.5 degree steps); `plane` 0 lies flat, 1 stands upright, and a branch is
//! one of each, so it never vanishes edge-on. Tint material 0 draws the texture's own
//! colours; any other takes its colour from that material's texture, so grass
//! matches the ground it grows from. The shader adds wind (foliage.wgsl).

use crate::world::material::Mat;
use super::{ground_height_h, Quad};
use crate::world::gen::{pidx, M, MY, PAD, PAD3, PADY};
use crate::world::material::*;
use crate::world::noise::{hash3, perlin2, smoothstep, unit};

pub const CARD: u32 = 0;
pub const BILLBOARD: u32 = 1;
pub const SPRAY: u32 = 2;
/// A fern frond: like SPRAY but lying flat and arching, rising from its root
/// at `droop` (1.5 degree steps) and curving over toward the tip.
pub const ARCH: u32 = 3;
/// A floating leaf: a square lying flat on the water over the bed it roots
/// in, whatever the depth, turned by `angle` and lifting on the swell. Its
/// root is kept at the water's own surface rather than at the bed, because
/// a sprite cannot read the fields: `scatter`'s `water` looks the level up
/// once per patch, so a lake or a river carries pads as the sea does.
pub const FLOAT: u32 = 4;
/// Kelp: a strand from a holdfast on the bed, loose in the water, which the
/// shader shapes to the sea as it stands now (foliage.wgsl `kelp_at`): it
/// stands up through deep water, and what is longer than the water is deep
/// lies along the surface, so it rides the tide. Every sprite of a strand
/// carries the holdfast as its root, the strand's heading as `angle` and its
/// length in eighths of a metre as `height`; word3 is texture layer:8
/// part:2 index:8 blade length:6 (quarter metres). Part STIPE is segment
/// `index` of the stipe, BLADE a blade at `index`/255 along it turned by
/// `seed`, BULB the float at its end.
pub const STRAND: u32 = 5;
/// Litter (`scatter` in a ground's file, `LITTER`): small things lying on the
/// ground or growing low on it. Word3 is texture layer:8 stand:1 sway:1
/// slope x:7 slope z:7 wet:1. A flat one lies on the ground's slope (the
/// rise per voxel along x and z, in sixteenths, biased by 64), turned by
/// `angle` and lifted a hair off it; a standing one is a card turned by
/// `angle`, half of a crossed pair, that bends in the wind if `sway`. A
/// `wet` one is not hidden under the sea at high water.
pub const LITTER: u32 = 6;
pub const STIPE: u32 = 0;
pub const BLADE: u32 = 1;
pub const BULB: u32 = 2;

/// Stipe segments in a strand `len` metres long (as stored: eighths). The
/// shader works the same number out from the stored length (`kelp_segs`).
pub fn kelp_segs(len: f32) -> u32 {
    ((len / 0.8).ceil() as u32).clamp(2, 40)
}

/// Sprite texture layers, in the order foliage textures are built.
pub mod layer {
    pub const TUFT_SHORT: u32 = 0;
    pub const TUFT_TALL: u32 = 1;
    pub const TUFT_SEED: u32 = 2;
    pub const FLOWERS_WHITE: u32 = 3;
    pub const FLOWERS_BLUE: u32 = 4;
    pub const LEAVES_A: u32 = 5;
    pub const LEAVES_B: u32 = 6;
    pub const NEEDLES: u32 = 7;
    /// Big plants, drawn at the full texture size (render/sprite_plants.rs).
    pub const FROND: u32 = 8;
    pub const FIREWEED: u32 = 9;
    pub const HEATHER: u32 = 10;
    pub const GLASSBLOOM: u32 = 11;
    /// Sagebrush leaf clusters (a billboard, like LEAVES_A).
    pub const SAGE: u32 = 12;
    /// Long grass, 1.1 to 1.6 m: a grass layer, but drawn at the full texture
    /// size like the big plants.
    pub const TUFT_LONG: u32 = 13;
    /// Rabbitbrush: a dome of upright grey-green stems with yellow heads.
    pub const RABBITBRUSH: u32 = 14;
    /// A 2 m patch of grass on one wide card, standing in for the tufts
    /// further off than they are drawn (FADE_FAR).
    pub const TUFT_PATCH: u32 = 15;
    /// Yellow composites and scarlet paintbrush: the prairie's extra colours
    /// (small layers like FLOWERS_WHITE, though numbered after the big plants).
    pub const FLOWERS_YELLOW: u32 = 16;
    pub const FLOWERS_RED: u32 = 17;
    /// Forest understorey shrubs (herbs): small-leaved huckleberry and
    /// broad-leaved thimbleberry, each a clump of leafy stems.
    pub const HUCKLEBERRY: u32 = 18;
    pub const THIMBLEBERRY: u32 = 19;
    /// Flower stalks over desert rosettes, stiff in the wind (STILL): an
    /// agave's tall candelabra of yellow flower clusters, the same gone dry,
    /// and a yucca's spike of creamy bells.
    pub const AGAVE_STALK: u32 = 20;
    pub const AGAVE_STALK_DRY: u32 = 21;
    pub const YUCCA_STALK: u32 = 22;
    /// Pink rose blooms among leaves, a billboard on rose bushes (untinted).
    pub const ROSES: u32 = 23;
    /// Marsh plants in their own colours (Lowmouth): a clump of cattail
    /// leaves, a cattail's stem and brown head (a stalk, like an agave's),
    /// a sawgrass tussock, and a saw palmetto's fans.
    pub const CATTAIL: u32 = 24;
    pub const CATTAIL_HEAD: u32 = 25;
    pub const SAWGRASS: u32 = 26;
    pub const PALMETTO: u32 = 27;
    /// Sugar cane: a tall clump of jointed stalks and ribbon leaves.
    pub const CANE: u32 = 28;
    /// Small pale yellow blooms among a vine's leaves (untinted).
    pub const VINE_FLOWERS: u32 = 29;
    /// Wisteria: hanging racemes, full at the shoulder and paling toward the
    /// tip. Painted pale and tinted by the strand it hangs from, so the vine's
    /// coat (violet, lilac, white) colours its flowers too.
    pub const WISTERIA: u32 = 30;
    /// Glow-worm threads: fine strands hung with drops of blue light, under
    /// a glowing cave roof (untinted, self-lit in foliage.wgsl).
    pub const GLOW_THREADS: u32 = 31;
    /// A water lily's leaf, seen from above: a round pad with a notch cut to
    /// its middle, drawn flat on the water (kind FLOAT).
    pub const LILY_PAD: u32 = 32;
    /// The lily's own bloom, a small flat star of petals in its own colours.
    pub const LILY_FLOWER: u32 = 33;
    /// Lupine: a clump of dense violet flower spikes over fans of leaves
    /// (Ribshore's dunes), in its own colours like fireweed.
    pub const LUPINE: u32 = 34;
    /// Other leaf shapes, each a filler (A) and a rim (B) card drawn like
    /// LEAVES_A and LEAVES_B (sprite_tex.rs `cluster` and `rim`): broad ovate
    /// leaves, rounded five-lobed bramble leaves, long narrow willow leaves and
    /// heart-shaped ivy leaves.
    pub const LEAVES_BROAD_A: u32 = 35;
    pub const LEAVES_BROAD_B: u32 = 36;
    pub const LEAVES_LOBED_A: u32 = 37;
    pub const LEAVES_LOBED_B: u32 = 38;
    pub const LEAVES_NARROW_A: u32 = 39;
    pub const LEAVES_NARROW_B: u32 = 40;
    pub const LEAVES_HEART_A: u32 = 41;
    pub const LEAVES_HEART_B: u32 = 42;
    /// Maple leaves: three long toothed lobes and two short ones.
    pub const LEAVES_MAPLE_A: u32 = 43;
    pub const LEAVES_MAPLE_B: u32 = 44;
    /// Kelp (kind STRAND): a length of stipe, a blade, and a bull kelp's
    /// float, painted grey and tinted by the plant's own materials.
    pub const KELP_STIPE: u32 = 45;
    pub const KELP_BLADE: u32 = 46;
    pub const KELP_FLOAT: u32 = 47;
    /// Poppies: cups of orange petals on thin stems over grass, the fourth
    /// colour a ground's `bloom` can name.
    pub const FLOWERS_ORANGE: u32 = 48;
    /// Water hyacinth (Herb::Rosettes): a rosette of glossy round leaves on
    /// swollen stalks seen from the side (a card standing out of the water)
    /// and from above (lying on it), tinted by the plant's material, and
    /// its lilac flower spike in its own colours.
    pub const HYACINTH: u32 = 49;
    pub const HYACINTH_MAT: u32 = 50;
    pub const HYACINTH_SPIKE: u32 = 51;
    /// Litter and low ground plants (kind LITTER, render/sprite_litter.rs),
    /// in their own colours: fallen broad leaves, conifer needles with a
    /// cone, pebbles, cobbles, twigs, moss cushions, lichen rosettes, a
    /// cluster of mushrooms, clover, rushes, a dry straw tuft, a thistle,
    /// shells, a strand line of wrack, small succulent rosettes, horsetail,
    /// and moss with glowing specks (self-lit, like GLOW_THREADS).
    pub const LEAF_LITTER: u32 = 52;
    pub const NEEDLE_LITTER: u32 = 53;
    pub const PEBBLES: u32 = 54;
    pub const COBBLES: u32 = 55;
    pub const TWIGS: u32 = 56;
    pub const MOSS: u32 = 57;
    pub const LICHEN: u32 = 58;
    pub const MUSHROOMS: u32 = 59;
    pub const CLOVER: u32 = 60;
    pub const RUSHES: u32 = 61;
    pub const STRAW: u32 = 62;
    pub const THISTLE: u32 = 63;
    pub const SHELLS: u32 = 64;
    pub const WRACK: u32 = 65;
    pub const SUCCULENTS: u32 = 66;
    pub const HORSETAIL: u32 = 67;
    pub const GLOW_MOSS: u32 = 68;
    /// Broken sky-glass on the ground (Glassfall's strewn field).
    pub const GLASS_SHARDS: u32 = 69;
    /// Fallen bamboo leaves: long, narrow and straw-gold, criss-crossed.
    pub const BAMBOO_LITTER: u32 = 70;
    /// A jungle floor's fallen leaves: wider than a cell, so they carpet it.
    pub const JUNGLE_LITTER: u32 = 71;
    /// Glow-worm strands under a glowworm ceiling: GLOW_THREADS drawn for a
    /// card twice as tall as it is wide (Rule::Canopy `tall`), so the drops
    /// come out round on the longer strands.
    pub const GLOW_STRANDS: u32 = 72;
    /// The far cover of ground where grass is not what grows (a biome's
    /// `far_cover`): low cushions of heath run together, and rounded bushes
    /// standing apart. Drawn like TUFT_PATCH, one card for a whole cell.
    pub const HEATH_PATCH: u32 = 73;
    pub const SCRUB_PATCH: u32 = 74;
    pub const COUNT: u32 = 75;

    /// Layers numbered after FROND that are still drawn small (sprite_tex.rs).
    pub fn small(l: u32) -> bool {
        l < FROND || (l >= LEAVES_BROAD_A && l < HEATH_PATCH && !(LEAF_LITTER..=JUNGLE_LITTER).contains(&l)) || l == FLOWERS_YELLOW || l == FLOWERS_RED || l == ROSES || l == VINE_FLOWERS || l == WISTERIA || l == GLOW_THREADS || l == LILY_FLOWER
    }

    /// Blooms drawn in their own colour on a canopy, not the block's.
    pub fn untinted(l: u32) -> bool {
        l == ROSES || l == VINE_FLOWERS || l == GLOW_THREADS || l == GLOW_STRANDS || l == LILY_FLOWER
    }

    /// Billboards that are drawn with a top and a bottom: a wisteria raceme
    /// hangs and a glowworm thread drops from the roof, so these keep the
    /// camera's own up instead of taking a random roll.
    pub fn upright(l: u32) -> bool {
        l == WISTERIA || l == GLOW_THREADS || l == GLOW_STRANDS
    }
}

/// How a card shrinks away with distance (word3 bits 18-19, foliage.wgsl):
/// grass, near-only fill grass, out as far as leaves, or far-only grass
/// patches that grow in as the tufts shrink away.
pub const FADE_GRASS: u32 = 0;
pub const FADE_NEAR: u32 = 1 << 18;
pub const FADE_LEAF: u32 = 2 << 18;
pub const FADE_FAR: u32 = 3 << 18;
/// Word3 bit 20: a card the wind doesn't bend (foliage.wgsl), for woody stalks.
pub const STILL: u32 = 1 << 20;
/// Word3 bit 21: a card that grows under the sea as well as over it, so
/// foliage.wgsl doesn't hide it at the waterline (eelgrass).
pub const WET: u32 = 1 << 21;

/// Word3 bit 24 on a billboard, spray or card: it lasts out to the edge of
/// full detail (render/foliage.rs REACH_FADE) rather than shrinking away with
/// the leaves, and goes in the stalks' run. A sapling's crown (`tuft_wood`)
/// has no leaf blocks behind it to carry it once its cards are gone, so it
/// holds until the stand-in crown takes over. Bit 24 means something else
/// on other kinds (litter's wet).
pub const REACH: u32 = 1 << 24;

/// Wood: what a sapling's tufts look for round them (a stem or a twig).
fn wood(m: Mat) -> bool {
    m != AIR && rounds(m) && !super::leaf_blocks::block_leaf(m)
}

/// A sapling's tuft (world/flora.rs `sprite_crown`): leaf voxel `(x, y, z)`
/// standing in the open, with wood within `reach` voxels across, at its
/// level or one above or below (a stem drawn as a leaning line of voxels
/// skips some levels). The nearest such wood and how far it is across, in
/// voxels. None for any other leaf voxel, which keeps its leaf cards.
///
/// In the open means no other leaf voxel touching it, not even at a corner,
/// at most four solid voxels touching it and at most twenty within two: a
/// twig's end or a stem's tip, and not a leaf lying on the ground (soil
/// rounds, so it passes for wood) or on a big tree's limb. Without the
/// counts every leaf of autumn litter took a crown, which nearly doubled a
/// maple wood's sprites.
fn tuft_wood(at: &impl Fn(isize, isize, isize) -> Mat, x: isize, y: isize, z: isize, reach: isize) -> Option<([isize; 3], f32)> {
    // The voxels touching it first, which turns most leaves away at once.
    let mut solid = 0;
    for k in 0..27isize {
        let m = at(x + k % 3 - 1, y + k / 3 % 3 - 1, z + k / 9 - 1);
        if k != 13 && m != AIR {
            solid += 1;
            if solid > 4 || super::leaf_blocks::block_leaf(m) {
                return None;
            }
        }
    }
    for k in 0..125isize {
        let (dx, dy, dz) = (k % 5 - 2, k / 5 % 5 - 2, k / 25 - 2);
        let m = at(x + dx, y + dy, z + dz);
        if dx.abs().max(dy.abs()).max(dz.abs()) == 2 && m != AIR {
            solid += 1;
            if solid > 20 {
                return None;
            }
        }
    }
    // Straight under or over it: the top of the stem a leader stands on.
    for dy in [-1isize, 1] {
        if wood(at(x, y + dy, z)) {
            return Some(([x, y + dy, z], 0.0));
        }
    }
    for r in 1..=reach {
        let mut best: Option<([isize; 3], isize)> = None;
        for dy in [0isize, -1, 1] {
            for dz in -r..=r {
                for dx in -r..=r {
                    let d2 = dx * dx + dz * dz;
                    if dx.abs().max(dz.abs()) == r && wood(at(x + dx, y + dy, z + dz)) && best.is_none_or(|b| d2 < b.1) {
                        best = Some(([x + dx, y + dy, z + dz], d2));
                    }
                }
            }
        }
        if let Some((w, d2)) = best {
            return Some((w, (d2 as f32).sqrt()));
        }
    }
    None
}

/// One kind of litter a ground's `scatter` can name (kind LITTER).
#[derive(Clone, Copy, Debug)]
pub struct Litter {
    pub name: &'static str,
    pub layer: u32,
    /// Lies on the ground, following its slope; otherwise it stands, a
    /// crossed pair of cards.
    pub flat: bool,
    /// Standing: bends in the wind.
    pub sway: bool,
    /// Across (flat) or tall (standing), metres.
    pub size: (f32, f32),
    /// Standing: width over height (render/sprite_litter.rs draws each to it).
    pub aspect: f32,
    /// Pieces at one spot, and how far they spread, metres.
    pub count: (u32, u32),
    pub spread: f32,
    /// May lie under water: stones, shells, wrack, plants of the water's
    /// edge. The rest only grow above the water beside them.
    pub wet: bool,
    /// Only with nothing over it in the chunk: lichen on open rock, never on
    /// a stone floor indoors.
    pub open: bool,
}

const fn flat(name: &'static str, layer: u32, size: (f32, f32), count: (u32, u32), spread: f32, wet: bool, open: bool) -> Litter {
    Litter { name, layer, flat: true, sway: false, size, aspect: 1.0, count, spread, wet, open }
}

const fn stand(name: &'static str, layer: u32, sway: bool, size: (f32, f32), aspect: f32, count: (u32, u32), spread: f32, wet: bool) -> Litter {
    Litter { name, layer, flat: false, sway, size, aspect, count, spread, wet, open: false }
}

/// The litter a ground's `scatter` may name, in no world's colours: each is
/// drawn in its own (render/sprite_litter.rs), so one set suits every world.
pub const LITTER_KINDS: [Litter; 20] = [
    flat("leaf_litter", layer::LEAF_LITTER, (0.6, 1.0), (1, 2), 0.8, false, false),
    flat("needle_litter", layer::NEEDLE_LITTER, (0.6, 0.95), (1, 2), 0.8, false, false),
    flat("pebbles", layer::PEBBLES, (0.35, 0.6), (1, 2), 0.6, true, false),
    flat("cobbles", layer::COBBLES, (0.5, 0.85), (1, 1), 0.0, true, false),
    flat("twigs", layer::TWIGS, (0.5, 0.9), (1, 1), 0.0, false, false),
    flat("moss", layer::MOSS, (0.4, 0.75), (1, 3), 0.7, false, false),
    flat("lichen", layer::LICHEN, (0.3, 0.55), (1, 2), 0.5, false, true),
    stand("mushrooms", layer::MUSHROOMS, false, (0.1, 0.18), 1.4, (1, 2), 0.4, false),
    flat("clover", layer::CLOVER, (0.35, 0.55), (1, 3), 0.6, false, false),
    stand("rushes", layer::RUSHES, true, (0.5, 0.85), 0.75, (2, 4), 0.8, true),
    stand("straw", layer::STRAW, true, (0.25, 0.45), 1.3, (1, 2), 0.5, false),
    stand("thistle", layer::THISTLE, true, (0.45, 0.75), 0.7, (1, 2), 0.4, false),
    flat("shells", layer::SHELLS, (0.45, 0.7), (1, 2), 0.6, true, false),
    flat("wrack", layer::WRACK, (0.6, 1.0), (1, 2), 0.9, true, false),
    stand("succulents", layer::SUCCULENTS, false, (0.1, 0.18), 1.6, (1, 3), 0.35, false),
    stand("horsetail", layer::HORSETAIL, true, (0.35, 0.6), 0.6, (2, 3), 0.5, true),
    flat("glow_moss", layer::GLOW_MOSS, (0.4, 0.75), (1, 3), 0.7, false, false),
    flat("glass_shards", layer::GLASS_SHARDS, (0.35, 0.6), (1, 2), 0.6, true, false),
    flat("bamboo_litter", layer::BAMBOO_LITTER, (1.2, 1.6), (1, 2), 0.9, false, false),
    flat("jungle_litter", layer::JUNGLE_LITTER, (1.2, 1.6), (1, 2), 0.9, false, false),
];

/// The index in `LITTER_KINDS` of the litter called `name`, if there is one.
pub fn litter_index(name: &str) -> Option<u8> {
    LITTER_KINDS.iter().position(|l| l.name == name).map(|i| i as u8)
}

/// What lies on ground `m`: its file's `scatter`, or for the built-in sand,
/// which has no file, shells and wrack along the strand line.
fn strewn_on(m: Mat) -> &'static [crate::world::matlib::Scatter] {
    use crate::world::matlib::Scatter;
    const BEACH: [Scatter; 2] = [
        Scatter { litter: 12, share: 0.05, shore: Some(2.0) },
        Scatter { litter: 13, share: 0.05, shore: Some(1.2) },
    ];
    if m == SAND {
        return &BEACH;
    }
    crate::world::matlib::scatter(m)
}

/// Side of a litter cell, voxels (1 m): each holds at most one spot of
/// each kind of litter, in a column picked by hash.
const LITTER_CELL: i32 = 4;

#[derive(Clone, Copy, Debug)]
enum Rule {
    /// Tufts on the top face. In a meadow, a noise field decides how much grows
    /// tall (density runs from `sparse` to `dense` with it); elsewhere `tall` is fixed.
    /// `short` scales the height of the shortest grass (the material's `grass`
    /// block; 1.0 is what every grass had before).
    /// `prairie` grass grows four flower colours in patches, and now and then a
    /// field of one (`flower`).
    Ground {
        tint: Mat,
        sparse: f32,
        dense: f32,
        meadow: bool,
        tall: f32,
        prairie: bool,
        wild: bool,
        /// Height of the shortest grass, 1.0 being what every grass had
        /// before the material's `grass` block could raise it.
        short: f32,
        /// One flower standing through the grass: (layer, share), from the
        /// material's `bloom`. In place of the meadow's own wildflowers.
        bloom: Option<(u32, f32)>,
    },
    /// Clusters on open faces of a canopy.
    /// `tint` is the material whose colour the leaf cards take; 0 is the
    /// block's own. An autumn vine is a brown stem with red leaves on it.
    /// `mix`: a leaf material shared by many species (plain LEAVES grows on
    /// oaks, maples, alders and hazels alike) takes one of `MIXED` per grove
    /// instead of `layers`, so neighbouring woods differ in leaf shape.
    /// `stretch`: a card this many times as tall as it is wide (1 is square);
    /// a hanging layer keeps its top where a square card's would be.
    Canopy {
        layers: &'static [u32],
        chance: f32,
        size: (f32, f32),
        tint: Mat,
        mix: bool,
        stretch: f32,
    },
    /// Branch sprays out of the open sides of a conifer, `size` long.
    Branches { chance: f32, size: (f32, f32) },
    /// A whole small plant drawn as sprites from the one voxel that marks it
    /// (flora.rs form "herb"): a ring of arching fronds, or clumps of stems.
    Herb(Herb),
}

/// Leaf-card pairs, one per leaf shape (render/sprite_tex.rs).
const POINTED: &[u32] = &[layer::LEAVES_A, layer::LEAVES_B];
const BROAD: &[u32] = &[layer::LEAVES_BROAD_A, layer::LEAVES_BROAD_B];
const LOBED: &[u32] = &[layer::LEAVES_LOBED_A, layer::LEAVES_LOBED_B];
const NARROW: &[u32] = &[layer::LEAVES_NARROW_A, layer::LEAVES_NARROW_B];
const HEART: &[u32] = &[layer::LEAVES_HEART_A, layer::LEAVES_HEART_B];
const MAPLE: &[u32] = &[layer::LEAVES_MAPLE_A, layer::LEAVES_MAPLE_B];
/// The shapes a `mix` canopy picks from, one per grove. Narrow leaves are
/// left out: they read as willow, which plain LEAVES never is.
const MIXED: [&[u32]; 4] = [POINTED, BROAD, LOBED, HEART];
/// Side of a grove (voxels, 16 m): the trees in one share a leaf shape.
const GROVE: i32 = 64;

/// The leaf shape a `mix` canopy takes at voxel column (`wx`, `wz`): one per
/// GROVE cell, the cell edges warped by noise so the border between two
/// shapes wanders through a wood instead of running straight.
fn grove(wx: i32, wz: i32) -> &'static [u32] {
    let (fx, fz) = (wx as f32, wz as f32);
    let k = 1.0 / GROVE as f32;
    let gx = (fx + perlin2(fx * k * 0.5, fz * k * 0.5, 611) * GROVE as f32 * 0.6).div_euclid(GROVE as f32) as i32;
    let gz = (fz + perlin2(fx * k * 0.5, fz * k * 0.5, 612) * GROVE as f32 * 0.6).div_euclid(GROVE as f32) as i32;
    MIXED[hash3(gx, 0, gz, 77) as usize % MIXED.len()]
}

/// The leaf shapes a `"leaves"` rule may name (render/sprite_tex.rs draws
/// each); a leaves rule with none takes one of `MIXED` per grove.
pub const LEAF_SHAPES: [(&str, &[u32]); 6] = [("pointed", POINTED), ("broad", BROAD), ("lobed", LOBED), ("narrow", NARROW), ("heart", HEART), ("maple", MAPLE)];

/// The rules a material's `sprites` entry may name (`library_rule`).
pub const SPRITE_RULES: [&str; 45] = [
    "floating rosette",
    "floating giant",
    "agave stalk",
    "yucca stalk",
    "cattail leaves",
    "cattail head",
    "sawgrass",
    "cane",
    "palmetto",
    "fern",
    "lupine",
    "poppy",
    "fireweed",
    "heather",
    "glassbloom",
    "huckleberry",
    "thimbleberry",
    "rabbitbrush",
    "rabbitbrush flowers",
    "ocotillo flower",
    "ocotillo cane",
    "tamarisk",
    "pine duff",
    "juniper",
    "palm frond",
    "rose bush",
    "sage",
    "wildflower",
    "steppe grass",
    "shore grass",
    "prairie",
    "grass",
    "forest floor",
    "needles",
    "glow threads",
    "glowworm threads",
    "karst moss",
    "wisteria",
    "vine leaves",
    "autumn vine",
    "vine",
    "flower",
    "leaves",
    "sparse leaves",
    "none",
];

/// The rule a material's name would once have chosen: what grew on library
/// materials before each said so in its `sprites` entry. `--validate` uses it
/// to point at a material whose name says LEAVES or GRASS but which declares
/// nothing, since that is usually a forgotten entry rather than a choice.
/// `name` is the table's form, upper case with spaces (matlib::name).
pub fn guess(name: &str) -> Option<(&'static str, Option<&'static str>)> {
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    let exact: [(&str, &'static str); 21] = [
        ("AGAVE STALK", "agave stalk"),
        ("YUCCA STALK", "yucca stalk"),
        ("CATTAIL LEAVES", "cattail leaves"),
        ("CATTAIL HEAD", "cattail head"),
        ("SAWGRASS BLADES", "sawgrass"),
        ("CANE LEAVES", "cane"),
        ("PALMETTO FRONDS", "palmetto"),
        ("HEATHER", "heather"),
        ("GLASSBLOOM", "glassbloom"),
        ("HUCKLEBERRY", "huckleberry"),
        ("THIMBLEBERRY", "thimbleberry"),
        ("RABBITBRUSH", "rabbitbrush"),
        ("RABBITBRUSH FLOWERS", "rabbitbrush flowers"),
        ("OCOTILLO FLOWER", "ocotillo flower"),
        ("OCOTILLO CANE", "ocotillo cane"),
        ("TAMARISK", "tamarisk"),
        ("PINE DUFF", "pine duff"),
        ("JUNIPER FOLIAGE", "juniper"),
        ("PALM FROND", "palm frond"),
        ("ROSE BUSH", "rose bush"),
        ("SAGE", "sage"),
    ];
    // FERN, LUPINE and FIREWEED came before the exact names below them in the
    // old order, but no exact name holds them, so the order is the same.
    if name == "FERN" || name.contains("FERN ") {
        return Some(("fern", None));
    }
    if name.contains("LUPINE") {
        return Some(("lupine", None));
    }
    if name.contains("FIREWEED") {
        return Some(("fireweed", None));
    }
    if let Some((_, k)) = exact.iter().find(|(n, _)| *n == name) {
        return Some((k, None));
    }
    let key = if name.starts_with("WILDFLOWER") {
        "wildflower"
    } else if name == "STEPPE GRASS" {
        "steppe grass"
    } else if name.contains("SHORE GRASS") {
        "shore grass"
    } else if name == "PRAIRIE GRASS" {
        "prairie"
    } else if name.contains("GRASS") {
        "grass"
    } else if name.contains("FOREST FLOOR") {
        "forest floor"
    } else if name.contains("NEEDLES") {
        "needles"
    } else if name == "GLOWWORM CEILING" {
        "glowworm threads"
    } else if name == "LANTERN FILM" {
        "glow threads"
    } else if name == "KARST MOSS" {
        "karst moss"
    } else if name.contains("WISTERIA") {
        "wisteria"
    } else if name == "VINE LEAVES" {
        "vine leaves"
    } else if name == "AUTUMN VINE" {
        "autumn vine"
    } else if name.contains("VINE") {
        "vine"
    } else if name.contains("FLOWER") && !name.contains("GRASS") {
        "flower"
    } else if name.contains("LEAVES") || name.contains("MAPLE") {
        let shape = if has(&["WILLOW", "BAMBOO", "REED", "SILVER"]) {
            Some("narrow")
        } else if has(&["MAPLE", "GOLD LEAVES"]) {
            Some("maple")
        } else if has(&["BRAMBLE"]) {
            Some("lobed")
        } else if has(&["IVY", "COTTONWOOD", "HYACINTH"]) {
            Some("heart")
        } else if has(&["BEECH", "TUPELO", "GLOSSY", "LIVE OAK", "BUCKTHORN", "PROTEA"]) {
            Some("broad")
        } else {
            None
        };
        // A MAPLE name without LEAVES and no shape: nothing (it had a shape,
        // maple, so this does not happen, but the old rule said so).
        if shape.is_none() && !name.contains("LEAVES") {
            return None;
        }
        return Some(("leaves", shape));
    } else {
        return None;
    };
    Some((key, None))
}

#[derive(Clone, Copy, Debug)]
enum Herb {
    /// 8 to 12 arching fronds round the root.
    Fern,
    /// `count` clumps, each a crossed pair of cards of `layer` in its own
    /// colours, scattered over `spread` voxels, `height` voxels tall and
    /// `aspect` as wide as tall (sprite_plants.rs draws each to its aspect).
    Clumps {
        layer: u32,
        count: (u32, u32),
        spread: f32,
        height: (f32, f32),
        aspect: f32,
    },
    /// A flower stalk rising from a rosette (flora.rs plant `stalk`): one
    /// crossed pair of still cards, `height` voxels tall and `aspect` as wide,
    /// of `layer`, or of `dry` on a share `dry_share` of plants.
    Stalk { layer: u32, dry: u32, dry_share: f32, height: (f32, f32), aspect: f32 },
    /// Floating leaves (kind FLOAT): `count` pads of `layer`, each lying flat on
    /// the water over the bed, scattered over `spread` voxels and `size`
    /// voxels across, a share `bloom` of them carrying a `flower` card.
    Pads {
        layer: u32,
        flower: u32,
        count: (u32, u32),
        spread: f32,
        size: (f32, f32),
        bloom: f32,
    },
    /// Kelp (kind STRAND) from its marker voxel on the bed: matlib `Kelp`.
    Kelp(crate::world::matlib::Kelp),
    /// Floating rosettes (water hyacinth) over the bed: `count` of them
    /// packed within `spread` voxels, each `size` voxels across, drawn
    /// lying on the water (FLOAT) and as a crossed pair of cards standing a
    /// little out of it, a share `spike` with a flower spike over them.
    Rosettes { count: (u32, u32), spread: f32, size: (f32, f32), spike: f32 },
}

fn rule(m: Mat) -> Option<Rule> {
    match m {
        GRASS => Some(Rule::Ground {
            tint: GRASS,
            sparse: 0.10,
            dense: 0.85,
            meadow: true,
            tall: 0.0,
            prairie: false,
            wild: false,
            short: 1.0,
            bloom: None,
        }),
        // Dune grass, thin and tinted like the meadow.
        SAND => Some(Rule::Ground {
            tint: GRASS,
            sparse: 0.06,
            dense: 0.06,
            meadow: false,
            tall: 1.0,
            prairie: false,
            wild: false,
            short: 1.0,
            bloom: None,
        }),
        LEAVES | LEAVES_AUTUMN => Some(Rule::Canopy {
            mix: true,
            tint: 0,
            layers: POINTED,
            chance: 0.5,
            size: (2.2, 3.2),
            stretch: 1.0,
        }),
        BIRCH_LEAVES => Some(Rule::Canopy {
            mix: false,
            tint: 0,
            layers: POINTED,
            chance: 0.5,
            size: (2.2, 3.2),
            stretch: 1.0,
        }),
        PINE => Some(Rule::Branches { chance: 0.75, size: (1.7, 2.6) }),
        _ => library_rule(m),
    }
}

/// Library materials (ids 17 and up) grow what their `sprites` entry names
/// (matlib::sprites). A material that names nothing grows nothing, except
/// that ground with a `grass` block grows short dry tufts, and a `floating`
/// material its pads.
fn library_rule(m: Mat) -> Option<Rule> {
    rule_for(m, crate::world::matlib::sprites(m))
}

/// The rule for material `m` growing `spec` (a rule and a leaf shape).
fn rule_for(m: Mat, spec: Option<(&str, Option<&str>)>) -> Option<Rule> {
    let own = crate::world::matlib::grass(m);
    // Floating leaves, whatever the material is called: its marker voxel sits
    // on the bed and the pads lie on the water over it.
    if let Some(k) = crate::world::matlib::kelp(m) {
        return Some(Rule::Herb(Herb::Kelp(k)));
    }
    // Floating rosettes ask by name, ahead of the pads every floating
    // material grows, so the same material keeps its pads in builds from
    // before this rule (which ignore a name they don't know).
    if spec.is_some_and(|(k, _)| k == "floating rosette") {
        return Some(Rule::Herb(Herb::Rosettes {
            count: (7, 12),
            spread: 5.0,
            size: (1.8, 3.0),
            spike: 0.12,
        }));
    }
    // Giant pads (the Victoria lily): a few huge round leaves, 1.5 to 2.5 m
    // across, drawn with the lily's own pad and flower.
    if spec.is_some_and(|(k, _)| k == "floating giant") {
        return Some(Rule::Herb(Herb::Pads {
            layer: layer::LILY_PAD,
            flower: layer::LILY_FLOWER,
            count: (1, 3),
            spread: 10.0,
            size: (6.0, 10.0),
            bloom: 0.08,
        }));
    }
    if crate::world::matlib::has(m, crate::world::matlib::flag::FLOATING) {
        return Some(Rule::Herb(Herb::Pads {
            layer: layer::LILY_PAD,
            flower: layer::LILY_FLOWER,
            count: (4, 9),
            spread: 3.8,
            size: (2.2, 4.4),
            bloom: 0.13,
        }));
    }
    let (key, shape) = spec.unwrap_or(("", None));
    // Prairie grass grows the four-colour flower fields; wildflower grass (a
    // hay meadow) grows them thicker, short grass included.
    let wild = key == "wildflower";
    let prairie = key == "prairie" || wild;
    let ground = |sparse: f32, dense: f32, meadow, tall| {
        let [sparse, dense, short] = own.unwrap_or([sparse, dense, 1.0]);
        Some(Rule::Ground {
            tint: m,
            sparse,
            dense,
            meadow,
            tall,
            prairie,
            wild,
            short,
            bloom: crate::world::matlib::bloom(m),
        })
    };
    let clumps = |layer, count, spread, height, aspect| Some(Rule::Herb(Herb::Clumps { layer, count, spread, height, aspect }));
    let canopy = |layers: &'static [u32], chance, size| {
        Some(Rule::Canopy {
            mix: false,
            tint: 0,
            layers,
            chance,
            size,
            stretch: 1.0,
        })
    };
    match key {
        "agave stalk" => Some(Rule::Herb(Herb::Stalk {
            layer: layer::AGAVE_STALK,
            dry: layer::AGAVE_STALK_DRY,
            dry_share: 0.35,
            height: (8.4, 14.0),
            aspect: 0.6,
        })),
        "yucca stalk" => Some(Rule::Herb(Herb::Stalk {
            layer: layer::YUCCA_STALK,
            dry: layer::YUCCA_STALK,
            dry_share: 0.0,
            height: (4.5, 8.0),
            aspect: 0.32,
        })),
        "cattail leaves" => clumps(layer::CATTAIL, (2, 3), 0.8, (6.0, 8.5), 0.5),
        "cattail head" => Some(Rule::Herb(Herb::Stalk {
            layer: layer::CATTAIL_HEAD,
            dry: layer::CATTAIL_HEAD,
            dry_share: 0.0,
            height: (7.0, 9.6),
            aspect: 0.14,
        })),
        "sawgrass" => clumps(layer::SAWGRASS, (2, 4), 1.4, (5.0, 6.8), 0.85),
        "cane" => clumps(layer::CANE, (3, 5), 1.1, (11.0, 15.0), 0.45),
        "palmetto" => clumps(layer::PALMETTO, (2, 3), 1.3, (3.0, 4.6), 1.3),
        "fern" => Some(Rule::Herb(Herb::Fern)),
        "lupine" => clumps(layer::LUPINE, (3, 4), 1.4, (2.6, 4.2), 0.75),
        // A few poppies together, knee-low orange cups on wiry stems.
        "poppy" => clumps(layer::FLOWERS_ORANGE, (2, 3), 0.9, (1.3, 1.9), 1.0),
        "fireweed" => clumps(layer::FIREWEED, (2, 3), 1.2, (4.0, 6.6), 0.6),
        // A low mat: several wide, short clumps run together.
        "heather" => clumps(layer::HEATHER, (4, 6), 2.4, (1.4, 2.6), 1.4),
        "glassbloom" => clumps(layer::GLASSBLOOM, (2, 3), 1.0, (3.6, 5.6), 0.9),
        // A loose, knee-to-waist-high bush: several clumps run together.
        "huckleberry" => clumps(layer::HUCKLEBERRY, (3, 5), 2.2, (3.0, 4.6), 1.25),
        "thimbleberry" => clumps(layer::THIMBLEBERRY, (3, 4), 2.0, (3.2, 5.0), 1.2),
        // A rounded bush of upright stems: a few wide clumps run together.
        "rabbitbrush" => clumps(layer::RABBITBRUSH, (3, 4), 1.4, (2.6, 4.0), 1.15),
        // The flower heads at a rabbitbrush's cane tips: the marker voxels
        // there draw no faces, only a fine spray in the flowers' mustard
        // yellow (SAGE, tinted by the material), so a head is sprites rather
        // than a 0.25 m cube.
        "rabbitbrush flowers" => clumps(layer::SAGE, (1, 2), 0.8, (1.0, 1.5), 1.2),
        // The scarlet flame at an ocotillo's cane tip: a narrow feathery
        // spike (NEEDLES, tinted by the material).
        "ocotillo flower" => clumps(layer::NEEDLES, (1, 2), 0.4, (1.6, 2.4), 0.4),
        // Small leaves set along the canes, in the leaf green of
        // ocotillo_leaves (a tint only; no voxel is made of it).
        "ocotillo cane" => Some(Rule::Canopy {
            mix: false,
            tint: crate::world::matlib::engine().ocotillo_leaves.unwrap_or(m),
            layers: NARROW,
            chance: 0.45,
            size: (0.7, 1.1),
            stretch: 1.0,
        }),
        // Feathery scale-leaved sprays round the tamarisk's crown.
        "tamarisk" => canopy(&[layer::SAGE], 0.75, (2.0, 3.0)),
        // Ponderosa parkland: brown needle litter between tan bunchgrass. The
        // tufts take their colour from dry_bunchgrass, not from the duff.
        "pine duff" => Some(Rule::Ground {
            tint: crate::world::matlib::engine().dry_bunchgrass.unwrap_or(m),
            sparse: 0.3,
            dense: 0.85,
            meadow: true,
            tall: 0.0,
            prairie: false,
            wild: false,
            short: 1.0,
            bloom: None,
        }),
        // Scale-leaved sprays feathering the juniper's clumps, in its own colour.
        "juniper" => canopy(&[layer::SAGE], 0.7, (1.6, 2.4)),
        // Stiff fans sticking out all round a cabbage palm's head.
        "palm frond" => canopy(&[layer::PALMETTO], 0.85, (1.8, 2.6)),
        // Leaves with roses among them, the roses in their own colour.
        "rose bush" => canopy(&[layer::LEAVES_B, layer::ROSES, layer::ROSES], 0.8, (1.0, 1.6)),
        // Small grey leaves feathering the sagebrush's rounded crown.
        "sage" => canopy(&[layer::SAGE], 0.6, (1.8, 2.6)),
        "wildflower" => ground(0.3, 0.9, true, 0.0),
        // Grazed turf in an open arena: low tufts everywhere and no meadow
        // stands of long grass, which in a fight are a wall. `tall` 0.4 picks
        // the tall and seeding cards, whose colour the straw turns gold, over
        // the short card's dark green, and still stands only knee-high.
        "steppe grass" => ground(0.3, 0.3, false, 0.4),
        "shore grass" => ground(0.04, 0.35, true, 0.0),
        "grass" | "prairie" => ground(0.10, 0.85, true, 0.0),
        "forest floor" => ground(0.12, 0.12, false, 0.2),
        "needles" => Some(Rule::Branches { chance: 0.75, size: (1.7, 2.6) }),
        // Threads hanging from a glowing cave roof.
        "glow threads" => canopy(&[layer::GLOW_THREADS], 0.1, (1.0, 2.0)),
        // Glow-worm strands under a glowworm ceiling: twice as many as the
        // lantern film's threads, and twice as long on cards as wide as theirs.
        "glowworm threads" => Some(Rule::Canopy {
            mix: false,
            tint: 0,
            layers: &[layer::GLOW_STRANDS],
            chance: 0.2,
            size: (1.0, 2.0),
            stretch: 2.0,
        }),
        // Now and then a fern sticking out of the moss on a wall.
        "karst moss" => canopy(&[layer::FROND], 0.06, (1.4, 2.4)),
        // Wisteria strands: leaves, and racemes hanging all down them.
        "wisteria" => canopy(&[layer::LEAVES_B, layer::WISTERIA, layer::WISTERIA, layer::WISTERIA], 0.75, (1.7, 2.6)),
        // The common vine: small leaves, so a strand stays a strand, and now
        // and then a spray of pale yellow flowers.
        "vine leaves" => canopy(
            &[layer::LEAVES_HEART_A, layer::LEAVES_HEART_B, layer::LEAVES_HEART_A, layer::LEAVES_HEART_B, layer::VINE_FLOWERS],
            0.45,
            (1.2, 1.9),
        ),
        // A vine in autumn: the stem goes brown and keeps its small leaves,
        // which turn red (maple_red's colour) rather than the stem's.
        "autumn vine" => Some(Rule::Canopy {
            mix: false,
            tint: crate::world::matlib::engine().maple_red.unwrap_or(0),
            layers: LOBED,
            chance: 0.6,
            size: (1.2, 1.9),
            stretch: 1.0,
        }),
        // Hanging strands: small leaves, so a strand stays a strand.
        "vine" => canopy(HEART, 0.4, (1.2, 1.9)),
        // Flower heads on a crown (an elder's corymbs): leaf cards in the
        // block's own cream, so the heads read as blossom and not as slabs.
        "flower" => canopy(&[layer::LEAVES_B, layer::LEAVES_A], 0.7, (1.3, 2.0)),
        // A species whose leaves have a shape of their own (willow, maple,
        // ivy...), or plain leaves shared by many species, which take one
        // shape per grove.
        "leaves" => match shape.and_then(|s| LEAF_SHAPES.iter().find(|(n, _)| *n == s)) {
            Some((_, layers)) => canopy(layers, 0.5, (2.2, 3.2)),
            None => Some(Rule::Canopy {
                mix: true,
                tint: 0,
                layers: POINTED,
                chance: 0.5,
                size: (2.2, 3.2),
                stretch: 1.0,
            }),
        },
        // Leaves on a crown so big (the figs) that the full share of cards
        // costs more than it shows: under half as many, a third wider each.
        "sparse leaves" => {
            let layers = shape.and_then(|s| LEAF_SHAPES.iter().find(|(n, _)| *n == s)).map_or(POINTED, |(_, l)| *l);
            canopy(layers, 0.2, (3.0, 4.3))
        }
        "none" => None,
        // Any other ground with a `grass` block in its file (Saltmirror's
        // fan sand): short dry tufts in the ground's own colour, no meadow.
        _ if own.is_some() => ground(0.05, 0.2, false, 0.0),
        _ => None,
    }
}

/// `rule` for every material id, worked out again whenever a world installs
/// its own material ids (`matlib::generation`); each table is leaked, a
/// handful a session.
///
/// Read without a lock: the mesher asks for every voxel on every worker
/// thread, and a shared RwLock there made eight workers slower than one.
/// Two threads seeing a new generation at once may each build a table; one
/// wins and the other is leaked too.
fn rules() -> &'static [Option<Rule>] {
    use std::sync::atomic::{AtomicPtr, Ordering};
    struct Rules {
        gen: u32,
        table: Vec<Option<Rule>>,
    }
    static RULES: AtomicPtr<Rules> = AtomicPtr::new(std::ptr::null_mut());
    let gen = crate::world::matlib::generation();
    // SAFETY: only ever set to a leaked Box that is never freed.
    if let Some(r) = unsafe { RULES.load(Ordering::Acquire).as_ref() } {
        if r.gen == gen {
            return &r.table;
        }
    }
    let r: &'static mut Rules = Box::leak(Box::new(Rules {
        gen,
        // As far as the ids in use; past that, no rule.
        table: (0..crate::world::matlib::id_end()).map(|m| rule(m as Mat)).collect(),
    }));
    RULES.store(r, Ordering::Release);
    &r.table
}

/// The sprite rule of material `m`, if it has one.
#[inline]
fn rule_of(m: Mat) -> Option<Rule> {
    rules().get(m as usize).copied().flatten()
}

/// Whether `m` marks a herb, a plant drawn only as sprites: the mesher draws
/// no faces for it.
/// Material `m` grows leaf clusters or branch sprays on its open faces, so
/// something standing on it sits on the sprites, not the voxel top
/// (flit.rs perches).
pub fn leafy(m: Mat) -> bool {
    matches!(rule_of(m), Some(Rule::Canopy { mix: false, tint: 0, .. }) | Some(Rule::Branches { .. }))
}

/// Fill tufts and long grass, on unless VOXEL_GRASS_FILL=0 (for measuring
/// what they cost).
fn extras_on() -> bool {
    !lur_base::knob::VOXEL_GRASS_FILL.off()
}

/// A far cover card, in voxels of its own chunk: 1.6 m wide at full detail,
/// and twice that at each coarser level, which is what keeps the count flat
/// as the rings widen. It stands about as tall as it is wide on purpose. A
/// card much wider than tall is a stroke, and a field of strokes all turned
/// the same way (they face the camera) combs the hillside into corduroy;
/// near enough to square, the same field reads as fuzz.
pub const PATCH_W: f32 = 6.4;
/// The same for a biome's own far cover: cushions and bushes are lower than
/// the grass a card stands for, so the card is narrower to keep them from
/// flattening into strokes.
const FAR_W: f32 = 4.4;
/// The FAR COVER MATCH experiment (render/exp.rs): read the meadows' tall
/// and short patches in full-detail voxels at every level, so the coarse
/// rings' cover follows the same patches as the full detail's.
pub static FAR_COVER_MATCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// How far a lush or dry site (`lush` 1 or 0) moves a meadow's tall share,
/// and the density of ground without meadows, either way.
const LUSH_TALL: f32 = 0.8;
const LUSH_THICK: f32 = 0.8;
/// The cells the cards stand in, in voxels: 1 m at full detail. The cards are
/// wider than the cells, so each piece of ground lies under two or three of
/// them and they run together into one stand of grass instead of reading as
/// a scatter of separate marks.
pub const PATCH_CELL: i32 = 4;

/// The hash of the far cover cell voxel column (`wx`, `wz`) is in, where that
/// column is the one of its cell the card stands in; None elsewhere.
#[inline]
fn patch_spot(wx: i32, wz: i32) -> Option<u32> {
    let hc = hash3(wx.div_euclid(PATCH_CELL), 0, wz.div_euclid(PATCH_CELL), 23);
    let cm = PATCH_CELL as u32 - 1;
    (wx.rem_euclid(PATCH_CELL) == (hc & cm) as i32 && wz.rem_euclid(PATCH_CELL) == (hc >> 3 & cm) as i32).then_some(hc)
}

/// Litter (`scatter`), on unless VOXEL_LITTER=0 (for comparisons).
fn litter_on() -> bool {
    !lur_base::knob::VOXEL_LITTER.off()
}

/// Far grass patches, on unless VOXEL_GRASS_PATCHES=0 (for comparisons).
fn patches_on() -> bool {
    !lur_base::knob::VOXEL_GRASS_PATCHES.off()
}

/// Boxes no sprite may be rooted in, metres `[lo, hi]`: the room a moving
/// platform sweeps (`platforms::Platforms::keep_out`). A sprite is drawn
/// from the voxels alone and the mesher never sees a platform, so without
/// this the grass on the floor of a lift pit grows straight up through the
/// plate resting on it.
static KEEP_OUT: std::sync::RwLock<Vec<[f32; 6]>> = std::sync::RwLock::new(Vec::new());

/// Replace the boxes no sprite may grow in. Chunks already meshed keep what
/// they have until they are meshed again.
pub fn set_keep_out(boxes: Vec<[f32; 6]>) {
    *KEEP_OUT.write().unwrap() = boxes;
}

/// How far under a box a root is still kept out, metres: the tallest grass
/// card stands about this high, so anything rooted closer would poke up
/// into the plate.
const KEEP_BELOW: f32 = 1.7;

pub fn marker(m: Mat) -> bool {
    m >= 17 && matches!(rule_of(m), Some(Rule::Herb(_)))
}

/// The sprite layer a material's `bloom` names: white, blue, yellow, red or
/// orange.
pub fn flower_layer(name: &str) -> Option<u32> {
    Some(match name {
        "white" => layer::FLOWERS_WHITE,
        "blue" | "purple" => layer::FLOWERS_BLUE,
        "yellow" => layer::FLOWERS_YELLOW,
        "red" => layer::FLOWERS_RED,
        "orange" => layer::FLOWERS_ORANGE,
        _ => return None,
    })
}

/// The flower layer for a meadow tuft at voxel (fx, fz), if it flowers. `pick`
/// is the tuft's own uniform draw. Plain meadows grow white and blue drifts.
/// Prairie grass grows those plus yellow and scarlet, one colour leading in
/// each ~25 m patch with the others sprinkled through, and here and there a
/// field where flowers crowd in and nearly all are one colour. Over a whole
/// prairie that comes to about 15% more flowers than a plain meadow (test
/// `prairie_flower_share`).
fn flower(fx: f32, fz: f32, tall: f32, pick: f32, prairie: bool) -> Option<u32> {
    let drift = smoothstep(0.1, 0.45, perlin2(fx * 0.05, fz * 0.05, 503));
    if !prairie {
        if pick >= 0.12 * tall * drift {
            return None;
        }
        let blue = perlin2(fx * 0.03, fz * 0.03, 504) > 0.0;
        return Some(if blue { layer::FLOWERS_BLUE } else { layer::FLOWERS_WHITE });
    }
    let field = smoothstep(FIELD.0, FIELD.1, perlin2(fx * 0.009, fz * 0.009, 507));
    let p = 0.12 * tall * drift * (1.0 - field) + field * FIELD.2 * (0.5 + 0.5 * tall);
    if pick >= p {
        return None;
    }
    const COLOURS: [u32; 4] = [layer::FLOWERS_WHITE, layer::FLOWERS_BLUE, layer::FLOWERS_YELLOW, layer::FLOWERS_RED];
    // The patch colour: four bands of a slow noise, each about a quarter of the
    // ground, slow enough that a field (about 10 m) is mostly one colour.
    let hue = perlin2(fx * 0.01, fz * 0.01, 508);
    let lead = [-0.2f32, 0.0, 0.2].iter().filter(|&&b| hue > b).count();
    // Where in [0, p) the pick fell is a second uniform draw, free.
    let u = pick / p;
    let pure = 0.65 + 0.33 * field;
    if u < pure {
        return Some(COLOURS[lead]);
    }
    let other = ((u - pure) / (1.0 - pure) * 3.0) as usize;
    Some(COLOURS[(lead + 1 + other.min(2)) % 4])
}

/// How thick the wildflowers drawn on ground material `m` stand at (x, z)
/// metres: the chance a tuft there is a flower, by the same fields `flower`
/// and the meadow's tall-grass patches use, so it is high in the drifts of
/// bloom a meadow shows and 0 on ground that grows none. Hummingbirds
/// (creatures/hummer.rs) look for flowers with it.
pub fn bloom_at(m: Mat, x: f32, z: f32) -> f32 {
    let Some(Rule::Ground { meadow: true, prairie, wild, .. }) = rule_of(m) else {
        return 0.0;
    };
    let (fx, fz) = ((x * 4.0).floor(), (z * 4.0).floor());
    let n = perlin2(fx * 0.018, fz * 0.018, 501) * 0.7 + perlin2(fx * 0.07, fz * 0.07, 502) * 0.3;
    let tall = smoothstep(-0.15, 0.3, n);
    let drift = smoothstep(0.1, 0.45, perlin2(fx * 0.05, fz * 0.05, 503));
    let (tall, prairie, scale) = if wild { (tall.max(0.7), true, 2.5) } else { (tall, prairie, 1.0) };
    let p = if prairie {
        let field = smoothstep(FIELD.0, FIELD.1, perlin2(fx * 0.009, fz * 0.009, 507));
        0.12 * tall * drift * (1.0 - field) + field * FIELD.2 * (0.5 + 0.5 * tall)
    } else {
        0.12 * tall * drift
    };
    (p * scale).min(1.0)
}

/// Flower fields on prairie grass: the noise band where they fade in, and
/// their flower share at full height.
const FIELD: (f32, f32, f32) = (0.62, 0.74, 0.3);

/// Face normals in mesh.rs direction order.
const NORMALS: [[isize; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// One kelp plant from its holdfast at `p` (the chunk's voxels; `bed` is the
/// same height in metres) under water standing at `surface` metres at high
/// water: a few strands, each its stipe in segments, its blades and, for bull
/// kelp, its float (kind STRAND). A strand is as long as its share of the
/// water plus a canopy (about a crown for giant kelp, a hand or two for bull
/// kelp, whose blades do the trailing), which lies on the surface at high
/// water and gets longer there as the tide goes out.
fn kelp(k: &crate::world::matlib::Kelp, p: [f32; 3], bed: f32, surface: f32, scale: f32, rnd: &mut impl FnMut() -> f32, out: &mut Vec<Quad>) {
    let depth = surface - bed;
    if depth < 0.6 {
        return;
    }
    let n = (k.stems[0] + rnd() * (k.stems[1] - k.stems[0] + 0.99)).floor().max(1.0) as u32;
    let word = |layer: u32, part: u32, index: u32, blade: f32| layer | part << 8 | (index & 255) << 10 | ((blade * 4.0).round().clamp(0.0, 63.0) as u32) << 18;
    for _ in 0..n {
        let share = k.reach[0] + (k.reach[1] - k.reach[0]) * rnd();
        // Bull kelp ends at its float with its blades streaming on from
        // there; a long stipe lying along the water read as a rope.
        let canopy = if k.float != 0 { 0.15 + 0.3 * rnd() } else { 0.7 + 0.7 * rnd() };
        let len = depth * share + k.size * canopy;
        // As stored, so the shader cuts the stipe at the same joints.
        let len = (len * 8.0).round().clamp(8.0, 255.0) / 8.0;
        let heading = (rnd() * 256.0) as u32;
        let jitter = 0.3 / scale;
        let root = [p[0] + (rnd() - 0.5) * jitter, p[1], p[2] + (rnd() - 0.5) * jitter];
        let segs = kelp_segs(len);
        let w = k.width / scale;
        for i in 0..segs {
            out.push(pack_ext(root, k.stipe, STRAND, heading, w, len, 0, word(layer::KELP_STIPE, STIPE, i, 0.0)));
        }
        if k.float != 0 {
            // Bull kelp: a bare stipe, the float on its end, and long
            // blades streaming from the float.
            out.push(pack_ext(root, k.float, STRAND, heading, 0.34 / scale, len, 0, word(layer::KELP_FLOAT, BULB, 255, 0.0)));
            let blades = 6 + (rnd() * 5.0) as u32;
            for _ in 0..blades {
                let bl = k.size * (1.6 + 1.4 * rnd());
                let sd = (rnd() * 255.0) as u32;
                out.push(pack_ext(root, k.blade, STRAND, heading, (0.18 + 0.08 * rnd()) / scale, len, sd, word(layer::KELP_BLADE, BLADE, 255, bl)));
            }
        } else {
            // Giant kelp: a blade about every metre up the stipe and on
            // along the canopy, each on its own side.
            let blades = (len / 0.9).round().max(2.0) as u32;
            for j in 0..blades {
                let t = (0.12 + 0.88 * (j as f32 + rnd() * 0.6) / blades as f32).min(1.0);
                let bl = k.size * (0.6 + 0.4 * rnd());
                let sd = (rnd() * 255.0) as u32;
                out.push(pack_ext(root, k.blade, STRAND, heading, (0.2 + 0.08 * rnd()) / scale, len, sd, word(layer::KELP_BLADE, BLADE, (t * 255.0) as u32, bl)));
            }
        }
    }
}

/// What `litter` needs to know of the chunk being scattered.
struct Site<'a, A: Fn(isize, isize, isize) -> Mat, C: Fn(isize, isize, isize) -> Option<f32>> {
    at: &'a A,
    ch: &'a C,
    smooth: bool,
    scale: f32,
    water: &'a dyn Fn(f32, f32) -> f32,
}

/// One kind of litter `e` on the open top of voxel `p` (padded) at world
/// voxel `w`: in each 1 m cell one column, picked by hash, may hold a spot
/// of it, as often as the litter's share and its patches say. The patches
/// are a slow noise of its own, tens of metres across, so a wood has a
/// stretch thick with fallen leaves and another nearly bare, and two kinds
/// on one ground don't follow each other.
fn litter<A: Fn(isize, isize, isize) -> Mat, C: Fn(isize, isize, isize) -> Option<f32>>(
    s: &Site<A, C>,
    e: &crate::world::matlib::Scatter,
    p: [isize; 3],
    w: [i32; 3],
    out: &mut Vec<Quad>,
) {
    let spec = &LITTER_KINDS[e.litter as usize];
    let salt = 97 + e.litter as u32 * 13;
    let (cx, cz) = (w[0].div_euclid(LITTER_CELL), w[2].div_euclid(LITTER_CELL));
    let hc = hash3(cx, salt as i32, cz, 61);
    let cm = LITTER_CELL as u32 - 1;
    if w[0].rem_euclid(LITTER_CELL) != (hc & cm) as i32 || w[2].rem_euclid(LITTER_CELL) != (hc >> 3 & cm) as i32 {
        return;
    }
    let scale = s.scale;
    let (mx, mz) = ((w[0] as f32 + 0.5) * scale, (w[2] as f32 + 0.5) * scale);
    let n = perlin2(mx / 30.0, mz / 30.0, 700 + salt) * 0.7 + perlin2(mx / 11.0, mz / 11.0, 701 + salt) * 0.3;
    // Past a share of 0.5 the bare stretches fill too, until at 1 every
    // cell has its spot: a floor carpeted in leaves, not strewn with them.
    let fill = ((e.share - 0.5) * 2.0).clamp(0.0, 1.0);
    let chance = (e.share * 2.0 * (fill + (1.0 - fill) * smoothstep(-0.3, 0.3, n))).min(1.0);
    if unit(hash3(cx, w[1], cz, 62 + salt)) >= chance {
        return;
    }
    let at = s.at;
    let [px, py, pz] = p;
    // A metre of air over it, and for lichen nothing at all up to the
    // chunk's top: open rock, not a floor under a roof.
    if (1..=4).any(|k| at(px, py + k, pz) != AIR) {
        return;
    }
    if spec.open && ((py + 5)..PADY as isize).any(|y| at(px, y, pz) != AIR) {
        return;
    }
    // Above the water beside it, or (`shore`) only just above it.
    let top = (w[1] + 1) as f32 * scale;
    let level = (s.water)(mx, mz);
    if !spec.wet && top < level + 0.05 {
        return;
    }
    if let Some(shore) = e.shore {
        if top > level + shore || top < level - 0.6 {
            return;
        }
    }
    let mut rng = hash3(w[0], w[1], w[2], 63 + salt);
    let mut rnd = || {
        rng = crate::world::noise::hash32(rng.wrapping_add(0x9e37_79b9));
        unit(rng)
    };
    let (m0, my0) = (M as f32, MY as f32);
    let ground = |x: f32, z: f32| -> Option<f32> {
        if s.smooth {
            ground_height_h(at, s.ch, x, z, (py + 1) as f32)
        } else {
            Some((py + 1) as f32)
        }
    };
    // The ground it lies on rides as the tint: the shader takes that
    // ground's hue for the shade light, standing in for the light the ground
    // round it would throw back up (foliage.wgsl, kind 6).
    let under = at(px, py, pz);
    let pieces = spec.count.0 + (rnd() * (spec.count.1 - spec.count.0 + 1) as f32) as u32;
    let wet = if spec.wet { 1 << 24 } else { 0 };
    for i in 0..pieces.min(spec.count.1) {
        // The first anywhere in its column, the rest round it.
        let (ox, oz) = if i == 0 {
            (0.1 + 0.8 * rnd(), 0.1 + 0.8 * rnd())
        } else {
            (0.5 + (rnd() - 0.5) * spec.spread / scale, 0.5 + (rnd() - 0.5) * spec.spread / scale)
        };
        // Kept inside the chunk and its border, where the ground can be read.
        let qx = (px as f32 + ox).clamp(m0 + 0.05, m0 + 31.95);
        let qz = (pz as f32 + oz).clamp(m0 + 0.05, m0 + 31.95);
        let size = (spec.size.0 + (spec.size.1 - spec.size.0) * rnd()) / scale;
        let a = (rnd() * 256.0) as u32;
        let seed = (rnd() * 255.0) as u32;
        let Some(g) = ground(qx, qz) else { continue };
        // Another level's ground (under an overhang, down a step): not here.
        if (g - (py + 1) as f32).abs() > 1.5 {
            continue;
        }
        if spec.flat {
            // Lie on the ground's slope, read either side of the middle. A
            // card over a ridge, a step or a hollow would float at its
            // edges or sink into the ground: leave it out.
            let r = (size * 0.4).clamp(0.5, 1.5);
            let (Some(xa), Some(xb), Some(za), Some(zb)) = (ground(qx + r, qz), ground(qx - r, qz), ground(qx, qz + r), ground(qx, qz - r)) else {
                continue;
            };
            let (bx, bz) = (xa + xb - 2.0 * g, za + zb - 2.0 * g);
            if bx.abs() > 0.3 || bz.abs() > 0.3 {
                continue;
            }
            let (sx, sz) = ((xa - xb) / (2.0 * r), (za - zb) / (2.0 * r));
            if sx * sx + sz * sz > 1.0 {
                continue;
            }
            let qs = |v: f32| ((v * 16.0).round() + 64.0).clamp(0.0, 127.0) as u32;
            // In a hollow the ground rises toward the card's edges, by half
            // the bend at `r` and more beyond it: lift the card by that, so
            // its edges don't sink into the ground and flicker along the
            // line where they cross it. Each piece of a spot lies a step
            // (the 1/16 voxel the position is stored in) over the last, so
            // two that overlap are never in one plane.
            let reach = (size * 0.5 / r).max(1.0);
            let sag = (bx.max(bz).max(0.0) * 0.5 * reach * reach).min(0.3);
            let lift = 0.03 / scale + sag + i as f32 / 16.0;
            let pos = [qx - m0, g - my0 + lift, qz - m0];
            let word3 = spec.layer | qs(sx) << 10 | qs(sz) << 17 | wet;
            out.push(pack_ext(pos, under, LITTER, a, size, size, seed, word3));
        } else {
            // Sunk a little, so it grows out of the ground on a slope too.
            let pos = [qx - m0, g - my0 - 0.03 / scale, qz - m0];
            let word3 = spec.layer | 1 << 8 | (spec.sway as u32) << 9 | 64 << 10 | 64 << 17 | wet;
            for turn in [0, 64] {
                out.push(pack_ext(pos, under, LITTER, a + turn, size * spec.aspect, size, seed, word3));
            }
        }
    }
}

fn pack(p: [f32; 3], tint: Mat, kind: u32, angle: u32, w: f32, h: f32, seed: u32, layer: u32, dir: u32) -> Quad {
    pack_ext(p, tint, kind, angle, w, h, seed, layer | dir << 8)
}

fn pack_ext(p: [f32; 3], tint: Mat, kind: u32, angle: u32, w: f32, h: f32, seed: u32, word3: u32) -> Quad {
    let q = |v: f32, max: u32| ((v * 16.0).round().max(0.0) as u32).min(max);
    let e = |v: f32| ((v * 8.0).round().max(1.0) as u32).min(255);
    [
        q(p[0], 1023) | q(p[2], 1023) << 10 | q(p[1] + 2.0, 2047) << 20,
        // The tint rides in the top half until `Mesh::index_sprites` puts
        // its palette index in the low byte.
        (tint as u32) << 16 | kind << 8,
        (angle & 255) | e(w) << 8 | e(h) << 16 | (seed & 255) << 24,
        word3,
    ]
}

/// Sprites for one chunk. `v` is the padded voxel array the mesher reads,
/// `origin` the world voxel coordinates of the chunk's (0, 0, 0) and `smooth`
/// whether the ground is drawn sloped (tufts stand on the drawn slope).
///
/// `out` comes back in four runs so the renderer can draw less of it further
/// away: fill tufts (drawn only near the camera, foliage::NEAR), then the
/// other grass and flowers (out to foliage::GRASS_FAR), then everything else
/// (leaves, sprays, herbs; out to foliage::FAR), then the far grass patches
/// (from foliage::PATCH_FADE out to foliage::PATCH_FAR), with the flower stalks
/// (out to foliage::STALK_FAR) just before the patches. Returns the lengths of
/// the fill, grass, patch and stalk runs.
/// `lush` is how lush the ground at a point (metres) grows by its site
/// (world/site.rs `Site::lush`), 0.5 where nothing says otherwise: it moves
/// grass a little taller and thicker on wet, sheltered ground and shorter and
/// thinner on dry, exposed ground, round the patterns it already has.
#[allow(clippy::too_many_arguments)]
pub fn scatter(
    v: &[Mat; PAD3],
    smooth: bool,
    colh: Option<&[f32]>,
    origin: [i32; 3],
    scale: f32,
    cover_only: bool,
    water: &dyn Fn(f32, f32) -> f32,
    lush: &dyn Fn(f32, f32) -> f32,
    far: &dyn Fn(f32, f32) -> Option<crate::world::fields::FarCard>,
    out: &mut Vec<Quad>,
) -> (u32, u32, u32, u32) {
    // Sizes are stored in the column's own voxels, so a card doubles in
    // metres with every coarser level. That is right for its width, which
    // has to keep up with the ring it covers, but grass four metres tall
    // would stand off a far ridge like a hedge; take the square root of the
    // step out of the height, so it grows but more slowly.
    let lodf = (scale / crate::world::gen::VOXEL).max(1.0);
    let hscale = 1.0 / lodf.sqrt();
    let keep_out = KEEP_OUT.read().unwrap().clone();
    let mut fill: Vec<Quad> = Vec::new();
    let mut grass: Vec<Quad> = Vec::new();
    let mut patches: Vec<Quad> = Vec::new();
    // Flower stalks: obvious from far off, so they get their own run that
    // far chunks still draw (foliage::STALK_FADE).
    let mut stalks: Vec<Quad> = Vec::new();
    let ch = |x: isize, z: isize, _: isize| -> Option<f32> {
        let c = colh?;
        if x < 0 || z < 0 || x >= PAD as isize || z >= PAD as isize {
            return None;
        }
        Some(c[z as usize * PAD + x as usize])
    };
    out.clear();
    let at = |x: isize, y: isize, z: isize| -> Mat {
        if x < 0 || z < 0 || y < 0 || x >= PAD as isize || z >= PAD as isize || y >= PADY as isize {
            AIR
        } else {
            v[pidx(x as usize, y as usize, z as usize)]
        }
    };
    // Material of the ground surface of column (x, z) within a level of t, if any.
    let surface = |x: isize, z: isize, t: isize| -> Option<Mat> {
        [t, t + 1, t - 1].into_iter().find_map(|s| {
            let m = at(x, s - 1, z);
            (m != AIR && at(x, s, z) == AIR).then_some(m)
        })
    };
    let (m0, my0) = (M as isize, MY as isize);
    for y in 0..32isize {
        let py = y + my0;
        for z in 0..32isize {
            let pz = z + m0;
            for x in 0..32isize {
                let px = x + m0;
                let m = at(px, py, pz);
                if m == AIR {
                    continue;
                }
                let r = rule_of(m);
                // Past the full-detail radius a column carries the far cover
                // and nothing else: tufts, leaves, herbs and litter have all
                // shrunk away long before, and the cover is what the
                // distance is made of.
                let strewn = if cover_only || !litter_on() { &[][..] } else { strewn_on(m) };
                // The far cover of a biome that names its own (heath, scrub),
                // whatever this ground grows close to: at the one column of
                // its cell a grass card would stand in.
                let own_far = if patches_on() && at(px, py + 1, pz) == AIR { patch_spot(origin[0] + x as i32, origin[2] + z as i32) } else { None }.and_then(|hc| {
                    let (cx, cz) = ((origin[0] + x as i32) as f32 + 0.5, (origin[2] + z as i32) as f32 + 0.5);
                    far(cx * scale, cz * scale).filter(|c| c.ground == m).map(|c| (hc, c))
                });
                if own_far.is_none() && strewn.is_empty() && (r.is_none() || cover_only && !matches!(r, Some(Rule::Ground { .. }))) {
                    continue;
                }
                let (wx, wy, wz) = (origin[0] + x as i32, origin[1] + y as i32, origin[2] + z as i32);
                if !keep_out.is_empty() {
                    // The top of this voxel, in metres, and the cell round it.
                    let (rx, ry, rz) = ((wx as f32 + 0.5) * scale, (wy + 1) as f32 * scale, (wz as f32 + 0.5) * scale);
                    let h = scale * 0.5;
                    if keep_out
                        .iter()
                        .any(|b| rx + h > b[0] && rx - h < b[3] && rz + h > b[2] && rz - h < b[5] && ry > b[1] - KEEP_BELOW && ry <= b[4])
                    {
                        continue;
                    }
                }
                if !strewn.is_empty() && at(px, py + 1, pz) == AIR {
                    let site = Site { at: &at, ch: &ch, smooth, scale, water };
                    for e in strewn {
                        litter(&site, e, [px, py, pz], [wx, wy, wz], &mut grass);
                    }
                }
                if let Some((hc, c)) = own_far {
                    if let (Some(l), true) = (c.layer, unit(crate::world::noise::hash32(hc ^ 0x5c1e)) < c.share) {
                        let ground = if smooth {
                            ground_height_h(at, ch, px as f32 + 0.5, pz as f32 + 0.5, (py + 1) as f32).unwrap_or((py + 1) as f32)
                        } else {
                            (py + 1) as f32
                        };
                        let pos = [x as f32 + 0.5, ground - my0 as f32 - 0.4, z as f32 + 0.5];
                        // Cushions and bushes are not all one height.
                        let hgt = c.height / crate::world::gen::VOXEL * hscale * (0.75 + 0.5 * unit(hc.rotate_left(9)));
                        patches.push(pack(pos, c.tint, CARD, hc >> 8 & 255, FAR_W, hgt, hc >> 16 & 255, l as u32 | FADE_FAR, 7));
                    }
                }
                let Some(r) = r.filter(|r| !cover_only || matches!(r, Rule::Ground { .. })) else {
                    continue;
                };
                match r {
                    Rule::Ground {
                        tint,
                        sparse,
                        dense,
                        meadow,
                        tall,
                        prairie,
                        wild,
                        short,
                        bloom: one_flower,
                    } => {
                        if at(px, py + 1, pz) != AIR {
                            continue;
                        }
                        // Meadows: broad patches where most of the grass grows
                        // tall, leaning taller where the site is lush and
                        // shorter where it is dry (`lush`, 0.5 neutral).
                        let (fx, fz) = (wx as f32, wz as f32);
                        let site = lush((fx + 0.5) * scale, (fz + 0.5) * scale) - 0.5;
                        let tall = if meadow {
                            // The noise is in this level's voxels, so each
                            // coarser ring had meadows twice the size of the
                            // one inside it; matched, it is in full-detail
                            // voxels everywhere.
                            let (fx, fz) = if FAR_COVER_MATCH.load(std::sync::atomic::Ordering::Relaxed) { (fx * lodf, fz * lodf) } else { (fx, fz) };
                            let n = perlin2(fx * 0.018, fz * 0.018, 501) * 0.7 + perlin2(fx * 0.07, fz * 0.07, 502) * 0.3;
                            (smoothstep(-0.15, 0.3, n) + site * LUSH_TALL).clamp(0.0, 1.0)
                        } else {
                            tall
                        };
                        let d = (sparse + (dense - sparse) * tall) * if meadow { 1.0 } else { 1.0 + site * LUSH_THICK };
                        // A drowned meadow (eelgrass): its cards are not hidden
                        // at the waterline the way land grass is.
                        let wet = if crate::world::matlib::has(m, crate::world::matlib::flag::UNDERWATER) { WET } else { 0 };
                        // Far patches: in each 2 m cell (8 x 8 columns) one column,
                        // picked by hash, may hold a crossed pair of wide cards
                        // standing in for the cell's tufts. A cell of sparse
                        // grass (d = 0.1) holds about six tufts, whose cards cover
                        // about as much as one patch, so almost every cell gets
                        // one; sparse ones are lower.
                        if own_far.is_none() && patches_on() {
                            let (cx, cz) = (wx.div_euclid(PATCH_CELL), wz.div_euclid(PATCH_CELL));
                            if let Some(hc) = patch_spot(wx, wz).filter(|_| unit(hash3(cx, wy, cz, 24)) < (d * 20.0).min(1.0)) {
                                let ground = if smooth {
                                    ground_height_h(at, ch, px as f32 + 0.5, pz as f32 + 0.5, (py + 1) as f32).unwrap_or((py + 1) as f32)
                                } else {
                                    (py + 1) as f32
                                };
                                // Sunk a little, so on a slope the low end stays down.
                                let pos = [x as f32 + 0.5, ground - my0 as f32 - 0.4, z as f32 + 0.5];
                                // Half again as tall as the tufts it stands
                                // for: a card this wide, seen from above down
                                // a slope, reads as a dark stroke lying on
                                // the ground unless it has some height to it.
                                let hgt = ((short + 1.7 * tall) * (0.75 + 0.25 * d.min(1.0)) + 0.35) * 1.5 * hscale;
                                // One card, not a crossed pair: it turns to
                                // face the camera (foliage.wgsl), so the
                                // second of a pair would land on top of it.
                                let a = hc >> 8 & 255;
                                patches.push(pack(pos, tint, CARD, a, PATCH_W, hgt, hc >> 16 & 255, layer::TUFT_PATCH | FADE_FAR | wet, 7));
                            }
                        }
                        if cover_only {
                            continue;
                        }
                        // One tuft a column at most, seen from any distance, and in
                        // meadows up to three more that only the near ring draws
                        // (FADE_NEAR): close up the gaps between tufts show, while
                        // further off the cards overlap anyway. Dunes and forest
                        // floor stay sparse.
                        let base = unit(hash3(wx, wy, wz, 17)) < d;
                        let mut rng = hash3(wx, wy, wz, 18);
                        let mut rnd = || {
                            rng = crate::world::noise::hash32(rng.wrapping_add(0x9e37_79b9));
                            unit(rng)
                        };
                        let fill_p = if meadow && extras_on() { (d + 0.15).min(0.9) } else { 0.0 };
                        let fills = (0..3).filter(|_| rnd() < fill_p).count();
                        if !base && fills == 0 {
                            continue;
                        }
                        // No tufts on a border with another ground: the shader blends
                        // the two there, and grass standing on sand looks wrong.
                        if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| surface(px + dx, pz + dz, py + 1).is_some_and(|s| s != m)) {
                            continue;
                        }
                        // Long grass: patches inside the tall meadow where blades
                        // reach 1.1 to 1.6 m, where there is room overhead. The
                        // stands thin out over several metres at their edges, and
                        // fill tufts are seldom long, or close up a stand is a wall.
                        let long = if meadow && extras_on() {
                            tall * smoothstep(0.0, 0.5, perlin2(fx * 0.03, fz * 0.03, 505))
                        } else {
                            0.0
                        };
                        let room = (2..=8).take_while(|&k| at(px, py + k, pz) == AIR).count();
                        for i in 0..(base as usize + fills) {
                            let near = !base || i > 0;
                            // Anywhere in the column, so close up the tufts show no grid.
                            let ox = 0.05 + 0.9 * rnd();
                            let oz = 0.05 + 0.9 * rnd();
                            let ground = if smooth {
                                ground_height_h(at, ch, (px as f32) + ox, (pz as f32) + oz, (py + 1) as f32).unwrap_or((py + 1) as f32)
                            } else {
                                (py + 1) as f32
                            };
                            let pos = [x as f32 + ox, ground - my0 as f32, z as f32 + oz];
                            let jitter = 0.75 + 0.5 * rnd();
                            let pick = rnd();
                            let is_long = room == 7 && rnd() < long * if near { 0.25 } else { 0.8 };
                            let (width, height) = if is_long {
                                let hgt = 4.4 + 2.2 * rnd();
                                (hgt * 0.75, hgt)
                            } else {
                                // Fill tufts a little shorter, an understorey.
                                let mut hgt = (short + 1.7 * tall) * jitter * if near { 0.85 } else { 1.0 };
                                if room == 0 {
                                    hgt = hgt.min(1.0);
                                }
                                ((hgt * 1.1).clamp(1.2, 2.6), hgt)
                            };
                            let bloom = if let Some((l, share)) = one_flower {
                                // Drifts of the one flower: thick in some
                                // stretches, thin in others, never gone.
                                let drift = smoothstep(-0.4, 0.5, perlin2(fx * 0.02, fz * 0.02, 509));
                                (!is_long && pick < share * (0.45 + 1.1 * drift)).then_some(l)
                            } else if !near && !is_long && meadow {
                                if wild {
                                    flower(fx, fz, tall.max(0.7), pick * 0.4, true)
                                } else {
                                    flower(fx, fz, tall, pick, prairie)
                                }
                            } else {
                                None
                            };
                            let (tint, layer) = if let Some(l) = bloom {
                                (0, l)
                            } else if is_long {
                                (tint, layer::TUFT_LONG)
                            } else if tall < 0.35 {
                                (tint, layer::TUFT_SHORT)
                            } else if pick < 0.35 * tall {
                                (tint, layer::TUFT_SEED)
                            } else {
                                (tint, layer::TUFT_TALL)
                            };
                            let a = (rnd() * 256.0) as u32;
                            let seed = (rnd() * 255.0) as u32;
                            let (dst, fade) = if near { (&mut fill, FADE_NEAR) } else { (&mut grass, FADE_GRASS) };
                            for turn in [0, 64] {
                                dst.push(pack(pos, tint, CARD, a + turn, width, height, seed, layer | fade | wet, 7));
                            }
                        }
                    }
                    Rule::Canopy {
                        layers,
                        chance,
                        size,
                        tint: leaf_tint,
                        mix,
                        stretch,
                    } => {
                        let layers = if mix { grove(wx, wz) } else { layers };
                        // A sapling's tuft: a cluster of cards round the
                        // one voxel, which no leaf block draws.
                        if lodf <= 1.0 && tuft_wood(&at, px, py, pz, 1).is_some() {
                            let mut rng = hash3(wx, wy, wz, 53);
                            let mut rnd = || {
                                rng = crate::world::noise::hash32(rng.wrapping_add(0x9e37_79b9));
                                rng
                            };
                            let n = 6 + rnd() % 3;
                            for _ in 0..n {
                                let a = unit(rnd()) * std::f32::consts::TAU;
                                let rr = 1.3 * unit(rnd()).sqrt();
                                let mut off = [a.cos() * rr, (unit(rnd()) - 0.35) * 1.3, a.sin() * rr];
                                // Mirrored back into the chunk where it would
                                // fall behind it: a sprite can't sit there.
                                for k in [0, 2] {
                                    if [x, y, z][k] as f32 + 0.5 + off[k] < 0.05 {
                                        off[k] = -off[k];
                                    }
                                }
                                let mut p = [x as f32 + 0.5 + off[0], y as f32 + 0.5 + off[1], z as f32 + 0.5 + off[2]];
                                let h = rnd();
                                let s = (size.0 + (size.1 - size.0) * unit(h)) * 0.8;
                                let layer = layers[(h >> 4) as usize % layers.len()];
                                let tint = if layer::untinted(layer) || layer == layer::PALMETTO {
                                    0
                                } else if leaf_tint != 0 {
                                    leaf_tint
                                } else {
                                    m
                                };
                                let roll = if layer::upright(layer) { 0 } else { h >> 24 };
                                if layer::upright(layer) {
                                    p[1] -= s * (stretch - 1.0) * 0.5;
                                }
                                // Lit as the face it stands out from would be.
                                let (ax, ay, az) = (off[0].abs(), off[1].abs(), off[2].abs());
                                let d = if ay >= ax && ay >= az {
                                    if off[1] >= 0.0 { 2 } else { 3 }
                                } else if ax >= az {
                                    if off[0] >= 0.0 { 0 } else { 1 }
                                } else if off[2] >= 0.0 {
                                    4
                                } else {
                                    5
                                };
                                stalks.push(pack(p, tint, BILLBOARD, roll, s, s * stretch, h >> 16, layer | REACH, d));
                            }
                            continue;
                        }
                        for (d, n) in NORMALS.iter().enumerate() {
                            if at(px + n[0], py + n[1], pz + n[2]) != AIR {
                                continue;
                            }
                            // In a gap inside a crown drawn as leaf blocks: unseen.
                            if crate::mesh::in_leaf_block(v, smooth, px + n[0], py + n[1], pz + n[2]) {
                                continue;
                            }
                            let h = hash3(wx * 6 + d as i32, wy, wz, 31);
                            // Fewer underneath, where they would only be seen from below.
                            let c = if d == 3 { chance * 0.5 } else { chance };
                            if unit(h) >= c {
                                continue;
                            }
                            let h2 = crate::world::noise::hash32(h);
                            let mut p = [x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5];
                            for k in 0..3 {
                                let j = if n[k] == 0 { (unit(h2 >> (k * 8) as u32 | h2 << 7) - 0.5) * 0.7 } else { 0.0 };
                                p[k] += n[k] as f32 * 0.55 + j;
                            }
                            let s = size.0 + (size.1 - size.0) * unit(h2);
                            let layer = layers[(h2 >> 4) as usize % layers.len()];
                            // Flowers keep their own colour; leaves take the block's.
                            // A palm or tree fern's fronds (`palm frond`) use the
                            // palmetto picture, which is drawn in its own green
                            // as the herb wears it, not in the grey leaf
                            // pictures are drawn in for tinting: the frond's
                            // dark material over it came out black.
                            let tint = if layer::untinted(layer) || layer == layer::PALMETTO {
                                0
                            } else if leaf_tint != 0 {
                                leaf_tint
                            } else {
                                m
                            };
                            let roll = if layer::upright(layer) { 0 } else { h >> 24 };
                            if layer::upright(layer) {
                                // Hanging from its top: the longer card reaches further down.
                                p[1] -= s * (stretch - 1.0) * 0.5;
                            }
                            out.push(pack(p, tint, BILLBOARD, roll, s, s * stretch, h >> 16, layer, d as u32));
                        }
                    }
                    Rule::Herb(herb) => {
                        // Only the marker voxel standing on something grows the plant.
                        // A marker up in a plant (a flower head at a leaning
                        // cane's tip) may have air below it: it grows if it
                        // touches the plant anywhere in the 3x3x3 round it
                        // instead (a cane of tube bark is a corner-joined line,
                        // so its tip meets the head only at an edge or corner).
                        let below = at(px, py - 1, pz);
                        if below == m {
                            continue;
                        }
                        if below == AIR {
                            let held = (0..27).filter(|&k| k != 13).any(|k: isize| {
                                let o = at(px + k % 3 - 1, py + k / 3 % 3 - 1, pz + k / 9 - 1);
                                o != AIR && o != m && !marker(o)
                            });
                            if !held {
                                continue;
                            }
                        }
                        let h = hash3(wx, wy, wz, 41);
                        let mut rng = h;
                        let mut rnd = || {
                            rng = crate::world::noise::hash32(rng.wrapping_add(0x9e37_79b9));
                            unit(rng)
                        };
                        // Up in a plant, the root is the marker voxel's own
                        // floor: the ground search would find the terrain a
                        // voxel or two down and drop the sprites onto it.
                        let aloft = below == AIR || crate::world::material::tubes(below) || crate::world::material::rounds(below);
                        let ground = if smooth && !aloft {
                            ground_height_h(at, ch, px as f32 + 0.5, pz as f32 + 0.5, py as f32).unwrap_or(py as f32)
                        } else {
                            py as f32
                        };
                        let gy = ground - my0 as f32;
                        if let Herb::Stalk {
                            layer,
                            dry,
                            dry_share,
                            height,
                            aspect,
                        } = herb
                        {
                            let l = if rnd() < dry_share { dry } else { layer };
                            let hgt = height.0 + (height.1 - height.0) * rnd();
                            let p = [x as f32 + 0.5, gy - 0.1, z as f32 + 0.5];
                            let a = (rnd() * 256.0) as u32;
                            let sd = (rnd() * 255.0) as u32;
                            for turn in [0, 64] {
                                stalks.push(pack(p, 0, CARD, a + turn, hgt * aspect, hgt, sd, l | FADE_LEAF | STILL, 7));
                            }
                        } else if let Herb::Pads {
                            layer,
                            flower,
                            count,
                            spread,
                            size,
                            bloom,
                        } = herb
                        {
                            // Lily pads: flat leaves on the water over the bed,
                            // each turned its own way, now and then a bloom.
                            // The water's surface, not the bed, is the root
                            // the shader lays them on (FLOAT): one lookup
                            // for the patch, at its marker voxel. Never
                            // below the bed, so a pad is never buried.
                            let surface = {
                                let (mx, mz) = ((wx as f32 + 0.5) * scale, (wz as f32 + 0.5) * scale);
                                (water(mx, mz) / scale - origin[1] as f32).max(gy)
                            };
                            let n = count.0 + (rnd() * (count.1 - count.0 + 1) as f32) as u32;
                            for _ in 0..n.min(count.1) {
                                let ox = (rnd() - 0.5) * spread;
                                let oz = (rnd() - 0.5) * spread;
                                let p = [x as f32 + 0.5 + ox, surface, z as f32 + 0.5 + oz];
                                let s = size.0 + (size.1 - size.0) * rnd();
                                let a = (rnd() * 256.0) as u32;
                                let sd = (rnd() * 255.0) as u32;
                                out.push(pack(p, m, FLOAT, a, s, s, sd, layer | FADE_LEAF, 7));
                                if rnd() < bloom {
                                    out.push(pack(p, 0, FLOAT, a + 37, s * 0.45, s * 0.45, sd ^ 91, flower | FADE_LEAF, 7));
                                }
                            }
                        } else if let Herb::Rosettes { count, spread, size, spike } = herb {
                            // Water hyacinth: rosettes packed into a mat on
                            // the water over the bed, each lying on it and
                            // standing a little out of it, now and then
                            // with a flower spike. The standing cards are
                            // rooted just under the surface, so they rise
                            // out of the water rather than off it.
                            let surface = {
                                let (mx, mz) = ((wx as f32 + 0.5) * scale, (wz as f32 + 0.5) * scale);
                                (water(mx, mz) / scale - origin[1] as f32).max(gy)
                            };
                            let n = count.0 + (rnd() * (count.1 - count.0 + 1) as f32) as u32;
                            for _ in 0..n.min(count.1) {
                                // Packed toward the middle of the mat.
                                let ox = (rnd() + rnd() - 1.0) * spread;
                                let oz = (rnd() + rnd() - 1.0) * spread;
                                let p = [x as f32 + 0.5 + ox, surface, z as f32 + 0.5 + oz];
                                let s = size.0 + (size.1 - size.0) * rnd();
                                let a = (rnd() * 256.0) as u32;
                                let sd = (rnd() * 255.0) as u32;
                                out.push(pack(p, m, FLOAT, a, s, s, sd, layer::HYACINTH_MAT | FADE_LEAF, 7));
                                let stand = [p[0], surface - 0.25, p[2]];
                                let hgt = s * (0.8 + 0.25 * rnd());
                                for turn in [0, 64] {
                                    out.push(pack(stand, m, CARD, a + turn, s * 0.95, hgt, sd, layer::HYACINTH | FADE_LEAF, 7));
                                }
                                if rnd() < spike {
                                    let sh = hgt * (1.7 + 0.5 * rnd());
                                    for turn in [32, 96] {
                                        out.push(pack(stand, 0, CARD, a + turn, sh * 0.4, sh, sd ^ 77, layer::HYACINTH_SPIKE | FADE_LEAF, 7));
                                    }
                                }
                            }
                        } else if let Herb::Kelp(k) = herb {
                            kelp(&k, [x as f32 + 0.5, gy, z as f32 + 0.5], (origin[1] as f32 + gy) * scale, water((wx as f32 + 0.5) * scale, (wz as f32 + 0.5) * scale), scale, &mut rnd, out);
                        } else if let Herb::Clumps { layer, count, spread, height, aspect } = herb {
                            // Clumps of stems, each on a crossed pair of cards.
                            let n = count.0 + (rnd() * (count.1 - count.0 + 1) as f32) as u32;
                            for _ in 0..n.min(count.1) {
                                let ox = (rnd() - 0.5) * spread;
                                let oz = (rnd() - 0.5) * spread;
                                let p = [x as f32 + 0.5 + ox, gy, z as f32 + 0.5 + oz];
                                let hgt = height.0 + (height.1 - height.0) * rnd();
                                let a = (rnd() * 256.0) as u32;
                                let sd = (rnd() * 255.0) as u32;
                                // Herb layers are painted in their own colours;
                                // the grey leaf sprays (a flower head up in a
                                // shrub) take the marker material's.
                                let tint = if layer == layer::SAGE || layer == layer::NEEDLES { m } else { 0 };
                                for turn in [0, 64] {
                                    out.push(pack(p, tint, CARD, a + turn, hgt * aspect, hgt, sd, layer | FADE_LEAF, 7));
                                }
                            }
                        } else {
                            // A shuttlecock of 8 to 12 fronds, the inner ones steeper.
                            let n = 8 + (rnd() * 5.0) as u32;
                            let a0 = rnd();
                            for k in 0..n {
                                let heading = a0 + (k as f32 + 0.4 * rnd()) / n as f32;
                                let a = ((heading.rem_euclid(1.0)) * 256.0) as u32;
                                let len = 3.2 + 1.8 * rnd();
                                let rise = 42 + (rnd() * 14.0) as u32;
                                let p = [x as f32 + 0.5, gy + 0.15, z as f32 + 0.5];
                                let word3 = layer::FROND | 7 << 8 | rise << 12;
                                out.push(pack_ext(p, m, ARCH, a, len * 0.32, len, rnd().to_bits() >> 16, word3));
                            }
                        }
                    }
                    Rule::Branches { chance, size } => {
                        // A sapling's tuft: a whorl of sprays round the stem,
                        // their reach told by how far out the tuft stands
                        // (world/flora.rs `sprite_crown`), or over the stem's
                        // top, its leader.
                        if let Some((w, dist)) = if lodf <= 1.0 { tuft_wood(&at, px, py, pz, 6) } else { None } {
                            let mut rng = hash3(wx, wy, wz, 59);
                            let mut rnd = || {
                                rng = crate::world::noise::hash32(rng.wrapping_add(0x9e37_79b9));
                                rng
                            };
                            let spray = |out: &mut Vec<Quad>, root: [f32; 3], a: f32, len: f32, droop: u32, seed: u32| {
                                let a = (a.rem_euclid(1.0) * 256.0) as u32;
                                for plane in 0..2u32 {
                                    let wd = if plane == 0 { len * 0.8 } else { len * 0.65 };
                                    out.push(pack_ext(root, m, SPRAY, a, wd, len, seed, layer::NEEDLES | plane << 11 | droop << 12 | REACH));
                                }
                            };
                            // The leader's tuft caps the stem: no wood beside
                            // it or over it. A whorl's stands two voxels or
                            // more out (flora.rs), though where the stem
                            // leans a voxel nearer it can touch.
                            let capped = (0..18isize).all(|k| !wood(at(px + k % 3 - 1, py + k / 9, pz + k / 3 % 3 - 1)));
                            if !(capped && dist < 1.9) {
                                // The stem's voxel, which flora.rs keeps on
                                // the far side of the tuft from the chunk's
                                // low corner, so it is never behind it.
                                let root = [((w[0] - m0) as f32 + 0.5).max(0.0), y as f32 + 0.5, ((w[2] - m0) as f32 + 0.5).max(0.0)];
                                let len0 = 1.5 * (dist.max(2.0) - 2.0) + 2.2;
                                let n = 6 + rnd() % 2;
                                let a0 = unit(rnd());
                                for k in 0..n {
                                    let a = a0 + (k as f32 + 0.35 * unit(rnd())) / n as f32;
                                    let len = len0 * (0.8 + 0.4 * unit(rnd()));
                                    let droop = 6 + rnd() % 11;
                                    spray(&mut stalks, root, a, len, droop, rnd() >> 24);
                                }
                                // A ring of short ones a little higher,
                                // between the whorl's: the twigs that fill a
                                // young fir between its tiers.
                                let up = [root[0], root[1] + 0.9, root[2]];
                                for k in 0..3 {
                                    let len = len0 * (0.45 + 0.2 * unit(rnd()));
                                    spray(&mut stalks, up, a0 + (k as f32 + 0.5) / 3.0, len, 4 + rnd() % 8, rnd() >> 24);
                                }
                                // And sprigs facing the camera round the
                                // whorl, which give it some depth from the
                                // side, where every spray is edge-on.
                                for k in 0..3 {
                                    let a = (a0 + (k as f32 + 0.25) / 3.0) * std::f32::consts::TAU;
                                    let r = len0 * (0.35 + 0.2 * unit(rnd()));
                                    let p = [(root[0] + a.cos() * r).max(0.05), root[1] + 0.15, (root[2] + a.sin() * r).max(0.05)];
                                    let s = (len0 * 0.65).max(1.3);
                                    let h = rnd();
                                    stalks.push(pack(p, m, BILLBOARD, h >> 24, s, s, h >> 16, layer::NEEDLES | REACH, 2));
                                }
                            } else {
                                // Two stiff cards straight up, and a few short
                                // sprays round their foot.
                                let root = [x as f32 + 0.5, y as f32, z as f32 + 0.5];
                                let hgt = 2.2 + 1.2 * unit(rnd());
                                let a = rnd() & 255;
                                for turn in [0, 64] {
                                    stalks.push(pack(root, m, CARD, a + turn, hgt * 0.45, hgt, rnd() >> 24, layer::NEEDLES | FADE_LEAF | STILL | REACH, 7));
                                }
                                let a0 = unit(rnd());
                                for k in 0..3 {
                                    let len = 1.2 + 0.6 * unit(rnd());
                                    spray(&mut stalks, root, a0 + k as f32 / 3.0, len, 12 + rnd() % 10, rnd() >> 24);
                                }
                            }
                            continue;
                        }
                        // Sides only: a conifer reads as tiers of level branches.
                        for d in [0usize, 1, 4, 5] {
                            let n = NORMALS[d];
                            if at(px + n[0], py, pz + n[2]) != AIR {
                                continue;
                            }
                            // In a gap inside a crown drawn as leaf blocks: unseen.
                            if crate::mesh::in_leaf_block(v, smooth, px + n[0], py, pz + n[2]) {
                                continue;
                            }
                            let h = hash3(wx * 6 + d as i32, wy, wz, 37);
                            if unit(h) >= chance {
                                continue;
                            }
                            let h2 = crate::world::noise::hash32(h);
                            // Root well inside the face, so only the outer part of
                            // the branch shows past the rounded crown.
                            let mut p = [x as f32 + 0.5, y as f32 + 0.3 + 0.4 * unit(h2 >> 3), z as f32 + 0.5];
                            p[0] -= n[0] as f32 * 0.15;
                            p[2] -= n[2] as f32 * 0.15;
                            // Branches are longer lower in the crown: count crown above.
                            let above = (1..=6).take_while(|&k| at(px, py + k, pz) == m || at(px - n[0], py + k, pz - n[2]) == m).count();
                            // Heading: the face normal, turned up to 35 degrees either way.
                            let base = (n[2] as f32).atan2(n[0] as f32);
                            let yaw = base + (unit(h2) - 0.5) * 1.2;
                            let a = ((yaw / std::f32::consts::TAU).rem_euclid(1.0) * 256.0) as u32;
                            let len = (size.0 + (size.1 - size.0) * unit(h2 << 9 | h2 >> 23)) * (0.7 + 0.08 * above as f32);
                            let droop = 10 + (unit(h2 << 17 | h2 >> 15) * 10.0) as u32 + 2 * above as u32;
                            for plane in 0..2u32 {
                                let w = if plane == 0 { len * 0.8 } else { len * 0.5 };
                                let word3 = layer::NEEDLES | (d as u32) << 8 | plane << 11 | droop << 12;
                                out.push(pack_ext(p, m, SPRAY, a, w, len, h >> 16, word3));
                            }
                        }
                    }
                }
            }
        }
    }
    let (n_fill, n_grass, n_patch, n_stalk) = (fill.len() as u32, grass.len() as u32, patches.len() as u32, stalks.len() as u32);
    if n_fill + n_grass + n_patch + n_stalk > 0 {
        let rest = std::mem::take(out);
        out.reserve(fill.len() + grass.len() + rest.len() + stalks.len() + patches.len());
        out.extend(fill);
        out.extend(grass);
        out.extend(rest);
        out.extend(stalks);
        out.extend(patches);
    }
    (n_fill, n_grass, n_patch, n_stalk)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every library material that grew sprites by its name still grows the
    /// same ones by its `sprites` entry. Run once when the entries were
    /// written; kept ignored, since a material may now choose differently
    /// from what its name would have said (`guess`), which is the point.
    /// `SPRITES_GUESS=out.tsv` also writes name, rule and shape per material.
    #[test]
    #[ignore]
    fn sprites_entries_match_what_names_chose() {
        let _table = crate::world::matlib::table_lock();
        let (lib, _) = crate::library::Library::load(&crate::library::data_root());
        let upper = |n: &str| n.to_uppercase().replace('_', " ");
        if let Some(p) = lur_base::knob::SPRITES_GUESS.get() {
            let mut out = String::new();
            for m in lib.materials.iter().filter(|m| m.coat_of.is_none()) {
                let g = guess(&upper(&m.name));
                out += &format!(
                    "{}	{}	{}
",
                    m.name,
                    g.map_or("", |g| g.0),
                    g.and_then(|g| g.1).unwrap_or("")
                );
            }
            std::fs::write(p, out).unwrap();
            return;
        }
        // A material has a voxel id only in a world that reaches it, so go
        // world by world; between them they reach every material in use.
        let mut wrong = Vec::new();
        let mut seen = 0;
        for w in crate::worldload::folders().into_iter().filter(|w| w != "random") {
            let (lib, _) = crate::worldload::library_for(&crate::worldload::WorldFiles::read(&w));
            for m in lib.materials.iter().filter(|m| m.id != 0) {
                let name = crate::world::matlib::name(m.id).unwrap();
                let (was, now) = (format!("{:?}", rule_for(m.id, guess(name))), format!("{:?}", library_rule(m.id)));
                if was != now {
                    wrong.push(format!("{w} {}: by name {was}, by entry {now}", m.name));
                }
                seen += 1;
            }
        }
        assert!(seen > 0);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// A pad lies on the water the world has at that spot, not on the sea:
    /// the surface goes into the sprite's root (foliage.wgsl kind FLOAT
    /// lays the leaf on it), so a lake or a river two metres above sea
    /// level carries its lilies two metres up.
    #[test]
    fn lily_pads_lie_on_the_water_over_their_bed() {
        // The fixture library, which has a floating material and gives
        // every material an id (fixture.rs). The lock is held until the
        // pads have been laid: the table is one per process, and another
        // test installing another world mid-test takes this id's meaning
        // away (`matlib::table_lock`).
        let (_lib, _table) = crate::fixture::installed();
        let lily = crate::world::matlib::LIB_IDS.map(|m| m as Mat)
            .find(|&m| crate::world::matlib::has(m, crate::world::matlib::flag::FLOATING))
            .expect("the library has a floating plant in it");
        let mut v: Box<[Mat; PAD3]> = vec![AIR; PAD3].into_boxed_slice().try_into().unwrap();
        // A bed at the bottom of the chunk with the marker standing on it.
        for z in 0..PAD {
            for x in 0..PAD {
                for y in 0..MY + 4 {
                    v[pidx(x, y, z)] = DIRT;
                }
                v[pidx(x, MY + 4, z)] = lily;
            }
        }
        let scale = crate::world::gen::VOXEL;
        // The chunk starts at 0 m, the bed is at 1 m, the lake surface 3 m up.
        let level = 3.0f32;
        let mut out = Vec::new();
        scatter(&v, false, None, [0, 0, 0], scale, false, &|_, _| level, &|_, _| 0.5, &|_, _| None, &mut out);
        let pads: Vec<f32> = out.iter().filter(|q| (q[1] >> 8) & 255 == FLOAT).map(|q| (((q[0] >> 20) & 2047) as f32 / 16.0 - 2.0) * scale).collect();
        assert!(!pads.is_empty(), "no pads were laid at all");
        for y in &pads {
            assert!((y - level).abs() < 0.05, "a pad lies at {y} m and the water is at {level} m");
        }
    }

    fn meadow() -> Box<[Mat; PAD3]> {
        let mut v: Box<[Mat; PAD3]> = vec![AIR; PAD3].into_boxed_slice().try_into().unwrap();
        for y in 0..MY + 8 {
            for z in 0..PAD {
                for x in 0..PAD {
                    v[pidx(x, y, z)] = if y + 1 == MY + 8 { GRASS } else { DIRT };
                }
            }
        }
        v
    }

    #[test]
    fn grass_grows_tufts_on_its_surface() {
        let v = meadow();
        let mut out = Vec::new();
        scatter(&v, true, None, [0, 0, 0], crate::world::gen::VOXEL, false, &|_, _| f32::MIN, &|_, _| 0.5, &|_, _| None, &mut out);
        assert!(out.len() > 100, "{} sprites", out.len());
        for q in &out {
            let y = (q[0] >> 20) as f32 / 16.0 - 2.0;
            // The ground top is at chunk level 8; flat ground, so tufts stand on
            // it and far cover cards are sunk a little into it.
            let sunk = if q[3] & (3 << 18) == FADE_FAR { 0.4 } else { 0.0 };
            assert!((y - 8.0 + sunk).abs() < 0.07, "tuft base at {y}");
        }
    }

    #[test]
    fn grass_comes_back_in_runs_by_draw_distance() {
        let v = meadow();
        let mut out = Vec::new();
        // A spot where the meadow is tall and long grass grows, and one where it doesn't.
        for origin in [[0, 0, 0], [640, 0, 320], [-900, 0, 1500]] {
            let (n_fill, n_grass, n_patch, _) = scatter(&v, true, None, origin, crate::world::gen::VOXEL, false, &|_, _| f32::MIN, &|_, _| 0.5, &|_, _| None, &mut out);
            assert!(n_fill > 0 && n_grass > 0 && n_patch > 0, "{n_fill} fill, {n_grass} grass, {n_patch} patches at {origin:?}");
            assert_eq!((n_fill + n_grass + n_patch) as usize, out.len(), "nothing but grass on a meadow");
            // At most one far cover card per cell, and a chunk holds
            // (32 / PATCH_CELL)^2 of them.
            let cells = (32 / PATCH_CELL) * (32 / PATCH_CELL);
            assert!(n_patch <= cells as u32, "{n_patch} patches, {cells} cells");
            for (i, q) in out.iter().enumerate() {
                let fade = q[3] & (3 << 18);
                let i = i as u32;
                let want = if i < n_fill {
                    FADE_NEAR
                } else if i < n_fill + n_grass {
                    FADE_GRASS
                } else {
                    FADE_FAR
                };
                assert_eq!(fade, want, "sprite {i}");
            }
        }
    }

    /// Litter on a forest floor lies on the ground (a hair over it) or
    /// stands in it (a hair under), in patches: some of a big square has
    /// none and some has plenty.
    #[test]
    fn litter_lies_on_the_ground() {
        assert_eq!(LITTER_KINDS[12].name, "shells");
        assert_eq!(LITTER_KINDS[13].name, "wrack");
        let _table = crate::world::matlib::table_lock();
        let _ = crate::worldload::library_for(&crate::worldload::WorldFiles::read("hemlow"));
        let floor = crate::world::matlib::id_of("forest_floor").expect("hemlow reaches forest_floor");
        assert!(!crate::world::matlib::scatter(floor).is_empty(), "forest_floor has no scatter");
        let mut v = meadow();
        for z in 0..PAD {
            for x in 0..PAD {
                v[pidx(x, MY + 7, z)] = floor;
            }
        }
        let mut out = Vec::new();
        let mut counts = Vec::new();
        for i in 0..24 {
            let origin = [i * 32 * 7, 0, (i % 5) * 32 * 11];
            scatter(&v, true, None, origin, crate::world::gen::VOXEL, false, &|_, _| f32::MIN, &|_, _| 0.5, &|_, _| None, &mut out);
            let litter: Vec<&Quad> = out.iter().filter(|q| (q[1] >> 8) & 255 == LITTER).collect();
            for q in &litter {
                let y = ((q[0] >> 20) & 2047) as f32 / 16.0 - 2.0;
                let stand = (q[3] >> 8) & 1 == 1;
                let want = if stand { 8.0 - 0.12 } else { 8.0 + 0.12 };
                // Later pieces of a flat spot lie a 1/16 step over the one before.
                let steps = if stand { 0.0 } else { 2.0 / 16.0 };
                assert!(y > want - 0.07 && y < want + steps + 0.07, "litter at {y}, stand {stand}");
                if !stand {
                    assert_eq!((q[3] >> 10) & 127, 64, "flat ground, but a slope");
                }
            }
            counts.push(litter.len());
        }
        let (lo, hi) = (*counts.iter().min().unwrap(), *counts.iter().max().unwrap());
        assert!(hi > 20 && lo * 3 < hi, "litter per chunk {counts:?}");
    }

    #[test]
    fn covered_grass_grows_nothing() {
        let mut v = meadow();
        for z in 0..PAD {
            for x in 0..PAD {
                v[pidx(x, MY + 8, z)] = PLANKS;
            }
        }
        let mut out = Vec::new();
        scatter(&v, false, None, [0, 0, 0], crate::world::gen::VOXEL, false, &|_, _| f32::MIN, &|_, _| 0.5, &|_, _| None, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn pine_grows_level_branches_from_its_sides() {
        let mut v: Box<[Mat; PAD3]> = vec![AIR; PAD3].into_boxed_slice().try_into().unwrap();
        for i in 0..8 {
            v[pidx(M + 4 * i, MY + 10, M + 5)] = PINE;
        }
        let mut out = Vec::new();
        scatter(&v, false, None, [0, 0, 0], crate::world::gen::VOXEL, false, &|_, _| f32::MIN, &|_, _| 0.5, &|_, _| None, &mut out);
        assert!(!out.is_empty());
        for q in &out {
            assert_eq!(q[1] >> 8 & 255, SPRAY);
            let d = q[3] >> 8 & 7;
            assert!(d != 2 && d != 3, "a branch on face {d}");
        }
        // One flat and one upright card per branch.
        assert_eq!(out.iter().filter(|q| q[3] >> 11 & 1 == 0).count() * 2, out.len());
    }

    #[test]
    fn a_leaf_block_grows_clusters_outward() {
        let mut v: Box<[Mat; PAD3]> = vec![AIR; PAD3].into_boxed_slice().try_into().unwrap();
        let mut out = Vec::new();
        // Many single leaf blocks, so the hash lets some faces through.
        for i in 0..8 {
            v[pidx(M + 4 * i, MY + 10, M + 5)] = LEAVES;
        }
        scatter(&v, false, None, [0, 0, 0], crate::world::gen::VOXEL, false, &|_, _| f32::MIN, &|_, _| 0.5, &|_, _| None, &mut out);
        assert!(!out.is_empty());
        for q in &out {
            assert_eq!(q[1] >> 8 & 255, BILLBOARD);
            let y = (q[0] >> 20) as f32 / 16.0 - 2.0;
            assert!((9.5..=11.5).contains(&y), "cluster at {y}");
        }
    }
}

#[cfg(test)]
mod flower_tests {
    use super::*;

    /// Prairie grass should flower about 15% more than a plain meadow, counted
    /// over a big square with the meadow's own tall-grass noise.
    #[test]
    fn bloom_is_only_on_meadows() {
        // Sand grows no flowers; a meadow grass grows them somewhere.
        assert_eq!((0..50).map(|i| bloom_at(SAND, i as f32 * 3.1, 7.0)).fold(0.0f32, f32::max), 0.0);
        let meadow = (1..crate::world::matlib::id_end() as Mat).find(|&m| matches!(rule_of(m), Some(Rule::Ground { meadow: true, .. })));
        if let Some(m) = meadow {
            let most = (0..400).map(|i| bloom_at(m, (i % 20) as f32 * 9.0, (i / 20) as f32 * 9.0)).fold(0.0f32, f32::max);
            assert!(most > 0.02 && most <= 1.0, "{most}");
        }
    }

    #[test]
    fn prairie_flower_share() {
        let (mut plain, mut prairie, mut n, mut fields) = (0u32, 0u32, 0u32, 0u32);
        let mut colours = [0u32; layer::COUNT as usize];
        for z in 0..1600 {
            for x in 0..1600 {
                let (fx, fz) = (x as f32, z as f32);
                let nn = perlin2(fx * 0.018, fz * 0.018, 501) * 0.7 + perlin2(fx * 0.07, fz * 0.07, 502) * 0.3;
                let tall = smoothstep(-0.15, 0.3, nn);
                let pick = unit(hash3(x, 0, z, 99));
                plain += flower(fx, fz, tall, pick, false).is_some() as u32;
                if let Some(l) = flower(fx, fz, tall, pick, true) {
                    prairie += 1;
                    colours[l as usize] += 1;
                }
                fields += (perlin2(fx * 0.009, fz * 0.009, 507) > FIELD.0) as u32;
                n += 1;
            }
        }
        let ratio = prairie as f32 / plain as f32;
        eprintln!(
            "plain {:.4} prairie {:.4} ratio {ratio:.3} field ground {:.3} colours w/b/y/r {:?}",
            plain as f32 / n as f32,
            prairie as f32 / n as f32,
            fields as f32 / n as f32,
            [3, 4, 16, 17].map(|l| colours[l])
        );
        assert!((1.08..1.25).contains(&ratio), "ratio {ratio}");
    }
}
