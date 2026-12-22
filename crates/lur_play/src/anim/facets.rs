//! Faceted animals: a creature with a file in `library/meshes/` is drawn
//! from that file's triangles instead of the mesh baked from its voxels
//! (docs/CREATURES.md "Faceted animals"). `tools/faceted/export.py` writes
//! the file from a model traced off reference sheets.
//!
//! The creature keeps everything else of its library entry: its rig's bones
//! and roles (so its motors, activities and displays are the same), its
//! collision box, the joints it starts from. What the file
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
use crate::models::{Lods, Model};
use glam::Vec3;
use serde::Deserialize;
use std::collections::HashMap;

/// One bone's triangles: corners in metres in the creature's frame (flat
/// x, y, z), a weight per corner, three corners a triangle, and a colour
/// (an index into `Faceted::colours`) per triangle.
#[derive(Deserialize, Clone)]
pub struct Part {
    pub v: Vec<f32>,
    pub w: Vec<f32>,
    pub t: Vec<u32>,
    pub c: Vec<u16>,
}

/// A faceted creature as export.py writes it.
#[derive(Deserialize, Clone)]
pub struct Faceted {
    pub name: String,
    /// Each bone's joint, metres, creature frame (origin on the ground at
    /// the model's pivot, facing -z).
    pub joints: HashMap<String, [f32; 3]>,
    /// sRGB, 0 to 255, and an optional fourth value for glow, as in a
    /// library entry's `colors` (the rime wolf's coat).
    pub colours: Vec<Vec<f32>>,
    /// Rig bones this mesh draws as part of their parent, so it has neither
    /// a joint nor triangles for them.
    #[serde(default)]
    pub merged: Vec<String>,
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
    /// A town body's clothes and hair (tools/faceted/folk.py), by name: what
    /// `wear` puts on it. `wears` is what it has on as a plain creature.
    #[serde(default)]
    pub extras: HashMap<String, Extra>,
    #[serde(default)]
    pub wears: Vec<String>,
    /// What each colour dyes (`skin`, `coat`) and how much lighter or darker
    /// than its cloth it is, so a town's kit can dye the body anew.
    #[serde(default)]
    pub roles: Vec<String>,
    #[serde(default)]
    pub shade: Vec<f32>,
}

/// One garment: its triangles by bone at both levels, and the bones of the
/// body it covers whole.
#[derive(Deserialize, Clone)]
pub struct Extra {
    pub near: HashMap<String, Part>,
    #[serde(default)]
    pub far: HashMap<String, Part>,
    #[serde(default)]
    pub hides: Vec<String>,
}

impl Faceted {
    /// Put on the extras named in `wears`, in the cut for sitting down where
    /// `sit` and there is one. `hair_x_top`, the hair over the hat line, goes
    /// on only with no hat, and a bare `scalp` where neither hair nor hat
    /// covers it. Names the file lacks come back.
    pub fn wear(&mut self, wears: &[String], sit: bool) -> Vec<String> {
        let hat = wears.iter().any(|w| w.starts_with("hat_"));
        let hair = wears.iter().any(|w| w.starts_with("hair_") && w != "hair_bald");
        let mut on: Vec<String> = Vec::new();
        for w in wears {
            let cut = format!("{w}_sit");
            on.push(if sit && self.extras.contains_key(&cut) { cut } else { w.clone() });
            if !hat && self.extras.contains_key(&format!("{w}_top")) {
                on.push(format!("{w}_top"));
            }
        }
        if !hat && !hair && self.extras.contains_key("scalp") {
            on.push("scalp".into());
        }
        let mut lacking = Vec::new();
        for name in on {
            let Some(e) = self.extras.get(&name) else {
                lacking.push(name);
                continue;
            };
            for (parts, more) in [(&mut self.near, &e.near), (&mut self.far, &e.far)] {
                for b in &e.hides {
                    parts.remove(b);
                }
                for (bone, p) in more {
                    let q = parts.entry(bone.clone()).or_insert_with(|| Part { v: Vec::new(), w: Vec::new(), t: Vec::new(), c: Vec::new() });
                    let n = q.w.len() as u32;
                    q.v.extend(&p.v);
                    q.w.extend(&p.w);
                    q.t.extend(p.t.iter().map(|i| i + n));
                    q.c.extend(&p.c);
                }
            }
        }
        lacking
    }
}

