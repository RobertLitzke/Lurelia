//! Library inheritance: an entry that names a parent with `"like"` starts from
//! the parent's resolved JSON and overrides it. Used for creatures, plants,
//! city kits, materials and biomes.
//!
//! How keys combine is the kind's own (`Rules`, from `library::Kind::RULES`),
//! so a key name means something only in the kinds that have it. What
//! follows is every rule there is; each kind has the ones for its own keys.
//!
//! - Every key the child gives replaces the parent's, except the objects in
//!   `merged` (colours, behaviour, variation), which merge key by key, and
//!   `extra_ops`, which is appended to the parent's `ops` (later ops win, and
//!   `"mat": "air"` carves, so a child can remove a part of the parent too).
//! - `scale` multiplies the parent's sizes (`scaled`); sizes the child gives
//!   itself are taken as written.
//! - A material's `texture`, `top` and `bottom` recipes merge key by key, and
//!   so does each one's `calm` block. `shade` (a brightness multiple) and
//!   `hue` (toward warm above 0, cool below, as a creature's `vary.hue`)
//!   repaint every colour the child takes from its parent and leave the ones
//!   it gives itself, so a darker bed of the same rock is three lines:
//!   `"like": "quartzite", "shade": 0.78`.
//! - Identity is never inherited: name, version, introduced_by, notes, rarity,
//!   a material's legacy `id` and its old names (`was`), and nor are
//!   `morphs`, whose colours are absolute, or a creature's `forms`.
//! - A biome's lists (`lists`) are replaced whole when the child gives one,
//!   but a child can also edit its parent's: `"add": {"creatures": [...]}`
//!   puts each entry in place of the parent's entry of the same name, or at
//!   the end if the parent has none, and `"drop": {"features":
//!   ["granite_stack"]}` takes entries out by name. Placement is seeded by
//!   name (`flora::name_key`), so the entries left keep their plants where
//!   they were.
//! - `abstract` (a parent that is never placed itself) is not inherited.
//! - Chains are allowed (a child of a child); cycles and unknown parents are
//!   errors and the entry is skipped.

use serde_json::{Map, Value};
use std::collections::HashMap;

/// How one kind's keys combine under `like`. A key in none of the lists is
/// the child's where it gives one and the parent's where it does not.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// Keys merged key by key rather than replaced.
    pub merged: &'static [&'static str],
    /// Blocks inside a merged one that merge key by key too (a recipe's `calm`).
    pub merged_inner: &'static [&'static str],
    /// A material's colour recipes, which `shade` and `hue` repaint.
    pub recipes: &'static [&'static str],
    /// Keys never inherited. `morphs` is among a creature's and a plant's
    /// because a morph's colours are absolute: a child is a different animal
    /// or plant, so its parent's coats would paint it the parent's colours. A
    /// child that comes in coats says so itself.
    /// A creature's `forms` likewise: an elk's hind is an elk, not a deer.
    pub own: &'static [&'static str],
    /// A biome's lists that `add` and `drop` edit. Where there are none,
    /// `add` and `drop` are keys like any other.
    pub lists: &'static [&'static str],
    /// Sizes `scale` multiplies: single numbers or [lo, hi] ranges. Where
    /// there are none here or in `scaled_in`, `scale` is a key like any other.
    pub scaled: &'static [&'static str],
    /// Sizes inside a block that `scale` multiplies too, as (block, key):
    /// flying height lives in the behaviour block.
    pub scaled_in: &'static [(&'static str, &'static str)],
    /// Blocks whose `voice` is not inherited. A creature's voice is its own
    /// (`Behaviour::voice`): `like` is mostly about shape, and a crow built
    /// on a starling doesn't sing.
    pub voiced: &'static [&'static str],
    /// Whether `extra_ops` is appended to the parent's `ops`.
    pub extra_ops: bool,
    /// Blocks laid over another of the entry's own once it is resolved, as
    /// (block, the one it is laid over): `fold`.
    pub folded: &'static [(&'static str, &'static str)],
}

