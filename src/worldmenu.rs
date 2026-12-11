//! A grid of world cards, each with the world's picture, for the ways to
//! play that are played on explore worlds (explore and zombies); then a
//! world's own page, its options down the left over its pictures and what
//! it is on a card to the right. main.rs owns `Screen::Worlds` and
//! `Screen::WorldPage` and what each choice does.

use crate::cards::{self, Frame};
use crate::launch::{Kind, Launch};
use crate::menu::{heading_type, italic, pal, unit, world_title, Choice, Item, Menu};
use crate::playmenu::Way;
use crate::thumbs::Thumbs;
use lur_ui::font::Face;
use lur_ui::hud::{with_a, Hud, Ink, Type};

/// The worlds a way to play has cards for, in the list's order: every
/// arena for the arena, and otherwise the places to explore that offer its
/// game.
pub fn worlds(way: Way) -> Vec<String> {
    let game = way.game();
    crate::launch::available()
        .into_iter()
        .filter(|w| match way {
            Way::Arena => crate::launch::info(w).kind() == Kind::Arena,
            _ => crate::launch::info(w).kind() == Kind::World && crate::launch::games(w).iter().any(|g| g.name == game),
        })
        .collect()
}

/// The game a world's card opens it in: for an arena the one last played if
/// it offers it, else its own first; otherwise the way's own.
pub fn game_for(way: Way, world: &str, last: &str) -> String {
    let games = crate::launch::games(world);
    match way {
        Way::Arena => games.iter().find(|g| g.name == last).or(games.first()).map_or_else(|| way.game().to_string(), |g| g.name.clone()),
        _ => way.game().to_string(),
    }
}

/// The cups a way to play has cards for, ahead of its worlds: the arena's
/// cups and rotations (`library/cups/` with `"way": "arena"`) whose first
/// map is on the list.
pub fn cups(way: Way) -> &'static [crate::cup::CupDef] {
    static C: std::sync::OnceLock<Vec<crate::cup::CupDef>> = std::sync::OnceLock::new();
    if way != Way::Arena {
        return &[];
    }
    C.get_or_init(|| {
        let have = crate::launch::available();
        crate::cup::load_all(&crate::library::data_root())
            .into_iter()
            .filter(|c| c.way == crate::cup::Way::Arena && c.rounds.first().is_some_and(|r| have.contains(&r.world)))
            .collect()
    })
}

/// Where a world's card is on its grid, past the cups.
pub fn card_of(way: Way, world: &str) -> usize {
    cups(way).len() + worlds(way).iter().position(|w| w == world).unwrap_or(0)
}

/// Every card: the cups, then the worlds.
pub fn items(way: Way) -> Vec<Item> {
    let cups = cups(way).iter().enumerate().map(|(i, c)| Item::new(&c.title, Choice::ArenaCup(i as u8)));
    cups.chain(worlds(way).iter().enumerate().map(|(i, w)| Item::new(&world_title(w), Choice::WorldCard(i as u8))))
        .collect()
}

/// What a cup's card says under its name: how many rounds and where, and
/// its trophy if one has been won.
fn cup_blurb(c: &crate::cup::CupDef, trophies: &crate::cup::Trophies) -> String {
    let maps: Vec<String> = c.rounds.iter().map(|r| crate::menu::soften(&world_title(&r.world))).collect();
    let what = if c.rotation { "A rotation" } else { "A cup" };
    let won = match trophies.best(&c.name, crate::cup::ARENA_CLASS).map(|f| f.place) {
        Some(1) => " Gold won.",
        Some(2) => " Silver won.",
        Some(3) => " Bronze won.",
        _ => "",
    };
    format!("{what} of {}: {}.{won}", maps.len(), maps.join(", "))
}

/// How the grid is laid out at this window size: columns, the cards' size
/// and the gap between them, where the first row stands, and how many rows
/// show.
pub struct Grid {
    pub cols: usize,
    pub card_w: f32,
    pub card_h: f32,
    pub pic_h: f32,
    pub gap: f32,
    pub top: f32,
    pub rows: usize,
    pub x0: f32,
}

