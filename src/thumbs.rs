//! The pictures on the menus' cards (the worlds', and the kart screens'
//! drivers and karts): each shrunk into a cell of the HUD's thumbnail sheet
//! (`hud::THUMB`), the cell asked for longest ago given up when it is full.
//! Decoding a picture takes longer than a frame, so they are read on a
//! worker thread and put on the sheet as they arrive; a card draws its
//! picture once it is there.
//!
//! An arena's card shows its plan (`--schematic`), which is drawn from the
//! arena itself, so the same worker redraws it first whenever it is missing
//! or older than what the arena is built from. The card holds its
//! placeholder meanwhile.

use crate::menu::load_picture_at;
use crate::render::Renderer;
use lur_ui::hud::{THUMB_CELLS, THUMB_H, THUMB_W};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Instant, SystemTime};

/// Seconds a picture takes to fade in once it has come.
const FADE_S: f32 = 0.3;

/// The picture a world's card shows: `<world>/card.png` where it has one,
/// else an arena's plan (`--schematic`), else the first of its bundled
/// pictures.
pub fn card_picture(world: &str) -> Option<PathBuf> {
    let dir = crate::worldload::world_dir(world);
    for name in ["card.png", "schematic.png"] {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    let mut pics: Vec<PathBuf> = std::fs::read_dir(dir.join("pictures"))
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
        .collect();
    pics.sort();
    pics.into_iter().next()
}

/// The newest change to what an arena is built from: its own world,
/// chronicle and ground, and the library structures its chronicle names
/// (an imported map's rooms).
fn built_at(world: &str) -> Option<SystemTime> {
    let dir = crate::worldload::world_dir(world);
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let mut newest = ["world.json", "chronicle.json", "ground.bin"].iter().filter_map(|f| modified(&dir.join(f))).max()?;
    let chronicle = std::fs::read_to_string(dir.join("chronicle.json")).unwrap_or_default();
    if let Ok(rd) = std::fs::read_dir(crate::library::data_root().join("library").join("structures")) {
        for e in rd.flatten() {
            let p = e.path();
            let named = p.file_stem().and_then(|s| s.to_str()).is_some_and(|s| chronicle.contains(&format!("\"{s}\"")));
            if named {
                if let Some(t) = modified(&p) {
                    newest = newest.max(t);
                }
            }
        }
    }
    Some(newest)
}

/// Whether an arena's plan needs drawing: there is no `card.png` to show
/// instead, and the plan is missing or older than the arena. A minute's
/// difference doesn't count: a clone writes every file at about the same
/// time, in no useful order.
pub fn plan_stale(world: &str) -> bool {
    let dir = crate::worldload::world_dir(world);
    if dir.join("card.png").is_file() {
        return false;
    }
    let plan = std::fs::metadata(dir.join("schematic.png")).and_then(|m| m.modified()).ok();
    match (plan, built_at(world)) {
        (None, _) => true,
        (Some(p), Some(b)) => p + std::time::Duration::from_secs(60) < b,
        (Some(_), None) => false,
    }
}

/// Draw an arena's plan by running this program with `--schematic`: the
/// plan loads the whole arena, which the running game must not do to its
/// own world. Waits for it; false if it could not be drawn.
fn redraw_plan(world: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut cmd = std::process::Command::new(exe);
    cmd.args(["--world", world, "--schematic"])
        .current_dir(crate::library::data_root())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashing up behind the menu.
        cmd.creation_flags(0x0800_0000);
    }
    cmd.status().is_ok_and(|s| s.success())
}

/// Where a cell's picture comes from.
enum Source {
    /// A world's card picture (`card_picture`), an arena's plan redrawn
    /// first when it is stale.
    World { arena: bool },
    File(PathBuf),
}

#[derive(Default)]
pub struct Thumbs {
    /// The cell each picture was given, by world or file name.
    cells: HashMap<String, Entry>,
    /// Counts the asks: the sheet asks every frame for what the screen
    /// shows, so the one asked for longest ago is the one to give up when
    /// the sheet is full.
    asks: u64,
    /// Pictures decoded and waiting to go on the sheet, a channel per batch
    /// still being read, each with the name it was read for.
    rx: Vec<Receiver<(usize, String, Vec<u8>)>>,
}

struct Entry {
    cell: usize,
    /// When its picture went on the sheet (`Some(None)` for one there from
    /// the start, which needs no fade).
    came: Option<Option<Instant>>,
    /// The last ask that wanted it.
    asked: u64,
}

impl Thumbs {
    /// Ask for these worlds' pictures: each gets a cell, and those not
    /// already asked for are read on a worker thread.
    pub fn want(&mut self, worlds: &[String]) {
        let jobs: Vec<(String, Source)> = worlds
            .iter()
            .map(|w| {
                let arena = crate::launch::info(w).kind() == crate::launch::Kind::Arena;
                (w.clone(), Source::World { arena })
            })
            .collect();
        self.ask(jobs);
    }

    /// Ask for pictures that are files of their own (the kart screens'
    /// drivers and karts), each by a name `cell` will know it by.
    pub fn want_files(&mut self, files: &[(String, PathBuf)]) {
        self.ask(files.iter().map(|(k, p)| (k.clone(), Source::File(p.clone()))).collect());
    }

