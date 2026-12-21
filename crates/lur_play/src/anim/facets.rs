//! Faceted animals: a creature with a file in `library/meshes/` is drawn
//! from that file's triangles instead of the mesh baked from its voxels
//! (docs/CREATURES.md "Faceted animals"). `tools/faceted/export.py` writes
//! the file from a model traced off the user's reference sheets.
//!
//! The creature keeps everything else of its library entry: its rig's bones
//! and roles (so its motors, activities and displays are the same), its
//! collision box, its voxels for the skeleton it leaves. What the file
//! changes is where the joints are, since the faceted body is not the voxel
//! one, and what each part draws. Each part's triangles come with a weight
//! per corner, as the bake's seams do (mesh/decimate.rs): 1 where the surface
//! turns with the parent bone, so a bent joint stretches the skin instead of
//! opening it. The faces shade flat, and are drawn in voxel mode too.
//!
//! Only the file's own creature takes it, not entries `like` it: a cow elk
//! or an ice elk is a different animal and gets a file of its own.

use super::Rig;
use crate::mesh::decimate::Vert;
use glam::Vec3;
use serde::Deserialize;
use std::collections::HashMap;

/// One bone's triangles: corners in metres in the creature's frame (flat
/// x, y, z), a weight per corner, three corners a triangle, and a colour
/// (an index into `Faceted::colours`) per triangle.
#[derive(Deserialize)]
pub struct Part {
    pub v: Vec<f32>,
    pub w: Vec<f32>,
    pub t: Vec<u32>,
    pub c: Vec<u16>,
}

/// A faceted creature as export.py writes it.
#[derive(Deserialize)]
pub struct Faceted {
    pub name: String,
    /// Each bone's joint, metres, creature frame (origin on the ground at
    /// the model's pivot, facing -z).
    pub joints: HashMap<String, [f32; 3]>,
    /// sRGB, 0 to 255, and an optional fourth value for glow, as in a
    /// library entry's `colors` (the rime wolf's coat).
    pub colours: Vec<Vec<f32>>,
    /// The rig's `feed_head` and `feed_crouch` for this body alone, when its
    /// grazing needs other numbers than the voxel forms that share the rig
    /// (the bison: its head hangs below the neck joint).
    #[serde(default)]
    pub feed_head: Option<f32>,
    #[serde(default)]
    pub feed_crouch: Option<f32>,
    /// The graze motor's neck bend for this body alone (`Rig::feed_neck`).
    #[serde(default)]
    pub feed_neck: Option<f32>,
    /// How this bird folds its wings when it perches (`Rig::wing_fold`):
    /// the eagle's wings fold inside its body, where flight.rs's own fold
    /// left its deep inner wing as a plate on the flank.
    #[serde(default)]
    pub wing_fold: Option<[[f32; 3]; 2]>,
    /// How far this bird's neck leans out in flight (`Rig::fly_neck`), for
    /// this body alone: the heron flies with its S drawn back, where the
    /// voxel heron's 1.0 hung the faceted head below the chest.
    #[serde(default)]
    pub fly_neck: Option<f32>,
    /// How far this bird's body tips forward in flight (`Rig::fly_tip`), for
    /// this body alone: the faceted gull is drawn level as it flies, where the
    /// voxel gull is drawn tipped up and leans 0.3 forward.
    #[serde(default)]
    pub fly_tip: Option<f32>,
    /// How much of the tip the head turns back up in flight (`Rig::fly_head`):
    /// a songbird drawn perched held its head upright over a level body.
    #[serde(default)]
    pub fly_head: Option<f32>,
    /// How this body lies on its back afloat (`Rig::back_pose`): per bone,
    /// (pitch, yaw, roll) in radians, in the body's frame. Bones it leaves
    /// out lie as they stand. The otter folds its paws on its chest.
    #[serde(default)]
    pub back_pose: Option<HashMap<String, [f32; 3]>>,
    pub near: HashMap<String, Part>,
    pub far: HashMap<String, Part>,
    /// A bird's folded wings, drawn in place of the spread ones as it folds
    /// them (anim/mod.rs `push_parts_at`): per wing bone, triangles in the
    /// creature frame that turn with the body, not the wing. A rigid spread
    /// wing folded whole stood out as a plate (the eagle, the heron); a real
    /// folded wing is far smaller, its feathers stacked.
    #[serde(default)]
    pub folded: Option<Folded>,
    /// Feather cards (sprite feathers): per bone, flat cards drawn alpha-cut
    /// at the near level only, when `Settings::feathers` is on. Older builds
    /// ignore the key.
    #[serde(default)]
    pub feathers: Option<HashMap<String, Vec<Card>>>,
}