impl Rules {
    /// The rules of a kind with nothing but identity to keep from its
    /// parent: every other key the child gives replaces the parent's.
    pub const PLAIN: Rules = Rules {
        merged: &[],
        merged_inner: &[],
        recipes: &[],
        own: &["name", "version", "introduced_by", "notes", "like"],
        lists: &[],
        scaled: &[],
        scaled_in: &[],
        voiced: &[],
        extra_ops: false,
        folded: &[],
    };

    /// Every kind's rules at once, which is how entries were resolved while
    /// the key lists were global. Still what `resolve`, `over` and `root`
    /// use, for callers that do not say a kind (vehicles, games, the EDIT
    /// page), and what the library's tests compare each kind's own rules
    /// against.
    pub const ALL: Rules = Rules {
        merged: &["colors", "behaviour", "in_water", "vary", "texture", "top", "bottom"],
        merged_inner: &["calm"],
        recipes: &["texture", "top", "bottom"],
        own: &["name", "version", "introduced_by", "notes", "rarity", "like", "morphs", "forms", "id", "was", "abstract"],
        lists: &LISTS,
        scaled: &["voxel", "half_w", "height", "trunk_radius", "crown_radius", "fly_height"],
        scaled_in: &[("behaviour", "fly_height")],
        voiced: &["behaviour", "in_water"],
        extra_ops: true,
        folded: &[("in_water", "behaviour")],
    };

    /// Whether `scale` means anything to this kind.
    fn scales(&self) -> bool {
        !self.scaled.is_empty() || !self.scaled_in.is_empty()
    }
}

/// A biome's lists that `add` and `drop` edit.
pub const LISTS: [&str; 5] = ["plants", "features", "creatures", "cave_creatures", "collectibles"];
/// Keys that name an entry of those lists.
const ENTRY_NAMES: [&str; 4] = ["plant", "creature", "structure", "item"];

/// The name an entry of a biome's list goes by (`{"plant": "fern", ...}`).
fn entry_name(v: &Value) -> Option<&str> {
    ENTRY_NAMES.iter().find_map(|k| v.get(*k).and_then(|n| n.as_str()))
}

/// Apply a child's `add` and `drop` to the lists in `out`.
fn edit_lists(out: &mut Map<String, Value>, child: &Map<String, Value>) {
    if let Some(Value::Object(add)) = child.get("add") {
        for (list, items) in add {
            let Value::Array(items) = items else { continue };
            let Value::Array(target) = out.entry(list.clone()).or_insert_with(|| Value::Array(Vec::new())) else { continue };
            for it in items {
                match entry_name(it).and_then(|n| target.iter().position(|t| entry_name(t) == Some(n))) {
                    Some(k) => target[k] = it.clone(),
                    None => target.push(it.clone()),
                }
            }
        }
    }
    if let Some(Value::Object(drop)) = child.get("drop") {
        for (list, names) in drop {
            let Value::Array(names) = names else { continue };
            let names: Vec<&str> = names.iter().filter_map(|n| n.as_str()).collect();
            if let Some(Value::Array(target)) = out.get_mut(list) {
                target.retain(|t| entry_name(t).is_none_or(|n| !names.contains(&n)));
            }
        }
    }
}

/// What is wrong with a child's `add` and `drop` against its parent: a list
/// that isn't one, an entry with no name, or a drop of something the parent
/// doesn't have.
fn list_edit_problems(rules: &Rules, parent: &Map<String, Value>, child: &Map<String, Value>) -> Vec<String> {
    let mut out = Vec::new();
    if rules.lists.is_empty() {
        return out;
    }
    for key in ["add", "drop"] {
        let Some(v) = child.get(key) else { continue };
        let Some(edits) = v.as_object() else {
            out.push(format!("{key} must be an object of lists ({})", rules.lists.join(", ")));
            continue;
        };
        for (list, items) in edits {
            if !rules.lists.contains(&list.as_str()) {
                out.push(format!("{key}: {list} is not one of {}", rules.lists.join(", ")));
                continue;
            }
            let Some(items) = items.as_array() else {
                out.push(format!("{key}.{list} must be a list"));
                continue;
            };
            if child.contains_key(list) {
                out.push(format!("{key}.{list} with {list} given whole: give one or the other"));
            }
            for it in items {
                if key == "add" && entry_name(it).is_none() {
                    out.push(format!("add.{list}: an entry names no {}", ENTRY_NAMES.join(" or ")));
                }
                if key == "drop" {
                    let Some(n) = it.as_str() else {
                        out.push(format!("drop.{list} takes names"));
                        continue;
                    };
                    let has = parent.get(list).and_then(|l| l.as_array()).is_some_and(|l| l.iter().any(|t| entry_name(t) == Some(n)));
                    if !has {
                        out.push(format!("drop.{list}: the parent has no {n}"));
                    }
                }
            }
        }
    }
    out
}

