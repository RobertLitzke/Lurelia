//! The skeleton of a faceted animal, built from its mesh.
//!
//! Nothing here is authored. The joints say where the long bones run, the
//! head's own triangles drawn in a little are the skull, and the body cut
//! across every so often gives each pair of ribs its round. Every part stays
//! within the flesh it came out of, on the creature's own rig, so a skeleton
//! lies, sags and is dragged by the same code as the animal was.
//!
//! `bones.rs` does the same from voxels, for a creature with no mesh.

use super::facets::{Faceted, Part};
use super::{Rig, Role};
use crate::models::{Lods, Model};
use glam::Vec3;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// Which of a skeleton's two colours: old bone, and the shade of it.
const BONE: u16 = 0;
const DARK: u16 = 1;

/// How far in from the skin the ribs and the skull lie.
const IN: f32 = 0.82;

fn empty() -> Part {
    Part {
        v: Vec::new(),
        w: Vec::new(),
        t: Vec::new(),
        c: Vec::new(),
    }
}

/// One flat triangle, facing away from `from`.
fn face(p: &mut Part, a: Vec3, b: Vec3, c: Vec3, from: Vec3, colour: u16) {
    let out = (b - a).cross(c - a).dot((a + b + c) / 3.0 - from) >= 0.0;
    let k = p.w.len() as u32;
    for q in if out { [a, b, c] } else { [a, c, b] } {
        p.v.extend(q.to_array());
        p.w.push(0.0);
    }
    p.t.extend([k, k + 1, k + 2]);
    p.c.push(colour);
}

