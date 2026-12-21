use super::*;

/// A key an op does not have fails the op, naming the key, where it used
/// to be dropped without a word (`Op` is internally tagged, which
/// `parse_known` cannot see into).
#[test]
fn an_op_refuses_a_key_it_does_not_have() {
    let ok: Result<Op, _> = serde_json::from_value(serde_json::json!({"op": "recolour", "at": [0, 0, 0], "until": [1, 1, 1], "from": "a", "to": "b"}));
    assert!(ok.is_ok(), "{ok:?}");
    let bad: Result<Op, _> = serde_json::from_value(serde_json::json!({"op": "recolour", "at": [0, 0, 0], "until": [1, 1, 1], "from": "a", "to": "b", "part": "tail"}));
    let e = bad.expect_err("an unknown key inside an op was accepted").to_string();
    assert!(e.contains("part"), "the error does not name the key: {e}");
}
use serde_json::json;

/// `library/schema/structure.schema.json` is generated from `StructureDef`
/// and `Op` and their doc comments, so it says what the loader reads. After
/// changing either, rewrite it with `WRITE_SCHEMA=1 cargo test structure_schema`.
#[test]
fn structure_schema_is_current() {
    let want = serde_json::to_string_pretty(&schemars::schema_for!(StructureDef)).unwrap() + "\n";
    let path = data_root().join("library/schema/structure.schema.json");
    if lur_base::knob::WRITE_SCHEMA.is_set() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(have == want, "{} is out of date: run WRITE_SCHEMA=1 cargo test structure_schema", path.display());
}

/// The schemas of the other kinds, generated the same way from their loader
/// types: `library/schema/<kind>.schema.json`. Each allows `notes` and keys
/// starting with `_` at the top, as the loader does, and for a kind that
/// inherits, the keys `inherit.rs` reads (`like`, and `scale`,
/// `extra_ops`, `shade`, `hue` where they apply), and asks for the required
/// keys only of an entry with no `like`, since a child takes them from its
/// parent. Rewrite with `WRITE_SCHEMA=1 cargo test kind_schemas`.
#[test]
fn kind_schemas_are_current() {
    use serde_json::{json, Value};
    fn shape(mut s: Value, extra: &[(&str, Value)], inherits: bool) -> Value {
        let o = s.as_object_mut().unwrap();
        let props = o.entry("properties").or_insert_with(|| json!({})).as_object_mut().unwrap();
        props
            .entry("notes")
            .or_insert(json!({"description": "One sentence on what the entry is, for people and the catalogue.", "type": "string"}));
        for (k, v) in extra {
            props.insert(k.to_string(), v.clone());
        }
        o.insert("additionalProperties".into(), json!(false));
        o.insert("patternProperties".into(), json!({"^_": {}}));
        if inherits {
            if let Some(req) = o.remove("required") {
                o.insert("if".into(), json!({"not": {"required": ["like"]}}));
                o.insert("then".into(), json!({"required": req}));
            }
        }
        s
    }
    let like = || {
        (
            "like",
            json!({"description": "The entry this one is a variant of (inherit.rs): it starts from that entry and overrides what it gives.", "type": "string"}),
        )
    };
    let scale = || {
        (
            "scale",
            json!({"description": "With `like`: multiplies the parent's sizes; sizes this entry gives are taken as written.", "type": "number"}),
        )
    };
    let kinds: Vec<(&str, Value)> = vec![
        (
            "material",
            shape(
                serde_json::to_value(schemars::schema_for!(MaterialDef)).unwrap(),
                &[
                    like(),
                    (
                        "shade",
                        json!({"description": "With `like`: a brightness multiple on every colour taken from the parent.", "type": "number"}),
                    ),
                    (
                        "hue",
                        json!({"description": "With `like`: warms (above 0) or cools (below) every colour taken from the parent.", "type": "number"}),
                    ),
                ],
                true,
            ),
        ),
        ("plant", shape(serde_json::to_value(schemars::schema_for!(PlantDef)).unwrap(), &[like(), scale()], true)),
        (
            "creature",
            shape(
                serde_json::to_value(schemars::schema_for!(CreatureDef)).unwrap(),
                &[
                    like(),
                    scale(),
                    (
                        "extra_ops",
                        json!({"description": "With `like`: ops appended to the parent's (later ops win; `\"mat\": \"air\"` carves).", "type": "array", "items": {"$ref": "#/$defs/Op"}}),
                    ),
                ],
                true,
            ),
        ),
        (
            "biome",
            shape(
                serde_json::to_value(schemars::schema_for!(BiomeDef)).unwrap(),
                &[
                    like(),
                    (
                        "add",
                        json!({"description": "With `like`: entries for the parent's lists (plants, features, creatures, cave_creatures, collectibles), each in place of the parent's entry of the same name or else at the end.", "type": "object"}),
                    ),
                    (
                        "drop",
                        json!({"description": "With `like`: names to take out of the parent's lists, by list: {\"features\": [\"granite_stack\"]}.", "type": "object"}),
                    ),
                ],
                true,
            ),
        ),
        ("habitat", shape(serde_json::to_value(schemars::schema_for!(HabitatDef)).unwrap(), &[], false)),
        ("substance", shape(serde_json::to_value(schemars::schema_for!(SubstanceDef)).unwrap(), &[], false)),
        ("realm", shape(serde_json::to_value(schemars::schema_for!(RealmDef)).unwrap(), &[], false)),
        ("kit", shape(serde_json::to_value(schemars::schema_for!(crate::world::route::kit::KitDef)).unwrap(), &[], false)),
    ];
    let mut stale = Vec::new();
    for (kind, schema) in kinds {
        let want = serde_json::to_string_pretty(&schema).unwrap() + "\n";
        let path = data_root().join(format!("library/schema/{kind}.schema.json"));
        if lur_base::knob::WRITE_SCHEMA.is_set() {
            std::fs::write(&path, &want).unwrap();
            continue;
        }
        if std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n") != want {
            stale.push(path.display().to_string());
        }
    }
    assert!(stale.is_empty(), "out of date, run WRITE_SCHEMA=1 cargo test kind_schemas: {stale:?}");
}