    /// A free cell, or once the sheet is full the one asked for longest ago
    /// (not in this ask), its picture given up.
    fn free_cell(&mut self) -> Option<usize> {
        if self.cells.len() < THUMB_CELLS {
            return Some(self.cells.len());
        }
        let now = self.asks;
        let (key, cell) = self.cells.iter().filter(|(_, e)| e.asked < now).min_by_key(|(_, e)| e.asked).map(|(k, e)| (k.clone(), e.cell))?;
        self.cells.remove(&key);
        Some(cell)
    }

    fn ask(&mut self, wanted: Vec<(String, Source)>) {
        self.asks += 1;
        let now = self.asks;
        let mut jobs = Vec::new();
        for (key, source) in wanted {
            if let Some(e) = self.cells.get_mut(&key) {
                e.asked = now;
                continue;
            }
            let Some(cell) = self.free_cell() else { continue };
            self.cells.insert(key.clone(), Entry { cell, came: None, asked: now });
            jobs.push((cell, key, source));
        }
        if jobs.is_empty() {
            return;
        }
        let (tx, rx) = channel();
        // A batch keeps its own channel until it is done, so a second list
        // asked for while the first is still being read loses nothing.
        self.rx.push(rx);
        std::thread::Builder::new()
            .name("card pictures".into())
            .spawn(move || {
                // Those with a picture ready first, then the plans to draw.
                let stale = |key: &str, s: &Source| matches!(s, Source::World { arena: true }) && plan_stale(key);
                let (now, later): (Vec<_>, Vec<_>) = jobs.into_iter().partition(|(_, k, s)| !stale(k, s));
                for (cell, key, source) in now.into_iter().chain(later) {
                    if stale(&key, &source) && !redraw_plan(&key) {
                        eprintln!("card pictures: could not draw {key}'s plan");
                    }
                    let path = match &source {
                        Source::World { .. } => card_picture(&key),
                        Source::File(p) => Some(p.clone()).filter(|p| p.is_file()),
                    };
                    let Some(path) = path else { continue };
                    if let Some(px) = load_picture_at(&path, THUMB_W as usize, THUMB_H as usize) {
                        if tx.send((cell, key, px)).is_err() {
                            return;
                        }
                    }
                }
            })
            .ok();
    }

    /// Put the pictures that have come in on the sheet.
    pub fn update(&mut self, renderer: &Renderer) {
        let mut came = Vec::new();
        self.rx.retain(|rx| loop {
            match rx.try_recv() {
                Ok(got) => came.push(got),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            }
        });
        let now = Instant::now();
        for (cell, key, px) in came {
            self.put(renderer, cell, &key, &px, Some(now));
        }
    }

    /// Wait for every picture asked for (headless shots, which draw once).
    pub fn wait(&mut self, renderer: &Renderer) {
        for rx in std::mem::take(&mut self.rx) {
            while let Ok((cell, key, px)) = rx.recv() {
                self.put(renderer, cell, &key, &px, None);
            }
        }
    }

    /// A picture onto its cell, unless the cell has gone to another picture
    /// while this one was being read.
    fn put(&mut self, renderer: &Renderer, cell: usize, key: &str, px: &[u8], at: Option<Instant>) {
        let Some(e) = self.cells.get_mut(key).filter(|e| e.cell == cell) else { return };
        renderer.upload_thumb(cell, px);
        e.came = Some(at);
    }

    /// The cell holding a world's picture once it is there, and how far it
    /// has faded in.
    pub fn cell(&self, name: &str) -> Option<(usize, f32)> {
        let e = self.cells.get(name)?;
        let a = match e.came? {
            None => 1.0,
            Some(t) => (t.elapsed().as_secs_f32() / FADE_S).min(1.0),
        };
        Some((e.cell, a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A full sheet gives up the cell asked for longest ago, never one the
    /// same ask wants.
    #[test]
    fn a_full_sheet_reuses_the_oldest_cell() {
        let mut t = Thumbs::default();
        let file = |k: usize| (format!("t{k}"), PathBuf::from("no such picture.png"));
        let first: Vec<_> = (0..THUMB_CELLS).map(file).collect();
        t.want_files(&first);
        t.want_files(&[file(5)]);
        assert_eq!(t.cells.len(), THUMB_CELLS);
        t.want_files(&[file(9000)]);
        assert_eq!(t.cells.len(), THUMB_CELLS);
        assert!(t.cells.contains_key("t5"), "asked for since");
        let kept = (0..THUMB_CELLS).filter(|k| t.cells.contains_key(&format!("t{k}"))).count();
        assert_eq!(kept, THUMB_CELLS - 1, "one of the first ask given up");
        let reused = t.cells["t9000"].cell;
        assert!(reused < THUMB_CELLS);
        // One ask for more than the sheet holds keeps what it can.
        let many: Vec<_> = (10_000..10_000 + THUMB_CELLS + 3).map(file).collect();
        t.want_files(&many);
        assert_eq!(t.cells.len(), THUMB_CELLS);
    }
}