/// A tube of `sides` along `line`, each place with its own radius, closed to
/// a blunt point at both ends.
fn tube(p: &mut Part, line: &[(Vec3, f32)], sides: usize, colour: u16) {
    if line.len() < 2 {
        return;
    }
    let ring = |i: usize| -> Vec<Vec3> {
        let (at, r) = line[i];
        let d = (line[(i + 1).min(line.len() - 1)].0 - line[i.saturating_sub(1)].0).normalize_or(Vec3::Z);
        let side = d.cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize_or(Vec3::X);
        let up = side.cross(d);
        (0..sides)
            .map(|k| at + r * (side * (TAU * k as f32 / sides as f32).cos() + up * (TAU * k as f32 / sides as f32).sin()))
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = (0..line.len()).map(ring).collect();
    for i in 1..line.len() {
        let mid = (line[i].0 + line[i - 1].0) * 0.5;
        for k in 0..sides {
            let m = (k + 1) % sides;
            face(p, rings[i - 1][k], rings[i - 1][m], rings[i][m], mid, colour);
            face(p, rings[i - 1][k], rings[i][m], rings[i][k], mid, colour);
        }
    }
    for (i, next) in [(0, 1), (line.len() - 1, line.len() - 2)] {
        let (at, r) = line[i];
        let tip = at + (at - line[next].0).normalize_or(Vec3::Z) * r * 0.6;
        for k in 0..sides {
            face(p, rings[i][k], rings[i][(k + 1) % sides], tip, line[next].0, colour);
        }
    }
}

/// A long bone from `a` to `b`, thick at the ends and thin between.
fn long_bone(p: &mut Part, a: Vec3, b: Vec3, r: f32, sides: usize) {
    let at = |t: f32| a + (b - a) * t;
    tube(p, &[(at(0.03), r * 1.45), (at(0.2), r), (at(0.8), r * 0.9), (at(0.97), r * 1.35)], sides, BONE);
}

/// A run of `n` vertebrae from `a` to `b`: a knob and a waist for each.
fn vertebrae(p: &mut Part, a: Vec3, b: Vec3, r: f32, n: usize, sides: usize) {
    let line: Vec<(Vec3, f32)> = (0..=2 * n).map(|k| (a + (b - a) * (k as f32 / (2 * n) as f32), if k % 2 == 1 { r * 1.3 } else { r * 0.75 })).collect();
    tube(p, &line, sides, BONE);
}

fn corners(p: &Part) -> Vec<Vec3> {
    p.v.chunks_exact(3).map(|c| Vec3::new(c[0], c[1], c[2])).collect()
}

/// The box round where `p` crosses the plane at `z`: (low, high) in x and y.
fn section(p: &Part, vs: &[Vec3], z: f32) -> Option<(glam::Vec2, glam::Vec2)> {
    let (mut lo, mut hi) = (glam::Vec2::splat(f32::MAX), glam::Vec2::splat(f32::MIN));
    for t in p.t.chunks_exact(3) {
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (vs[t[i] as usize], vs[t[j] as usize]);
            if (a.z - z) * (b.z - z) < 0.0 {
                let q = a.lerp(b, (z - a.z) / (b.z - a.z)).truncate();
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
    }
    (hi.x > lo.x && hi.y > lo.y).then_some((lo, hi))
}

/// The head's triangles without its hair: a shell of its own that reaches past
/// the head above, below and on both sides (a lion's mane) leaves no bone.
/// Horns and antlers reach up and out, never down past the chin.
fn shorn(p: &Part) -> Part {
    let key = |k: u32| {
        let i = k as usize * 3;
        [p.v[i], p.v[i + 1], p.v[i + 2]].map(|x: f32| (x * 1e4).round() as i32)
    };
    fn root(up: &mut HashMap<[i32; 3], [i32; 3]>, mut a: [i32; 3]) -> [i32; 3] {
        while let Some(&b) = up.get(&a).filter(|b| **b != a) {
            a = b;
        }
        up.entry(a).or_insert(a);
        a
    }
    let mut up = HashMap::new();
    for t in p.t.chunks_exact(3) {
        for k in [t[1], t[2]] {
            let (a, b) = (root(&mut up, key(t[0])), root(&mut up, key(k)));
            up.insert(b, a);
        }
    }
    let of: Vec<[i32; 3]> = p.t.chunks_exact(3).map(|t| root(&mut up, key(t[0]))).collect();
    let mut shells: HashMap<[i32; 3], (usize, Vec3, Vec3)> = HashMap::new();
    for (t, r) in p.t.chunks_exact(3).zip(&of) {
        let s = shells.entry(*r).or_insert((0, Vec3::MAX, Vec3::MIN));
        s.0 += 1;
        for k in t {
            let i = *k as usize * 3;
            let v = Vec3::new(p.v[i], p.v[i + 1], p.v[i + 2]);
            (s.1, s.2) = (s.1.min(v), s.2.max(v));
        }
    }
    // The biggest shell is the head; a tie goes by position, so the skull
    // comes out the same every run.
    let Some((_, &(_, lo, hi))) = shells.iter().max_by_key(|(k, s)| (s.0, **k)) else {
        return empty();
    };
    let past = (hi - lo) * 0.1;
    let hair = |r: &[i32; 3]| {
        let (_, a, b) = shells[r];
        a.x < lo.x - past.x && b.x > hi.x + past.x && a.y < lo.y - past.y && b.y > hi.y + past.y
    };
    // Its corners are copied too: the skull is placed by where they lie.
    let mut out = empty();
    for ((t, r), c) in p.t.chunks_exact(3).zip(&of).zip(&p.c) {
        if hair(r) {
            continue;
        }
        for k in t {
            let i = *k as usize;
            out.t.push(out.w.len() as u32);
            out.v.extend(&p.v[i * 3..i * 3 + 3]);
            out.w.push(p.w[i]);
        }
        out.c.push(*c);
    }
    out
}

/// The skull: the head's triangles drawn in toward its middle, and a dark
/// socket on each side. The middle is the median, so antlers and horns do not
/// pull it up.
fn skull(p: &Part, sockets: bool) -> Part {
    let mut vs = corners(p);
    let pick = |f: &dyn Fn(&Vec3) -> f32, at: f32| {
        let mut a: Vec<f32> = vs.iter().map(f).collect();
        a.sort_by(f32::total_cmp);
        a[((a.len() - 1) as f32 * at) as usize]
    };
    let mid = Vec3::new(0.5 * (pick(&|v| v.x, 0.0) + pick(&|v| v.x, 1.0)), pick(&|v| v.y, 0.5), pick(&|v| v.z, 0.5));
    let (high, back, front) = (pick(&|v| v.y, 0.7), pick(&|v| v.z, 0.8), pick(&|v| v.z, 0.1));
    for v in &mut vs {
        *v = mid + (*v - mid) * IN;
    }
    let mut out = empty();
    for t in p.t.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| vs[t[k] as usize]);
        // Kept as wound, not turned out from the middle: a horn has an
        // inside of its own.
        let n = (b - a).cross(c - a);
        face(&mut out, a, b, c, (a + b + c) / 3.0 - n, if n.normalize_or(Vec3::Y).y < -0.5 { DARK } else { BONE });
    }
    if sockets {
        // Where a line across the head at eye height meets the skull.
        let (y, z) = (mid.y + (high - mid.y) * IN, mid.z + (back - mid.z) * 0.15);
        let r = (back - front).abs() * 0.11;
        for side in [-1.0f32, 1.0] {
            let mut x: Option<f32> = None;
            for t in p.t.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| vs[t[k] as usize]);
                let cross = |p: Vec3, q: Vec3| (q.y - p.y) * (z - p.z) - (q.z - p.z) * (y - p.y);
                let (u, v, w) = (cross(b, c), cross(c, a), cross(a, b));
                let sum = u + v + w;
                if sum.abs() > 1e-12 && [u, v, w].iter().all(|k| k / sum >= 0.0) {
                    let at = (a.x * u + b.x * v + c.x * w) / sum;
                    if x.is_none_or(|x| (at - x) * side > 0.0) {
                        x = Some(at);
                    }
                }
            }
            let Some(x) = x.filter(|x| (x - mid.x) * side > 0.0) else { continue };
            let c = Vec3::new(x, y, z);
            let rim: Vec<Vec3> = (0..6).map(|k| c + r * Vec3::new(0.0, (TAU * k as f32 / 6.0).sin(), (TAU * k as f32 / 6.0).cos())).collect();
            for k in 0..6 {
                face(&mut out, rim[k], rim[(k + 1) % 6], c + Vec3::X * side * r * 0.45, c - Vec3::X * side * r, DARK);
            }
        }
    }
    out
}