/// `src` up to its first `#[cfg(test)] mod`, or all of it when it has none.
fn test_free(src: &str) -> &str {
    let cut = src.match_indices("#[cfg(test)]").map(|(at, _)| at).find(|&at| src[at + "#[cfg(test)]".len()..].trim_start().starts_with("mod "));
    &src[..cut.unwrap_or(src.len())]
}

/// A material this world cannot reach gets no id and no texture layer,
/// so a material the engine names in code must be listed in
/// `engine_mats!` (world/matlib.rs) or it would quietly draw as air. Code
/// that reads `matlib::engine()` cannot miss; this catches a name written out.
#[test]
fn materials_named_in_code_are_reached_by_every_world() {
    fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                rs_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    // The game's own code and the crates' beside it.
    rs_files(&data_root().join("src"), &mut files);
    let game = files.len();
    rs_files(&data_root().join("crates"), &mut files);
    assert!(game > 0 && files.len() > game, "no source files found to scan");
    let lib = shipped();
    for f in files {
        let src = std::fs::read_to_string(&f).unwrap_or_default();
        // A test names the materials of the world it builds; only what the
        // game itself runs has to find its material in every world.
        let src = test_free(&src);
        for pat in ["id_of(\"", ".material(\""] {
            for (at, _) in src.match_indices(pat) {
                let rest = &src[at + pat.len()..];
                let Some(end) = rest.find('"') else { continue };
                let name = &rest[..end];
                if name == "air" || crate::world::matlib::builtin_id(name).is_some() {
                    continue;
                }
                // A generated material (a plant coat, a grain copy) is
                // reached with the entry it was made from, never on its
                // own, so it is not an engine material.
                if name.contains('@') {
                    continue;
                }
                if !lib.materials.iter().any(|m| m.name == name) {
                    continue; // not a library material: nothing to reach
                }
                assert!(
                    crate::worldload::ENGINE_MATERIALS.contains(&name),
                    "{} names the library material {name:?} in code, so it must be in \
                     engine_mats! in world/matlib.rs (and read through matlib::engine()) or worlds that do not reach it draw nothing",
                    f.display()
                );
            }
        }
    }
}

/// Morph weights are relative and come out as shares.
#[test]
fn morph_weights_become_shares() {
    let (lib, errs) = shipped_with_errors();
    assert!(errs.is_empty(), "{errs:#?}");
    let wi = lib.plant("wisteria").expect("wisteria");
    let coats = lib.plant_coats(wi);
    assert_eq!(coats.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["violet", "lilac", "white"]);
    // Written 6, 3 and 1, so six in ten, three in ten and one in ten.
    assert!((coats[0].share - 0.6).abs() < 1e-6, "{}", coats[0].share);
    assert!((coats[2].share - 0.1).abs() < 1e-6);
    assert!((coats.iter().map(|c| c.share).sum::<f32>() - 1.0).abs() < 1e-6);
    assert_eq!(coats[0].shades, 3);

    // flowering_cherry: eight in ten in blossom, two already in leaf.
    let ch = lib.plant("flowering_cherry").expect("flowering_cherry");
    let coats = lib.plant_coats(ch);
    assert_eq!(coats.len(), 2, "the leaf and the alternative");
    assert!((coats[0].share - 0.8).abs() < 1e-6);
    assert!((coats[1].share - 0.2).abs() < 1e-6);
    assert_eq!(coats[1].paint, vec![("leaf".to_string(), Paint::Material("leaves".into()))]);

    // A plant with neither comes in one colouring and has no coats, so
    // nothing downstream treats "one coat" as a case of plain.
    assert!(lib.plant_coats(lib.plant("oak").unwrap()).is_empty());
}

