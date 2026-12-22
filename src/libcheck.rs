//! Every problem with the library and the world it is
//! loaded for, for `--validate` and the load screen.

use crate::library::*;
use crate::world::flora::Form;
use std::collections::HashMap;

/// What `--validate` checks of one kind of entry (`library::Kind`). Every
/// kind in `library_kinds!` has one, or this file does not compile.
trait Check: Kind {
    /// Whether two entries of one name are reported.
    const TWICE: bool = true;

    /// Every problem with the kind's entries: cross-references that don't
    /// resolve, duplicate ids, bad verbs.
    fn check(lib: &Library, out: &mut Vec<String>);
}

/// Cross-references that don't resolve, duplicate names and ids, bad verbs:
/// each kind's own checks in the order the kinds load, then the names
/// defined twice.
pub fn validate(lib: &Library) -> Vec<String> {
    let mut out = Vec::new();
    macro_rules! check_all {
        ($($(#[$doc:meta])* $field:ident: $kind:ty,)*) => {
            $(<$kind as Check>::check(lib, &mut out);)*
            $(twice(&lib.$field, &mut out);)*
        };
    }
    lur_world::library_kinds!(check_all);
    // The kart adventure's parts, rivals and roadside scenes, and the
    // challenge ladders (library/adventure, library/missions).
    let root = crate::library::data_root();
    out.extend(crate::adventure::catalog::Catalogue::load(&root).errors.into_iter().map(|e| format!("adventure: {e}")));
    for l in [crate::missions::ladder::Ladder::Kart, crate::missions::ladder::Ladder::Arena] {
        if let Err(e) = crate::missions::ladder::load(&root, l) {
            out.push(format!("missions: {e}"));
        }
    }
    out
}

/// Names that more than one entry of a kind has.
fn twice<T: Check>(table: &Table<T>, out: &mut Vec<String>) {
    if !T::TWICE {
        return;
    }
    let mut seen = std::collections::HashSet::new();
    for n in table.iter().map(|e| e.name()) {
        if !seen.insert(n) {
            out.push(format!("{} {n} defined twice", T::WHAT));
        }
    }
}

/// By name: a material this world has no id for still exists.
fn mat(lib: &Library, name: &str, what: &str, out: &mut Vec<String>) {
    if lib.material(name).is_none() && !lib.materials.iter().any(|m| m.name == name) {
        out.push(format!("{what}: unknown material {name}"));
    }
}

fn realm(lib: &Library, r: &String, what: &str, out: &mut Vec<String>) {
    if !lib.realms.iter().any(|x| &x.name == r) {
        out.push(format!("{what}: unknown realm {r} (library/realms/)"));
    }
}

impl Check for MaterialDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        let mut seen = HashMap::new();
        for m in &lib.materials {
            if let Some(i) = m.file_id.filter(|i| !(17..255).contains(i)) {
                out.push(format!("material {}: id {i} outside 17..254", m.name));
            }
            if let Some(d) = &m.drift {
                // The field is shipped as the multiply that takes the
                // material's own texture to each end, so an end the texture
                // cannot reach is worth saying before the world is built.
                let face = m.top.as_ref().unwrap_or(&m.texture);
                let (calm, classic) = d.pairs();
                for (style, pair, base) in [("calm", calm, face.calm.as_ref().map_or(face.base, |c| c.base)), ("classic", classic, face.base)] {
                    let Some([lo, hi]) = pair else { continue };
                    let gap = [0, 1, 2].map(|i| lo[i] - hi[i]);
                    if (gap[0] * gap[0] + gap[1] * gap[1] + gap[2] * gap[2]).sqrt() < MIN_APART {
                        out.push(format!("material {}: the two ends of its {style} drift are the same colour to look at", m.name));
                    }
                    for (end, c) in [("first", lo), ("second", hi)] {
                        if let Some(i) = (0..3).find(|&i| base[i] <= 1.0 || !(0.0..=2.0).contains(&(c[i] / base[i]))) {
                            out.push(format!(
                                "material {}: the {end} end of its {style} drift is out of reach in {}: the texture is {:.0} there and the drift asks for {:.0}",
                                m.name,
                                ["red", "green", "blue"][i],
                                base[i],
                                c[i]
                            ));
                            break;
                        }
                    }
                }
            }
            if let Some(other) = m.file_id.and_then(|i| seen.insert(i, m.name.clone())) {
                out.push(format!("material {}: id {} already used by {other}", m.name, m.file_id.unwrap_or(0)));
            }
            // What grows on it (mesh/sprites.rs): a rule the engine has, a
            // leaf shape only on leaves, and an entry wherever the name says
            // LEAVES, GRASS, NEEDLES and the like, since without one nothing
            // grows there and that is more often forgotten than meant.
            use crate::mesh::sprites::{guess, LEAF_SHAPES, SPRITE_RULES};
            match &m.sprites {
                Some(s) => {
                    if !SPRITE_RULES.contains(&s.rule()) {
                        out.push(format!("material {}: sprites {:?} is not a rule (one of {})", m.name, s.rule(), SPRITE_RULES.join(", ")));
                    }
                    if let Some(sh) = s.shape() {
                        if s.rule() != "leaves" && s.rule() != "sparse leaves" {
                            out.push(format!("material {}: only leaves and sparse leaves take a shape, not {}", m.name, s.rule()));
                        } else if !LEAF_SHAPES.iter().any(|(n, _)| *n == sh) {
                            let all: Vec<&str> = LEAF_SHAPES.iter().map(|(n, _)| *n).collect();
                            out.push(format!("material {}: leaf shape {sh:?} is not one of {}", m.name, all.join(", ")));
                        }
                    }
                }
                None if m.coat_of.is_none() => {
                    if let Some((rule, shape)) = guess(&m.name.to_uppercase().replace('_', " ")) {
                        let want = match shape {
                            Some(sh) => format!("{{\"rule\": \"{rule}\", \"shape\": \"{sh}\"}}"),
                            None => format!("\"{rule}\""),
                        };
                        out.push(format!(
                            "material {}: its name reads like {rule} but nothing grows on it: give it \"sprites\": {want}, or \"none\"",
                            m.name
                        ));
                    }
                }
                None => {}
            }
            // Litter (`scatter`): a sprite the engine draws, at a share it can
            // reach.
            for e in &m.scatter {
                if crate::mesh::sprites::litter_index(&e.sprite).is_none() {
                    let all: Vec<&str> = crate::mesh::sprites::LITTER_KINDS.iter().map(|l| l.name).collect();
                    out.push(format!("material {}: scatter {:?} is not litter the engine draws (one of {})", m.name, e.sprite, all.join(", ")));
                }
                if !(0.0..=1.0).contains(&e.share) {
                    out.push(format!("material {}: scatter {} share {} is outside 0 to 1", m.name, e.sprite, e.share));
                }
            }
            // An old name must be free: a material that has it now wins, so
            // the merge would quietly do nothing.
            for w in &m.was {
                if lib.materials.iter().any(|o| &o.name == w) {
                    out.push(format!("material {}: was {w}, but a material is still called that", m.name));
                }
                if let Some(o) = lib.materials.iter().find(|o| o.name != m.name && o.was.contains(w)) {
                    out.push(format!("material {}: was {w}, and so was {}", m.name, o.name));
                }
            }
        }
    }
}