/// One feather card, in metres in the creature's frame at rest: its base
/// on the skin `p`, the run from base to tip `d` (unit), the way across its
/// vane `s` (unit), its length and width, its colour (sRGB 0 to 255) and its
/// kind, which picks the cut-out's outline (scene.wgsl `feather_half`).
#[derive(Deserialize)]
pub struct Card {
    pub p: [f32; 3],
    pub d: [f32; 3],
    pub s: [f32; 3],
    pub l: f32,
    pub w: f32,
    pub rgb: [f32; 3],
    pub k: String,
    /// Index into `Faceted::colours`, set by `load`.
    #[serde(skip)]
    pub ci: u16,
}

/// The card kinds, in the order the shader numbers them.
pub const CARD_KINDS: [&str; 4] = ["contour", "fan", "crest", "hair"];

/// The folded wings' triangles at both levels, keyed by wing bone.
#[derive(Deserialize)]
pub struct Folded {
    pub near: HashMap<String, Part>,
    pub far: HashMap<String, Part>,
}

/// The faceted mesh for library creature `name`, if it has one. A file that
/// is there but does not read is an error, for the world's problems.
pub fn load(name: &str) -> Result<Option<Faceted>, String> {
    load_from(&crate::library::data_root().join("library").join("meshes").join(format!("{name}.json")), name)
}

/// A faceted prop drawn by something other than a creature (a platform's
/// `mesh`: Bonebight's drift-bells), from `library/meshes/props/`. One part,
/// `body`, on a joint at the origin.
pub fn load_prop(name: &str) -> Result<Option<Faceted>, String> {
    load_from(&crate::library::data_root().join("library").join("meshes").join("props").join(format!("{name}.json")), name)
}

fn load_from(path: &std::path::Path, name: &str) -> Result<Option<Faceted>, String> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut f: Faceted = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if f.name != name {
        return Err(format!("{}: is for {}, not {name}", path.display(), f.name));
    }
    if f.colours.iter().any(|c| !(3..=4).contains(&c.len())) {
        return Err(format!("{}: a colour needs three values, or four with glow", path.display()));
    }
    let folded = f.folded.as_ref().map(|x| x.near.iter().chain(x.far.iter()));
    for (b, p) in f.near.iter().chain(f.far.iter()).chain(folded.into_iter().flatten()) {
        let n = p.v.len() / 3;
        if p.v.len() % 3 != 0 || p.w.len() != n || p.t.len() % 3 != 0 || p.c.len() != p.t.len() / 3 {
            return Err(format!("{}: part {b} has mismatched lists", path.display()));
        }
        if p.t.iter().any(|&i| i as usize >= n) || p.c.iter().any(|&c| c as usize >= f.colours.len()) {
            return Err(format!("{}: part {b} points past its corners or colours", path.display()));
        }
    }
    // The cards' colours join the mesh's, so they get palette slots with them.
    if let Some(fs) = f.feathers.as_mut() {
        for (b, cards) in fs.iter_mut() {
            for c in cards.iter_mut() {
                if !CARD_KINDS.contains(&c.k.as_str()) {
                    return Err(format!("{}: a feather on {b} is of kind {}, not one of {CARD_KINDS:?}", path.display(), c.k));
                }
                let rgb = c.rgb.to_vec();
                c.ci = match f.colours.iter().position(|x| x[..3] == rgb[..] && x.len() == 3) {
                    Some(i) => i as u16,
                    None => {
                        f.colours.push(rgb);
                        (f.colours.len() - 1) as u16
                    }
                };
            }
        }
    }
    Ok(Some(f))
}

/// A bone's feather cards packed as `pack` packs its triangles: two
/// triangles a card, drawn from both sides by the feather pipeline. Each
/// corner's face bits hold its place on the card (u across, v along) and the
/// card's kind; the occlusion byte holds a seed per card, for its barbs and
/// sway. A corner turns with the parent bone as much as the skin nearest it.
pub fn pack_feathers(cards: &[Card], skin: Option<&Part>, joint: Vec3, model_pivot: Vec3, voxel: f32, slot: &[u8]) -> Vec<Vert> {
    let base = crate::world::material::PALETTE_BASE as u32;
    let near_w = |q: Vec3| -> f32 {
        let Some(p) = skin else { return 0.0 };
        let mut best = (f32::MAX, 0.0);
        for (i, c) in p.v.chunks_exact(3).enumerate() {
            let d = q.distance_squared(Vec3::new(c[0], c[1], c[2]));
            if d < best.0 {
                best = (d, p.w[i]);
            }
        }
        best.1
    };
    let mut out = Vec::with_capacity(cards.len() * 6);
    for (n, c) in cards.iter().enumerate() {
        let (p, d, s) = (Vec3::from(c.p), Vec3::from(c.d), Vec3::from(c.s));
        let kind = CARD_KINDS.iter().position(|k| *k == c.k).unwrap_or(0) as u32;
        let corners = [p - s * c.w * 0.5, p + s * c.w * 0.5, p + d * c.l + s * c.w * 0.5, p + d * c.l - s * c.w * 0.5];
        let nrm = s.cross(d).normalize_or(Vec3::Y);
        let mat = base + slot[c.ci as usize] as u32 - 1;
        let seed = (n as u32).wrapping_mul(97) & 255;
        let wb = near_w(p);
        for &k in &[0usize, 1, 2, 0, 2, 3] {
            let l = (corners[k] - joint) / voxel + model_pivot;
            let corner = [0u32, 1, 3, 2][k]; // bit 0 u, bit 1 v
            let mut v = crate::mesh::decimate::pack_facet(l.to_array(), [nrm.x as f64, nrm.y as f64, nrm.z as f64], mat, wb, kind << 2 | corner);
            v[3] = (v[3] & !(255 << 8)) | seed << 8;
            out.push(v);
        }
    }
    out
}