/// The backbone and ribs of a stretch of the body, and the struts that carry
/// each limb joint `to` from the backbone.
fn trunk(p: &Part, to: &[Vec3], fine: bool) -> Part {
    let vs = corners(p);
    let mut out = empty();
    let (lo, hi) = vs.iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v.z), h.max(v.z)));
    let n = if fine { 9 } else { 5 };
    let mut spine: Vec<(Vec3, f32)> = Vec::new();
    for k in 0..n {
        let z = lo + (hi - lo) * (0.06 + 0.88 * k as f32 / (n - 1) as f32);
        let Some((a, b)) = section(p, &vs, z) else { continue };
        let (mid, half) = ((a + b) * 0.5, (b - a) * 0.5 * IN);
        let r = (half.y * 0.07).max(0.004);
        spine.push((Vec3::new(mid.x, mid.y + half.y - r, z), r * 1.6));
        for side in [-1.0f32, 1.0] {
            let bow = if fine { 6 } else { 3 };
            // Leaning back as it goes down, and stopping short of the belly.
            let rib: Vec<(Vec3, f32)> = (0..=bow)
                .map(|i| {
                    let t = i as f32 / bow as f32;
                    let g = 0.1 + t * PI * 0.78;
                    (
                        Vec3::new(mid.x + side * g.sin() * half.x, mid.y + g.cos() * half.y, (z + (hi - lo) * 0.05 * t).min(hi)),
                        r * (1.0 - 0.45 * t),
                    )
                })
                .collect();
            tube(&mut out, &rib, 3, BONE);
        }
    }
    for j in to {
        let Some(&(near, r)) = spine.iter().min_by(|a, b| a.0.distance_squared(*j).total_cmp(&b.0.distance_squared(*j))) else {
            continue;
        };
        if near.distance(*j) > r * 2.0 {
            tube(&mut out, &[(near, r * 1.5), ((near + *j) * 0.5, r), (*j, r * 1.5)], if fine { 4 } else { 3 }, BONE);
        }
    }
    if spine.len() > 1 {
        tube(&mut out, &spine, if fine { 5 } else { 3 }, DARK);
    }
    out
}

