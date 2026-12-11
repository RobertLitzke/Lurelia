//! Hashes this crate's source and lur_base's (where the noise lives) into
//! `LUR_WORLD_SRC`, so a cached world build (world/cache.rs) made by other
//! code is never read back. Comment lines and line endings are left out, so
//! editing a doc comment keeps every cache.

use std::path::Path;

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn main() {
    let roots = [Path::new("src").to_path_buf(), Path::new("../lur_base/src").to_path_buf()];
    let mut files = Vec::new();
    for r in &roots {
        println!("cargo:rerun-if-changed={}", r.display());
        walk(r, &mut files);
    }
    files.sort();
    // FNV-1a over 64 bits: the same on every machine and run.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: &[u8]| {
        for &c in b {
            h ^= c as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for f in &files {
        let rel = f.to_string_lossy().replace('\\', "/");
        eat(rel.as_bytes());
        let text = std::fs::read_to_string(f).unwrap_or_default();
        for line in text.lines() {
            let t = line.trim();
            if t.is_empty() || t.starts_with("//") {
                continue;
            }
            eat(t.as_bytes());
            eat(b"\n");
        }
    }
    println!("cargo:rustc-env=LUR_WORLD_SRC={h:016x}");
}