/// Move the rig's joints to the faceted body's, set each bone's hull
/// (what it lies on, anim/limp.rs) from its corners, and take the file's
/// graze numbers and wing fold if it has them. `voxel` and `pivot`
/// are the creature model's. Bones the file lacks keep theirs, with a
/// problem said.
pub fn bind(f: &Faceted, rig: &mut Rig, voxel: f32, pivot: Vec3, problems: &mut Vec<String>) {
    let to_model = |p: Vec3| p / voxel + pivot;
    for b in rig.bones.iter_mut() {
        let Some(j) = f.joints.get(&b.name) else {
            problems.push(format!("library/meshes/{}.json: no joint for bone {}", f.name, b.name));
            continue;
        };
        b.joint = to_model(Vec3::from(*j));
        b.hull = match f.near.get(&b.name) {
            Some(p) => hull(&p.v.chunks_exact(3).map(|c| to_model(Vec3::new(c[0], c[1], c[2]))).collect::<Vec<_>>(), b.joint),
            None => Vec::new(),
        };
    }
    if let Some(h) = f.feed_head {
        rig.feed_head = Some(h);
    }
    if let Some(c) = f.feed_crouch {
        rig.feed_crouch = c;
    }
    if f.feed_neck.is_some() {
        rig.feed_neck = f.feed_neck;
    }
    if f.wing_fold.is_some() {
        rig.wing_fold = f.wing_fold;
    }
    if let Some(n) = f.fly_neck {
        rig.fly_neck = n;
    }
    if let Some(t) = f.fly_tip {
        rig.fly_tip = t;
    }
    if let Some(h) = f.fly_head {
        rig.fly_head = h;
    }
    if let Some(bp) = &f.back_pose {
        for k in bp.keys().filter(|k| !rig.bones.iter().any(|b| &b.name == *k)) {
            problems.push(format!("library/meshes/{}.json: back_pose names {k}, not a bone", f.name));
        }
        rig.back_pose = Some(rig.bones.iter().map(|b| bp.get(&b.name).map_or(Vec3::ZERO, |v| Vec3::from(*v))).collect());
    }
}

/// The corners furthest out from `joint` in fourteen directions (the six
/// axes and eight diagonals), as `slice::hulls` picks voxels.
fn hull(pts: &[Vec3], joint: Vec3) -> Vec<Vec3> {
    let mut dirs = vec![Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z];
    for k in 0..8 {
        let s = |bit: i32| if k >> bit & 1 == 1 { 1.0 } else { -1.0 };
        dirs.push(Vec3::new(s(0), s(1), s(2)).normalize());
    }
    let mut out: Vec<Vec3> = Vec::new();
    for d in dirs {
        let Some(&best) = pts.iter().max_by(|a, b| (**a - joint).dot(d).total_cmp(&(**b - joint).dot(d))) else { continue };
        if best.distance(joint) >= 1.0 && out.iter().all(|o| o.distance(best) >= 1.5) {
            out.push(best);
        }
    }
    out
}

/// One part's triangles packed as the renderer reads a baked mesh, relative
/// to the part model's own pivot (`model_pivot`, its joint in the part's
/// voxel units). `slot` maps the file's colours to palette slots in the
/// creature's block.
pub fn pack(p: &Part, joint: Vec3, model_pivot: Vec3, voxel: f32, slot: &[u8]) -> Vec<Vert> {
    let corner = |i: u32| {
        let i = i as usize * 3;
        Vec3::new(p.v[i], p.v[i + 1], p.v[i + 2])
    };
    let base = crate::world::material::PALETTE_BASE as u32;
    let mut out = Vec::with_capacity(p.t.len());
    for (f, (tri, &c)) in p.t.chunks_exact(3).zip(&p.c).enumerate() {
        let (a, b, d) = (corner(tri[0]), corner(tri[1]), corner(tri[2]));
        let n = (b - a).cross(d - a).normalize_or(Vec3::Y);
        let mat = base + slot[c as usize] as u32 - 1;
        for &i in tri {
            let l = (corner(i) - joint) / voxel + model_pivot;
            out.push(crate::mesh::decimate::pack_facet(l.to_array(), [n.x as f64, n.y as f64, n.z as f64], mat, p.w[i as usize], f as u32));
        }
    }
    out
}