impl Check for PlantDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for (pi, p) in lib.plants.iter().enumerate() {
            if p.hosts.iter().any(|h| !["tree", "cliff", "wall", "rock", "ground"].contains(&h.as_str())) {
                out.push(format!("plant {}: hosts must be \"tree\", \"cliff\", \"wall\", \"rock\" or \"ground\"", p.name));
            }
            if let Some(c) = &p.crust {
                if c != "bracket" && c != "patch" {
                    out.push(format!("plant {}: crust must be \"bracket\" or \"patch\"", p.name));
                }
            }
            if let Some(site) = &p.site {
                for (field, r) in site.ranges() {
                    if let Some([lo, hi]) = r {
                        if !(0.0..=1.0).contains(&lo) || !(0.0..=1.0).contains(&hi) || lo > hi {
                            out.push(format!("plant {}: site {field} must be [lo, hi] with 0 <= lo <= hi <= 1", p.name));
                        }
                    }
                }
                if matches!(p.form, crate::world::flora::Form::Vine | crate::world::flora::Form::Crust) && !p.hosts.iter().any(|h| h == "ground") {
                    out.push(format!("plant {}: a vine or crust grows on its host; a site block does nothing", p.name));
                }
            }
            for v in &p.vines {
                if !lib.plant(&v.plant).is_some_and(|i| lib.plants[i].form == crate::world::flora::Form::Vine) {
                    out.push(format!("plant {}: vines names {}, which is not a plant of form \"vine\"", p.name, v.plant));
                }
            }
            for a in p.affords.iter().filter(|a| !crate::creatures::affordance::AFFORDANCES.contains(&a.as_str())) {
                out.push(format!("plant {}: unknown affordance {a}", p.name));
            }
            mat(lib, &p.bark, &format!("plant {}", p.name), out);
            if let Some(l) = &p.leaf {
                mat(lib, l, &format!("plant {}", p.name), out);
            }
            if let Some(l) = &p.autumn {
                mat(lib, l, &format!("plant {}", p.name), out);
            }
            if let Some(l) = &p.flower {
                mat(lib, l, &format!("plant {}", p.name), out);
            }
            for x in &p.flower_seasons {
                if !["spring", "summer", "autumn", "winter"].contains(&x.as_str()) {
                    out.push(format!("plant {}: flower_seasons: unknown season {x}", p.name));
                }
            }
            let pwhat = format!("plant {}", p.name);
            check_morphs(&p.morphs, &PLANT_SLOTS.map(String::from), true, &pwhat, lib, out);
            check_coats(&lib.plant_coats(pi), &pwhat, out);
            if p.water_depth.is_some() && p.standing_water.is_some() {
                out.push(format!("plant {}: water_depth (kelp) and standing_water don't go together", p.name));
            }
            // Water plants: kelp, the coral forms, and crusts that grow on
            // rock under the water (plate coral on a reef wall).
            let water_form = p.form == Form::Kelp || p.form.is_coral();
            if water_form && p.water_depth.is_none() {
                out.push(format!("plant {}: a {} needs water_depth", p.name, p.form));
            }
            // Canes may grow under water too: sea whips.
            if p.water_depth.is_some() && !water_form && p.form != Form::Crust && p.form != Form::Canes {
                out.push(format!("plant {}: water_depth goes with kelp, coral, crust and canes forms (water plants)", p.name));
            }
            if !(0.0..=1.0).contains(&p.rarity) || (p.rarity > 0.0 && p.like.is_none()) {
                out.push(format!("plant {}: rarity must be 0..1 and needs a parent (like)", p.name));
            }
        }
        for p in &lib.plants {
            p.realms.iter().for_each(|r| realm(lib, r, &format!("plant {}", p.name), out));
        }
    }
}