/// The mistakes a morph invites, each caught before a world is built.
#[test]
fn bad_morphs_are_caught() {
    let one = |json: serde_json::Value| -> Vec<String> {
        let morphs: Vec<MorphDef> = serde_json::from_value(json).expect("parses");
        // Any library does: a creature's morph may not name a material, so
        // none is looked up.
        let lib = crate::fixture::library();
        let mut out = Vec::new();
        let slots = ["coat".to_string(), "belly".to_string()];
        check_morphs(&morphs, &slots, false, "creature test", lib, &mut out);
        check_coats(&coats(&morphs), "creature test", &mut out);
        out
    };
    let says = |out: &[String], what: &str| assert!(out.iter().any(|e| e.contains(what)), "wanted {what:?} in {out:#?}");

    says(&one(json!([{"name": "a", "colors": {"nose": [1, 2, 3]}}])), "not one of its colours");
    says(&one(json!([{"name": "a", "colors": {"coat": "bark"}}])), "must be a colour, not the material");
    says(&one(json!([{"name": "a", "colors": {"coat": [1, 2]}}])), "wants 3 or 4 numbers");
    says(&one(json!([{"name": "a", "colors": {"coat": [1, 2, 300]}}])), "outside 0..255");
    says(&one(json!([{"name": "a", "colors": {"coat": [[1, 2, 3], [4, 5, 6, 1.2]]}}])), "one end glows");
    says(&one(json!([{"name": "a", "weight": 0, "colors": {"coat": [1, 2, 3]}}])), "weight must be above 0");
    says(&one(json!([{"name": "a", "shades": 9, "colors": {"coat": [1, 2, 3]}}])), "shades must be 1 to 8");
    says(
        &one(json!([{"name": "a", "colors": {"coat": [1, 2, 3]}}, {"name": "a", "colors": {"coat": [9, 9, 9]}}])),
        "two morphs called a",
    );
    says(&one(json!([{"name": "a", "colors": {}}])), "paints nothing does nothing");
    // Two coats nobody could tell apart, and one too rare to ever meet.
    says(
        &one(json!([{"name": "a", "colors": {"coat": [100, 100, 100]}}, {"name": "b", "colors": {"coat": [103, 101, 100]}}])),
        "the same colour to look at",
    );
    says(
        &one(json!([{"name": "a", "weight": 1000, "colors": {"coat": [10, 20, 30]}}, {"name": "b", "weight": 1, "colors": {"coat": [200, 180, 160]}}])),
        "too rare to ever be met",
    );
    // Shades of one coat that could not differ from each other.
    says(&one(json!([{"name": "a", "shades": 8, "colors": {"coat": [[100, 100, 100], [104, 100, 100]]}}])), "steps of under");
    // And the good case says nothing at all.
    assert!(one(json!([
        {"name": "wild", "weight": 9, "colors": {"coat": [[120, 90, 60], [150, 115, 80]]}},
        {"name": "pale", "weight": 1, "shades": 2, "colors": {"coat": [[220, 215, 205], [245, 243, 238]]}}
    ]))
    .is_empty());
}

/// Coats are not inherited: a morph's colours are absolute, so a child
/// would wear its parent's.
#[test]
fn coats_do_not_pass_to_a_child() {
    let (lib, errs) = shipped_with_errors();
    assert!(errs.is_empty(), "{errs:#?}");
    let wisteria = &lib.plants[lib.plant("wisteria").unwrap()];
    assert!(!wisteria.morphs.is_empty(), "the worked example still has its coats");
    // karst_vine is `like hanging_vine`, which has none; give the parent
    // coats in a resolve and the child must still have none.
    let parent = json!({"name": "p", "form": "vine", "height": [1, 2], "bark": "x", "leaf": "x",
        "morphs": [{"name": "violet", "colors": {"leaf": [1, 2, 3]}}]});
    let child = json!({"name": "c", "like": "p", "height": [3, 4]});
    let mut errors = Vec::new();
    let out = crate::inherit::resolve(vec![("p".into(), parent), ("c".into(), child)], &mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    assert!(out[0].1.get("morphs").is_some(), "the parent keeps its own");
    assert!(out[1].1.get("morphs").is_none(), "the child inherits none");
}

/// The shipped library as `Library::load` gives it, loaded once for every
/// test in this file that asserts something about shipped content. A test
/// that changes it (ids for one world, a world's biomes) takes a copy,
/// which is the same library a fresh load would give and costs a small
/// part of one.
fn shipped() -> &'static Library {
    &shipped_with_errors().0
}

/// `shipped`, with the errors the load reported, for the tests that assert
/// there are none.
fn shipped_with_errors() -> &'static (Library, Vec<String>) {
    static LIB: std::sync::OnceLock<(Library, Vec<String>)> = std::sync::OnceLock::new();
    LIB.get_or_init(|| Library::load(&data_root()))
}

/// The folder of every shipped world with a chronicle, in name order. Empty
/// when there is no `worlds` folder to read.
fn shipped_worlds() -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(data_root().join("worlds")) else {
        return Vec::new();
    };
    let mut dirs: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.join("chronicle.json").exists()).collect();
    dirs.sort();
    dirs
}