fn scale_value(v: &mut Value, s: f64) {
    match v {
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                *v = Value::from(f * s);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| scale_value(x, s)),
        _ => {}
    }
}

fn scale_sizes(rules: &Rules, m: &mut Map<String, Value>, s: f64, skip: &Map<String, Value>) {
    for k in rules.scaled {
        if skip.contains_key(*k) {
            continue;
        }
        if let Some(v) = m.get_mut(*k) {
            scale_value(v, s);
        }
    }
    for (block, key) in rules.scaled_in {
        if let Some(Value::Object(b)) = m.get_mut(*block) {
            let own = skip.get(*block).and_then(|b| b.as_object()).is_some_and(|b| b.contains_key(*key));
            if !own {
                if let Some(v) = b.get_mut(*key) {
                    scale_value(v, s);
                }
            }
        }
    }
}

/// Repaint the colours of a material's recipes the child does not give
/// itself: `shade` multiplies them, `hue` warms them (red up, blue down) or,
/// below 0, cools them. Colours stay in 0..255 and keep a fourth value.
fn repaint(rules: &Rules, m: &mut Map<String, Value>, shade: f64, hue: f64, child: &Map<String, Value>) {
    let mul = [shade * (1.0 + hue), shade, shade * (1.0 - hue)];
    let paint = |v: &mut Value| {
        if let Value::Array(a) = v {
            for (i, x) in a.iter_mut().take(3).enumerate() {
                if let Some(f) = x.as_f64() {
                    *x = Value::from((f * mul[i]).round().clamp(0.0, 255.0) as i64);
                }
            }
        }
    };
    let own = |block: Option<&Value>, key: &str| block.and_then(|b| b.as_object()).is_some_and(|b| b.contains_key(key));
    for r in rules.recipes {
        let Some(Value::Object(rec)) = m.get_mut(*r) else { continue };
        let mine = child.get(*r);
        for key in ["base", "alt"] {
            if !own(mine, key) {
                if let Some(v) = rec.get_mut(key) {
                    paint(v);
                }
            }
        }
        let mine_calm = mine.and_then(|b| b.get("calm"));
        if let Some(Value::Object(calm)) = rec.get_mut("calm") {
            for key in ["base", "alt"] {
                if !own(mine_calm, key) {
                    if let Some(v) = calm.get_mut(key) {
                        paint(v);
                    }
                }
            }
        }
    }
}

/// One entry laid over another, for a caller holding the two as values: the
/// EDIT page resolves the entry it is showing the same way the loader does
/// (src/editor). Under every kind's rules at once (`Rules::ALL`).
pub fn over(parent: &Value, child: &Value) -> Value {
    over_with(&Rules::ALL, parent, child)
}

/// `over` under one kind's rules.
pub fn over_with(rules: &Rules, parent: &Value, child: &Value) -> Value {
    match (parent.as_object(), child.as_object()) {
        (Some(p), Some(c)) => Value::Object(merge(rules, p, c)),
        _ => child.clone(),
    }
}

/// An entry with no `like`, as the loader resolves it: a root entry may
/// still scale itself and carry `extra_ops`. The EDIT page uses this for
/// the top of a chain, so a scaled root such as the anhinga opens there.
/// Under every kind's rules at once (`Rules::ALL`).
pub fn root(v: &Value) -> Value {
    root_with(&Rules::ALL, v)
}

/// `root` under one kind's rules.
pub fn root_with(rules: &Rules, v: &Value) -> Value {
    match v.as_object() {
        Some(own) => Value::Object(root_map(rules, own)),
        None => v.clone(),
    }
}

