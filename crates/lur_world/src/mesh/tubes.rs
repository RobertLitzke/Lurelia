//! Tubes: thin upright stems bevelled into octagons, and the level of
//! detail up to which stems are drawn as tubes at all.

use super::*;

/// Bevel of a tube's edges, sixteenths of a voxel. An equal-sided octagon
/// inside a one-voxel square wants 16 / (2 + sqrt 2) = 4.69; 5 is the nearest
/// the packing holds, which leaves the chamfers a touch wider than the flats
/// and the stem a little rounder than a regular octagon.
pub(super) const BEVEL: i32 = 5;

/// The face of tube voxel `i` (padded index) toward direction `d`, bevelled:
/// each edge of the face that runs along the stem (the voxel continues past
/// it one way or the other) with open air beyond it and round the corner is
/// pulled in by BEVEL, and the slanted strip that closes the corner is
/// returned too, made by whichever of the two faces meeting there has the
/// lower axis. Corner offsets as for rounded quads. None when no edge bevels.
///
/// A face the stem runs into (the voxel carries on straight through the
/// opposite face) is an end cap, and is cut to the same octagon as the
/// cross-section. One quad can't be an octagon, so the cap comes back as
/// three: the middle band (the face itself, pulled in along `ua`) and a
/// trapezoid closing each end, in the first two chamfer slots. The sides'
/// own chamfers already run down to its slanted edges, so it needs none.
/// Left square, a cap stuck out past the octagon and the open ring at its
/// rim showed daylight through the stem: the white specks at the foot of a
/// bamboo culm.
#[allow(clippy::type_complexity)]
pub(super) fn tube_face(v: &[Mat; PAD3], i: isize, d: usize) -> Option<([[i32; 3]; 4], [Option<[[i32; 3]; 4]>; 4])> {
    let (na, sign, ua, va) = DIRS[d];
    let toward = sign as isize * STRIDE[na];
    let air = |j: isize| v[j as usize] == AIR;
    let stem = |j: isize| tubes(v[j as usize]);
    // Ground beside or under the stem: keep this voxel square, as a tree's
    // foot stays square where ground is within a voxel. A bevelled face is
    // not pulled down to the sloped ground the way a plain one is, so a
    // bevelled foot stands clear of it and the gaps show light through the
    // hollow stem.
    let hard = |j: isize| {
        let m = v[j as usize];
        m != AIR && !tubes(m)
    };
    for dy in [-1isize, 0] {
        for dz in -1isize..=1 {
            for dx in -1isize..=1 {
                if (dy, dx, dz) != (0, 0, 0) && hard(i + dy * STRIDE[1] + dz * STRIDE[2] + dx * STRIDE[0]) {
                    return None;
                }
            }
        }
    }
    let mut face = [[0i32; 3]; 4];
    let mut chamfers = [None; 4];
    let mut any = false;
    // (edge axis, side, the face corners on that edge)
    let edges = [(ua, -1, [0usize, 3]), (ua, 1, [1, 2]), (va, -1, [0, 1]), (va, 1, [2, 3])];
    let open = |axis: usize, side: i32| {
        let step = side as isize * STRIDE[axis];
        air(i + step) && air(i + step + toward)
    };
    // The stem runs into this face: cut the cap to the octagon, but only
    // where every voxel around the stem's cross-section is air, which is when
    // all four side faces are bevelled and all four corner chamfers run down
    // to the cap. Hemmed in, it stays the square it has always been. The
    // voxel beyond the cap itself may be anything: a culm's foot stands on
    // the ground.
    let clear = |axis: usize, side: i32| {
        let step = side as isize * STRIDE[axis];
        let other = if axis == ua { va } else { ua };
        air(i + step) && air(i + step + STRIDE[other]) && air(i + step - STRIDE[other])
    };
    if stem(i - toward) && edges.iter().all(|&(axis, side, _)| clear(axis, side)) {
        let b = BEVEL;
        let (full, inner) = (16 - b, b - 16);
        // Middle band: the square pulled in by the bevel at each ua edge.
        for (k, c) in face.iter_mut().enumerate() {
            c[ua] = if k == 1 || k == 2 { -b } else { b };
        }
        // The end trapezoids, each from a flat side of the octagon out to the
        // two slanted ones. Corner order follows the face's, so they wind the
        // same way and face out with it.
        let mut lo = [[0i32; 3]; 4];
        lo[0][va] = b;
        lo[1][ua] = inner;
        lo[2][ua] = inner;
        lo[3][va] = -b;
        let mut hi = [[0i32; 3]; 4];
        hi[0][ua] = full;
        hi[1][va] = b;
        hi[2][va] = -b;
        hi[3][ua] = full;
        return Some((face, [Some(lo), Some(hi), None, None]));
    }
    for (n, &(axis, side, on)) in edges.iter().enumerate() {
        let along = if axis == ua { va } else { ua };
        if !open(axis, side) {
            continue;
        }
        if !stem(i + STRIDE[along]) && !stem(i - STRIDE[along]) {
            continue;
        }
        any = true;
        for &k in &on {
            face[k][axis] -= side * BEVEL;
        }
        if na < axis {
            let mut c = [[0i32; 3]; 4];
            for (k, ck) in c.iter_mut().enumerate() {
                if on.contains(&k) {
                    ck[na] = -sign * BEVEL;
                } else {
                    ck[axis] = side * (16 - BEVEL);
                }
            }
            chamfers[n] = Some(c);
        }
    }
    any.then_some((face, chamfers))
}

/// The coarsest level whose stems are drawn as tubes: full detail only.
/// Past it (about 128 m) stems and trunks are plain voxel faces, which
/// read better there (low plants are more distinct at a distance) and which
/// saved 0.5-0.9 ms a frame from the air over Ribshore's broom and
/// Saurischia's horsetails (notes/DETAIL_AND_SPEED_IDEAS.md).
pub(super) const TUBE_MAX_LOD: u8 = 0;

/// Stem bevelling is on unless VOXEL_TUBES=0 (for before/after comparisons),
/// and only up to TUBE_MAX_LOD (`lod`: the chunk's level, `MeshOpts::lod`).
pub(super) fn tubes_on(lod: u8) -> bool {
    !lur_base::knob::VOXEL_TUBES.off()
        && lod <= TUBE_MAX_LOD
}