impl Check for StructureDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for s in &lib.structures {
            for v in s.slots.values() {
                mat(lib, v, &format!("structure {}", s.name), out);
            }
            fn walk(ops: &[Op], f: &mut dyn FnMut(&str)) {
                for op in ops {
                    match op {
                        Op::Box { mat, .. }
                        | Op::Walls { mat, .. }
                        | Op::Gable { mat, .. }
                        | Op::Ellipsoid { mat, .. }
                        | Op::Cylinder { mat, .. }
                        | Op::Log { mat, .. }
                        | Op::Disc { mat, .. }
                        | Op::Dish { mat, .. }
                        | Op::Segment { mat, .. }
                        | Op::Set { mat, .. } => f(mat),
                        Op::RecolourBelow { .. } | Op::Recolour { .. } => {}
                        Op::Repeat { ops, .. } => walk(ops, f),
                    }
                }
            }
            let mut bad = Vec::new();
            // By name, not by id: past 238 materials a world leaves the ones
            // it cannot reach without an id, and a structure it never places
            // is not a misspelling.
            walk(&s.ops, &mut |m| {
                if m != "carve" && !s.slots.contains_key(m) && lib.material(m).is_none() && !lib.materials.iter().any(|d| d.name == m) {
                    bad.push(m.to_string());
                }
            });
            for b in bad {
                out.push(format!("structure {}: {b} is neither a slot nor a material", s.name));
            }
        }
    }
}

// Route kits.
impl Check for crate::world::route::kit::KitDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for k in &lib.kits {
            if !["grade", "deck", "follow", "none", "bore"].contains(&k.ground.as_str()) {
                out.push(format!("kit {}: ground must be grade, deck, follow, none or bore, not {}", k.name, k.ground));
            }
            if let Some(m) = &k.mat {
                mat(lib, m, &format!("kit {}", k.name), out);
            }
            if let Some(m) = &k.shoulder {
                mat(lib, m, &format!("kit {}", k.name), out);
            }
            for r in &k.rails {
                mat(lib, &r.mat, &format!("kit {} rail", k.name), out);
                if let Some(m) = &r.mat2 {
                    mat(lib, m, &format!("kit {} rail", k.name), out);
                }
                if r.to <= r.from {
                    out.push(format!("kit {}: a rail from {} to {} holds no voxels", k.name, r.from, r.to));
                }
            }
            for p in &k.posts {
                mat(lib, &p.mat, &format!("kit {} post", k.name), out);
                if p.size[0] >= p.every {
                    out.push(format!("kit {}: posts {} m long every {} m run together into a wall", k.name, p.size[0], p.every));
                }
            }
            if let Some(d) = &k.deck {
                mat(lib, &d.mat, &format!("kit {} deck", k.name), out);
                if let Some(u) = &d.under {
                    mat(lib, u, &format!("kit {} deck", k.name), out);
                }
            }
            if let Some(w) = &k.walk {
                mat(lib, &w.mat, &format!("kit {} walk", k.name), out);
                if let Some(c) = &w.kerb {
                    mat(lib, c, &format!("kit {} kerb", k.name), out);
                }
            }
            if let Some(p) = &k.piers {
                mat(lib, &p.mat, &format!("kit {} pier", k.name), out);
            }
            if let Some(s) = &k.span {
                if lib.kit(s).is_none() {
                    out.push(format!("kit {}: unknown span kit {s}", k.name));
                } else if s == &k.name {
                    out.push(format!("kit {}: names itself as its own span", k.name));
                }
            }
            if k.ground == "deck" && k.deck.is_none() {
                out.push(format!("kit {}: a deck line needs a deck", k.name));
            }
            if k.width <= 0.0 && k.ground == "grade" {
                out.push(format!("kit {}: a graded line with no width paves nothing", k.name));
            }
        }
    }
}

impl Check for crate::world::city::Kit {
    fn check(lib: &Library, out: &mut Vec<String>) {
        // City kits: every material and plant they name. Checked by name
        // rather than by id, since only the materials the world being built
        // reaches have ids (`reach`).
        for k in &lib.cities {
            for n in k.names() {
                let known = lib.materials.iter().any(|m| &m.name == n) || lib.plants.iter().any(|p| &p.name == n);
                if !known {
                    out.push(format!("city kit {}: no material or plant called {n}", k.name));
                }
            }
            let d = &k.dress;
            for n in d.lamp.iter().chain(&d.cafes) {
                if lib.structure(n).is_none() {
                    out.push(format!("city kit {}: no structure called {n}", k.name));
                }
            }
            for n in [&d.fascia, &d.hanging, &d.board].into_iter().flatten() {
                if lib.sign_style(n).is_none() {
                    out.push(format!("city kit {}: no sign style called {n}", k.name));
                }
            }
            // The walls, fences and hedges of its towns are route kits.
            for n in k.town.route_kits() {
                if !lib.kits.iter().any(|r| &r.name == n) {
                    out.push(format!("city kit {}: no route kit called {n}", k.name));
                }
            }
        }
    }
}