/// One feather card, in metres in the creature's frame at rest: its base
/// on the skin `p`, the run from base to tip `d` (unit), the way across its
/// vane `s` (unit), its length and width, its colour (sRGB 0 to 255) and its
/// kind, which picks the cut-out's outline (scene.wgsl `feather_half`).
#[derive(Deserialize, Clone)]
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
#[derive(Deserialize, Clone)]
pub struct Folded {
    pub near: HashMap<String, Part>,
    pub far: HashMap<String, Part>,
}

/// The faceted mesh for library creature `name`, if it has one. A file that
/// is there but does not read is an error, for the world's problems.
pub fn load(name: &str) -> Result<Option<Faceted>, String> {
    let mut f = load_bare(name)?;
    if let Some(f) = f.as_mut().filter(|f| !f.extras.is_empty()) {
        let wears = std::mem::take(&mut f.wears);
        let lacking = f.wear(&wears, false);
        if !lacking.is_empty() {
            return Err(format!("library/meshes/{name}.json: wears {lacking:?}, which its extras lack"));
        }
    }
    Ok(f)
}

/// The same with nothing on, for `Faceted::wear`.
pub fn load_bare(name: &str) -> Result<Option<Faceted>, String> {
    load_from(&crate::library::data_root().join("library").join("meshes").join(format!("{name}.json")), name)
}

/// A faceted prop drawn by something other than a creature (a platform's
/// `mesh`: Bonebight's drift-bells), from `library/meshes/props/`. One part,
/// `body`, on a joint at the origin.
pub fn load_prop(name: &str) -> Result<Option<Faceted>, String> {
    load_from(&crate::library::data_root().join("library").join("meshes").join("props").join(format!("{name}.json")), name)
}

/// The most shades a file's cards may use: a model has
/// `models::PALETTE_SLOTS` for these, its mesh and its entry together. The
/// lion's mane was painted in 460, and all past the last slot came out one
/// brown.
const CARD_COLOURS: usize = 112;

/// A card's colour on a grid `step` apart.
fn snap(rgb: [f32; 3], step: i32) -> [i32; 3] {
    rgb.map(|x| ((x / step as f32).round() as i32 * step).min(255))
}

