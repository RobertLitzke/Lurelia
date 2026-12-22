//! What the townsfolk look like: a dozen or so looks for each town kit's
//! `folk`, drawn from its outfits and colours. A look is one of the five
//! bodies (library/meshes/town_*.json) wearing one outfit in its own block of
//! the palette, as part models beside the body's own creature entry; many
//! people share it.

use crate::anim::{facets, Rig};
use crate::models::{self, Model};
use crate::util::Rng;
use crate::world::noise::hash32;
use crate::world::fields::World;
use crate::world::town::life::FolkKit;
use glam::Vec3;
use std::collections::HashMap;

/// How many looks a kit has: enough that a street has no two alike side by
/// side, few enough that they draw in one call a part.
pub const LOOKS: usize = 14;

/// The bodies, by the names a kit's `bodies` and `wears` give them.
pub const BODIES: [&str; 5] = ["man", "woman", "child", "elder", "elder_woman"];

#[derive(Clone)]
pub struct Look {
    /// An index into `BODIES`.
    pub body: usize,
    pub rig: Rig,
    /// The same in clothes cut for sitting down, where it wears any.
    pub seated: Option<Rig>,
    pub voxel: f32,
    pub pivot: Vec3,
    pub height: f32,
    /// Something in the right hand: a basket, or a cane.
    pub basket: bool,
    pub cane: bool,
}

/// Every kit in use and its looks.
#[derive(Default, Clone)]
pub struct Cast {
    kits: Vec<(FolkKit, Vec<Look>)>,
}

/// The library creatures a town with this `folk` needs loaded.
pub fn entries(k: &FolkKit) -> Vec<String> {
    let bodies = BODIES.iter().filter(|b| k.per_house > 0.0 && k.bodies.get(**b).is_some_and(|w| *w > 0.0)).map(|b| format!("town_{b}"));
    bodies.chain(k.animals.keys().cloned()).collect()
}

impl Cast {
    pub fn build(worlds: &[&World], models: &mut Vec<Model>, colours: &mut Vec<[f32; 4]>, problems: &mut Vec<String>) -> Cast {
        let mut cast = Cast::default();
        let mut bare: HashMap<usize, facets::Faceted> = HashMap::new();
        for w in worlds {
            for t in &w.towns {
                if t.folk.per_house <= 0.0 || cast.kits.iter().any(|(k, _)| *k == t.folk) {
                    continue;
                }
                let mut looks = Vec::new();
                for (body, n) in share(&t.folk, LOOKS) {
                    let name = format!("town_{}", BODIES[body]);
                    let Some(at) = w.lib.creature(&name) else {
                        problems.push(format!("town {}: no creature {name}", t.name));
                        continue;
                    };
                    if let std::collections::hash_map::Entry::Vacant(e) = bare.entry(body) {
                        match facets::load_bare(&name) {
                            Ok(Some(f)) => _ = e.insert(f),
                            Ok(None) => problems.push(format!("no library/meshes/{name}.json")),
                            Err(e) => problems.push(e),
                        }
                    }
                    let Some(f) = bare.get(&body) else { continue };
                    for i in 0..n {
                        looks.extend(look(&t.folk, body, i, f, at, models, colours, problems));
                    }
                }
                cast.kits.push((t.folk.clone(), looks));
            }
        }
        cast
    }

    /// The models moved `by` up the list they were appended to.
    pub fn offset(&mut self, by: usize) {
        for l in self.kits.iter_mut().flat_map(|(_, l)| l) {
            l.rig.offset_models(by);
            if let Some(r) = &mut l.seated {
                r.offset_models(by);
            }
        }
    }

    pub fn of(&self, k: &FolkKit) -> &[Look] {
        self.kits.iter().find(|(x, _)| x == k).map_or(&[], |(_, l)| l)
    }
}

/// `total` looks shared among the bodies by their weights, each body that
/// has a weight getting one at least.
fn share(k: &FolkKit, total: usize) -> Vec<(usize, usize)> {
    let w: Vec<(usize, f32)> = BODIES.iter().enumerate().filter_map(|(i, b)| Some((i, *k.bodies.get(*b)?))).filter(|(_, w)| *w > 0.0).collect();
    let sum: f32 = w.iter().map(|(_, w)| w).sum();
    w.into_iter().map(|(i, w)| (i, ((w / sum * total as f32).round() as usize).max(1))).collect()
}