/// The skeleton of `f` on `rig`, near or far: a part for every bone that
/// leaves one. An ear or a fin of skin has none.
pub fn build(f: &Faceted, rig: &Rig, fine: bool) -> HashMap<String, Part> {
    let parts = if fine { &f.near } else { &f.far };
    let joint = |b: usize| f.joints.get(&rig.bones[b].name).map(|j| Vec3::from(*j));
    let mut out = HashMap::new();
    for (b, bone) in rig.bones.iter().enumerate() {
        let (Some(p), Some(j)) = (parts.get(&bone.name).filter(|p| !p.t.is_empty()), joint(b)) else {
            continue;
        };
        let kids: Vec<Vec3> = (0..rig.bones.len())
            .filter(|&k| rig.bones[k].parent == Some(b) && rig.bones[k].role != Role::Ear)
            .filter_map(joint)
            .collect();
        let made = match bone.role {
            Role::Ear => continue,
            Role::Head | Role::Jaw => skull(&shorn(p), fine && bone.role == Role::Head),
            Role::Root | Role::Spine => trunk(p, &kids, fine),
            Role::Neck | Role::Tail | Role::Leg | Role::Arm | Role::Wing => {
                let vs = corners(p);
                let tip = vs.iter().copied().max_by(|a, c| a.distance_squared(j).total_cmp(&c.distance_squared(j))).map(|v| j + (v - j) * 0.88);
                let Some(end) = kids.iter().copied().max_by(|a, c| a.distance_squared(j).total_cmp(&c.distance_squared(j))).or(tip) else {
                    continue;
                };
                let len = end.distance(j);
                if len < 1e-3 {
                    continue;
                }
                // A third of how far the skin is off the bone's own line.
                let d = (end - j) / len;
                let mut off: Vec<f32> = vs.iter().map(|v| (*v - j - d * (*v - j).dot(d)).length()).collect();
                off.sort_by(f32::total_cmp);
                let r = (off[off.len() / 3] * 0.34).clamp(len * 0.02, len * 0.16);
                let mut out = empty();
                if matches!(bone.role, Role::Neck | Role::Tail) {
                    let n = ((len / (r * 4.0)).round() as usize).clamp(1, if fine { 7 } else { 2 });
                    vertebrae(&mut out, j, end, r, n, if fine { 5 } else { 3 });
                } else {
                    long_bone(&mut out, j, end, r, if fine { 5 } else { 3 });
                }
                out
            }
        };
        if !made.t.is_empty() {
            out.insert(bone.name.clone(), made);
        }
    }
    out
}

/// A faceted animal's skeleton: its parts near and far, on its joints.
pub struct Skeleton {
    near: HashMap<String, Part>,
    far: HashMap<String, Part>,
    joints: HashMap<String, [f32; 3]>,
}

impl Skeleton {
    pub fn of(f: &Faceted, rig: &Rig) -> Self {
        Skeleton {
            near: build(f, rig, true),
            far: build(f, rig, false),
            joints: f.joints.clone(),
        }
    }

    /// The living animal's rig (`rig`, on its mesh's joints) for its bones:
    /// they do not sag, and lie on bone rather than on flesh.
    pub fn rig(&self, rig: &Rig, voxel: f32, pivot: Vec3) -> Rig {
        let mut out = rig.clone();
        out.soft = None;
        for b in &mut out.bones {
            let on: Vec<Vec3> = self.near.get(&b.name).map_or(Vec::new(), |p| corners(p).into_iter().map(|v| v / voxel + pivot).collect());
            b.hull = super::facets::hull(&on, b.joint);
        }
        out
    }

