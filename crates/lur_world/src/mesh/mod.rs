//! Greedy mesher. Turns a padded voxel array (see gen.rs for the margins) into
//! packed quads, grouped by face direction so the renderer can skip directions
//! that face away from the camera.
//!
//! The packed quad layout is in mesh/quad.rs.
//!
//! Face directions: 0 +X, 1 -X, 2 +Y, 3 -Y, 4 +Z, 5 -Z. For each, the (u, v) axes are
//! chosen so u x v points along the face normal and corners (0,0),(1,0),(1,1),(0,1)
//! wind counter-clockwise seen from outside. The shader uses the same table.
//!
//! Slopes. With `smooth` on, small steps in the ground become even slopes. Each
//! corner of a ground surface moves up or down, by at most a voxel, to the mean
//! height of the ground surfaces in the 4x4 block of columns around it, counting
//! only surfaces within four levels. A staircase rising one voxel every four
//! columns, every column, or two every column comes out as a straight incline.
//! Side faces move their edges to match: the top edge to the ground above, the
//! bottom edge to the ground below, and the middle edge of a two-voxel riser
//! between the two, so risers close up. The answer depends only on the corner
//! and the surface height, so every face that shares a corner moves it to the
//! same place. Cliffs, trees, planks and brick keep their square edges.
//!
//! Blends. Also with `smooth` on, a ground top face beside other ground carries
//! that material and, per corner, the share of it among the four columns at
//! that corner. The shader draws whichever material wins against a noisy
//! threshold, so a grass and sand border runs smooth and wavy instead of in
//! voxel steps. Two neighbouring faces see the same shares from opposite sides.
//!
//! Trees. Corners of tree faces (bark and leaves) whose eight surrounding
//! voxels are all tree or air are placed by surface nets: at the mean of the
//! points where the tree's surface crosses the edges between those eight voxel
//! centres. Canopies become rounded faceted blobs and trunks octagons. The
//! position depends only on the eight voxels, so the surface stays closed. A
//! corner with ground among its eight stays square, so a trunk meets the
//! sloped ground exactly; the bark just above it rounds like the rest.
//!
//! Leaf blocks. In full-detail chunks, foliage (`block_leaf`) is not meshed
//! voxel by voxel: `leaf_blocks` groups the voxels into 0.5 m cells, takes a
//! cell with at least `BLOCK_MIN` leaf voxels of its eight as leaves, and
//! meshes that grid the way trees are rounded (surface nets on the cell
//! grid), one 2x2 quad a cell face. Crowns were 85-90% of all drawn quads;
//! this draws about a quarter as many for the same crown. Each face is lit by
//! the crown's smoothed shape rather than its facets (`quad::normal_bits`),
//! as rounded foliage is at coarser detail too. Bark is meshed as if the
//! leaves weren't there, so no gap can open where a limb enters a crown;
//! only bark buried a whole cell deep in leaves makes no faces, since
//! nothing can see it (`deep_leaves`). The voxels
//! themselves stay 0.25 m: collision, digging and the leaf sprites use them.
//! Chunks of the next level (0.5 m voxels, 128-256 m away at the default
//! detail radius) draw 1 m blocks the same way. Leaf sprites that would sit
//! inside a block are left out (`in_leaf_block`).
//! `VOXEL_LEAF_BLOCKS=0` meshes leaves voxel by voxel, for comparisons.
//!
//! Leaning stems. A thin stem that leans off an axis is drawn as a slanted
//! tube fitted through its voxels instead of their faces (mesh/lean.rs).
//!
//! A blended or rounded quad is always 1x1 (a leaf block's 2x2). A sloped
//! ground top merges only with tops in its own plane (`plane_merge_at`;
//! `VOXEL_PLANE_MERGE=0` turns it off); other sloped quads are 1x1. Each direction's group
//! keeps its tilted quads (sloped or rounded) at the end; `tilted` counts them,
//! so the renderer can draw just those where a tilted face might show.

mod lean;
#[cfg(test)]
mod ground_count;
pub use lean::{Thread, THREAD_MAX_R};
pub mod decimate;
pub mod quad;
pub mod sprites;
mod corners;
mod leaf_blocks;
#[cfg(test)]
mod mesh_bench;
mod palette;
mod rounding;
#[cfg(test)]
mod tests;
mod tubes;

pub(crate) use corners::{crisp_order, crisp_thin};
pub use corners::{ground_corner, ground_height_h, ground_height_with};
use corners::*;
pub use leaf_blocks::in_leaf_block;
use leaf_blocks::*;
pub use palette::Palette;
use rounding::*;
use tubes::*;

use crate::world::material::Mat;
use crate::world::gen::{M, MY, PAD, PAD3, PADY};
use crate::world::material::{rounds, smooths, tubes, AIR};