/// One look: the outfit and each colour drawn in turn from the kit's lists,
/// so neighbours in the list differ.
#[allow(clippy::too_many_arguments)] // what it draws from and where it goes
fn look(k: &FolkKit, body: usize, i: usize, f: &facets::Faceted, at: usize, models: &mut Vec<Model>, colours: &mut Vec<[f32; 4]>, problems: &mut Vec<String>) -> Option<Look> {
    let mut rng = Rng::new(hash32(body as u32 * 97 + i as u32 * 7 + 5));
    let none = Vec::new();
    let outfits = k.wears.get(BODIES[body]).filter(|o| !o.is_empty());
    let wears = outfits.map_or(&none, |o| &o[i % o.len()]);
    // A role's colour from the kit's list, a different one for each look.
    // The lists run round from a place of the body's own.
    let mut turn = body;
    let mut pick = |role: &str| {
        let list = k.colours.get(role).filter(|l| !l.is_empty())?;
        turn += 3;
        Some(list[(i + turn + rng.next() as usize % 2) % list.len()])
    };
    let mut paint: HashMap<&str, [f32; 3]> = HashMap::new();
    for role in ["skin", "hair", "coat", "trim", "vest", "shirt", "trousers", "boot", "skirt", "apron", "hat", "band", "shawl"] {
        if let Some(c) = pick(role) {
            paint.insert(role, c);
        }
    }
    if body >= 3 {
        // Grey with age.
        paint.insert("hair", [[206.0, 202.0, 194.0], [176.0, 172.0, 166.0], [226.0, 224.0, 218.0]][i % 3]);
    }
    let from = |paint: &HashMap<&str, [f32; 3]>, role: &str| paint.get(role).copied();
    // What follows another part when the kit does not say.
    for (role, of) in [("vest", "coat"), ("cuff", "coat"), ("shin", "trousers"), ("sole", "band")] {
        if !paint.contains_key(role) {
            if let Some(c) = from(&paint, of) {
                paint.insert(role, c);
            }
        }
    }
    if let Some(s) = from(&paint, "skin") {
        // Cheeks and lips are the skin's own colour, warmer.
        paint.insert("blush", [s[0] * 0.99, s[1] * 0.965, s[2] * 0.955]);
        paint.insert("lip", [s[0] * 0.86, s[1] * 0.66, s[2] * 0.68]);
    }
    let start = colours.len();
    let slots: Vec<u8> = f
        .colours
        .iter()
        .enumerate()
        .map(|(j, own)| {
            let rgb = match f.roles.get(j).and_then(|r| paint.get(r.as_str())) {
                Some(c) => c.iter().map(|x| (x * f.shade.get(j).copied().unwrap_or(1.0)).min(255.0)).collect(),
                None => own.clone(),
            };
            models::block_slot(colours, start, models::linear_colour(&rgb))
        })
        .collect();
    let block = (models::FIXED_SLOTS + start) as u32;
    let mut dressed = |sit: bool, problems: &mut Vec<String>| -> Option<Rig> {
        let mut f = f.clone();
        let lacking = f.wear(wears, sit);
        if !lacking.is_empty() {
            problems.push(format!("folk: town_{} has no {lacking:?} to wear", BODIES[body]));
        }
        let mut rig = models[at].rig.clone()?;
        let first = models.len();
        // Any part with voxels will do for one the entry's own outfit hides
        // (trousers under a skirt): only that it has some is looked at.
        let whole = rig.bones.iter().map(|b| b.model).find(|&m| !models[m].mesh.quads.is_empty())?;
        for b in &mut rig.bones {
            let m = &models[b.model];
            let mut part = facets::twin(m, None);
            if part.mesh.quads.is_empty() {
                part.mesh = models[whole].mesh.clone();
            }
            part.block = block;
            b.model = models.len();
            models.push(part);
        }
        let bones: Vec<String> = rig.bones.iter().map(|b| b.name.clone()).collect();
        facets::dress(models, first, &bones, &f, &slots, models[at].voxel);
        Some(rig)
    };
    let rig = dressed(false, problems)?;
    let cut = wears.iter().any(|w| f.extras.contains_key(&format!("{w}_sit")));
    let seated = if cut { dressed(true, problems) } else { None };
    let m = &models[at];
    Some(Look {
        body,
        rig,
        seated,
        voxel: m.voxel,
        pivot: m.pivot,
        height: m.height,
        basket: wears.iter().any(|w| w == "basket"),
        cane: wears.iter().any(|w| w == "cane"),
    })
}