impl Check for CreatureDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for (ci, c) in lib.creatures.iter().enumerate() {
            for (name, v) in [
                ("rain", c.behaviour.rain),
                ("snow", c.behaviour.snow),
                ("heat", c.behaviour.heat),
                ("wind", c.behaviour.wind),
                ("winter", c.behaviour.winter),
            ] {
                if let Some(v) = v {
                    if !(0.0..=1.0).contains(&v) {
                        out.push(format!("creature {}: {name} must be 0 to 1, not {v}", c.name));
                    }
                }
            }
            if let Some(o) = c.behaviour.off_hours {
                if !(0.0..=1.0).contains(&o) {
                    out.push(format!("creature {}: off_hours must be 0 to 1, not {o}", c.name));
                }
            }
            for n in c.behaviour.flees_from.iter().chain(&c.behaviour.hunts) {
                if n != "player" && lib.creature(n).is_none() {
                    out.push(format!("creature {}: unknown creature {n}", c.name));
                }
            }
            if let Some(w) = &c.in_water {
                // The water form is handed to a mover that wants water under
                // it, and nothing else in the library would put it there.
                if !matches!(crate::creatures::locomotion::verb(w.movement).mover, crate::creatures::locomotion::Mover::School) {
                    out.push(format!("creature {}: in_water movement must be school, not {}", c.name, w.movement));
                }
                if w.movement == c.behaviour.movement {
                    out.push(format!("creature {}: in_water repeats its land movement; leave it out", c.name));
                }
            }
            crate::anim::validate(c, out);
            let roles: Vec<crate::anim::Role> = c.rig.as_ref().map_or(Vec::new(), |r| r.bones.iter().map(|b| b.role).collect());
            crate::creatures::display::validate(&c.name, &c.behaviour.displays, c.behaviour.movement, &roles, out);
            if let Some(v) = &c.behaviour.voice {
                crate::creatures::voice::validate(&c.name, v, &c.behaviour.displays, out);
            }
            for d in c.behaviour.displays.iter().filter(|d| d.food_local() && d.food.is_none()) {
                out.push(format!("creature {}: display {} has the local param but no food", c.name, d.kind));
            }
            for f in c.behaviour.displays.iter().filter_map(|d| d.food.as_ref()) {
                if lib.creature(f).is_none() && !lib.collectibles.iter().any(|i| i.name == *f) {
                    out.push(format!("creature {}: display food {f} is no creature or collectible", c.name));
                }
            }
            op_colours(&c.ops, &c.colors, &format!("creature {}", c.name), out);
            if let Some(g) = &c.behaviour.group {
                if g.size[0] == 0 || g.size[0] > g.size[1] {
                    out.push(format!("creature {}: group size must be [low, high] with 1 <= low <= high", c.name));
                }
            }
            if !(0.0..=1.0).contains(&c.rarity) || (c.rarity > 0.0 && c.like.is_none()) {
                out.push(format!("creature {}: rarity must be 0..1 and needs a parent (like)", c.name));
            }
            let slots: Vec<String> = c.colors.keys().cloned().collect();
            let cwhat = format!("creature {}", c.name);
            check_morphs(&c.morphs, &slots, false, &cwhat, lib, out);
            let coats = lib.creature_coats(ci);
            check_coats(&coats, &cwhat, out);
            check_fit(&coats, &c.colors, &cwhat, out);
            for (k, f) in c.forms.each() {
                if lib.creature(f).is_none() {
                    out.push(format!("{cwhat}: form {k} names {f}, which is no creature"));
                }
            }
        }
        for c in &lib.creatures {
            c.realms.iter().for_each(|r| realm(lib, r, &format!("creature {}", c.name), out));
        }
    }
}