/// (normal axis, sign, u axis, v axis); axes 0 = x, 1 = y, 2 = z.
pub const DIRS: [(usize, i32, usize, usize); 6] = [(0, 1, 1, 2), (0, -1, 2, 1), (1, 1, 2, 0), (1, -1, 0, 2), (2, 1, 0, 1), (2, -1, 1, 0)];

pub use quad::Quad;

/// Unit normal of face direction `d` (0 +X, 1 -X, 2 +Y, 3 -Y, 4 +Z, 5 -Z).
pub fn dir_normal(d: usize) -> glam::Vec3 {
    use glam::Vec3;
    match d {
        0 => Vec3::X,
        1 => Vec3::NEG_X,
        2 => Vec3::Y,
        3 => Vec3::NEG_Y,
        4 => Vec3::Z,
        _ => Vec3::NEG_Z,
    }
}

#[derive(Default, Clone)]
pub struct Mesh {
    pub quads: Vec<Quad>,
    /// Number of quads for each direction, in order; quads are stored grouped.
    pub dir_counts: [u32; 6],
    /// Each group is [flat quads | rounded tree quads | sloped ground quads].
    /// Rounded quads stay in their own direction's group, so the shadow pass
    /// can draw trees as their square voxel faces (a performance compromise:
    /// see GUIDE.md). Sloped quads go to the group of the axis their
    /// triangles face most. Both tilted sections are sorted by how far their
    /// quads lean from the group's axis (see LEANS): `tails[c][g]` counts the
    /// sloped quads at the end of group g leaning more than LEANS[c - 1] (all
    /// of them for c = 0), and `rtails[c][g]` the same for the rounded section,
    /// which ends where the sloped one starts. Each quad decodes by its own
    /// direction.
    pub tails: [[u32; 6]; LEANS.len() + 1],
    pub rtails: [[u32; 6]; LEANS.len() + 1],
    /// Grass, flowers and leaf clusters (see sprites.rs), uploaded after the
    /// face groups. Only full-detail chunks have them.
    pub sprites: Vec<Quad>,
    /// The first `sprite_fill` sprites are fill tufts drawn only near the
    /// camera, the next `sprite_grass` the rest of the grass (sprites::scatter).
    pub sprite_fill: u32,
    pub sprite_grass: u32,
    /// The last `sprite_patch` are the far grass patches; just before them,
    /// `sprite_stalk` flower stalks that stay full size out to
    /// foliage::STALK_FADE.
    pub sprite_patch: u32,
    pub sprite_stalk: u32,
    /// Faces of see-through voxels (window glass: `flag::SEE_THROUGH`),
    /// uploaded after the sprites and drawn blended over everything solid.
    /// The face groups mesh these voxels as air, so what stands behind a
    /// window is drawn and the sun shines in through it.
    pub glass: Vec<Quad>,
    /// The materials of the quads and sprites: their material fields are
    /// 8-bit indices into this, and the shaders read the ids back from the
    /// copy uploaded with the chunk (render/mod.rs).
    pub palette: Palette,
}

impl Mesh {
    /// Put the sprites' tints in the palette: `sprites::scatter` leaves each
    /// tint's id in word1's top half.
    pub fn index_sprites(&mut self) {
        for q in &mut self.sprites {
            let l = self.palette.index((q[1] >> 16) as Mat);
            q[1] = (q[1] & 0xff00) | l;
        }
    }

    /// The quads with their material fields turned back into ids, each cut
    /// to a byte: what a mesh held before palettes. For tests and the
    /// `--profile-gen` hash, which match older builds while every id is
    /// below 256.
    pub fn quads_by_id(&self) -> Vec<Quad> {
        let id = |l: u32| self.palette.id(l & 255) as u32 & 255;
        let mut out = self.quads.clone();
        for q in &mut out {
            q[1] = q[1] & !255 | id(q[1]);
            if !quad::rounded(q) {
                // The blend material, or a crisp border's low one.
                q[2] = q[2] & !(255 << 16) | id(q[2] >> 16) << 16;
                if q[3] & 255 != 0 {
                    q[2] = q[2] & !(255 << 24) | id(q[2] >> 24) << 24;
                    q[3] = q[3] & !255 | id(q[3]);
                }
            }
        }
        out
    }

    /// The sprites with their tints turned back into ids, as `quads_by_id`.
    pub fn sprites_by_id(&self) -> Vec<Quad> {
        let mut out = self.sprites.clone();
        for q in &mut out {
            q[1] = q[1] & !255 | self.palette.id(q[1] & 255) as u32 & 255;
        }
        out
    }
}

/// Lean classes of tilted quads: (cos, tan) of the largest lean in each. A
/// quad leaning past the last is "wild" and always drawn.
pub const LEANS: [(f32, f32); 4] = [(0.966, 0.27), (0.9, 0.49), (0.766, 0.84), (0.578, 1.42)];