/// The finest grid that brings the cards' colours down to `most`.
fn card_step(colours: impl Iterator<Item = [f32; 3]> + Clone, most: usize) -> i32 {
    let distinct = |step: i32| colours.clone().map(|c| snap(c, step)).collect::<std::collections::HashSet<_>>().len();
    (1..=32).find(|s| distinct(*s) <= most).unwrap_or(32)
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
    let extras = f.extras.values().flat_map(|x| x.near.iter().chain(x.far.iter()));
    for (b, p) in f.near.iter().chain(f.far.iter()).chain(folded.into_iter().flatten()).chain(extras) {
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
        let step = card_step(fs.values().flatten().map(|c| c.rgb), CARD_COLOURS);
        for (b, cards) in fs.iter_mut() {
            for c in cards.iter_mut() {
                if !CARD_KINDS.contains(&c.k.as_str()) {
                    return Err(format!("{}: a feather on {b} is of kind {}, not one of {CARD_KINDS:?}", path.display(), c.k));
                }
                let rgb = snap(c.rgb, step).map(|x| x as f32).to_vec();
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
            // The swordbill's bill is split off only to fit its voxels in a
            // part; the mesh draws it with the head. Such a file says so by
            // listing the bone in `merged`.
            if !f.merged.contains(&b.name) {
                problems.push(format!("library/meshes/{}.json: no joint for bone {}", f.name, b.name));
            }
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

/// A model drawn on the same joint as `m`: its place, size and voxels, and
/// `lod` for what it draws.
pub fn twin(m: &Model, lod: Option<Lods>) -> Model {
    Model {
        mesh: m.mesh.clone(),
        voxel: m.voxel,
        pivot: m.pivot,
        half_w: m.half_w,
        height: m.height,
        reach: m.reach,
        rig: None,
        skeleton: None,
        block: m.block,
        lod: lod.map(Box::new),
    }
}

/// Make the part models at `first`, one per bone of `bones`, draw this
/// animal's triangles. A bone the file has none for draws nothing, since its
/// voxels sit where the old joint was. Feather cards and folded wings are
/// models of their own, added at the end of `models`.
pub fn dress(models: &mut Vec<Model>, first: usize, bones: &[String], f: &Faceted, slots: &[u8], voxel: f32) {
    let (near_laps, far_laps) = (laps(&f.near), laps(&f.far));
    for (b, name) in bones.iter().enumerate() {
        let Some(m) = models.get_mut(first + b) else { continue };
        let joint = f.joints.get(name).map_or(Vec3::ZERO, |j| Vec3::from(*j));
        let pivot = m.pivot;
        let pack = |p: Option<&Part>| p.map_or(Vec::new(), |p| pack(p, joint, pivot, voxel, slots));
        let lapped = |parts: &HashMap<String, Part>, laps: &HashMap<String, Vec<(usize, Vec3)>>| {
            let p = parts.get(name)?;
            Some(lap(p, laps.get(name)?, joint, pivot, voxel))
        };
        let (near, far) = (pack(lapped(&f.near, &near_laps).as_ref()), pack(lapped(&f.far, &far_laps).as_ref()));
        if near.is_empty() {
            m.mesh.quads.clear();
        }
        let l = m.lod.get_or_insert_with(Default::default);
        l.coarse = Default::default();
        l.near = near;
        l.far = far;
        l.faceted = true;
        // Its feather cards: a model of its own on the same joint and
        // instance, drawn by the feather pipeline (render `cards`).
        if let Some(cards) = f.feathers.as_ref().and_then(|x| x.get(name)).filter(|c| !c.is_empty() && !m.mesh.quads.is_empty()) {
            let near = pack_feathers(cards, f.near.get(name), joint, m.pivot, voxel, slots);
            let cards = twin(
                m,
                Some(Lods {
                    near,
                    faceted: true,
                    cards: true,
                    ..Default::default()
                }),
            );
            models.push(cards);
            let k = models.len() - 1;
            if let Some(l) = models[first + b].lod.as_mut() {
                l.feathers = Some(k - (first + b));
            }
        }
        // A wing's folded twin: a model of its own on the same joint, drawn
        // instead of the wing as it folds (anim/mod.rs).
        let Some(fold) = f.folded.as_ref().filter(|x| x.near.contains_key(name)) else { continue };
        let m = &models[first + b];
        if m.mesh.quads.is_empty() {
            // push_parts_at skips a part with no quads; the twin's own
            // triangles are what it draws
            continue;
        }
        let folded = twin(
            m,
            Some(Lods {
                near: pack(fold.near.get(name)),
                far: pack(fold.far.get(name)),
                faceted: true,
                ..Default::default()
            }),
        );
        models.push(folded);
        let k = models.len() - 1;
        if let Some(l) = models[first + b].lod.as_mut() {
            l.folded = Some(k - (first + b));
        }
    }
}

/// Where each part's skin meets another part's: the corners on its open edges
/// that another part shares, and the way out over that edge along the skin.
fn laps(parts: &HashMap<String, Part>) -> HashMap<String, Vec<(usize, Vec3)>> {
    let at = |p: &Part, i: usize| Vec3::new(p.v[i * 3], p.v[i * 3 + 1], p.v[i * 3 + 2]);
    // To a tenth of a millimetre, as the files are written.
    let key = |v: Vec3| (v * 1e4).round().as_ivec3().to_array();
    let mut owners: HashMap<[i32; 3], Vec<&str>> = HashMap::new();
    for (name, p) in parts {
        for i in 0..p.w.len() {
            let o = owners.entry(key(at(p, i))).or_default();
            if !o.contains(&name.as_str()) {
                o.push(name);
            }
        }
    }
    let mut all = HashMap::new();
    for (name, p) in parts {
        let mut edges: HashMap<[[i32; 3]; 2], (u32, Vec3)> = HashMap::new();
        for t in p.t.chunks_exact(3) {
            let c = [0, 1, 2].map(|k| at(p, t[k] as usize));
            let n = (c[1] - c[0]).cross(c[2] - c[0]);
            for k in 0..3 {
                let (a, b) = (c[k], c[(k + 1) % 3]);
                let mut e = [key(a), key(b)];
                e.sort();
                let e = edges.entry(e).or_default();
                *e = (e.0 + 1, (b - a).cross(n).normalize_or_zero());
            }
        }
        let shared = |k: &[i32; 3]| owners.get(k).is_some_and(|o| o.len() > 1);
        let mut out: HashMap<[i32; 3], Vec3> = HashMap::new();
        for (e, (_, way)) in edges.iter().filter(|(e, (n, _))| *n == 1 && e.iter().all(shared)) {
            for k in e {
                *out.entry(*k).or_default() += *way;
            }
        }
        let list = (0..p.w.len()).filter_map(|i| Some((i, out.get(&key(at(p, i)))?.normalize_or_zero()))).collect();
        all.insert(name.clone(), list);
    }
    all
}

/// `p` with its shared edges run a hair past the seam, so the parts lap
/// rather than butt. Each part's corners are packed as half floats from its
/// own joint, so the two copies of a shared corner round to places up to half
/// a millimetre apart, and a thin wing let the sky through in pinpricks.
fn lap(p: &Part, edge: &[(usize, Vec3)], joint: Vec3, model_pivot: Vec3, voxel: f32) -> Part {
    let mut v = p.v.clone();
    for &(i, way) in edge {
        let at = Vec3::new(p.v[i * 3], p.v[i * 3 + 1], p.v[i * 3 + 2]);
        let most = ((at - joint) / voxel + model_pivot).abs().max_element().max(1.0);
        // The step between half floats of this size, in voxels.
        let step = 2f32.powi(most.log2().floor() as i32 - 10);
        let to = at + way * (1.5 * step).max(0.01) * voxel;
        v[i * 3..i * 3 + 3].copy_from_slice(&to.to_array());
    }
    Part {
        v,
        t: p.t.clone(),
        w: p.w.clone(),
        c: p.c.clone(),
    }
}

/// The corners furthest out from `joint` in fourteen directions (the six
/// axes and eight diagonals), as `slice::hulls` picks voxels.
pub fn hull(pts: &[Vec3], joint: Vec3) -> Vec<Vec3> {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Two parts that butt along an edge lap there, by more than half floats
    /// round, and nothing else of them moves.
    #[test]
    fn parts_lap_at_a_seam() {
        let part = |x: [f32; 2]| Part {
            v: vec![x[0], 0.0, 0.0, x[1], 0.0, 0.0, x[1], 0.0, 1.0, x[0], 0.0, 1.0],
            w: vec![0.0; 4],
            t: vec![0, 2, 1, 0, 3, 2],
            c: vec![0, 0],
        };
        let parts = HashMap::from([("inner".to_string(), part([0.0, 1.0])), ("tip".to_string(), part([1.0, 2.0]))]);
        let l = laps(&parts);
        let moved = |n: &str| lap(&parts[n], &l[n], Vec3::ZERO, Vec3::ZERO, 0.05).v;
        let (inner, tip) = (moved("inner"), moved("tip"));
        let by = [inner[3] - 1.0, inner[6] - 1.0, 1.0 - tip[0], 1.0 - tip[9]];
        assert!(by.iter().all(|&d| d > 0.0005 && d < 0.003), "{by:?}");
        assert_eq!((inner[0], inner[9], tip[3], tip[6]), (0.0, 0.0, 2.0, 2.0));
    }

    /// Every faceted animal's colours, its cards' with them, fit in a
    /// model's palette with room for its entry's own.
    #[test]
    fn every_mesh_fits_its_palette() {
        let dir = crate::library::data_root().join("library/meshes");
        let mut bad = Vec::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let f = load(&name).unwrap().unwrap();
            if f.colours.len() > crate::models::PALETTE_SLOTS - 24 {
                bad.push((name, f.colours.len()));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
}