/// Runs `check` on every world in `dirs` and fails once, at the end, with
/// every world that failed and what it said. A check fails by panicking,
/// as an assert does, so one world's failure no longer hides the worlds
/// after it in the list.
fn each_world(dirs: &[PathBuf], check: impl Fn(&Path, &str)) {
    let mut failed = Vec::new();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(dir, &name))) {
            let said = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "a panic that was not a message".to_string());
            failed.push(format!("{name}: {said}"));
        }
    }
    assert!(failed.is_empty(), "{} of {} worlds failed:\n{}", failed.len(), dirs.len(), failed.join("\n"));
}

/// `each_world` goes on past a world that fails and names every one that
/// did, which is the whole reason the per-world tests go through it.
#[test]
fn each_world_reports_every_world_that_fails() {
    let dirs = [PathBuf::from("worlds/first"), PathBuf::from("worlds/second"), PathBuf::from("worlds/third")];
    let seen = std::sync::Mutex::new(Vec::new());
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        each_world(&dirs, |_, name| {
            seen.lock().unwrap().push(name.to_string());
            assert!(name == "second", "{name} is not the second");
        })
    }));
    assert_eq!(*seen.lock().unwrap(), ["first", "second", "third"], "a failure stopped the walk");
    let said = failed.expect_err("two worlds failed and the walk passed");
    let said = said.downcast_ref::<String>().expect("the failure is a message");
    assert!(said.contains("2 of 3 worlds failed"), "{said}");
    assert!(said.contains("first: first is not the second") && said.contains("third: third is not the second"), "{said}");
    assert!(!said.contains("second:"), "{said}");
    // And a walk where every world passes says nothing.
    each_world(&dirs, |_, _| {});
}

/// Every world can give an id to each material it reaches: past 238 a
/// world would leave some of its own materials undrawable.
#[test]
fn every_world_has_ids_for_the_materials_it_reaches() {
    let root = data_root();
    each_world(&shipped_worlds(), |dir, _| {
        let mut lib = shipped().clone();
        let reach = crate::worldload::reach(&root.join("library"), &crate::worldload::WorldFiles::at(dir), &lib);
        let missing = lib.assign_ids(Some(reach));
        assert!(missing.is_empty(), "{}: no voxel id left for {:?}", dir.display(), missing);
    });
}

/// A world keeps only its own biomes, in library order (the first of equal
/// priority wins a cell), each already merged with its parent.
#[test]
fn a_world_keeps_only_its_own_biomes_in_order() {
    let whole = shipped();
    let order: Vec<String> = whole.biomes.iter().map(|b| b.name.clone()).collect();
    if !data_root().join("worlds").is_dir() {
        return;
    }
    each_world(&shipped_worlds(), |dir, _| {
        let mine = crate::worldload::biomes_of(&crate::worldload::WorldFiles::at(dir)).unwrap_or_else(|| panic!("{} lists its biomes", dir.display()));
        let mut lib = whole.clone();
        lib.keep_biomes(&mine);
        let kept: Vec<String> = lib.biomes.iter().map(|b| b.name.clone()).collect();
        let want: Vec<String> = order.iter().filter(|n| mine.contains(*n)).cloned().collect();
        assert_eq!(kept, want, "{}", dir.display());
        for (i, n) in kept.iter().enumerate() {
            assert_eq!(lib.biome(n), Some(i), "{}: {n}", dir.display());
        }
        assert!(order.iter().filter(|n| !mine.contains(*n)).all(|n| lib.biome(n).is_none()));
    });
    // A child whose parent goes is still whole: kh_ribbon_red takes its
    // plants from kh_ribbon.
    let mut lib = whole.clone();
    let plants = |l: &Library, n: &str| l.biomes[l.biome(n).unwrap()].plants.iter().map(|u| u.plant.clone()).collect::<Vec<_>>();
    let parent = plants(&lib, "kh_ribbon");
    lib.keep_biomes(&["kh_ribbon_red".to_string()].into());
    assert_eq!(plants(&lib, "kh_ribbon_red"), parent);
    assert!(lib.biomes.json["kh_ribbon_red"].get("like").is_none(), "reach would follow the parent");
    assert!(lib.biomes.json["kh_ribbon_red"].get("plants").is_some(), "reach sees the inherited lists");
}