/// Corners of a quad in voxel units within its chunk, winding order.
fn quad_corners(q: &Quad) -> [[f32; 3]; 4] {
    let p = quad::pos(q).map(|c| c as f32);
    let d = quad::dir(q);
    let (w, h) = quad::size(q);
    let (w, h) = (w as f32, h as f32);
    let rounded = quad::rounded(q);
    let packed = quad::round_bits(q);
    let sx = |v: u64, n: u32| ((v << (64 - n)) as i64 >> (64 - n)) as f32;
    let (na, sign, ua, va) = DIRS[d];
    [0usize, 1, 2, 3].map(|k| {
        let mut c = p;
        if sign > 0 {
            c[na] += 1.0;
        }
        c[ua] += if k == 1 || k == 2 { w } else { 0.0 };
        c[va] += if k >= 2 { h } else { 0.0 };
        if rounded {
            let b = packed >> (16 * k);
            let s = quad::round_scale(q) / 16.0;
            [c[0] + sx(b & 31, 5) * s, c[1] + sx(b >> 5 & 63, 6) * s, c[2] + sx(b >> 11 & 31, 5) * s]
        } else {
            [c[0], c[1] + sx((q[2] >> (4 * k)) as u64 & 15, 4) / 4.0, c[2]]
        }
    })
}

/// Group, section (0 flat, 1 rounded, 2 sloped) and lean class (0 for flat,
/// then 1 + the index into LEANS, or LEANS.len() + 1 for wild) of a quad.
fn classify(q: &Quad) -> (usize, u8, u8) {
    let d = quad::dir(q);
    if !tilted(q) {
        return (d, 0, 0);
    }
    let rounded = quad::rounded(q);
    let c = quad_corners(q);
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let unit = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l > 1e-6 {
            Some(v.map(|x| x / l))
        } else {
            None
        }
    };
    // The shader splits sloped and rounded quads into (0, 1, 2) and (0, 2, 3).
    let t1 = unit(cross(sub(c[1], c[0]), sub(c[2], c[0])));
    let t2 = unit(cross(sub(c[2], c[0]), sub(c[3], c[0])));
    let both = [t1, t2];
    let tris = || both.iter().flatten();
    if tris().next().is_none() {
        return (d, 1 + (!rounded) as u8, LEANS.len() as u8 + 1);
    }
    let mean = tris().fold([0.0; 3], |a, n| [a[0] + n[0], a[1] + n[1], a[2] + n[2]]);
    // Dominant axis of the mean normal, keeping the quad's own on a tie.
    let along = |g: usize| {
        let (na, sign, _, _) = DIRS[g];
        mean[na] * sign as f32
    };
    let g = if rounded {
        d
    } else {
        (0..6).fold(d, |best, g| if along(g) > along(best) + 1e-4 { g } else { best })
    };
    let (na, sign, _, _) = DIRS[g];
    let cos = tris().map(|n| n[na] * sign as f32).fold(1.0f32, f32::min);
    let class = 1 + LEANS.iter().take_while(|(c, _)| cos < *c).count() as u8;
    (g, 1 + (!rounded) as u8, class)
}

#[inline]
fn vertex_ao(s1: bool, s2: bool, c: bool) -> u32 {
    if s1 && s2 {
        0
    } else {
        3 - (s1 as u32 + s2 as u32 + c as u32)
    }
}

/// Index step for one voxel along an axis in the padded array (x, y, z).
const STRIDE: [isize; 3] = [1, (PAD * PAD) as isize, PAD as isize];
/// Padded coordinates of chunk voxel (0, 0, 0).
const OFF: [isize; 3] = [M as isize, MY as isize, M as isize];
const DY: isize = STRIDE[1];

#[inline]
fn idx(x: isize, y: isize, z: isize) -> usize {
    (y * DY + z * PAD as isize + x) as usize
}

/// Large buffers the mesher reuses from one chunk to the next on the same
/// worker thread. Allocating them fresh for every chunk on all workers at once
/// is the pattern that stalled the main thread before (see gen.rs GenScratch).
#[derive(Default)]
struct Pool {
    memo: Vec<i8>,
    rmemo: Vec<u16>,
    surf: Vec<[u8; SURF]>,
    surf_n: Vec<u8>,
    dens: Vec<u8>,
    dens_tmp: Vec<u8>,
    keys: Vec<u16>,
    quads: Vec<Quad>,
    marked: Vec<Mat>,
}

thread_local! {
    static POOL: std::cell::RefCell<Pool> = std::cell::RefCell::new(Pool::default());
}

/// A pooled buffer cleared and filled with `fill` to length `n`.
fn pooled<T: Clone>(slot: impl FnOnce(&mut Pool) -> &mut Vec<T>, n: usize, fill: T) -> Vec<T> {
    let mut v = POOL.with(|p| std::mem::take(slot(&mut p.borrow_mut())));
    v.clear();
    v.resize(n, fill);
    v
}

/// A sloped or rounded quad: its plane may face away from its direction.
pub fn tilted(q: &Quad) -> bool {
    quad::slope_bits(q) != 0 || quad::rounded(q)
}