fn root_map(rules: &Rules, own: &Map<String, Value>) -> Map<String, Value> {
    let mut m = own.clone();
    if rules.scales() {
        if let Some(s) = own.get("scale").and_then(|s| s.as_f64()) {
            scale_sizes(rules, &mut m, s, &Map::new());
        }
        m.remove("scale");
    }
    if rules.extra_ops {
        if let Some(Value::Array(extra)) = m.remove("extra_ops") {
            if let Some(Value::Array(ops)) = m.get_mut("ops") {
                ops.extend(extra);
            }
        }
    }
    m
}

/// Child over resolved parent.
fn merge(rules: &Rules, parent: &Map<String, Value>, child: &Map<String, Value>) -> Map<String, Value> {
    let mut out: Map<String, Value> = parent.iter().filter(|(k, _)| !rules.own.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    for b in rules.voiced {
        if let Some(Value::Object(o)) = out.get_mut(*b) {
            o.remove("voice");
        }
    }
    if rules.scales() {
        if let Some(s) = child.get("scale").and_then(|s| s.as_f64()) {
            scale_sizes(rules, &mut out, s, child);
        }
    }
    let shade = child.get("shade").and_then(|s| s.as_f64());
    let hue = child.get("hue").and_then(|s| s.as_f64());
    if shade.is_some() || hue.is_some() {
        repaint(rules, &mut out, shade.unwrap_or(1.0), hue.unwrap_or(0.0), child);
    }
    for (k, v) in child {
        match k.as_str() {
            "scale" if rules.scales() => {}
            // List edits, applied below.
            "add" | "drop" if !rules.lists.is_empty() => {}
            // A material's repaint, applied above. Only a material has
            // recipes to repaint; anywhere else the keys are the entry's own.
            "shade" | "hue" if rules.recipes.iter().any(|r| out.contains_key(*r)) => {}
            "extra_ops" if rules.extra_ops => {
                let ops = out.entry("ops").or_insert_with(|| Value::Array(Vec::new()));
                if let (Value::Array(o), Value::Array(extra)) = (ops, v) {
                    o.extend(extra.iter().cloned());
                }
            }
            key if rules.merged.contains(&key) => match (out.get_mut(key), v) {
                (Some(Value::Object(o)), Value::Object(c)) => {
                    for (ck, cv) in c {
                        match (o.get_mut(ck), cv) {
                            (Some(Value::Object(oi)), Value::Object(ci)) if rules.merged_inner.contains(&ck.as_str()) => {
                                for (ik, iv) in ci {
                                    oi.insert(ik.clone(), iv.clone());
                                }
                            }
                            _ => {
                                o.insert(ck.clone(), cv.clone());
                            }
                        }
                    }
                }
                _ => {
                    out.insert(k.clone(), v.clone());
                }
            },
            _ => {
                out.insert(k.clone(), v.clone());
            }
        }
    }
    if !rules.lists.is_empty() {
        edit_lists(&mut out, child);
    }
    out
}

/// Resolve every entry's `like` chain under every kind's rules at once
/// (`Rules::ALL`), for entries that are of no library kind.
pub fn resolve(entries: Vec<(String, Value)>, errors: &mut Vec<String>) -> Vec<(String, Value)> {
    resolve_with(&Rules::ALL, entries, errors)
}

/// Resolve every entry's `like` chain under one kind's rules. Entries come
/// as (file, JSON); the result keeps the input order and drops entries that
/// can't be resolved.
pub fn resolve_with(rules: &Rules, entries: Vec<(String, Value)>, errors: &mut Vec<String>) -> Vec<(String, Value)> {
    let names: HashMap<String, usize> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, (_, v))| v.get("name").and_then(|n| n.as_str()).map(|n| (n.to_string(), i)))
        .collect();
    let mut done: Vec<Option<Map<String, Value>>> = vec![None; entries.len()];
    let mut failed = vec![false; entries.len()];
    fn go(
        rules: &Rules,
        i: usize,
        entries: &[(String, Value)],
        names: &HashMap<String, usize>,
        done: &mut Vec<Option<Map<String, Value>>>,
        failed: &mut Vec<bool>,
        stack: &mut Vec<usize>,
        errors: &mut Vec<String>,
    ) -> bool {
        if done[i].is_some() {
            return true;
        }
        if failed[i] {
            return false;
        }
        let (file, v) = &entries[i];
        let Some(own) = v.as_object() else {
            errors.push(format!("{file}: not a JSON object"));
            failed[i] = true;
            return false;
        };
        let resolved = match own.get("like").and_then(|l| l.as_str()) {
            None => root_map(rules, own),
            Some(parent) => {
                let Some(&p) = names.get(parent) else {
                    errors.push(format!("{file}: like {parent}, which is not in the library"));
                    failed[i] = true;
                    return false;
                };
                if stack.contains(&p) || p == i {
                    errors.push(format!("{file}: like {parent} makes a cycle"));
                    failed[i] = true;
                    return false;
                }
                stack.push(i);
                let ok = go(rules, p, entries, names, done, failed, stack, errors);
                stack.pop();
                if !ok {
                    errors.push(format!("{file}: its parent {parent} failed to load"));
                    failed[i] = true;
                    return false;
                }
                for e in list_edit_problems(rules, done[p].as_ref().unwrap(), own) {
                    errors.push(format!("{file}: {e}"));
                }
                let mut m = merge(rules, done[p].as_ref().unwrap(), own);
                m.insert("like".into(), Value::from(parent));
                m
            }
        };
        done[i] = Some(resolved);
        true
    }
    for i in 0..entries.len() {
        let mut stack = Vec::new();
        go(rules, i, &entries, &names, &mut done, &mut failed, &mut stack, errors);
    }
    entries
        .into_iter()
        .zip(done)
        .filter_map(|((f, _), d)| {
            d.map(|mut m| {
                fold(rules, &mut m);
                (f, Value::Object(m))
            })
        })
        .collect()
}