#[test]
fn nerve_follows_like() {
    let (lib, errs) = shipped_with_errors();
    assert!(errs.is_empty(), "{errs:#?}");
    let f = |name: &str| {
        let c = lib.creatures.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no {name}"));
        (c.behaviour.flightiness, c.behaviour.juvenile_flightiness)
    };
    // A manta ray carries on as if nobody were there, and its children do.
    assert_eq!(f("manta_ray").0, 0.0);
    assert_eq!(f("sky_ray").0, 0.0);
    assert_eq!(f("kite_ray").0, 0.0);
    // A crocodile is slow to mind you, and its young are jumpier than it
    // is. In the water it is the same animal: `in_water` says how it
    // swims and the temperament carries over, here and down to the
    // alligator that inherits both.
    assert_eq!(f("crocodile"), (0.2, 1.4));
    assert_eq!(f("alligator"), (0.2, 1.4));
    for n in ["crocodile", "alligator"] {
        let w = lib.creatures.iter().find(|c| c.name == n).unwrap().in_water.as_ref().unwrap_or_else(|| panic!("{n} has no in_water"));
        assert_eq!(w.movement, Movement::School, "{n} swims");
        assert!(w.awash, "{n} swims with its eyes out");
        assert_eq!((w.flightiness, w.juvenile_flightiness), (0.2, 1.4), "{n} keeps its nerve in the water");
    }
    // A hare is at the other end, and a fawn stands and stares.
    assert_eq!(f("jackrabbit").0, 1.8);
    assert!(f("deer").1 < 1.0);
    // Children override their parent: the starling is the root bird, and
    // an eagle is nothing like a sparrow about people.
    assert_eq!(f("starling").0, 1.6);
    assert_eq!(f("sparrow").0, 1.7);
    assert_eq!(f("eagle").0, 0.4);
    // A child that says nothing takes its parent's.
    assert_eq!(f("dusk_wren").0, f("sparrow").0);
    assert_eq!(f("serow").0, f("bighorn").0);
}

/// Every world that is a place states a climate of its own, names only
/// kinds the engine has, and opens on one of them. Two of them are rules
/// about play rather than about the place, and are worth saying out loud:
/// Windbarrow never gets heat, because heat is a windless day and the
/// wind there never stops, and the duel bench gets one kind of day for
/// ever so a gun is always measured under the same sky.
#[test]
fn every_world_states_its_own_climate() {
    use crate::world::weather::{Climate, Kind};
    if !data_root().join("worlds").is_dir() {
        return;
    }
    let dirs = shipped_worlds();
    assert!(!dirs.is_empty());
    each_world(&dirs, |dir, name| {
        let def: crate::world::fields::WorldDef = serde_json::from_str(&std::fs::read_to_string(dir.join("world.json")).unwrap()).unwrap();
        assert!(!def.weather.is_empty(), "{name} has no climate");
        assert!(Climate::unknown(&def.weather).is_empty(), "{name}: {:?}", Climate::unknown(&def.weather));
        let climate = Climate::from_weights(&def.weather);
        let start = def.start_weather.as_deref().and_then(Kind::parse).unwrap_or_else(|| climate.commonest());
        assert!(climate.has(start), "{name} opens on a kind of day it never has");
        if let Some(w) = &def.start_weather {
            assert!(Kind::parse(w).is_some(), "{name}: no such weather as {w}");
        }
        match name {
            "windbarrow" => assert!(!climate.has(Kind::Heat), "the wind at Windbarrow never stops"),
            "duelbox" => {
                for k in [Kind::Heat, Kind::Clouds, Kind::Rain, Kind::Snow, Kind::Fog] {
                    assert!(!climate.has(k), "the bench must not vary");
                }
                assert!(climate.has(Kind::Sun));
            }
            "slagdeck" => assert!(!climate.has(Kind::Fog), "a match should not turn on how far you can see"),
            _ => {}
        }
    });
}

/// Every world states the parts of the year it has, names only real
/// seasons, and opens in one it has. The three worlds whose calendars
/// are rules about play rather than about the place are pinned by name.
#[test]
fn every_world_states_its_own_seasons() {
    use crate::world::season::Season;
    if !data_root().join("worlds").is_dir() {
        return;
    }
    let dirs = shipped_worlds();
    assert!(!dirs.is_empty());
    each_world(&dirs, |dir, name| {
        let def: crate::world::fields::WorldDef = serde_json::from_str(&std::fs::read_to_string(dir.join("world.json")).unwrap()).unwrap();
        assert!(!def.seasons.is_empty(), "{name} states no seasons");
        let unknown = crate::world::season::Calendar::unknown(&def.seasons);
        assert!(unknown.is_empty(), "{name}: {unknown:?}");
        let cal = def.calendar();
        let start = def.start_season.as_deref().and_then(Season::parse).unwrap_or_else(|| cal.first());
        assert!(cal.has(start), "{name} opens in a season it never has");
        // A world that goes bare needs trees that can: a winter with no
        // deciduous tree in it is only a change of light.
        match name {
            "duelbox" | "slagdeck" => {
                assert_eq!(cal.list(), vec![Season::Summer], "a match is played under one sky");
            }
            "thornpan" => {
                assert!(cal.has(Season::Winter), "the delta has a dry season");
                // And it never snows in it: that is what makes it dry.
                assert!(!crate::world::weather::Climate::from_weights(&def.weather).has(crate::world::weather::Kind::Snow));
            }
            "jadewater" => assert!(!cal.has(Season::Winter), "nothing goes bare in the tropics"),
            _ => {}
        }
    });
}