impl Check for BiomeDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for b in &lib.biomes {
            let what = format!("biome {}", b.name);
            mat(lib, &b.surface, &what, out);
            mat(lib, &b.subsurface, &what, out);
            if let Some(r) = &b.rock {
                mat(lib, r, &what, out);
            }
            if let Some(t) = b.far_cover.as_ref().and_then(|c| c.tint.as_ref()) {
                mat(lib, t, &format!("{what} far_cover"), out);
            }
            if let Some(s) = b.soil.filter(|s| !(0.0..=1.0).contains(s)) {
                out.push(format!("{what}: soil {s} must be 0 to 1"));
            }
            match &b.habitat {
                None => out.push(format!("{what}: names no habitat (library/habitats/)")),
                Some(h) if !lib.habitats.iter().any(|x| &x.name == h) => out.push(format!("{what}: unknown habitat {h}")),
                _ => {}
            }
            for p in &b.plants {
                match lib.plant(&p.plant) {
                    None => out.push(format!("{what}: unknown plant {}", p.plant)),
                    Some(i) => check_pick(&p.morph, &lib.plant_coats(i), &p.plant, &what, out),
                }
            }
            for f in &b.features {
                if lib.structure(&f.structure).is_none() {
                    out.push(format!("{what}: unknown structure {}", f.structure));
                }
            }
            for c in b.creatures.iter().chain(&b.cave_creatures) {
                if c.spawn_chance.is_some_and(|p| !(0.0..=1.0).contains(&p)) {
                    out.push(format!("{what}: {}: spawn_chance is a chance, 0 to 1", c.creature));
                }
                match lib.creature(&c.creature) {
                    None => out.push(format!("{what}: unknown creature {}", c.creature)),
                    Some(i) => check_pick(&c.morph, &lib.creature_coats(i), &c.creature, &what, out),
                }
            }
            for c in &b.collectibles {
                if lib.collectible(&c.item).is_none() {
                    out.push(format!("{what}: unknown collectible {}", c.item));
                }
            }
        }
        near_copies(lib, out);
        for b in &lib.biomes {
            for (r, s) in b.realm.iter().flatten() {
                realm(lib, r, &format!("biome {}", b.name), out);
                if !(0.0..=1.0).contains(s) {
                    out.push(format!("biome {}: realm {r} strength must be 0 to 1", b.name));
                }
            }
        }
    }
}

impl Check for lur_world::library::CaveDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for c in &lib.caves {
            let what = format!("cave kind {}", c.name);
            for m in c.wall.iter().chain(c.floor.iter()) {
                mat(lib, m, &what, out);
            }
            for f in &c.formations {
                mat(lib, &f.mat, &what, out);
                if f.length[0] > f.length[1] || f.radius[0] > f.radius[1] {
                    out.push(format!("{what}: a formation's length and radius are [low, high]"));
                }
            }
            for u in &c.creatures {
                if lib.creature(&u.creature).is_none() {
                    out.push(format!("{what}: unknown creature {}", u.creature));
                }
            }
            if !(0.0..=1.0).contains(&c.light.level) {
                out.push(format!("{what}: light.level is a share of the open sky's fill, 0 to 1"));
            }
        }
    }
}

impl Check for HabitatDef {
    // Two of one name were not reported for this kind before the checks
    // were split by kind, and that is left as it was.
    const TWICE: bool = false;

    fn check(lib: &Library, out: &mut Vec<String>) {
        for h in &lib.habitats {
            for (k, v) in h.values() {
                if v.is_some_and(|v| !(0.0..=1.0).contains(&v)) {
                    out.push(format!("habitat {}: {k} must be 0 to 1", h.name));
                }
            }
            for f in h.forage.iter().filter(|f| !FORAGE.contains(&f.as_str())) {
                out.push(format!("habitat {}: unknown forage {f} (one of {})", h.name, FORAGE.join(", ")));
            }
        }
    }
}

impl Check for SubstanceDef {
    // Two of one name were not reported for this kind before the checks
    // were split by kind, and that is left as it was.
    const TWICE: bool = false;

    fn check(lib: &Library, out: &mut Vec<String>) {
        // Substances (world/substance.rs): what they name must be a material,
        // and no material may be named by two.
        let mut claimed: HashMap<&str, &str> = HashMap::new();
        for s in &lib.substances {
            let what = format!("substance {}", s.name);
            if !s.unbreakable && !(s.hardness > 0.0 && s.hardness.is_finite()) {
                out.push(format!("{what}: hardness must be above 0"));
            }
            if !(s.weathering >= 0.0) {
                out.push(format!("{what}: weathering must be 0 or more"));
            }
            for m in &s.materials {
                // By entry, not id: a world holds ids only for what it reaches.
                if !lib.materials.iter().any(|x| &x.name == m) {
                    out.push(format!("{what}: unknown material {m}"));
                }
                if let Some(other) = claimed.insert(m.as_str(), s.name.as_str()) {
                    out.push(format!("{what}: material {m} is already {other}"));
                }
            }
            for k in s.names.iter().filter(|k| k.trim().is_empty()) {
                out.push(format!("{what}: an empty `match` fragment {k:?} matches everything"));
            }
        }
    }
}

impl Check for RealmDef {
    // Two of one name were not reported for this kind before the checks
    // were split by kind, and that is left as it was.
    const TWICE: bool = false;

    fn check(lib: &Library, out: &mut Vec<String>) {
        for r in &lib.realms {
            let what = format!("realm {}", r.name);
            for (h, cast) in &r.habitats {
                if !lib.habitats.iter().any(|x| &x.name == h) {
                    out.push(format!("{what}: unknown habitat {h}"));
                }
                for u in cast.plants.iter().filter(|u| lib.plant(&u.plant).is_none()) {
                    out.push(format!("{what}: {h}: unknown plant {}", u.plant));
                }
                for c in cast.creatures.iter().filter(|c| lib.creature(&c.creature).is_none()) {
                    out.push(format!("{what}: {h}: unknown creature {}", c.creature));
                }
            }
            for (a, b) in &r.ground {
                mat(lib, a, &what, out);
                mat(lib, b, &what, out);
            }
            if !(0.0..=1.0).contains(&r.mist) {
                out.push(format!("{what}: mist must be 0 to 1"));
            }
        }
    }
}

