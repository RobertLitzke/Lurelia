//! PLAY: a card for each way to play (explore, kart, arena, zombies), and
//! under them the full launch screen for every world and game. main.rs
//! owns `Screen::Modes` and what each card opens.

use crate::cards::{self, Frame};
use crate::launch::{Kind, Mode};
use crate::menu::{italic, pal, unit, Choice, Item, Menu};
use lur_ui::hud::{with_a, Hud, Ink};

/// A way to play: a card on the PLAY screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Explore,
    Kart,
    Arena,
    Zombies,
}

impl Way {
    pub const ALL: [Way; 4] = [Way::Explore, Way::Kart, Way::Arena, Way::Zombies];

    pub fn title(self) -> &'static str {
        match self {
            Way::Explore => "EXPLORE",
            Way::Kart => "KART",
            Way::Arena => "ARENA",
            Way::Zombies => "ZOMBIES",
        }
    }

    /// The game a card opens the launch screen on, where it opens that.
    pub fn game(self) -> &'static str {
        match self {
            Way::Explore => "explore",
            Way::Kart => crate::racemenu::GAME,
            Way::Arena => "deathmatch",
            Way::Zombies => "zombies",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Way::Explore => "Walk, ride, climb, fly and paddle through places with a past, at your own pace. Each world is a written history played out over the land.",
            Way::Kart => "Cups of races for points and trophies, a single race on any course, or a time trial against your own ghost.",
            Way::Arena => "Deathmatch, team deathmatch, capture the flag and instagib against bots on maps built for fighting, one map at a time or a cup of them against the same bots.",
            Way::Zombies => "A party of four crossing an explore world to a refuge, with the dead between you and it.",
        }
    }

    /// The colour along the top of its card.
    fn colour(self) -> [f32; 4] {
        let p = pal();
        match self {
            Way::Explore => p.apricot,
            Way::Kart => p.coral,
            Way::Arena => p.rose,
            Way::Zombies => p.mauve,
        }
    }
}

/// The worlds of a kind on the list.
fn worlds_of(kind: Kind) -> Vec<String> {
    crate::launch::available().into_iter().filter(|w| crate::launch::info(w).kind() == kind).collect()
}

/// What a card says it holds: a count on its left, a few names under it.
fn holds(way: Way) -> (String, Vec<String>) {
    let names = |ws: &[String]| ws.iter().take(5).map(|w| crate::menu::world_words(w)).collect::<Vec<_>>();
    match way {
        Way::Explore => {
            let ws: Vec<String> = worlds_of(Kind::World).into_iter().filter(|w| crate::launch::games(w).iter().any(|g| g.kind == Mode::Explore)).collect();
            (format!("{} WORLDS", ws.len()), names(&ws))
        }
        Way::Kart => {
            let cups = crate::racemenu::cups();
            (
                format!("{} COURSES, {} CUPS", crate::racemenu::courses().len(), cups.len()),
                cups.iter().map(|c| crate::menu::soften(&c.title)).collect(),
            )
        }
        Way::Arena => {
            let ws = worlds_of(Kind::Arena);
            let cups = crate::worldmenu::cups(Way::Arena).len();
            let count = if cups > 0 { format!("{} ARENAS, {cups} CUPS", ws.len()) } else { format!("{} ARENAS", ws.len()) };
            (count, names(&ws))
        }
        Way::Zombies => {
            let ws = crate::launch::worlds_for("zombies");
            (format!("{} WORLDS", ws.len()), names(&ws))
        }
    }
}

/// The cards, then the button for the full launch screen.
pub fn items() -> Vec<Item> {
    let mut out: Vec<Item> = Way::ALL.iter().enumerate().map(|(i, w)| Item::new(w.title(), Choice::PlayMode(i as u8))).collect();
    out.push(Item {
        help: "Any world with any game it offers, and every option, on one list.",
        ..Item::button("ALL WORLDS AND GAMES", Choice::Open)
    });
    out
}

pub fn draw(hud: &mut Hud, menu: &mut Menu, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    cards::frame(
        hud,
        menu,
        &Frame {
            trail: &[],
            heading: "PLAY",
            steps: &[],
            step: 0,
            foot: "Left and right to choose, Enter to go on, Esc for the title",
        },
        w,
        h,
    );
    let n = Way::ALL.len();
    let at = menu.at;
    let bh = crate::menu::button_height(u);
    let by = (h - 6.5 * u - bh).floor();
    let top = 15.0 * u;
    let cw = 21.0 * u;
    let ch = (by - 3.0 * u - top).min(52.0 * u);
    let (first, rects) = cards::row(n, at.min(n - 1), 0, n, cw, ch, top, w, u);
    for (k, r) in rects.iter().enumerate() {
        let i = first + k;
        let lit = i == at;
        let way = Way::ALL[i];
        cards::card_box(hud, *r, lit, u);
        let [x, y, cw, ch] = *r;
        let pad = 2.4 * u;
        let (ix, iw) = (x + pad, cw - pad * 2.0);
        // Its colour along the top, the name under it.
        hud.rect(x, y, cw, 0.9 * u, with_a(way.colour(), if lit { 1.0 } else { 0.65 }));
        let mut by = cards::title(hud, [x, y + 1.2 * u, cw, ch], way.title(), lit, u) + 1.0 * u;
        let bt = italic(u, 1.5);
        by = cards::para(hud, bt, ix, by + bt.size * 0.4, iw, 2.0 * u, 6, with_a(p.foot, 0.9), way.about()) + 0.6 * u;
        // What is in it under a hairline: how many, and the first few by
        // name, as many as the card has room for.
        let (count, names) = holds(way);
        hud.rect(ix, by.round(), iw, (0.08 * u).max(1.0), with_a(p.ink, 0.22));
        by += 1.4 * u + 1.2 * u;
        cards::fact(hud, ix, by, iw, &count, "", u);
        let nt = italic(u, 1.4);
        for name in &names {
            by += 2.2 * u;
            if by > y + ch - pad {
                break;
            }
            hud.set_lit(nt, ix, by, Ink::Flat(p.note), 0.5, name);
        }
    }
    cards::hits(menu, n, first, &rects);
    cards::buttons(hud, menu, &["ALL WORLDS AND GAMES"], n, by, w, u);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every way to play has somewhere to play it.
    #[test]
    fn every_way_has_worlds() {
        for way in Way::ALL {
            let (count, names) = holds(way);
            assert!(!names.is_empty(), "{count}");
        }
    }
}