pub fn grid(w: f32, h: f32) -> Grid {
    let u = unit(w, h);
    let gap = 2.0 * u;
    let margin = 7.0 * u;
    let cols = (((w - 2.0 * margin + gap) / (15.0 * u + gap)).floor() as usize).clamp(2, 7);
    let card_w = ((w - 2.0 * margin - gap * (cols - 1) as f32) / cols as f32).floor();
    let pic_h = (card_w * 9.0 / 16.0).floor();
    let card_h = pic_h + 7.4 * u;
    let top = 13.5 * u;
    let rows = (((h - top - 6.0 * u + gap) / (card_h + gap)).floor() as usize).max(1);
    Grid {
        cols,
        card_w,
        card_h,
        pic_h,
        gap,
        top,
        rows,
        x0: margin,
    }
}

/// How many rows `n` cards make.
pub fn row_count(n: usize, g: &Grid) -> usize {
    n.div_ceil(g.cols)
}

/// Keep the picked card's row in view, a page at a time: `menu.top` is the
/// first row shown. A pick that walks off the bottom turns to the page that
/// starts with its row, and off the top to the page that ends with it.
pub fn reveal(menu: &mut Menu, n: usize, g: &Grid) {
    let row = menu.at.min(n.saturating_sub(1)) / g.cols;
    if row < menu.top {
        menu.top = (row + 1).saturating_sub(g.rows);
    } else if row >= menu.top + g.rows {
        menu.top = row;
    }
    menu.top = menu.top.min(row_count(n, g).saturating_sub(g.rows));
}

/// Move the pick by an arrow key or a page key, and turn the page to it.
/// Down from a short last row lands on the last card rather than doing
/// nothing; PageUp and PageDown move a screenful of rows.
pub fn step(menu: &mut Menu, n: usize, g: &Grid, code: winit::keyboard::KeyCode) -> bool {
    use winit::keyboard::KeyCode as K;
    if n == 0 {
        return false;
    }
    let at = menu.at.min(n - 1) as isize;
    let (cols, page) = (g.cols as isize, (g.rows * g.cols) as isize);
    let last = n as isize - 1;
    let to = match code {
        K::KeyA | K::ArrowLeft => at - 1,
        K::KeyD | K::ArrowRight => at + 1,
        K::KeyW | K::ArrowUp => at - cols,
        K::KeyS | K::ArrowDown if at / cols < last / cols => (at + cols).min(last),
        K::KeyS | K::ArrowDown => at,
        K::PageUp => (at - page).max(at % cols),
        K::PageDown => (at + page).min(last),
        K::Home => 0,
        K::End => last,
        _ => return false,
    };
    if (0..=last).contains(&to) {
        menu.at = to as usize;
    }
    reveal(menu, n, g);
    true
}

/// Roll the grid by `rows` under the wheel, without moving the pick.
pub fn scroll(menu: &mut Menu, n: usize, g: &Grid, rows: i32) {
    let max = row_count(n, g).saturating_sub(g.rows) as i32;
    menu.top = (menu.top as i32 + rows).clamp(0, max) as usize;
}

/// The blurb and the line of facts a world's `foot` is made of.
fn about(world: &str) -> (&'static str, &'static str) {
    let foot = crate::launch::info(world).foot;
    match foot.split_once('\n') {
        Some((a, b)) => (a, b),
        None => ("", foot),
    }
}