impl Check for CollectibleDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for c in &lib.collectibles {
            op_colours(&c.ops, &c.colors, &format!("collectible {}", c.name), out);
        }
    }
}

impl Check for crate::world::places::SignStyle {
    // Two of one name were not reported for this kind before the checks
    // were split by kind, and that is left as it was.
    const TWICE: bool = false;

    fn check(lib: &Library, out: &mut Vec<String>) {
        for s in &lib.signs {
            if let Some(post) = &s.post {
                if lib.structure(post).is_none() {
                    out.push(format!("sign {}: unknown structure {post}", s.name));
                }
            }
            if s.board[0] <= 0.0 || s.board[1] <= 0.0 {
                out.push(format!("sign {}: board must have a width and a height", s.name));
            }
        }
    }
}

impl Check for WeaponDef {
    fn check(lib: &Library, out: &mut Vec<String>) {
        for w in &lib.weapons {
            let what = format!("weapon {}", w.name);
            // 1 to 10 are the digits; 11 is the super weapon, past them.
            if !(1..=11).contains(&w.slot) {
                out.push(format!("{what}: slot {} is not 1 to 11", w.slot));
            }
            if !w.view.is_empty() && crate::combat::viewmodel::shape_of(&w.view).is_none() {
                out.push(format!("{what}: no view called {} (combat::real::REAL)", w.view));
            }
            if w.ammo_start > w.ammo_max {
                out.push(format!("{what}: ammo_start {} is over ammo_max {}", w.ammo_start, w.ammo_max));
            }
            if let Some(d) = &w.dig {
                if !(0.1..=2.0).contains(&d.radius) {
                    out.push(format!("{what}: a bite of {} m is not 0.1 to 2 metres", d.radius));
                }
                if !(10.0..=1200.0).contains(&d.rpm) {
                    out.push(format!("{what}: {} bites a minute is not 10 to 1200", d.rpm));
                }
                if !(0.5..=8.0).contains(&d.range) {
                    out.push(format!("{what}: a spade that reaches {} m is not 0.5 to 8 metres", d.range));
                }
            }
            for b in &w.grip {
                if b[2] <= 0.0 || b[3] <= 0.0 || b[0] < 0.0 || b[1] < 0.0 || b[0] + b[2] > 1.0 || b[1] + b[3] > 1.0 {
                    out.push(format!("{what}: grip box {b:?} is not inside the 0..1 panel"));
                }
            }
            if w.mag > 0 && w.reload_s <= 0.0 {
                out.push(format!("{what}: a magazine of {} needs a reload_s", w.mag));
            }
            if w.zoom != 0.0 && !(0.05..=0.9).contains(&w.zoom) {
                out.push(format!("{what}: a zoom of {} is not between 0.05 and 0.9", w.zoom));
            }
            // A sight and a second mode share the right button only when the
            // mode charges: holding it scopes and winds up, letting go fires.
            // A mode that fires on the press would loose a round every time
            // somebody reached for the sight.
            if w.zoom > 0.0 && w.alt.as_ref().is_some_and(|a| a.charge_s <= 0.0) {
                out.push(format!("{what}: the right button cannot be both a sight and a mode that fires on the press (give it a charge_s)"));
            }
            if w.alt.as_ref().is_some_and(|a| a.recall.is_some()) && w.fire.lodge_s <= 0.0 {
                out.push(format!("{what}: the right button recalls a bolt the left never leaves in a wall (no lodge_s)"));
            }
            if w.fire.recall.is_some() {
                out.push(format!("{what}: a recall belongs on the right button"));
            }
            if let Some(kind) = &w.ammo_type {
                for o in &lib.weapons {
                    if o.name != w.name && o.ammo_type.as_ref() == Some(kind) && o.ammo_max != w.ammo_max {
                        out.push(format!("{what}: shares {kind} with {} but holds {} of it to its {}", o.name, w.ammo_max, o.ammo_max));
                    }
                }
            }
            if w.mag == 0 && w.reload_s > 0.0 {
                out.push(format!("{what}: reload_s means nothing without a mag"));
            }
            for (which, f) in [("fire", Some(&w.fire)), ("alt", w.alt.as_ref())] {
                let Some(f) = f else { continue };
                let what = format!("{what} {which}");
                if f.rpm <= 0.0 {
                    out.push(format!("{what}: rpm must be over 0"));
                }
                if f.pellets == 0 {
                    out.push(format!("{what}: 0 pellets fires nothing"));
                }
                if f.per_shot == 0 && f.recall.is_none() {
                    out.push(format!("{what}: per_shot 0 never runs out of ammo"));
                }
                if f.charge_s > 0.0 && f.charge_mult <= 1.0 {
                    out.push(format!("{what}: a charge worth {} is a wait for nothing", f.charge_mult));
                }
                if f.charge_s <= 0.0 && f.charge_mult != 1.0 {
                    out.push(format!("{what}: charge_mult means nothing without a charge_s"));
                }
                if f.head_mult < 1.0 {
                    out.push(format!("{what}: head_mult {} punishes a head shot", f.head_mult));
                }
                if f.bore_r > 0.0 {
                    if f.kind == FireKind::Shell {
                        out.push(format!("{what}: a shell cannot bore -- only a ray cuts as it goes"));
                    }
                    if !(0.1..=3.0).contains(&f.bore_r) {
                        out.push(format!("{what}: bore_r {} is not 0.1 to 3 metres", f.bore_r));
                    }
                }
                if f.billow > 0.0 {
                    if f.kind != FireKind::Beam {
                        out.push(format!("{what}: only a beam billows"));
                    }
                    if f.billow > 4.0 {
                        out.push(format!("{what}: a billow of {} is over four flamethrowers thick", f.billow));
                    }
                }
                if f.twist > 0.0 {
                    if f.kind != FireKind::Beam {
                        out.push(format!("{what}: only a beam has a thread round it to turn"));
                    }
                    if !(0.1..=20.0).contains(&f.twist) {
                        out.push(format!("{what}: a twist of {} turns a second is not 0.1 to 20", f.twist));
                    }
                }
                if let Some(c) = &f.cluster {
                    if f.kind != FireKind::Shell {
                        out.push(format!("{what}: only a shell can break into little ones"));
                    }
                    if !(2..=24).contains(&c.count) {
                        out.push(format!("{what}: a cluster of {} is not 2 to 24", c.count));
                    }
                    if c.speed <= 0.0 {
                        out.push(format!("{what}: the little ones need a speed to be thrown at"));
                    }
                    if c.fuse_s <= 0.0 {
                        out.push(format!("{what}: the little ones need a fuse, or they never go off"));
                    }
                    if c.damage <= 0.0 && c.splash.is_none() {
                        out.push(format!("{what}: the little ones do nothing at all"));
                    }
                    if !c.look.is_empty() && crate::combat::viewmodel::shell_of(&c.look).is_none() {
                        out.push(format!("{what}: no shell called {} ({})", c.look, crate::combat::viewmodel::SHELLS.join(", ")));
                    }
                }
                if f.goo_r > 0.0 {
                    if f.kind != FireKind::Shell {
                        out.push(format!("{what}: only a shell can lay goo -- a ray has nothing to leave behind"));
                    }
                    if !(0.2..=2.0).contains(&f.goo_r) {
                        out.push(format!("{what}: goo_r {} is not 0.2 to 2 metres", f.goo_r));
                    }
                    if f.stick_s <= 0.0 {
                        out.push(format!("{what}: goo_r needs a stick_s: that is the glob's fuse"));
                    }
                    if f.splash.is_none() {
                        out.push(format!("{what}: goo_r needs a splash: that is what the glob does when it goes"));
                    }
                }
                if !(0.0..=1.0).contains(&f.falloff) {
                    out.push(format!("{what}: falloff {} is not 0 to 1", f.falloff));
                }
                if f.arc_jumps > 0 && f.kind != FireKind::Beam {
                    out.push(format!("{what}: only a beam can arc from body to body"));
                }
                if f.arc_jumps > 0 && f.arc_m <= 0.0 {
                    out.push(format!("{what}: an arc needs arc_m, how far it can jump"));
                }
                match f.kind {
                    FireKind::Hitscan => {
                        if f.range <= 0.0 {
                            out.push(format!("{what}: a ray needs a range"));
                        }
                        if f.speed != 0.0 || f.bounces != 0 {
                            out.push(format!("{what}: speed and bounces mean nothing to a ray"));
                        }
                    }
                    FireKind::Shell => {
                        if f.speed <= 0.0 {
                            out.push(format!("{what}: a shell needs a speed"));
                        }
                        if f.pellets > 1 && f.spread_deg <= 0.0 {
                            out.push(format!("{what}: {} shells with no spread all fly the same line", f.pellets));
                        }
                        if f.stick_s > 0.0 && f.splash.is_none() {
                            out.push(format!("{what}: a shell that sticks has to have a burst to go off with"));
                        }
                    }
                    FireKind::Beam => {
                        if f.range <= 0.0 {
                            out.push(format!("{what}: a beam needs a range"));
                        }
                        if f.pellets > 1 || f.spread_deg > 0.0 {
                            out.push(format!("{what}: a beam is one line, so pellets and spread mean nothing"));
                        }
                        if f.splash.is_some() {
                            out.push(format!("{what}: a beam cannot burst -- it would go off every step it was held"));
                        }
                    }
                }
                if f.stick_s > 0.0 && f.kind != FireKind::Shell {
                    out.push(format!("{what}: only a shell can stick to anything"));
                }
                if f.head_mult > 1.0 && f.kind == FireKind::Shell && f.splash.is_some() {
                    out.push(format!("{what}: a shell that bursts where it lands has no head shot"));
                }
                if (f.lodge_s > 0.0 || f.wake_m > 0.0 || f.recall.is_some()) && f.kind != FireKind::Shell {
                    out.push(format!("{what}: lodge_s, wake_m and recall are for shells"));
                }
                if f.lodge_s > 0.0 && (f.bounces > 0 || f.splash.is_some() || f.stick_s > 0.0 || f.goo_r > 0.0) {
                    out.push(format!("{what}: a round that lodges does not bounce, burst, stick or lay goo"));
                }
                if f.wake_m > 0.0 && f.wake_push <= 0.0 {
                    out.push(format!("{what}: a wake_m with no wake_push pushes nobody"));
                }
                if f.recall.is_some() && f.per_shot != 0 {
                    out.push(format!("{what}: a recall fires nothing, so it costs nothing (per_shot 0)"));
                }
                if !f.look.is_empty() && crate::combat::viewmodel::shell_of(&f.look).is_none() {
                    out.push(format!("{what}: no shell called {} ({})", f.look, crate::combat::viewmodel::SHELLS.join(", ")));
                }
                if let Some(sp) = &f.splash {
                    if sp.radius <= 0.0 {
                        out.push(format!("{what}: a burst needs a radius"));
                    }
                }
            }
        }
        // A weapon's digit is its role's, so the guns a kit puts in one match
        // never share one (weapon_kit.rs).
        for w in &lib.weapons {
            match crate::weapon_kit::slot(&w.role) {
                None => out.push(format!("weapon {}: role {:?} is not one of {}", w.name, w.role, crate::weapon_kit::ROLES.map(|r| r.0).join(", "))),
                Some(s) if s != w.slot => out.push(format!("weapon {}: slot {} is not its role {}'s, {s}", w.name, w.slot, w.role)),
                Some(_) => {}
            }
        }
        out.extend(crate::weapon_kit::check(lib));
    }
}