/// Every world up to 2 km builds without warnings (bigger ones take too
/// long for a unit test; check those with --validate). Every one of them
/// is built, and the failure at the end names each world that did not
/// build or built with warnings.
#[test]
fn small_worlds_build_cleanly() {
    let root = data_root();
    each_world(&shipped_worlds(), |dir, _| {
        let def: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("world.json")).unwrap()).unwrap();
        if def["size_m"].as_f64().unwrap_or(0.0) > 2048.0 {
            return;
        }
        // Ids by this world's reach, as the game loads a world
        // (`worldload::library_for`). With every material counted as
        // reached the library no longer fits in 238 ids, so the ones that
        // missed out would come back as "unknown material".
        // The coats and the passable copies of race posts and smashable
        // props are reached the same way.
        let files = crate::worldload::WorldFiles::at(dir);
        let (lib, _) = crate::worldload::for_world(shipped().clone(), &root.join("library"), &files, false);
        let world = crate::world::chronicle::build_world_with(&files, lib, &[]).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        assert!(world.warnings.is_empty(), "{}: {:#?}", dir.display(), world.warnings);
    });
}

/// A coat's fourth number sets how bright a glow burns: the glassmoth's
/// lantern coat asks its wings for 2.4 over the model's 1.8.
#[test]
fn a_coat_can_brighten_a_glow() {
    let (lib, errs) = shipped_with_errors();
    assert!(errs.is_empty(), "{errs:#?}");
    let ci = lib.creature("glassmoth").expect("glassmoth");
    let coats = lib.creature_coats(ci);
    let wears = crate::variety::wears(&coats, &lib.creatures[ci].colors);
    let glow = |n: &str| wears.iter().find(|w| w.name == n).expect(n).at(0.5).glow;
    assert!((glow("lantern") - 2.4 / 1.8).abs() < 1e-3, "{}", glow("lantern"));
    assert!((glow("violet") - 1.0).abs() < 1e-6, "a coat that names no glow leaves it alone");
    // And nothing can light a colour that has no glow at all.
    let mut bad = lib.creatures[ci].clone();
    bad.morphs[1].colors.insert("mothbody".into(), Paint::One(vec![36.0, 28.0, 24.0, 1.0]));
    let mut out = Vec::new();
    super::coat::check_fit(&super::coat::coats_of(&bad.morphs), &bad.colors, "glassmoth", &mut out);
    assert!(out.iter().any(|e| e.contains("does not glow")), "{out:#?}");
}

/// A material merged into another (`was`) still answers to its old name, so
/// a save or a local file that names it loads the material it became.
#[test]
fn a_merged_material_answers_to_its_old_name() {
    let (lib, errs) = shipped_with_errors();
    assert!(errs.is_empty(), "{errs:#?}");
    let mut lib = lib.clone();
    let reach: std::collections::HashSet<String> = ["reedmace_head".to_string()].into_iter().collect();
    lib.assign_ids(Some(reach));
    // Through variables: a quoted name in `.material(` reads as an engine
    // material to `materials_named_in_code_are_reached_by_every_world`.
    let (now, was) = ("cattail_head", "reedmace_head");
    let id = lib.material(now).expect("an old name reaches the material it became");
    assert_eq!(lib.material(was), Some(id));
}

/// Every material as the loader resolves it, less what does not draw (name
/// aside): `DUMP_MATERIALS=out.txt cargo test dump_materials -- --ignored`.
/// Run before and after turning entries into `like` children and diff the
/// two files: a conversion that changes nothing on screen changes nothing here.
#[test]
#[ignore]
fn dump_materials() {
    let Some(path) = lur_base::knob::DUMP_MATERIALS.get() else { return };
    let (lib, errs) = Library::load(&data_root());
    assert!(errs.is_empty(), "{errs:#?}");
    let mut rows: Vec<String> = lib
        .materials
        .iter()
        .filter(|m| m.coat_of.is_none())
        .map(|m| {
            let mut m = m.clone();
            (m.version, m.introduced_by, m.like, m.was, m.file_id) = (0, String::new(), None, Vec::new(), None);
            format!("{m:?}")
        })
        .collect();
    // Plants, biomes and creatures as resolved JSON (sorted keys, so the
    // dump is the same from run to run, which a HashMap's Debug is not),
    // without identity and without nulls, which read as a missing key does.
    fn bare(v: &mut serde_json::Value) {
        if let serde_json::Value::Object(m) = v {
            m.retain(|k, x| !x.is_null() && !["like", "version", "introduced_by", "notes"].contains(&k.as_str()));
        }
    }
    for kind in ["plants", "biomes", "creatures"] {
        let mut e = Vec::new();
        let raw: Vec<(String, serde_json::Value)> = super::load_dir(&data_root().join("library").join(kind), &mut e);
        for (_, mut v) in crate::inherit::resolve(raw, &mut e) {
            bare(&mut v);
            rows.push(format!("{kind} {v}"));
        }
        assert!(e.is_empty(), "{e:#?}");
    }
    rows.sort();
    std::fs::write(path, rows.join("\n")).unwrap();
}