/// The grid: a card per world, its picture (once it has come in), its name
/// and what it is.
pub fn draw_grid(hud: &mut Hud, menu: &mut Menu, way: Way, thumbs: &Thumbs, trophies: &crate::cup::Trophies, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let list = worlds(way);
    // Each card: the world whose picture it wears, its name and its line.
    // The cups come first.
    let entries: Vec<(String, String, String)> = cups(way)
        .iter()
        .map(|c| (c.rounds[0].world.clone(), c.title.clone(), cup_blurb(c, trophies)))
        .chain(list.iter().map(|w| (w.clone(), world_title(w), about(w).0.to_string())))
        .collect();
    let n = entries.len();
    let g = grid(w, h);
    // The scroll is the wheel's and the keys' to set (`step`, `scroll`);
    // here it only has to stay in range when the window changes size.
    let rows_n = row_count(n, &g);
    menu.top = menu.top.min(rows_n.saturating_sub(g.rows));
    let foot = "Arrows to choose, PgUp and PgDn a page, wheel to scroll, Enter for the world, Esc for the ways to play";
    cards::frame_over(
        hud,
        menu,
        &Frame {
            trail: &["PLAY"],
            heading: way.title(),
            steps: &[],
            step: 0,
            foot,
        },
        true,
        w,
        h,
    );
    // How many, beside the heading.
    let ct = Type::new(Face::Caps, 1.3 * u, 0.2);
    let count = match cups(way).len() {
        0 => format!("{} {}", list.len(), if way == Way::Arena { "ARENAS" } else { "WORLDS" }),
        c => format!("{} ARENAS, {c} CUPS", list.len()),
    };
    let hx = 7.0 * u + Hud::measure(heading_type(u), way.title()) + 3.0 * u;
    hud.set_lit(ct, hx, 8.0 * u + heading_type(u).cap(), Ink::Flat(with_a(p.apricot, 0.85)), 0.5, &count);
    menu.hits = vec![[0.0; 4]; n];
    menu.minus.clear();
    menu.plus.clear();
    menu.drops.clear();
    let first = menu.top * g.cols;
    let last = (first + g.rows * g.cols).min(n);
    for (i, (world, name, blurb)) in entries.iter().enumerate().take(last).skip(first) {
        let (col, row) = (i % g.cols, i / g.cols - menu.top);
        let x = (g.x0 + col as f32 * (g.card_w + g.gap)).floor();
        let y = (g.top + row as f32 * (g.card_h + g.gap)).floor();
        let r = [x, y, g.card_w, g.card_h];
        let lit = i == menu.at;
        cards::card_box(hud, r, lit, u);
        // The picture across the top of the card, or its place held dark.
        let inset = (0.25 * u).max(1.0);
        let (px, py, pw, ph) = (x + inset, y + inset, g.card_w - 2.0 * inset, g.pic_h);
        match thumbs.cell(world) {
            Some((cell, a)) => {
                if a < 1.0 {
                    cards::no_picture(hud, px, py, pw, ph, world, u);
                }
                hud.thumb(cell, px, py, pw, ph, a)
            }
            None => cards::no_picture(hud, px, py, pw, ph, world, u),
        }
        // The pictures not picked sit a little back.
        let shine = cards::glow(r, lit);
        if shine < 0.99 {
            hud.rect(px, py, pw, ph, with_a(p.plum, 0.25 * (1.0 - shine)));
        }
        let pad = 1.5 * u;
        let (ix, iw) = (x + pad, g.card_w - pad * 2.0);
        // The name as large as fits the card, up to the menus' line size.
        let base = Type::new(if lit { Face::CapsBold } else { Face::Caps }, 1.4 * u, 0.15);
        let fit = (iw / Hud::measure(base, &name).max(1.0)).min(1.0);
        let tt = Type::new(if lit { Face::CapsBold } else { Face::Caps }, 1.4 * u * fit, 0.15);
        let by = y + g.pic_h + 1.4 * u + base.cap();
        hud.set_lit(tt, ix, by, if lit { Ink::Grad(&p.lit) } else { Ink::Flat(p.ink_value) }, 0.8, &name);
        let bt = italic(u, 1.25);
        cards::para(hud, bt, ix, by + 2.2 * u, iw, 1.65 * u, 2, with_a(p.foot, 0.85), blurb);
        menu.hits[i] = r;
    }
    // Rows off the bottom or top: how many worlds there are past them.
    let mt = Type::new(Face::Caps, 1.15 * u, 0.15);
    let more = |hud: &mut Hud, y: f32, k: usize, up: bool| {
        let words = format!("{} {k} MORE", if up { "\u{2039}" } else { "\u{203a}" });
        let ww = Hud::measure(mt, &words);
        hud.set_lit(mt, w - 7.0 * u - ww, y, Ink::Flat(with_a(p.apricot, 0.85)), 0.5, &words);
    };
    if first > 0 {
        more(hud, g.top - 1.2 * u, first, true);
    }
    let bottom = g.top + g.rows as f32 * (g.card_h + g.gap) - g.gap;
    if last < n {
        more(hud, bottom + 2.0 * u, n - last, false);
    }
    // A scrollbar in the right margin when there are more rows than fit,
    // counted in rows so the wheel and a drag of the thumb (main.rs) share
    // `Menu`'s own scroll with the lists.
    menu.shown = g.rows;
    menu.track = [0.0; 4];
    menu.thumb = [0.0; 4];
    if rows_n > g.rows {
        let bw = (0.55 * u).max(3.0);
        let grid_right = g.x0 + g.cols as f32 * (g.card_w + g.gap) - g.gap;
        let bx = (grid_right + ((w - grid_right) * 0.5).min(3.0 * u) - bw * 0.5).floor();
        let (by, bh) = (g.top, bottom - g.top);
        hud.rect(bx, by, bw, bh, with_a(p.apricot, 0.16));
        let max = rows_n - g.rows;
        let th = (bh * g.rows as f32 / rows_n as f32).max(2.0 * u);
        let ty = by + (bh - th) * menu.top as f32 / max as f32;
        hud.rect(bx, ty, bw, th, with_a(p.apricot, 0.7));
        menu.track = [bx, by, bw, bh];
        menu.thumb = [bx, ty, bw, th];
    }
}