// An effect has no checks here, as it had none before the checks were
// split by kind.
impl Check for lur_world::defs::fx::FxDef {
    // Two of one name were not reported for this kind before the checks
    // were split by kind, and that is left as it was.
    const TWICE: bool = false;

    fn check(_lib: &Library, _out: &mut Vec<String>) {}
}

// A lettering style has no checks here, as it had none before the checks were
// split by kind.
impl Check for lur_world::defs::lettering::StyleDef {
    // Two of one name were not reported for this kind before the checks
    // were split by kind, and that is left as it was.
    const TWICE: bool = false;

    fn check(_lib: &Library, _out: &mut Vec<String>) {}
}

// A juice recipe has no checks here, as it had none before the checks were
// split by kind.
impl Check for lur_world::defs::recipe::RecipeDef {
    // Two of one name were not reported for this kind before the checks
    // were split by kind, and that is left as it was.
    const TWICE: bool = false;

    fn check(_lib: &Library, _out: &mut Vec<String>) {}
}

/// Biomes of one habitat that list nearly the same plants and creatures
/// without being related through `like`: a world that copied another's
/// biome where it could have been a child of it (`like`, with `add` and
/// `drop` for what differs). Share of names in common, of all named by
/// either; both must reach it.
const NEAR_PLANTS: f32 = 0.75;
const NEAR_CREATURES: f32 = 0.75;