/// A plant child reaches its own materials and not the ones it replaced:
/// pale_birch swaps birch_bark for pale_bark, so a walk from it must not
/// reach birch_bark through its parent (`worldload::reach`).
#[test]
fn a_plant_child_does_not_reach_what_it_replaced() {
    let lib = shipped();
    let child = &lib.plants.json["pale_birch"];
    assert!(child.get("like").is_none(), "reach would follow the parent");
    assert_eq!(child.get("bark").and_then(|b| b.as_str()), Some("pale_bark"));
    let mut names = Vec::new();
    fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
            serde_json::Value::Object(o) => o.values().for_each(|x| strings(x, out)),
            _ => {}
        }
    }
    strings(child, &mut names);
    assert!(!names.iter().any(|n| n == "birch_bark" || n == "birch"), "{names:?}");
}

/// A material that matlib.rs gives a plant form's special handling is that
/// form's alone: the stem of a kelp, cane or bamboo is meshed as a thin tube
/// and a kelp's blade marks where kelp strands are drawn, for every plant
/// that wears the material. pale_kelp once wore pale_bark and pale_needles,
/// and every pale birch and spiral pine came out as tubes with no crown.
#[test]
fn special_stem_materials_are_not_shared_with_trees() {
    use crate::world::flora::Form;
    let lib = shipped();
    let special = |p: &PlantDef| -> Vec<String> {
        match p.form {
            Form::Kelp => [Some(&p.bark), p.leaf.as_ref(), p.flower.as_ref()].into_iter().flatten().cloned().collect(),
            Form::Bamboo | Form::Canes => vec![p.bark.clone()],
            _ => Vec::new(),
        }
    };
    let mut bad = Vec::new();
    for p in &lib.plants {
        for m in special(p) {
            for q in lib.plants.iter().filter(|q| q.form != p.form) {
                let worn = [Some(&q.bark), q.leaf.as_ref(), q.autumn.as_ref(), q.flower.as_ref()];
                if worn.into_iter().flatten().any(|n| *n == m) {
                    bad.push(format!("{} ({:?}) wears {m}, which {} ({:?}) uses specially", q.name, q.form, p.name, p.form));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// How long the library takes to load, and its slowest kinds, for #313:
/// `cargo test -p lur_world --release time_library_load -- --ignored --nocapture`.
#[test]
#[ignore]
fn time_library_load() {
    let root = data_root();
    let _ = Library::load(&root);
    let t = std::time::Instant::now();
    let n = 5;
    for _ in 0..n {
        let _ = Library::load(&root);
    }
    eprintln!("Library::load {:.0} ms", t.elapsed().as_secs_f32() * 1000.0 / n as f32);
    let lib = root.join("library");
    let time = |what: &str, f: &dyn Fn()| {
        let t = std::time::Instant::now();
        f();
        eprintln!("  {what:<12} {:>5.0} ms", t.elapsed().as_secs_f32() * 1000.0);
    };
    time("structures", &|| drop(load_dir::<StructureDef>(&lib.join("structures"), &mut Vec::new())));
    time("materials", &|| drop(load_kind::<MaterialDef>(&lib, &mut Vec::new())));
    time("creatures", &|| drop(load_kind::<CreatureDef>(&lib, &mut Vec::new())));
    time("plants", &|| drop(load_kind::<PlantDef>(&lib, &mut Vec::new())));
    time("biomes", &|| drop(load_dir::<serde_json::Value>(&lib.join("biomes"), &mut Vec::new())));
    let (mut l, _) = Library::load(&root);
    let t = std::time::Instant::now();
    l.coat_materials();
    l.assign_ids(None);
    eprintln!("  coats+ids    {:>5.0} ms", t.elapsed().as_secs_f32() * 1000.0);
}

/// The substance each material is, grouped: for reviewing the `match`
/// fragments after adding materials or substances. Installs the material
/// table, so it runs alone:
/// `cargo test -p lur_world substance_of_every_material -- --ignored --nocapture`.
#[test]
#[ignore]
fn substance_of_every_material() {
    let (mut lib, _) = Library::load(&data_root());
    lib.coat_materials();
    lib.assign_ids(None);
    crate::world::matlib::install(&lib);
    let mut rows: Vec<(String, String)> = lib.materials.iter().filter(|m| m.id != 0 && m.coat_of.is_none()).map(|m| (crate::world::matlib::substance(m.id).map_or("-".to_string(), |s| s.name.to_string()), m.name.clone())).collect();
    for b in 1..17u16 {
        rows.push((crate::world::matlib::substance(b).map_or("-".to_string(), |s| s.name.to_string()), format!("builtin {}", crate::world::material::name(b))));
    }
    rows.sort();
    let mut last = String::new();
    let mut line = String::new();
    for (s, m) in rows {
        if s != last {
            if !line.is_empty() { println!("{line}"); }
            line = format!("{s}:");
            last = s;
        }
        line.push(' ');
        line.push_str(&m);
    }
    println!("{line}");
}

#[test]
fn materials_are_the_substances_they_look_like() {
    use crate::world::substance::{fallback, resolve};
    use crate::world::surface::Surface;
    let lib = shipped();
    let of = |name: &str| {
        let k = resolve(&lib.substances, name, fallback(Surface::guess(name), false, false));
        k.map(|k| lib.substances[k].name.as_str())
    };
    for (m, want) in [
        ("granite", "granite"),
        ("cotswold_stone", "stone"),
        ("navajo_sandstone", "sandstone"),
        ("weathered_planks", "timber"),
        ("cedar_shingle_silver", "timber"),
        ("brick_brown", "brick"),
        ("dome_paint", "metal"),
        ("rust_iron", "metal"),
        ("concrete", "concrete"),
        ("glasswort", "foliage"),
        ("star_gold", "stone"),
        ("wash_sand", "sand"),
        ("path_dirt", "soil"),
        ("bog_moss", "turf"),
    ] {
        assert_eq!(of(m), Some(want), "{m}");
    }
}

/// Each kind that inherits resolves its entries under its own rules
/// (`Kind::RULES`) to the JSON it gets under every kind's rules at once
/// (`Rules::ALL`), which is how they were all resolved while the key lists
/// were global. An entry that fails here uses a key its kind's rules leave
/// out: add the key to the kind's rules, or take it out of the entry.
#[test]
fn each_kind_resolves_as_it_did_under_the_global_rules() {
    use crate::inherit::{resolve_with, Rules};
    let lib = data_root().join("library");
    let mut kinds = 0;
    macro_rules! same {
        ($($(#[$doc:meta])* $field:ident: $kind:ty,)*) => {$(
            if <$kind as Kind>::INHERITS {
                kinds += 1;
                let dir = <$kind as Kind>::DIR;
                let raw: Vec<(String, serde_json::Value)> = load_dir(&lib.join(dir), &mut Vec::new());
                assert!(!raw.is_empty(), "no entries in {dir}");
                let (mut own_errors, mut all_errors) = (Vec::new(), Vec::new());
                let own = resolve_with(&<$kind as Kind>::RULES, raw.clone(), &mut own_errors);
                let all = resolve_with(&Rules::ALL, raw, &mut all_errors);
                assert_eq!(own_errors, all_errors, "{dir}: the errors differ");
                assert_eq!(own.len(), all.len(), "{dir}: a different number of entries resolve");
                for ((file, a), (_, b)) in own.iter().zip(&all) {
                    assert!(a == b, "{dir}/{file} resolves differently under its kind's rules:
{a}
and under the global ones:
{b}");
                }
            }
        )*};
    }
    crate::library_kinds!(same);
    assert_eq!(kinds, 6, "materials, plants, city kits, creatures, biomes and caves inherit");
}

/// A word a closed vocabulary does not have fails the entry where it is
/// read, in an error that names the file and the word. As a string it
/// loaded, and the animal walked and grazed until `--validate` was run.
#[test]
fn a_misspelt_word_fails_the_entry_and_is_named() {
    let read = |kind: &str, file: &str| -> (PathBuf, serde_json::Value) {
        let dir = crate::fixture::root().join("library").join(kind);
        let text = std::fs::read_to_string(dir.join(file)).unwrap();
        (dir, serde_json::from_str(&text).unwrap())
    };
    let (dir, mut hare) = read(CreatureDef::DIR, "fix_hare.json");
    let mut errors = Vec::new();
    let ok = super::parse_resolved::<CreatureDef>(&dir, vec![("fix_hare.json".into(), hare.clone())], &mut errors);
    assert!(ok.len() == 1 && errors.is_empty(), "the fixture hare does not load as it is: {errors:?}");
    assert_eq!(ok[0].1.behaviour.movement, Movement::Hop);
    hare["behaviour"]["movement"] = json!("hopp");
    let bad = super::parse_resolved::<CreatureDef>(&dir, vec![("fix_hare.json".into(), hare)], &mut errors);
    assert!(bad.is_empty(), "a hare that moves by hopp loaded");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("fix_hare.json") && errors[0].contains("`hopp`") && errors[0].contains("`hop`"), "{}", errors[0]);

    let (dir, mut rock) = read(MaterialDef::DIR, "fix_rock.json");
    rock["texture"]["pattern"] = json!("specle");
    let mut errors = Vec::new();
    let bad = super::parse_resolved::<MaterialDef>(&dir, vec![("fix_rock.json".into(), rock)], &mut errors);
    assert!(bad.is_empty(), "a material with the pattern specle loaded");
    assert!(errors.len() == 1 && errors[0].contains("fix_rock.json") && errors[0].contains("`specle`"), "{errors:?}");
}