/// A world's page: its options, then GO, BACK and DEFAULTS. The world is
/// already chosen, so the launch screen's WORLD line is left off, and its
/// GAME line steps through this world's games alone; a world with one game
/// has no GAME line.
pub fn page_items(l: &Launch) -> Vec<Item> {
    let mut out: Vec<Item> = crate::menu::launch_items(l, None)
        .into_iter()
        .filter(|i| !matches!(i.choice, Choice::LaunchWorld | Choice::LaunchMode))
        .collect();
    if crate::launch::games(&l.world).len() > 1 {
        let g = l.def();
        out.insert(
            0,
            Item {
                help: g.help.as_str(),
                ..Item::value("GAME", Choice::PageGame, g.title.clone())
            },
        );
    }
    out
}

/// Step the page's game through this world's games, wrapping.
pub fn step_game(l: &mut Launch, dir: i32) {
    let games = crate::launch::games(&l.world);
    let n = games.len() as i32;
    if n == 0 {
        return;
    }
    let at = games.iter().position(|g| g.name == l.def().name).unwrap_or(0) as i32;
    let next = games[(at + if dir == 0 { 1 } else { dir }).rem_euclid(n) as usize].name.clone();
    l.set_game(&next);
}

/// The page: the options down the left over the world's own pictures, and
/// a card on the right with its picture, what it is and its facts.
pub fn draw_page(hud: &mut Hud, menu: &mut Menu, l: &Launch, way: Way, thumbs: &Thumbs, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let items = page_items(l);
    let help = items.get(menu.at).map(|i| i.help).filter(|h| !h.is_empty()).unwrap_or("Left and right to change, Enter to go");
    let title = world_title(&l.world);
    crate::menu::draw_menu(hud, menu, &title, &items, help, crate::menu::Place::Left, w, h);
    // The way here, over the heading.
    let t = Type::new(Face::Caps, 1.15 * u, 0.2);
    hud.set_lit(t, 7.2 * u, 4.6 * u + t.cap(), Ink::Flat(with_a(p.apricot, 0.85)), 0.5, &format!("PLAY  /  {}", way.title()));
    let cw = 27.0 * u;
    if w <= 66.0 * u + cw {
        return;
    }
    let (x, y) = (w - 7.0 * u - cw, 16.0 * u);
    let pic_h = (cw * 9.0 / 16.0).floor();
    let (blurb, facts) = about(&l.world);
    let bt = italic(u, 1.5);
    let ft = italic(u, 1.35);
    let pad = 2.2 * u;
    let iw = cw - pad * 2.0;
    let lines = Hud::wrap(bt, blurb, iw).len().min(9) as f32;
    let flines = Hud::wrap(ft, facts, iw).len().min(4) as f32;
    let ch = pic_h + pad * 2.0 + lines * 2.0 * u + 1.6 * u + flines * 1.8 * u + 1.0 * u;
    cards::card_box(hud, [x, y, cw, ch], false, u);
    let inset = (0.25 * u).max(1.0);
    let (px, py, pw) = (x + inset, y + inset, cw - 2.0 * inset);
    match thumbs.cell(&l.world) {
        Some((cell, a)) => {
            if a < 1.0 {
                cards::no_picture(hud, px, py, pw, pic_h, &l.world, u);
            }
            hud.thumb(cell, px, py, pw, pic_h, a);
        }
        None => cards::no_picture(hud, px, py, pw, pic_h, &l.world, u),
    }
    let by = y + pic_h + pad + bt.cap();
    let by = cards::para(hud, bt, x + pad, by, iw, 2.0 * u, 9, with_a(p.foot, 0.92), blurb);
    hud.rect(x + pad, (by - 0.6 * u).round(), iw, (0.08 * u).max(1.0), with_a(p.ink, 0.22));
    cards::para(hud, ft, x + pad, by + 1.4 * u, iw, 1.8 * u, 4, p.note, facts);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Explore has a card for every place to explore, each with a picture
    /// to show.
    #[test]
    fn every_explore_world_has_a_card_picture() {
        let ws = worlds(Way::Explore);
        assert!(ws.len() >= 10, "{ws:?}");
        let missing: Vec<&String> = ws.iter().filter(|w| crate::thumbs::card_picture(w).is_none()).collect();
        assert!(missing.is_empty(), "no card.png or pictures/ for {missing:?}");
    }

    /// Every arena has a plan for its card, up to date with the arena (the
    /// grid would redraw it, but a checked-in plan should not be stale), and
    /// a page that can step through more than one game offers them all.
    #[test]
    fn every_arena_has_a_plan() {
        // Only the arenas that ship: one kept locally (`local/worlds/`) has
        // its plan drawn by the grid when it is first shown.
        let shipped = crate::library::data_root().join("worlds");
        let ws: Vec<String> = worlds(Way::Arena).into_iter().filter(|w| crate::worldload::world_dir(w).starts_with(&shipped)).collect();
        assert!(!ws.is_empty());
        let missing: Vec<&String> = ws.iter().filter(|w| crate::thumbs::card_picture(w).is_none()).collect();
        assert!(missing.is_empty(), "no schematic.png for {missing:?}: run --world NAME --schematic");
        let stale: Vec<&String> = ws.iter().filter(|w| crate::thumbs::plan_stale(w)).collect();
        assert!(stale.is_empty(), "schematic.png older than the arena for {stale:?}: run --world NAME --schematic");
        if let Some(w) = ws.iter().find(|w| crate::launch::games(w).len() > 1) {
            let mut l = Launch::default();
            l.set_world(w);
            let first = l.def().name.clone();
            step_game(&mut l, 1);
            assert_ne!(l.def().name, first, "{w}");
            assert!(page_items(&l).iter().any(|i| i.choice == Choice::PageGame));
        }
    }

    /// The arrows turn whole pages, Down from a short last row lands on the
    /// last card, and the wheel stops at the ends.
    #[test]
    fn the_grid_pages() {
        use winit::keyboard::KeyCode as K;
        let g = Grid {
            cols: 4,
            card_w: 1.0,
            card_h: 1.0,
            pic_h: 1.0,
            gap: 0.0,
            top: 0.0,
            rows: 2,
            x0: 0.0,
        };
        let n = 18; // rows 0-4, the last holding two
        let mut m = Menu::default();
        m.at = 5;
        step(&mut m, n, &g, K::ArrowDown);
        assert_eq!((m.at, m.top), (9, 2), "down off row 1 turns to the page starting at row 2");
        step(&mut m, n, &g, K::ArrowUp);
        assert_eq!((m.at, m.top), (5, 0));
        m.at = 15;
        step(&mut m, n, &g, K::ArrowDown);
        assert_eq!(m.at, 17, "down from a short last row");
        assert_eq!(m.top, 3, "never past the last page");
        step(&mut m, n, &g, K::PageUp);
        assert_eq!(m.at, 9);
        scroll(&mut m, n, &g, -10);
        assert_eq!(m.top, 0);
        scroll(&mut m, n, &g, 10);
        assert_eq!(m.top, 3);
    }

    /// The grid fits the window: at 1080p four columns of two rows.
    #[test]
    fn the_grid_fits() {
        let g = grid(1920.0, 1080.0);
        assert!(g.cols >= 3 && g.rows >= 2, "{} x {}", g.cols, g.rows);
        assert!(g.x0 + g.cols as f32 * (g.card_w + g.gap) - g.gap <= 1920.0);
    }
}