/// Whether the voxels are a chunk of the world or an entity's model.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeshKind {
    /// Voxels are materials. The terrain's content rules apply (herb markers
    /// mesh as air, foliage may be drawn as leaf blocks), the mesh gets a
    /// palette of its own and sloped ground tops merge in their planes.
    Terrain,
    /// Voxels are palette slots, kept as they are in the mesh: a model's
    /// shader reads them as slots. None of the terrain's content rules, and
    /// its threads match its own palette voxels.
    Model,
}

/// How to mesh a padded voxel array (`mesh`). The default is a terrain chunk
/// at full detail with slopes on and nothing else known about it.
#[derive(Clone, Copy)]
pub struct MeshOpts<'a> {
    pub kind: MeshKind,
    /// Slopes, blends and rounding (see the module notes). For a model, its
    /// stepped edges bevelled into slopes as a built thing's, for the
    /// materials `world::matlib::with_model_bevel` has marked.
    pub smooth: bool,
    /// Merge equal faces into larger quads. Off only in tests that want one
    /// quad a face.
    pub merge: bool,
    /// Draw slab materials half height. Terrain only so far: a model's
    /// voxels are palette slots, not materials.
    pub slabs: bool,
    /// Each padded column's true ground height in voxels (PAD x PAD,
    /// z-major, in the padded array's coordinates), for even slopes.
    pub colh: Option<&'a [f32]>,
    /// Mesh foliage as leaf blocks of 2x2x2 voxels (the two finest levels;
    /// see the module notes), when slopes are on.
    pub leaf_blocks: bool,
    /// The threads that pass through the chunk (thin stems whose line is
    /// known, from `Generator::threads`, or a model's rods, from
    /// `models::Grid::rod`): they are drawn as round tubes along their lines
    /// (mesh/lean.rs), the voxels under them hidden.
    pub threads: &'a [Thread],
    /// The padded voxels that `owned` threads may hide
    /// (`Generator::chunk_threads`).
    pub own: &'a [bool],
    /// The level of detail of the column the chunk belongs to. Stems are
    /// drawn as tubes only up to `TUBE_MAX_LOD`.
    pub lod: u8,
}

impl Default for MeshOpts<'_> {
    fn default() -> Self {
        MeshOpts { kind: MeshKind::Terrain, smooth: true, merge: true, slabs: true, colh: None, leaf_blocks: false, threads: &[], own: &[], lod: 0 }
    }
}

impl<'a> MeshOpts<'a> {
    /// A model's voxels (palette materials): square faces, and none of the
    /// terrain's content rules, such as herb markers meshing as air. Rods whose
    /// line is known (`models::Grid::rod`) are drawn as round tubes along them
    /// (mesh/lean.rs), the voxels under them hidden.
    pub fn model(threads: &'a [Thread]) -> Self {
        MeshOpts { kind: MeshKind::Model, smooth: false, slabs: false, threads, ..Default::default() }
    }

    /// `model` smoothed, for the materials `world::matlib::with_model_bevel`
    /// has marked: their stepped edges bevelled into slopes as a built thing's.
    pub fn model_bevel(threads: &'a [Thread]) -> Self {
        MeshOpts { smooth: true, ..Self::model(threads) }
    }
}

/// `mesh` for a terrain chunk with nothing known but its voxels.
#[cfg(test)]
pub fn mesh_chunk(v: &[Mat; PAD3], smooth: bool, out: &mut Mesh) {
    mesh_chunk_h(v, smooth, None, false, out)
}

/// `mesh` for a terrain chunk at full detail with no threads: `colh` and
/// `blocks` are `MeshOpts::colh` and `MeshOpts::leaf_blocks`.
pub fn mesh_chunk_h(v: &[Mat; PAD3], smooth: bool, colh: Option<&[f32]>, blocks: bool, out: &mut Mesh) {
    mesh(v, &MeshOpts { smooth, colh, leaf_blocks: blocks, ..Default::default() }, out)
}

/// Mesh the padded voxels `v` into `out`, as `o` says: the one way in to
/// the mesher.
pub fn mesh(v: &[Mat; PAD3], o: &MeshOpts, out: &mut Mesh) {
    if o.kind == MeshKind::Model {
        return mesh_core(v, None, o, out);
    }
    let tp = std::time::Instant::now();
    let k = Kinds::new();
    let seen = v.iter().fold(0u8, |a, &m| a | k.0.get(m as usize).copied().unwrap_or(0));
    let blocks = o.leaf_blocks && o.smooth && leaf_blocks_on() && seen & K_LEAF != 0;
    let glass = seen & K_GLASS != 0;
    // Herb markers (one voxel at the foot of a fern or fireweed) are drawn
    // only as sprites: mesh as if they were air. So are leaves drawn as
    // blocks, and see-through voxels, which `mesh_glass` draws apart.
    if blocks || glass || seen & K_MARKER != 0 {
        let hide = K_MARKER | if blocks { K_LEAF } else { 0 } | if glass { K_GLASS } else { 0 };
        let mut c = pooled(|p| &mut p.marked, 0, AIR);
        c.extend(v.iter().map(|&m| if k.is(m, hide) { AIR } else { m }));
        mesh_nanos(5, tp);
        mesh_core(c.as_slice().try_into().unwrap(), blocks.then_some(v), o, out);
        POOL.with(|p| p.borrow_mut().marked = c);
    } else {
        mesh_nanos(5, tp);
        mesh_core(v, None, o, out);
    }
    out.glass.clear();
    if glass {
        mesh_glass(v, &k, out);
    }
}

