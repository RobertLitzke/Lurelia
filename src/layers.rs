//! The layer test: which modules may use which (ARCHITECTURE.md, "Layers").
//!
//! Every source file has a layer (`LAYERS`), and each layer may use only the
//! ones listed for it (`MAY_USE`), which for the app is all of them. The test
//! reads the source of the game and its crates, finds each reference from one
//! file to another and fails on any the table doesn't allow. `EXCEPTIONS` can
//! count references to be fixed later, and its counts only go down: the test
//! also fails when one is higher than it needs to be. It has been empty since
//! the layers became crates.
//!
//! It reads text and doesn't compile anything, so it has limits. It follows
//! `crate::`, `super::`, `self::` and child module paths, grouped imports,
//! imported modules (`use crate::world::noise; noise::fbm(..)`) and
//! `pub use`. It can't see methods called on a value, fields, or code made by
//! macros, and it treats a `mod x { .. }` written inside a file as part of
//! that file. Test code isn't checked.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// The layers, lowest first, and where their files are: a file (`game.rs`) or
/// a module with everything under it (`world`). The longest match wins, so
/// one file in a folder can be in a different layer from the rest.
///
/// Every layer but the app is a crate, so Cargo already stops one that a
/// lower layer needs from using it. Cargo doesn't stop a crate from adding a
/// layer it may not use, such as play using UI, and this does. A new crate
/// needs adding here.
const LAYERS: &[(&str, &[&str])] = &[
    ("base", &["lur_base"]),
    ("audio", &["lur_audio"]),
    ("body", &["lur_body"]),
    ("scene", &["lur_scene"]),
    ("ui", &["lur_ui"]),
    ("render", &["lur_render"]),
    ("shell", &["lur_app"]),
    ("world", &["lur_world"]),
    ("voxel_render", &["lur_voxel_render"]),
    ("play", &["lur_play"]),
    ("modes", &["lur_modes"]),
    (
        "app",
        &[
            "main",
            "active",
            "games",
            "mutators",
            "cli",
            "launch",
            "menu",
            "input",
            "pad",
            "game",
            "editor",
            "lookpage",
            "racemenu",
            "playmenu",
            "cards",
            "worldmenu",
            "thumbs",
            "camera",
            "screenshot",
            "tools",
            "sound",
            "libcheck",
            "adventure",
            "missions",
        ],
    ),
];

/// What each layer may use besides itself. The app may use everything.
const MAY_USE: &[(&str, &[&str])] = &[
    ("base", &[]),
    ("audio", &["base"]),
    ("body", &[]),
    ("scene", &["base"]),
    ("ui", &["base", "scene"]),
    ("render", &["base", "scene", "ui"]),
    ("shell", &["base", "scene", "ui", "render"]),
    ("world", &["base", "scene"]),
    ("voxel_render", &["base", "scene", "ui", "render", "world"]),
    ("play", &["base", "body", "scene", "world"]),
    ("modes", &["base", "scene", "ui", "world", "play"]),
];

/// References the rules don't allow yet: the top-level module they are in,
/// the layer they point to, and how many there are. Never raise a number or
/// add a line; lower or delete them as references are fixed.
const EXCEPTIONS: &[(&str, &str, usize)] = &[];

fn layer(file: &str) -> Option<&'static str> {
    let matches = |p: &str| file == p || file.strip_suffix(".rs") == Some(p) || file.strip_prefix(p).is_some_and(|rest| rest.starts_with('/'));
    LAYERS
        .iter()
        .flat_map(|(name, places)| places.iter().map(move |p| (*name, *p)))
        .filter(|(_, p)| matches(p))
        .max_by_key(|(_, p)| p.len())
        .map(|(name, _)| name)
}

fn allowed(from: &str, to: &str) -> bool {
    from == to || from == "app" || MAY_USE.iter().any(|(l, may)| *l == from && may.contains(&to))
}

/// A name, a `::` or one other character, and the line it is on.
struct Tok {
    text: String,
    line: usize,
}