    /// Make the part models at `first`, one per bone, draw it. `slots` are
    /// the palette slots of bone and of its shade.
    pub fn dress(&self, models: &mut [Model], first: usize, bones: &[String], slots: &[u8; 2], voxel: f32) {
        for (b, name) in bones.iter().enumerate() {
            let Some(m) = models.get_mut(first + b) else { continue };
            let joint = self.joints.get(name).map_or(Vec3::ZERO, |j| Vec3::from(*j));
            let pivot = m.pivot;
            let pack = |p: Option<&Part>| p.map_or(Vec::new(), |p| super::facets::pack(p, joint, pivot, voxel, slots));
            let (near, far) = (pack(self.near.get(name)), pack(self.far.get(name)));
            if near.is_empty() {
                m.mesh.quads.clear();
            }
            m.lod = Some(Box::new(Lods {
                near,
                far,
                faceted: true,
                ..Default::default()
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every animal that leaves bones leaves a skeleton that reads, within
    /// the box of the flesh it came from, and light enough to draw in herds.
    #[test]
    fn every_big_animal_leaves_a_skeleton_inside_it() {
        let (lib, problems) = crate::library::Library::load(&crate::library::data_root());
        assert!(problems.is_empty(), "{problems:?}");
        let mut checked = 0;
        for c in &lib.creatures {
            let (Some(def), Ok(Some(f))) = (c.rig.as_ref(), crate::anim::facets::load(&c.name)) else {
                continue;
            };
            if !crate::creatures::age::Stages::resolve(&c.ages, c.height).bones {
                continue;
            }
            let cells = vec![0u8; crate::anim::slice::Dims(c.grid).len()];
            let rig = crate::anim::slice::slice(def, &c.ops, &cells, crate::anim::slice::Dims(c.grid), &|_| true, c.voxel, c.half_w, c.height).rig;
            for fine in [true, false] {
                let made = build(&f, &rig, fine);
                let tris: usize = made.values().map(|p| p.c.len()).sum();
                assert!(tris > if fine { 150 } else { 60 }, "{}: only {tris} triangles of bone (fine {fine})", c.name);
                assert!(tris < 4000, "{}: {tris} triangles of bone", c.name);
                let flesh = if fine { &f.near } else { &f.far };
                let bounds = |ps: &mut dyn Iterator<Item = &Part>| ps.flat_map(corners).fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(v), h.max(v)));
                let (l, h) = bounds(&mut flesh.values());
                let (bl, bh) = bounds(&mut made.values());
                let give = (h - l).length() * 0.03;
                assert!(bl.cmpge(l - give).all() && bh.cmple(h + give).all(), "{}: bones {bl}..{bh} outside the body {l}..{h}", c.name);
                assert!(made.values().all(|p| p.v.iter().all(|x| x.is_finite())), "{}: a bone is not a number", c.name);
            }
            checked += 1;
        }
        assert!(checked > 20, "only {checked} skeletons checked");
    }

    /// A lion's skull is a cat's: the mane is hair and leaves no bone.
    #[test]
    fn a_mane_leaves_no_bone() {
        let f = crate::anim::facets::load("lion").unwrap().unwrap();
        for part in [&f.near["head"], &f.far["head"]] {
            let wide = |p: &Part| corners(p).iter().fold(0.0f32, |w, v| w.max(v.x.abs()));
            let skull = skull(&shorn(part), true);
            assert!(wide(&skull) < wide(part) * 0.55, "{} of {}", wide(&skull), wide(part));
        }
        // Antlers are bone, and stay.
        let deer = crate::anim::facets::load("deer").unwrap().unwrap();
        assert_eq!(shorn(&deer.near["head"]).c.len(), deer.near["head"].c.len());
    }
}