/// The faces of the see-through voxels in `v` into `out.glass`: meshed on
/// their own, with everything else as air, so a pane shows its faces
/// wherever it meets air or a wall and none between two of its own voxels.
/// (Where it meets a wall the face is hidden behind the wall's.) Flat, with
/// its materials put in `out`'s palette.
fn mesh_glass(v: &[Mat; PAD3], k: &Kinds, out: &mut Mesh) {
    let only: Vec<Mat> = v.iter().map(|&m| if k.is(m, K_GLASS) { m } else { AIR }).collect();
    let mut g = Mesh::default();
    mesh_core(only.as_slice().try_into().unwrap(), None, &MeshOpts { smooth: false, ..Default::default() }, &mut g);
    for mut q in g.quads {
        let id = g.palette.ids.get((q[1] & 255) as usize).copied().unwrap_or(AIR);
        q[1] = (q[1] & !255) | out.palette.index(id);
        out.glass.push(q);
    }
}

/// Merging sloped ground tops that lie in one plane is on unless
/// VOXEL_PLANE_MERGE=0.
fn plane_merge_on() -> bool {
    !lur_base::knob::VOXEL_PLANE_MERGE.off()
}

/// The rectangle of sloped ground tops from cell (u0, v0) that lie in one
/// plane, and its corner offsets: (width, height, word2). Nearly every ground
/// top carries true-height corners, so without this each is its own quad.
///
/// The caller has checked the first cell's shading is even. A cell joins
/// only with the same mask entry (material, the same shading), no
/// blend or crisp border, and every corner on the plane of the first cell,
/// exactly. Corner offsets are whole quarters and the plane's rise per cell
/// is the first cell's, so the test is in integers and the merged quad draws
/// the same surface its cells did. Its corner offsets are its outer cells'
/// corners, so they fit the four bits.
fn plane_merge_at(mask: &[u32; 1024], extra: &[u32; 1024], extra3: &[u32; 1024], u0: usize, v0: usize) -> (usize, usize, u32) {
    let o = |i: usize, c: u32| ((extra[i] >> (4 * c)) & 15) as i32;
    let sx = |x: i32| x << 28 >> 28;
    let i0 = v0 * 32 + u0;
    let k = mask[i0];
    let h0 = sx(o(i0, 0));
    let (a, b) = (sx(o(i0, 1)) - h0, sx(o(i0, 3)) - h0);
    let one = (1, 1, extra[i0]);
    if h0 + sx(o(i0, 2)) != sx(o(i0, 1)) + sx(o(i0, 3)) {
        return one;
    }
    // Corner c of a quad is at (+u if c is 1 or 2, +v if c is 2 or 3).
    let fits = |u: usize, v: usize| {
        let i = v * 32 + u;
        mask[i] == k
            && extra[i] >> 16 == 0
            && extra3[i] == 0
            && (0..4u32).all(|c| {
                let du = (u - u0) as i32 + (c == 1 || c == 2) as i32;
                let dv = (v - v0) as i32 + (c >= 2) as i32;
                sx(o(i, c)) == h0 + a * du + b * dv
            })
    };
    let mut w = 1;
    while u0 + w < 32 && fits(u0 + w, v0) {
        w += 1;
    }
    let mut h = 1;
    while v0 + h < 32 && (u0..u0 + w).all(|u| fits(u, v0 + h)) {
        h += 1;
    }
    if w == 1 && h == 1 {
        return one;
    }
    let (wi, hi) = (w as i32, h as i32);
    let c = [h0, h0 + a * wi, h0 + a * wi + b * hi, h0 + b * hi];
    let w2 = c.iter().enumerate().fold(0u32, |acc, (n, &x)| acc | ((x & 15) as u32) << (4 * n));
    (w, h, w2)
}

/// What the mesher asks of a material voxel by voxel (`K_*` bits), looked up
/// once a chunk: the predicates read the material table and a thread local,
/// which over a chunk's 57,000 voxels, two or three times over, cost a karst
/// world about 50 ms a column (2026-12-04).
struct Kinds(Vec<u8>);

const K_MARKER: u8 = 1;
const K_LEAF: u8 = 2;
const K_ROUNDS: u8 = 4;
const K_GLASS: u8 = 8;