fn near_copies(lib: &Library, out: &mut Vec<String>) {
    use std::collections::HashSet;
    let ancestors = |mut i: usize| {
        let mut chain = vec![i];
        while let Some(p) = lib.biomes[i].like.as_ref().and_then(|p| lib.biome(p)) {
            if chain.contains(&p) {
                break;
            }
            chain.push(p);
            i = p;
        }
        chain
    };
    let share = |a: &HashSet<&str>, b: &HashSet<&str>| {
        let all = a.union(b).count();
        if all == 0 { 1.0 } else { a.intersection(b).count() as f32 / all as f32 }
    };
    let sets: Vec<(HashSet<&str>, HashSet<&str>)> =
        lib.biomes.iter().map(|b| (b.plants.iter().map(|p| p.plant.as_str()).collect(), b.creatures.iter().map(|c| c.creature.as_str()).collect())).collect();
    let chains: Vec<Vec<usize>> = (0..lib.biomes.len()).map(ancestors).collect();
    for i in 0..lib.biomes.len() {
        for j in i + 1..lib.biomes.len() {
            let (a, b) = (&lib.biomes[i], &lib.biomes[j]);
            if a.is_abstract || b.is_abstract || a.habitat.is_none() || a.habitat != b.habitat {
                continue;
            }
            if chains[i].iter().any(|x| chains[j].contains(x)) {
                continue;
            }
            let ((pa, ca), (pb, cb)) = (&sets[i], &sets[j]);
            if pa.is_empty() && pb.is_empty() && ca.is_empty() && cb.is_empty() {
                continue;
            }
            let (sp, sc) = (share(pa, pb), share(ca, cb));
            if sp >= NEAR_PLANTS && sc >= NEAR_CREATURES {
                out.push(format!(
                    "biome {}: nearly a copy of {} ({:.0}% of plants and {:.0}% of creatures in common): make one a child of the other (`like`, with `add` and `drop`)",
                    b.name,
                    a.name,
                    sp * 100.0,
                    sc * 100.0
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{data_root, load_looks};

    /// Every library entry parses with no unknown keys and passes validation,
    /// so a broken entry fails `cargo test` before any world loads it.
    #[test]
    fn library_is_valid() {
        let (lib, errors) = Library::load(&data_root());
        assert!(errors.is_empty(), "library load: {errors:#?}");
        let problems = validate(&lib);
        assert!(problems.is_empty(), "library validate: {problems:#?}");
        let (looks, errors) = load_looks(&data_root());
        assert!(errors.is_empty(), "looks: {errors:#?}");
        for style in ["classic", "saturated"] {
            assert!(looks.iter().any(|l| l.name == style), "no look for the {style} style");
        }
    }
}