/// Splits source into tokens, without comments, strings, characters or
/// lifetimes.
fn lex(src: &str) -> Vec<Tok> {
    let s: Vec<char> = src.chars().collect();
    let at = |i: usize| s.get(i).copied().unwrap_or('\0');
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let (mut toks, mut i, mut line) = (Vec::new(), 0, 1);
    // Skips to `end`, counting lines.
    let skip = |i: &mut usize, end: usize, line: &mut usize| {
        let end = end.min(s.len());
        *line += s[*i..end].iter().filter(|c| **c == '\n').count();
        *i = end;
    };
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() {
            let end = i + 1;
            skip(&mut i, end, &mut line);
        } else if c == '/' && at(i + 1) == '/' {
            let mut j = i;
            while j < s.len() && s[j] != '\n' {
                j += 1;
            }
            i = j;
        } else if c == '/' && at(i + 1) == '*' {
            let (mut j, mut depth) = (i + 2, 1);
            while j < s.len() && depth > 0 {
                match (s[j], at(j + 1)) {
                    ('/', '*') => (depth, j) = (depth + 1, j + 2),
                    ('*', '/') => (depth, j) = (depth - 1, j + 2),
                    _ => j += 1,
                }
            }
            skip(&mut i, j, &mut line);
        } else if c == '"' {
            let mut j = i + 1;
            while j < s.len() && s[j] != '"' {
                j += if s[j] == '\\' { 2 } else { 1 };
            }
            skip(&mut i, j + 1, &mut line);
        } else if c == '\'' {
            if at(i + 1) == '\\' {
                let mut j = i + 3;
                while j < s.len() && s[j] != '\'' {
                    j += 1;
                }
                i = j + 1;
            } else if at(i + 2) == '\'' {
                let end = i + 3;
                skip(&mut i, end, &mut line);
            } else {
                i += 1;
                while word(at(i)) {
                    i += 1;
                }
            }
        } else if word(c) {
            let mut j = i;
            while word(at(j)) {
                j += 1;
            }
            let text: String = s[i..j].iter().collect();
            let mut hashes = 0;
            while at(j + hashes) == '#' {
                hashes += 1;
            }
            if matches!(text.as_str(), "r" | "br" | "cr") && at(j + hashes) == '"' {
                let mut k = j + hashes + 1;
                while k < s.len() && !(s[k] == '"' && (1..=hashes).all(|h| at(k + h) == '#')) {
                    k += 1;
                }
                skip(&mut i, k + 1 + hashes, &mut line);
            } else if text == "r" && hashes == 1 && word(at(j + 1)) {
                i = j + 1; // r#name: the name is the next token
            } else {
                toks.push(Tok { text, line });
                i = j;
            }
        } else if c == ':' && at(i + 1) == ':' {
            toks.push(Tok { text: "::".into(), line });
            i += 2;
        } else {
            toks.push(Tok { text: c.into(), line });
            i += 1;
        }
    }
    toks
}