impl Kinds {
    fn new() -> Kinds {
        // Only as far as the ids in use: a model's palette reaches 255.
        let end = crate::world::matlib::id_end().max(256);
        Kinds((0..end).map(|m| {
            let m = m as Mat;
            (sprites::marker(m) as u8) * K_MARKER
                | (block_leaf(m) as u8) * K_LEAF
                | (rounds(m) as u8) * K_ROUNDS
                | (crate::world::matlib::has(m, crate::world::matlib::flag::SEE_THROUGH) as u8) * K_GLASS
        }).collect())
    }

    #[inline]
    fn is(&self, m: Mat, k: u8) -> bool {
        self.0.get(m as usize).is_some_and(|&b| b & k != 0)
    }
}

/// Nanoseconds in each part of `mesh_core`, summed over all threads: lean
/// stems, corner setup, the six face sweeps, leaf blocks, regrouping. For the
/// headless stats (`gen_stage_ms`).
pub static MESH_NANOS: [std::sync::atomic::AtomicU64; 6] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

fn mesh_nanos(stage: usize, since: std::time::Instant) -> std::time::Instant {
    MESH_NANOS[stage].fetch_add(since.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    std::time::Instant::now()
}

/// Mesh `v` as it stands, with none of the terrain's content rules (`mesh`
/// has applied them); with `leaves`, also the leaf blocks of that array
/// (whose leaves `v` holds as air).
fn mesh_core(v: &[Mat; PAD3], leaves: Option<&[Mat; PAD3]>, o: &MeshOpts, out: &mut Mesh) {
    let MeshOpts { smooth, merge, slabs, colh, threads, own, .. } = *o;
    let model = o.kind == MeshKind::Model;
    let tm = std::time::Instant::now();
    out.quads.clear();
    out.sprites.clear();
    // A model's voxels are palette slots already.
    out.palette.reset(model);
    out.sprite_fill = 0;
    out.sprite_grass = 0;
    out.sprite_patch = 0;
    out.sprite_stalk = 0;
    out.dir_counts = [0; 6];
    out.tails = [[0; 6]; LEANS.len() + 1];
    out.rtails = [[0; 6]; LEANS.len() + 1];
    // Leaning stems are drawn as slanted tubes (mesh/lean.rs): their voxels
    // make no faces of their own and hide none beside them.
    // A model's threads (`MeshOpts::model`) are drawn though it is not
    // smoothed. A model (smoothed or not: `MeshOpts::model_bevel`) matches
    // its threads to its own palette voxels.
    let tubes_here = tubes_on(o.lod);
    let lean = if tubes_here && (smooth || !threads.is_empty()) {
        lean::leaning(v, threads, own, !smooth || model)
    } else {
        None
    };
    let tm = mesh_nanos(0, tm);
    let leaning = |i: isize| lean.as_ref().is_some_and(|l| l.flags[i as usize]);
    let solid = |i: isize| v[i as usize] != AIR && !leaning(i);
    // Bark buried in a crown's leaf blocks makes no faces (`deep_leaves`).
    let deep = leaves.filter(|_| deep_leaf_cull_on()).map(deep_leaves);
    let mut corners = if smooth { Some(Corners::new(v, colh)) } else { None };
    let tm = mesh_nanos(1, tm);
    // Mask entries: 0 = no face; otherwise material | ao << 8 | 1 << 16 (present)
    // | 1 << 17 when the corners differ or the face is sloped or blended, which
    // blocks merging. `extra` holds word2.
    let mut mask = [0u32; 32 * 32];
    let mut extra = [0u32; 32 * 32];
    let mut extra3 = [0u32; 32 * 32];
    // word0 bits of a rounded quad's smoothed normal (quad::normal_bits).
    let mut extran = [0u32; 32 * 32];
    let origin = OFF[0] * STRIDE[0] + OFF[1] * STRIDE[1] + OFF[2] * STRIDE[2];
    for (d, &(na, sign, ua, va)) in DIRS.iter().enumerate() {
        let start = out.quads.len();
        // Terrain tops only: models are drawn by other shaders.
        let plane_merge = merge && !model && d == 2 && plane_merge_on();
        let (sn, su, sv) = (STRIDE[na], STRIDE[ua], STRIDE[va]);
        let toward = sign as isize * sn;
        for slice in 0..32isize {
            let mut any = false;
            let base = origin + slice * sn;
            for vv in 0..32isize {
                let row = base + vv * sv;
                for uu in 0..32isize {
                    let i = row + uu * su;
                    let m = v[i as usize];
                    let mi = (vv * 32 + uu) as usize;
                    if m == AIR || leaning(i) {
                        mask[mi] = 0;
                        continue;
                    }
                    let q = i + toward;
                    // A slab fills only the lower half of its voxel, so it
                    // hides a face only where it reaches the whole of it: the
                    // top of what is under it, and the side of a slab beside
                    // it. Whatever stands on a slab, and the side of a full
                    // voxel next to one, still shows.
                    let half = slabs && crate::world::matlib::slab(m);
                    if solid(q) && !(slabs && crate::world::matlib::slab(v[q as usize]) && (d == 3 || (d != 2 && !half))) {
                        mask[mi] = 0;
                        continue;
                    }
                    if deep.as_ref().is_some_and(|dm| dm[q as usize]) {
                        mask[mi] = 0;
                        continue;
                    }
                    // Ambient occlusion from the eight voxels around q in the face plane.
                    let (um, up, vm, vp) = (solid(q - su), solid(q + su), solid(q - sv), solid(q + sv));
                    let mut a = [
                        vertex_ao(um, vm, solid(q - su - sv)),
                        vertex_ao(up, vm, solid(q + su - sv)),
                        vertex_ao(up, vp, solid(q + su + sv)),
                        vertex_ao(um, vp, solid(q - su + sv)),
                    ];
                    let mut word2 = 0u32;
                    let mut word3 = 0u32;
                    let mut rounded = false;
                    let mut gone = false;
                    // A thin stem: bevel the edges that run along it.
                    let tube = if !half && corners.is_some() && tubes(m) && tubes_here { tube_face(v, i, d) } else { None };
                    if half {
                        // A slab: the top face and the top edge of each side
                        // face come down half a voxel (two quarters). Its
                        // quads are 1x1, so the corners at the top are the
                        // ones the v (or u) axis moves up.
                        if d != 3 {
                            for k in 0..4 {
                                let up = d == 2 || (ua == 1 && (k == 1 || k == 2)) || (va == 1 && k >= 2);
                                if up {
                                    word2 |= ((-2i32 & 15) as u32) << (4 * k);
                                }
                            }
                        }
                    } else if let Some((face, chamfers)) = tube {
                        (word2, word3) = pack_round(&face);
                        rounded = true;
                        let mut pos = [0u32; 3];
                        pos[na] = slice as u32;
                        pos[ua] = uu as u32;
                        pos[va] = vv as u32;
                        for c in chamfers.iter().flatten() {
                            let (w2, w3) = pack_round(c);
                            let l = out.palette.index(m);
                            out.quads.push([quad::word0(pos, 1, 1, d, true), l | 0xff << 8, w2, w3]);
                        }
                    } else if let Some(cs) = corners.as_mut() {
                        let mut p = [0isize; 3];
                        p[na] = slice + OFF[na];
                        p[ua] = uu + OFF[ua];
                        p[va] = vv + OFF[va];
                        let xc = (p[0], p[2]);
                        let mut yc = xc;
                        if na == 0 {
                            yc.0 += sign as isize;
                        } else if na == 2 {
                            yc.1 += sign as isize;
                        }
                        let ground_top = na == 1 && smooths(m);
                        // Bottom and top height (quarters) of the two vertical edges
                        // of a side face; a riser whose edges both close up is dropped.
                        let along = if ua == 1 { va } else { ua };
                        let mut edge = [[0i32; 2]; 2];
                        let mut round = [[0i32; 3]; 4];
                        let mut any_round = false;
                        for k in 0..4 {
                            let mut c = p;
                            if sign > 0 {
                                c[na] += 1;
                            }
                            c[ua] += (k == 1 || k == 2) as isize;
                            c[va] += (k >= 2) as isize;
                            if let Some(r) = cs.round(c[0], c[1], c[2]) {
                                round[k] = r;
                                any_round = true;
                                continue;
                            }
                            let o = if d == 3 {
                                0
                            } else if na == 1 {
                                if ground_top {
                                    cs.get(c[0], c[2], c[1])
                                } else {
                                    0
                                }
                            } else {
                                cs.edge(c[0], c[2], c[1], xc, yc)
                            };
                            round[k] = [0, 4 * o, 0];
                            word2 |= ((o & 15) as u32) << (4 * k);
                            if na != 1 {
                                edge[(c[along] - p[along]) as usize][(c[1] > p[1]) as usize] = c[1] as i32 * 4 + o;
                            }
                        }
                        if any_round && crate::world::matlib::steps_only(m) && round.iter().all(|r| *r == [0; 3]) {
                            // Bevelled material in the middle of a flat face:
                            // no corner moved, so it stays a plain quad and can
                            // merge (a bevelled arena wall would otherwise be
                            // one quad a voxel). Not for material faceted all
                            // over (a dome, a granite whaleback): a flat
                            // stretch there drawn plain is lit unlike the
                            // facets round it and shows as a stepped patch.
                        } else if any_round {
                            (word2, word3) = pack_round(&round);
                            rounded = true;
                            extran[mi] = 0;
                            if crate::world::matlib::has(m, crate::world::matlib::flag::FOLIAGE) && !crate::world::matlib::facets(m) {
                                if let Some(t) = cs.trees.as_ref() {
                                    extran[mi] = smoothed(&t.dens, i).map_or(0, quad::normal_bits);
                                }
                            }
                            if crate::world::matlib::facets(m) {
                                // As on sloped ground: the steps that darkened
                                // these corners are facets now.
                                a = [3; 4];
                            }
                        } else {
                            gone = na != 1 && edge.iter().all(|e| e[1] <= e[0]);
                            if word2 != 0 {
                                // The steps that darkened these corners are slopes now.
                                a = [3; 4];
                            }
                            if ground_top {
                                let (hi, w3) = cs.blend(p[0], p[2], p[1] + 1, m, &mut out.palette);
                                word2 |= hi;
                                word3 = w3;
                            }
                        }
                    }
                    if gone {
                        mask[mi] = 0;
                        continue;
                    }
                    let ao = a[0] | a[1] << 2 | a[2] << 4 | a[3] << 6;
                    let uniform = a[0] == a[1] && a[1] == a[2] && a[2] == a[3];
                    mask[mi] = out.palette.index(m) | ao << 8 | 1 << 16 | ((!uniform || word2 != 0 || word3 != 0 || rounded) as u32) << 17 | (rounded as u32) << 18;
                    extra[mi] = word2;
                    extra3[mi] = word3;
                    any = true;
                }
            }
            if !any {
                continue;
            }
            // Greedy merge of equal, mergeable cells.
            for vv in 0..32usize {
                let mut uu = 0usize;
                while uu < 32 {
                    let k = mask[vv * 32 + uu];
                    if k == 0 {
                        uu += 1;
                        continue;
                    }
                    let mut w = 1;
                    let mut h = 1;
                    let mut w2 = extra[vv * 32 + uu];
                    // Blended faces and faces with uneven shading stay 1x1.
                    // Sloped ground tops merge only into one plane
                    // (`plane_merge`); the shader grows merged quads slightly
                    // within their plane to seal T-junctions.
                    if merge && k & (1 << 17) == 0 {
                        while uu + w < 32 && mask[vv * 32 + uu + w] == k {
                            w += 1;
                        }
                        'grow: while vv + h < 32 {
                            for i in 0..w {
                                if mask[(vv + h) * 32 + uu + i] != k {
                                    break 'grow;
                                }
                            }
                            h += 1;
                        }
                    } else if plane_merge && k >> 18 & 1 == 0 && (k >> 8 & 0xff) == (k >> 8 & 3) * 0x55 && extra[vv * 32 + uu] >> 16 == 0 && extra3[vv * 32 + uu] == 0 {
                        (w, h, w2) = plane_merge_at(&mask, &extra, &extra3, uu, vv);
                    }
                    for j in 0..h {
                        for i in 0..w {
                            mask[(vv + j) * 32 + uu + i] = 0;
                        }
                    }
                    let mut pos = [0u32; 3];
                    pos[na] = slice as u32;
                    pos[ua] = uu as u32;
                    pos[va] = vv as u32;
                    let mut w0 = quad::word0(pos, w as u32, h as u32, d, k >> 18 & 1 == 1);
                    if k >> 18 & 1 == 1 {
                        w0 |= extran[vv * 32 + uu];
                    }
                    out.quads.push([w0, k & 0xffff, w2, extra3[vv * 32 + uu]]);
                    uu += w;
                }
            }
        }
        let _ = start;
    }
    let tm = mesh_nanos(2, tm);
    if let Some(l) = leaves {
        leaf_blocks(l, out);
    }
    if let Some(l) = &lean {
        // A tube quad carries its material in word1's top half (lean.rs `hang`).
        for q in &l.quads {
            let m = out.palette.index((q[1] >> 16) as Mat);
            out.quads.push([q[0], m | (q[1] & 0xff00), q[2], q[3]]);
        }
    }
    let tm = mesh_nanos(3, tm);
    // Regroup (see Mesh::tails), so the renderer can draw just the part of a
    // group that might show.
    // A stable counting sort by (group, kind, lean class).
    const NC: usize = LEANS.len() + 2;
    let mut keys = pooled(|p| &mut p.keys, 0, 0u16);
    let mut start = [0u32; 6 * 3 * NC];
    for q in &out.quads {
        let (g, s, c) = classify(q);
        let k = (g * 3 + s as usize) * NC + c as usize;
        keys.push(k as u16);
        start[k] += 1;
        out.dir_counts[g] += 1;
        let tails = if s == 1 { &mut out.rtails } else { &mut out.tails };
        for (i, t) in tails.iter_mut().enumerate() {
            t[g] += (s != 0 && c as usize > i) as u32;
        }
    }
    let mut at = 0;
    for s in start.iter_mut() {
        (*s, at) = (at, at + *s);
    }
    let src = std::mem::replace(&mut out.quads, pooled(|p| &mut p.quads, keys.len(), [0; 4]));
    for (q, &k) in src.iter().zip(&keys) {
        out.quads[start[k as usize] as usize] = *q;
        start[k as usize] += 1;
    }
    POOL.with(|p| {
        let mut p = p.borrow_mut();
        p.keys = keys;
        p.quads = src;
    });
    mesh_nanos(4, tm);
}