/// Lay each of the kind's folded blocks over the block it goes with. A
/// creature's `in_water` block says only what changes once it is in the
/// water, so it is laid over the creature's own `behaviour`: its temperament
/// (how readily it bolts, what it runs from) carries over, its locomotion
/// does not. Done on the way out rather than during the merge, so a child
/// inherits the parent's water block as written and folds its own.
fn fold(rules: &Rules, m: &mut Map<String, Value>) {
    for (block, base) in rules.folded {
        let Some(Value::Object(over)) = m.get(*block).cloned() else {
            continue;
        };
        let Some(Value::Object(under)) = m.get(*base) else {
            continue;
        };
        let mut out = under.clone();
        for (k, v) in over {
            out.insert(k, v);
        }
        m.insert((*block).into(), Value::Object(out));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn children_override_merge_append_and_scale() {
        let parent = json!({"name": "rabbit", "version": 3, "voxel": 0.03, "height": 0.35, "colors": {"coat": [1, 2, 3], "dark": [0, 0, 0]},
            "ops": [{"op": "set", "at": [0, 0, 0], "mat": "coat"}], "behaviour": {"movement": "hop", "wary": 5}, "rarity": 0.5, "notes": "x"});
        let child = json!({"name": "hare", "like": "rabbit", "scale": 2.0, "height": 0.5, "colors": {"coat": [9, 9, 9]},
            "extra_ops": [{"op": "set", "at": [1, 1, 1], "mat": "dark"}], "behaviour": {"wary": 9}});
        let grandchild = json!({"name": "jack", "like": "hare", "scale": 1.5});
        let mut errors = Vec::new();
        let out = resolve(vec![("r".into(), parent), ("h".into(), child), ("j".into(), grandchild)], &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        let h = &out[1].1;
        assert_eq!(h["name"], "hare");
        assert!((h["voxel"].as_f64().unwrap() - 0.06).abs() < 1e-9, "scaled");
        assert_eq!(h["height"], 0.5, "the child's own size is not scaled");
        assert_eq!(h["colors"]["coat"], json!([9, 9, 9]));
        assert_eq!(h["colors"]["dark"], json!([0, 0, 0]), "colours merge");
        assert_eq!(h["behaviour"]["movement"], "hop", "behaviour merges");
        assert_eq!(h["behaviour"]["wary"], 9);
        assert_eq!(h["ops"].as_array().unwrap().len(), 2, "extra ops append");
        assert!(h.get("rarity").is_none() && h.get("version").is_none() && h.get("notes").is_none(), "identity is not inherited");
        let j = &out[2].1;
        assert!((j["voxel"].as_f64().unwrap() - 0.09).abs() < 1e-9, "scales compound down a chain");
        assert!((j["height"].as_f64().unwrap() - 0.75).abs() < 1e-9);
        assert_eq!(j["like"], "hare");
    }

    #[test]
    fn a_material_takes_its_parents_recipe_repainted() {
        let parent = json!({"name": "rock", "smooth": true, "id": 40, "was": ["stone_old"],
            "texture": {"pattern": "strata", "base": [100, 100, 100], "alt": [200, 200, 200], "scale": 3,
                        "calm": {"base": [120, 120, 120], "alt": [160, 160, 160]}}});
        let child = json!({"name": "dark_rock", "like": "rock", "shade": 0.5, "hue": 0.1,
            "texture": {"alt": [10, 20, 30], "calm": {"alt": [1, 2, 3]}}});
        let mut errors = Vec::new();
        let out = resolve(vec![("p".into(), parent), ("c".into(), child)], &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        let c = &out[1].1;
        let t = &c["texture"];
        // Taken from the parent: repainted, warmer.
        assert_eq!(t["base"], json!([55, 50, 45]));
        assert_eq!(t["calm"]["base"], json!([66, 60, 54]));
        // Given by the child: as written, and the rest of the recipe kept.
        assert_eq!(t["alt"], json!([10, 20, 30]));
        assert_eq!(t["calm"]["alt"], json!([1, 2, 3]));
        assert_eq!(t["pattern"], json!("strata"));
        assert_eq!(c["smooth"], json!(true));
        // Never the parent's identity: no id, no old names, no repaint keys.
        assert!(c.get("id").is_none() && c.get("was").is_none());
        assert!(c.get("shade").is_none() && c.get("hue").is_none());
    }

    #[test]
    fn a_biome_child_adds_to_and_drops_from_its_parents_lists() {
        let parent = json!({"name": "veld", "abstract": true, "surface": "grass",
            "plants": [{"plant": "acacia", "density": 1}],
            "features": [{"structure": "mound", "density": 1}, {"structure": "stack", "density": 1}],
            "creatures": [{"creature": "zebra", "count": 15}, {"creature": "lion", "count": 4}]});
        let child = json!({"name": "thorn", "like": "veld",
            "add": {"creatures": [{"creature": "zebra", "count": 7}, {"creature": "hyena", "count": 2}]},
            "drop": {"features": ["stack"]}});
        let bad = json!({"name": "bad", "like": "veld", "add": {"shrubs": []}, "drop": {"creatures": ["wolf"]}});
        let mut errors = Vec::new();
        let out = resolve(vec![("p".into(), parent), ("c".into(), child), ("b".into(), bad)], &mut errors);
        let c = &out[1].1;
        assert_eq!(c["creatures"], json!([{"creature": "zebra", "count": 7}, {"creature": "lion", "count": 4}, {"creature": "hyena", "count": 2}]), "replaced in place, new at the end");
        assert_eq!(c["features"], json!([{"structure": "mound", "density": 1}]));
        assert_eq!(c["plants"], json!([{"plant": "acacia", "density": 1}]), "an untouched list is the parent's");
        assert!(c.get("add").is_none() && c.get("drop").is_none(), "edits are applied, not kept");
        assert!(c.get("abstract").is_none(), "abstract is not inherited");
        assert_eq!(out[0].1["abstract"], json!(true));
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors.iter().any(|e| e.contains("shrubs")) && errors.iter().any(|e| e.contains("no wolf")), "{errors:?}");
    }

    #[test]
    fn unknown_parents_and_cycles_are_errors() {
        let mut errors = Vec::new();
        let out = resolve(
            vec![
                ("a".into(), json!({"name": "a", "like": "b"})),
                ("b".into(), json!({"name": "b", "like": "a"})),
                ("c".into(), json!({"name": "c", "like": "nope"})),
            ],
            &mut errors,
        );
        assert!(out.is_empty());
        assert!(errors.iter().any(|e| e.contains("cycle")));
        assert!(errors.iter().any(|e| e.contains("not in the library")));
    }
}