/// Takes out items marked `#[test]` or `#[cfg(test)]`, and names the files
/// that a marked `mod x;` leaves to the tests.
fn drop_tests(toks: Vec<Tok>) -> (Vec<Tok>, Vec<String>) {
    let t = |i: usize| toks.get(i).map_or("", |t| t.text.as_str());
    let (mut keep, mut files, mut i) = (vec![true; toks.len()], Vec::new(), 0);
    while i < toks.len() {
        let marked = t(i) == "#"
            && t(i + 1) == "["
            && (t(i + 2) == "test" && t(i + 3) == "]" || t(i + 2) == "cfg" && t(i + 4) == "test" && t(i + 5) == ")" || t(i + 2) == "cfg" && t(i + 4) == "all" && t(i + 6) == "test");
        if !marked {
            i += 1;
            continue;
        }
        let start = i;
        let (mut depth, mut item, mut import) = (0, false, false);
        while i < toks.len() {
            match t(i) {
                "(" | "[" => depth += 1,
                ")" | "]" => depth -= 1,
                "use" if depth == 0 => (item, import) = (true, true),
                "fn" | "struct" | "enum" | "impl" | "trait" | "const" | "static" | "type" if depth == 0 => item = true,
                "mod" if depth == 0 => {
                    item = true;
                    if t(i + 2) == ";" {
                        files.push(t(i + 1).to_string());
                    }
                }
                ";" if depth == 0 => break,
                // A marked field, variant or argument.
                "," if depth == 0 && !item => break,
                "{" if depth == 0 => {
                    let mut braces = 0;
                    while i < toks.len() {
                        match t(i) {
                            "{" => braces += 1,
                            "}" => braces -= 1,
                            _ => {}
                        }
                        if braces == 0 {
                            break;
                        }
                        i += 1;
                    }
                    if !import {
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        i = (i + 1).min(toks.len());
        keep[start..i].fill(false);
    }
    let mut keep = keep.into_iter();
    (toks.into_iter().filter(|_| keep.next() == Some(true)).collect(), files)
}

type Path = Vec<String>;

/// The module a file holds: `world/mod.rs` and `world.rs` are both `world`.
/// A crate's files are modules under its name, such as `lur_ui/hud.rs`.
fn module(file: &str) -> Path {
    let mut p: Path = file.trim_end_matches(".rs").split('/').map(String::from).collect();
    if p.last().is_some_and(|l| l == "mod" || l == "lib") || p == ["main"] {
        p.pop();
    }
    p
}

/// Reads one `use` tree from `i`, adding each path and the name it gets here
/// (`*` for a glob). Returns where the tree ends.
fn use_tree(t: &[Tok], mut i: usize, prefix: &[String], out: &mut Vec<(Path, String, usize)>) -> usize {
    let mut path = prefix.to_vec();
    while let Some(tok) = t.get(i) {
        match tok.text.as_str() {
            "{" => {
                i += 1;
                while let Some(tok) = t.get(i) {
                    match tok.text.as_str() {
                        "}" => return i + 1,
                        "," => i += 1,
                        _ => i = use_tree(t, i, &path, out).max(i + 1),
                    }
                }
                return i;
            }
            "*" => {
                out.push((path, "*".into(), tok.line));
                return i + 1;
            }
            name if name.starts_with(|c: char| c.is_alphabetic() || c == '_') => path.push(name.into()),
            // `::` at the start: another crate. Anything else isn't a tree.
            "::" if path.is_empty() => path.push(String::new()),
            _ => return i,
        }
        i += 1;
        if path.last().is_some_and(String::is_empty) {
            continue;
        }
        if t.get(i).is_some_and(|t| t.text == "::") {
            i += 1;
            continue;
        }
        let line = t[i - 1].line;
        let mut alias = path.last().cloned().unwrap_or_default();
        let from_self = alias == "self" && path.len() > 1;
        if from_self {
            path.pop();
            alias = path.last().cloned().unwrap_or_default();
        }
        if t.get(i).is_some_and(|t| t.text == "as") {
            alias = t.get(i + 1).map_or(String::new(), |t| t.text.clone());
            i += 2;
        }
        out.push((path, alias, line));
        return i;
    }
    i
}

/// Whether a path starting with this name is in one of the shared crates.
fn is_crate(name: &str) -> bool {
    name.starts_with("lur_")
}

#[derive(Default)]
struct Module {
    file: String,
    toks: Vec<Tok>,
    /// Modules in their own files under this one.
    children: HashSet<String>,
    /// Items defined in this file.
    defs: HashSet<String>,
    /// Names brought in by `use`, and what they stand for.
    names: HashMap<String, Path>,
    /// The ones other modules can see, and public globs.
    exports: HashMap<String, Path>,
    globs: Vec<Path>,
}

struct Source {
    modules: BTreeMap<Path, Module>,
}

#[derive(Debug, PartialEq)]
struct Ref {
    from: String,
    to: String,
    line: usize,
    path: String,
}

impl Source {
    /// The whole of `path`, if it is in this crate.
    fn absolute(&self, at: &Path, path: &[String]) -> Option<Path> {
        let first = path.first()?;
        let own = at.first().filter(|c| is_crate(c));
        if first == "crate" {
            return Some(own.into_iter().chain(&path[1..]).cloned().collect());
        }
        if is_crate(first) {
            return Some(path.to_vec());
        }
        let (mut base, mut rest) = (at.clone(), path);
        while let Some(p) = rest.first().filter(|p| *p == "self" || *p == "super") {
            if p == "super" {
                base.pop();
            }
            rest = &rest[1..];
        }
        let relative = rest.len() < path.len() || self.modules[at].children.contains(first);
        relative.then(|| base.into_iter().chain(rest.iter().cloned()).collect())
    }

    /// The module that a path's first part was imported as, and the rest.
    fn imported(&self, at: &Path, path: &[String]) -> Option<Path> {
        let mut module = self.modules[at].names.get(path.first()?)?.clone();
        for _ in 0..8 {
            if self.modules.contains_key(&module) {
                return Some(module.iter().chain(&path[1..]).cloned().collect());
            }
            // A module that another one re-exports.
            let (name, up) = module.split_last()?;
            module = self.modules.get(up)?.exports.get(name)?.clone();
        }
        None
    }

    /// The module whose file defines `path`, following `pub use`.
    fn resolve(&self, path: &[String], depth: usize) -> Option<Path> {
        if depth > 8 {
            return None;
        }
        let mut n = 0;
        while n < path.len() && self.modules.contains_key(&path[..n + 1]) {
            n += 1;
        }
        let found = path[..n].to_vec();
        let m = self.modules.get(&found)?;
        if let Some(name) = path.get(n).filter(|name| !m.defs.contains(*name)) {
            if let Some(target) = m.exports.get(name).filter(|t| t[..] != path[..n + 1]) {
                let target: Path = target.iter().chain(&path[n + 1..]).cloned().collect();
                return self.resolve(&target, depth + 1);
            }
            for g in &m.globs {
                let target: Path = g.iter().chain(&path[n..]).cloned().collect();
                if let Some(r) = self.resolve(&target, depth + 1) {
                    if self.modules[&r].defs.contains(name) {
                        return Some(r);
                    }
                }
            }
        }
        Some(found)
    }
}

/// Every reference from one of these files to another: one for each name
/// imported, and one for each time a path is written out in the code.
fn references(files: Vec<(String, String)>) -> Vec<Ref> {
    let (mut modules, mut tests) = (BTreeMap::new(), Vec::new());
    for (file, src) in files {
        let at = module(&file);
        let (toks, test_files) = drop_tests(lex(&src));
        tests.extend(test_files.into_iter().map(|f| at.iter().cloned().chain([f]).collect::<Path>()));
        let defs = toks
            .windows(3)
            .filter(|w| matches!(w[0].text.as_str(), "fn" | "struct" | "enum" | "trait" | "type" | "const" | "static" | "union"))
            .map(|w| if w[1].text == "mut" || w[1].text == "fn" { &w[2] } else { &w[1] }.text.clone())
            .collect();
        modules.insert(
            at,
            Module {
                file,
                toks,
                defs,
                ..Default::default()
            },
        );
    }
    modules.retain(|m: &Path, _| !tests.iter().any(|t| m.starts_with(t)));
    let paths: Vec<Path> = modules.keys().cloned().collect();
    for p in &paths {
        if let Some(parent) = p.split_last().and_then(|(_, up)| modules.get_mut(up)) {
            parent.children.insert(p[p.len() - 1].clone());
        }
    }

    // First the imports, which the paths in the code are read with.
    let mut source = Source { modules };
    let mut found: Vec<(Path, Path, usize)> = Vec::new();
    let mut imports: HashMap<Path, Vec<(usize, usize)>> = HashMap::new();
    // Imports that start with a name another import brought in.
    let mut later: Vec<(Path, Path, String, usize, bool)> = Vec::new();
    for at in &paths {
        let toks = std::mem::take(&mut source.modules.get_mut(at).expect("a module").toks);
        let (mut names, mut exports, mut globs) = (HashMap::new(), HashMap::new(), Vec::new());
        let mut i = 0;
        while i < toks.len() {
            if toks[i].text != "use" {
                i += 1;
                continue;
            }
            // Everything can see what main.rs imports, as `crate::name`.
            let public = at.is_empty() || i > 0 && (toks[i - 1].text == "pub" || i > 3 && toks[i - 1].text == ")" && toks[i - 4].text == "pub");
            let mut out = Vec::new();
            let end = use_tree(&toks, i + 1, &[], &mut out);
            imports.entry(at.clone()).or_default().push((i, end));
            i = end;
            for (path, name, line) in out {
                let Some(target) = source.absolute(at, &path) else {
                    later.push((at.clone(), path, name, line, public));
                    continue;
                };
                found.push((at.clone(), target.clone(), line));
                match (name.as_str(), public) {
                    ("*", true) => globs.push(target),
                    ("*", false) => {}
                    _ => {
                        if public {
                            exports.insert(name.clone(), target.clone());
                        }
                        names.insert(name, target);
                    }
                }
            }
        }
        let m = source.modules.get_mut(at).expect("a module");
        (m.toks, m.names, m.exports, m.globs) = (toks, names, exports, globs);
    }

    for (at, path, name, line, public) in later {
        let Some(target) = source.imported(&at, &path).filter(|_| path.len() > 1) else { continue };
        found.push((at.clone(), target.clone(), line));
        let m = source.modules.get_mut(&at).expect("a module");
        if name != "*" {
            if public {
                m.exports.insert(name.clone(), target.clone());
            }
            m.names.insert(name, target);
        } else if public {
            m.globs.push(target);
        }
    }

    for at in &paths {
        let m = &source.modules[at];
        let mut skip = imports.get(at).into_iter().flatten().peekable();
        let mut i = 0;
        while i < m.toks.len() {
            if let Some((_, end)) = skip.next_if(|(start, _)| *start == i) {
                i = *end;
                continue;
            }
            let start = i;
            let name = |i: usize| m.toks.get(i).is_some_and(|t| t.text.starts_with(|c: char| c.is_alphabetic() || c == '_'));
            let begins = name(i) && (i == 0 || !matches!(m.toks[i - 1].text.as_str(), "::" | "$"));
            i += 1;
            if !begins {
                continue;
            }
            let mut path = vec![m.toks[start].text.clone()];
            while m.toks.get(i).is_some_and(|t| t.text == "::") && name(i + 1) {
                path.push(m.toks[i + 1].text.clone());
                i += 2;
            }
            if path.len() < 2 {
                continue;
            }
            let target = source.absolute(at, &path).or_else(|| source.imported(at, &path));
            if let Some(target) = target {
                found.push((at.clone(), target, m.toks[start].line));
            }
        }
    }

    found
        .into_iter()
        .filter_map(|(at, path, line)| {
            let to = source.resolve(&path, 0).filter(|to| *to != at)?;
            let file = |m: &Path| source.modules[m].file.clone();
            Some(Ref {
                from: file(&at),
                to: file(&to),
                line,
                path: path.join("::"),
            })
        })
        .collect()
}

/// The source files under `src/`, with paths written `world/mod.rs`, and
/// under each `crates/*/src/`, written `lur_ui/hud.rs`.
fn read_source() -> Vec<(String, String)> {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = read_folder(&top.join("src"), "");
    for entry in std::fs::read_dir(top.join("crates")).expect("read crates/") {
        let entry = entry.expect("read crates/");
        files.extend(read_folder(&entry.path().join("src"), &format!("{}/", entry.file_name().to_string_lossy())));
    }
    files.sort();
    files
}

fn read_folder(root: &std::path::Path, prefix: &str) -> Vec<(String, String)> {
    let (mut dirs, mut files) = (vec![root.to_path_buf()], Vec::new());
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("read a source folder") {
            let path = entry.expect("read a source folder").path();
            if path.is_dir() {
                // A build folder left in src/ by mistake isn't source.
                if !path.ends_with("target") {
                    dirs.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                let name = path.strip_prefix(root).expect("under src").to_string_lossy().replace('\\', "/");
                files.push((format!("{prefix}{name}"), std::fs::read_to_string(&path).expect("read a source file")));
            }
        }
    }
    files
}

#[test]
fn every_module_only_uses_layers_below_it() {
    let files = read_source();
    let unplaced: Vec<&str> = files.iter().map(|(f, _)| f.as_str()).filter(|f| *f != "layers.rs" && layer(f).is_none()).collect();
    assert!(unplaced.is_empty(), "give these files a layer in LAYERS (src/layers.rs): {unplaced:?}");

    let mut broken: BTreeMap<(String, &str), Vec<Ref>> = BTreeMap::new();
    let refs = references(files);
    assert!(refs.len() > 5000, "found only {} references, so the search is broken", refs.len());
    for r in refs {
        let (Some(from), Some(to)) = (layer(&r.from), layer(&r.to)) else { continue };
        if !allowed(from, to) {
            let top = r.from.split('/').next().unwrap_or_default().trim_end_matches(".rs");
            broken.entry((top.to_string(), to)).or_default().push(r);
        }
    }

    let mut report = String::new();
    let keys: BTreeSet<(String, &str)> = broken.keys().cloned().chain(EXCEPTIONS.iter().map(|(from, to, _)| (from.to_string(), *to))).collect();
    for key in &keys {
        let refs = broken.get(key).map_or(&[][..], |v| v);
        let listed: usize = EXCEPTIONS.iter().filter(|(from, to, _)| *from == key.0 && *to == key.1).map(|e| e.2).sum();
        let (from, to) = key;
        if refs.len() > listed {
            report += &format!("\n{from} -> {to}: {} references, {listed} allowed. They are:\n", refs.len());
            for r in refs {
                report += &format!("  src/{}:{} uses {} ({})\n", r.from, r.line, r.path, r.to);
            }
        } else if refs.len() < listed {
            report += &format!(
                "\n{from} -> {to}: down to {} from {listed}. Lower its count in EXCEPTIONS{}.\n",
                refs.len(),
                if refs.is_empty() { ", or rather delete the line" } else { "" }
            );
        }
    }
    if !report.is_empty() && lur_base::knob::LAYERS_PRINT.is_set() {
        for ((from, to), refs) in &broken {
            println!("    (\"{from}\", \"{to}\", {}),", refs.len());
        }
    }
    assert!(report.is_empty(), "the layers have changed (ARCHITECTURE.md, \"Layers\"):\n{report}");
}

#[test]
fn layer_test_finds_every_kind_of_reference() {
    let file = |name: &str, src: &str| (name.to_string(), src.to_string());
    let refs = references(vec![
        file(
            "main.rs",
            "mod a; mod b; mod c; mod d; mod e;
use lur_x::thing;",
        ),
        file(
            "d.rs",
            "pub use lur_x::other;
fn f() { crate::thing::T; other::O; }",
        ),
        file(
            "e.rs",
            "use crate::d::other;
use other::O;
fn f() { other::O; }",
        ),
        file("lur_x/lib.rs", "pub mod thing; pub mod other;"),
        file("lur_x/thing.rs", "pub struct T;"),
        file(
            "lur_x/other.rs",
            "pub struct O;
use crate::thing::T;",
        ),
        file("a.rs", "pub struct A; pub fn f() {}"),
        file("b/mod.rs", "mod inner; pub use inner::Deep; pub(crate) use crate::a::*;\npub struct B;"),
        file("b/inner.rs", "pub struct Deep;\nuse super::B;\nfn g(_: &'static str) { let _c = '\\''; let _ = \"crate::a::A\"; }"),
        file(
            "c.rs",
            concat!(
                "use crate::{a::{self, A}, b::Deep as D};\n",
                "// crate::a::A\n",
                "/* crate::a::A /* crate::a::A */ */\n",
                "fn f<'a>() { a::f(); r#\"crate::a::A \"\"#; crate::b::A; std::mem::drop(1); $crate::a::A; }\n",
                "#[cfg(test)]\nuse crate::b::{B};\n",
                "#[cfg(test)]\nfn two<X, Y>(x: X, y: Y) { crate::b::B; }\n",
                "struct S { #[cfg(test)] x: crate::b::B, y: crate::b::B }\n",
                "#[test]\nfn t() { crate::b::B; }\n",
                "#[cfg(test)]\nmod tests;\n",
            ),
        ),
        file("c/tests.rs", "use crate::b::B;"),
    ]);
    let got: BTreeSet<String> = refs.iter().map(|r| format!("{}:{} {}", r.from, r.line, r.to)).collect();
    let want = [
        "main.rs:2 lur_x/thing.rs", // a crate
        "d.rs:1 lur_x/other.rs",
        "d.rs:2 lur_x/thing.rs", // by the name main.rs gives it
        "d.rs:2 lur_x/other.rs", // by an imported name
        "e.rs:1 lur_x/other.rs", // a module d.rs re-exports
        "e.rs:2 lur_x/other.rs", // an import that starts from that one
        "e.rs:3 lur_x/other.rs",
        "lur_x/other.rs:2 lur_x/thing.rs", // crate:: inside a crate
        "b/mod.rs:1 a.rs",                 // a public glob
        "b/mod.rs:1 b/inner.rs",           // a child module
        "b/inner.rs:2 b/mod.rs",           // super::
        "c.rs:1 a.rs",                     // a grouped import
        "c.rs:1 b/inner.rs",               // through pub use, renamed
        "c.rs:4 a.rs",                     // an imported module, and a path through the glob
        "c.rs:9 b/mod.rs",                 // a field next to a test-only one
    ];
    assert_eq!(got, want.iter().map(|w| w.to_string()).collect());
    let on_line_4 = refs.iter().filter(|r| r.from == "c.rs" && r.line == 4).count();
    assert_eq!(on_line_4, 2, "strings, comments, $crate and other crates don't count");

    assert!(allowed("play", "world") && allowed("app", "modes"));
    assert!(!allowed("world", "play") && !allowed("ui", "app"));
    assert_eq!(layer("lur_base/noise.rs"), Some("base"));
    assert_eq!(layer("lur_play/world_parts.rs"), Some("play"));
    assert_eq!(layer("lur_app/window.rs"), Some("shell"));
    assert_eq!(layer("lur_apple.rs"), None);
    assert_eq!(layer("sound/mod.rs"), Some("app"));
    assert_eq!(layer("sound/fx.rs"), Some("app"));
}

/// Environment variables that belong to the system or the toolchain, which
/// code may read directly. Everything else is one of the game's switches and
/// is a row in `lur_base::knob`.
const SYSTEM_VARS: &[&str] = &["APPDATA", "LOCALAPPDATA", "USERPROFILE", "HOME", "PATH", "TEMP", "TMP", "OUT_DIR"];
const SYSTEM_PREFIXES: &[&str] = &["CARGO_", "RUST_", "RUSTC_", "WGPU_", "RAYON_"];

/// Files whose switches are in the table but are still read directly,
/// because they were being edited when the rest moved. Empty this list once
/// they have moved too.
const KNOB_PENDING: &[&str] = &[];

/// The names read straight from the environment in `src`, as (line, name).
fn direct_reads(src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (n, line) in src.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for call in ["var(\"", "var_os(\""] {
            for (at, _) in line.match_indices(call) {
                let name = line[at + call.len()..].split('"').next().unwrap_or("");
                out.push((n + 1, name.to_string()));
            }
        }
    }
    out
}

#[test]
fn every_switch_is_read_through_the_knob_table() {
    let mut found = Vec::new();
    for (file, src) in read_source() {
        if file == "lur_base/knob.rs" || file.ends_with("build.rs") || KNOB_PENDING.iter().any(|p| file.starts_with(p)) {
            continue;
        }
        for (line, name) in direct_reads(&src) {
            if !SYSTEM_VARS.contains(&name.as_str()) && !SYSTEM_PREFIXES.iter().any(|p| name.starts_with(p)) {
                found.push(format!("{file}:{line} reads {name}"));
            }
        }
    }
    assert!(found.is_empty(), "read these through lur_base::knob, with a row in its table:\n  {}", found.join("\n  "));

    let sample = "let a = std::env::var(\"VG_X\").is_ok();\n// std::env::var(\"VG_Y\")\nlet b = env::var_os(\"HOME\");";
    assert_eq!(direct_reads(sample), vec![(1, "VG_X".to_string()), (3, "HOME".to_string())]);
}

/// The shaders, written `lur_voxel_render/shaders/scene.wgsl`, for the facts
/// test: WGSL lexes well enough as Rust for names and dots.
fn read_shaders() -> Vec<(String, String)> {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for entry in std::fs::read_dir(top.join("crates")).expect("read crates/") {
        let entry = entry.expect("read crates/");
        let dir = entry.path().join("src").join("shaders");
        let Ok(list) = std::fs::read_dir(&dir) else { continue };
        for f in list.flatten() {
            let path = f.path();
            if path.extension().is_some_and(|e| e == "wgsl") {
                let name = format!("{}/shaders/{}", entry.file_name().to_string_lossy(), f.file_name().to_string_lossy());
                files.push((name, std::fs::read_to_string(&path).expect("read a shader")));
            }
        }
    }
    files.sort();
    files
}

/// Every file that uses a fact (lur_world world/facts.rs) by one of its
/// tokens is its owner or a declared reader, and every declared reader uses
/// it. Prints the graph when either fails.
#[test]
fn every_fact_read_is_declared() {
    use lur_world::world::facts::FACTS;
    let files: Vec<(String, Vec<String>)> = read_source()
        .into_iter()
        .map(|(f, src)| (f, drop_tests(lex(&src)).0.into_iter().map(|t| t.text).collect()))
        .chain(read_shaders().into_iter().map(|(f, src)| (f, lex(&src).into_iter().map(|t| t.text).collect())))
        .collect();
    let uses = |toks: &[String], fact: &lur_world::world::facts::Fact| {
        fact.tokens.iter().any(|t| {
            let want: Vec<String> = lex(t).into_iter().map(|t| t.text).collect();
            toks.windows(want.len()).any(|w| w == want.as_slice())
        })
    };
    let mut wrong = Vec::new();
    for fact in FACTS {
        for (file, toks) in &files {
            if file == "lur_world/world/facts.rs" || file == "layers.rs" {
                continue;
            }
            let declared = file == fact.owner || fact.readers.contains(&file.as_str());
            let used = uses(toks, fact);
            if used && !declared {
                wrong.push(format!("{file} reads {} and is not one of its readers", fact.name));
            }
            if !used && declared && file != fact.owner {
                wrong.push(format!("{file} is declared a reader of {} and does not read it", fact.name));
            }
        }
        for r in fact.readers.iter().chain([&fact.owner]) {
            if !files.iter().any(|(f, _)| f == r) {
                wrong.push(format!("{} names {r}, which is not a source file", fact.name));
            }
        }
    }
    assert!(wrong.is_empty(), "fix the table in crates/lur_world/src/world/facts.rs:\n  {}\n\nthe facts as declared:\n{}", wrong.join("\n  "), lur_world::world::facts::listing());
}
