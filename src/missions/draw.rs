//! Drawing the missions screen: the page's list on the left (the menus'
//! own `draw_menu`), and on the right what the picked line is about. A
//! run's map stands between them on the run's pages and a past run's.

use super::{decode, Page, Sub, Ui, CARD, CHALLENGE, FIT, KART, NODE, PART, PAST, ROADSIDE, UPGRADE};
use crate::adventure::{self, catalog::Catalogue, log::RunLog, map, Run, Stage};
use crate::menu::{italic, pal, unit, Item, Menu, Place};
use crate::race::Card;
use lur_ui::font::Face;
use lur_ui::hud::{with_a, Hud, Ink, Type};

/// Writes down a column: headings, lines and wrapped paragraphs.
struct Pen<'a> {
    hud: &'a mut Hud,
    x: f32,
    y: f32,
    w: f32,
    u: f32,
    /// Nothing is written below this.
    stop: f32,
}

impl Pen<'_> {
    /// Room for another line.
    fn room(&self) -> bool {
        self.y + 2.0 * self.u < self.stop
    }

    fn head(&mut self, s: &str) {
        if !self.room() {
            return;
        }
        let p = pal();
        let t = Type::new(Face::CapsBold, 1.9 * self.u, 0.12);
        self.y += t.cap();
        self.hud.set_lit(t, self.x, self.y, Ink::Grad(&p.lit), 0.7, s);
        self.y += 1.8 * self.u;
    }

    fn small(&mut self, s: &str, a: f32) {
        if !self.room() {
            return;
        }
        let p = pal();
        let t = Type::new(Face::Caps, 1.2 * self.u, 0.18);
        self.y += t.cap();
        self.hud.set_lit(t, self.x, self.y, Ink::Flat(with_a(p.apricot, a)), 0.5, s);
        self.y += 1.3 * self.u;
    }

    fn line(&mut self, s: &str, ink: [f32; 4]) {
        let t = Type::new(Face::Caps, 1.4 * self.u, 0.1);
        for l in Hud::wrap(t, s, self.w) {
            if !self.room() {
                return;
            }
            self.y += t.cap();
            self.hud.set_lit(t, self.x, self.y, Ink::Flat(ink), 0.5, &l);
            self.y += 1.25 * self.u;
        }
    }

    fn para(&mut self, s: &str) {
        let p = pal();
        let t = italic(self.u, 1.6);
        let most = (((self.stop - self.y) / (2.2 * self.u)).floor() as usize).min(8);
        if most == 0 {
            return;
        }
        self.y = crate::cards::para(self.hud, t, self.x, self.y + t.cap(), self.w, 2.2 * self.u, most, p.ink, s) - t.cap();
        self.y += 0.6 * self.u;
    }

    fn gap(&mut self) {
        self.y += 1.2 * self.u;
    }

    /// A bar `v` of `of` long, in `ink`.
    fn bar(&mut self, v: f32, of: f32, ink: [f32; 4]) {
        let p = pal();
        let h = 0.7 * self.u;
        self.hud.rect(self.x, self.y, self.w, h, with_a(p.plum, 0.8));
        self.hud.rect(self.x, self.y, self.w * (v / of).clamp(0.0, 1.0), h, ink);
        self.y += h + 0.8 * self.u;
    }
}

fn heading(ui: &Ui, cat: &Catalogue) -> String {
    match ui.page {
        Page::Home => "MISSIONS".into(),
        Page::Kart => "KART".into(),
        Page::Start => "KART ADVENTURE".into(),
        Page::Past => "PAST RUNS".into(),
        Page::PastRun(_) => "A PAST RUN".into(),
        Page::Challenges(super::Ladder::Kart) => "KART CHALLENGES".into(),
        Page::Challenges(super::Ladder::Arena) => "ARENA CHALLENGES".into(),
        Page::Run => {
            let Some(r) = &ui.run else { return "KART ADVENTURE".into() };
            match (ui.sub, r.stage) {
                (Some(Sub::Deck), _) => "DECK AND CRATE".into(),
                (Some(Sub::Upgrade), _) => "UPGRADE A CARD".into(),
                (Some(Sub::Scrap), _) => "SCRAP".into(),
                (Some(Sub::Remove), _) => "TAKE A CARD AWAY".into(),
                (_, Stage::Map) => format!("THE ROAD, LEG {} OF {}", map::leg_of(r.next_row().min(map::ROWS - 1)).0 + 1, map::LEGS),
                (_, Stage::Pit | Stage::Racing) => "THE PIT".into(),
                (_, Stage::Reward) => "THE SPOILS".into(),
                (_, Stage::Garage) => "GARAGE".into(),
                (_, Stage::Dealer) => "PARTS DEALER".into(),
                (_, Stage::Roadside) => r.current().map_or_else(|| "ROADSIDE".into(), |n| r.node_title(n, cat)),
                (_, Stage::Over) => match r.end.as_deref() {
                    Some("won") => "THE RUN IS WON".into(),
                    Some("lost") => "BEATEN AT THE LAST".into(),
                    Some("wrecked") => "OUT OF CHASSIS".into(),
                    _ => "RUN OVER".into(),
                },
            }
        }
    }
}

fn foot(ui: &Ui) -> String {
    if !ui.said.is_empty() {
        return ui.said.join(", ");
    }
    match (ui.page, ui.run.as_ref().map(|r| r.stage)) {
        (Page::Run, Some(Stage::Map)) => "Pick the next node on the road; Esc keeps the run for later".into(),
        (Page::Run, Some(Stage::Pit)) => "Enter fits or takes off a part; one fits each slot".into(),
        (Page::Start, _) if ui.run.is_none() => "Left and right to change; START RUN to go".into(),
        _ => "Enter to choose, Esc to go back".into(),
    }
}

pub fn draw(ui: &Ui, hud: &mut Hud, menu: &mut Menu, items: &[Item], w: f32, h: f32) {
    let cat = Catalogue::get();
    let u = unit(w, h);
    let p = pal();
    crate::menu::draw_menu(hud, menu, &heading(ui, cat), items, &foot(ui), Place::Left, w, h);
    // The map's nodes are hit where they were last drawn: none unless one is.
    ui.map_hits.borrow_mut().clear();
    let picked = items.get(menu.at).and_then(|i| decode(i.choice));
    // Where the list's own lines end and its buttons begin.
    let rows: Vec<[f32; 4]> = items.iter().zip(&menu.hits).filter(|(i, r)| !i.button && r[2] > 0.0).map(|(_, r)| *r).collect();
    let list_end = rows.iter().map(|r| r[1] + r[3]).fold(16.0 * u, f32::max);
    let buttons_top = items.iter().zip(&menu.hits).filter(|(i, r)| i.button && r[2] > 0.0).map(|(_, r)| r[1]).fold(h - 8.0 * u, f32::min);
    // A page with the map has its words under the list, and the map on the
    // right; the others have their words on the right.
    let mapped = match ui.page {
        Page::Run => ui.sub.is_none() && ui.run.as_ref().is_some_and(|r| r.stage == Stage::Map),
        Page::PastRun(_) => true,
        _ => false,
    };
    let (px, py, pw, bottom) = if mapped {
        (7.0 * u, list_end + 3.0 * u, w * 0.5 - 9.0 * u, buttons_top - 2.0 * u)
    } else {
        let px = w * 0.62;
        (px, 9.0 * u, w - px - 6.0 * u, h - 8.0 * u)
    };
    let start = hud.items.len();
    let mut pen = Pen { hud, x: px, y: py, w: pw, u, stop: bottom };
    match ui.page {
        Page::Home => {
            pen.head("MISSIONS");
            pen.para("Things to do with a world beyond playing it: a run of kart races with a deck and a crate of parts, ladders of challenges for the karts and the arena, and a board of briefs for the camera.");
            pen.gap();
            pen.para("The photography board is in the camera's logbook (J) in any world: pin up to five briefs, and a photo fills any brief it meets, pinned or not.");
        }
        Page::Kart => {
            pen.head("KART ADVENTURE");
            pen.para("Three legs of races and stops on a branching road, about 45 minutes, each leg closed by a showdown. Chassis is the run's health: finish under the cut, wreck or restart and it goes down. The item boxes deal from your deck; parts from the crate are fitted in the pit.");
            if let Some(r) = &ui.run {
                pen.gap();
                run_status(&mut pen, r);
            }
        }
        Page::Start => match &ui.run {
            Some(r) => {
                pen.head("THE RUN STANDING");
                run_status(&mut pen, r);
            }
            None => {
                let d = crate::launch::drivers().get(ui.driver).map_or("bot_racer", |d| d.0);
                pen.head("STARTING WITH");
                pen.small("DECK", 0.8);
                pen.line(&adventure::catalog::starting_deck(d).iter().map(|c| Card::title_of(c)).collect::<Vec<_>>().join(", "), p.ink);
                let parts = adventure::catalog::starting_parts(d);
                if !parts.is_empty() {
                    pen.gap();
                    pen.small("PARTS", 0.8);
                    pen.line(&parts.iter().map(|x| super::part_title(x)).collect::<Vec<_>>().join(", "), p.ink);
                }
                pen.gap();
                pen.small(&format!("{} CHASSIS, NO PURSE", adventure::START_CHASSIS), 0.8);
                pen.gap();
                pen.para("Leg one's races need fourth or better, leg two's third, leg three's second. Each place under the cut costs chassis, and so does each wreck and each restart.");
            }
        },
        Page::Run => {
            if let Some(r) = &ui.run {
                run_panel(ui, r, picked, &mut pen, cat);
                if mapped {
                    let pick = picked.filter(|(k, _)| *k == NODE).map(|(_, j)| j);
                    let end = pen.y;
                    back(pen.hud, start, [px - 2.5 * u, py - 2.0 * u, pw + 5.0 * u, (end - py + 3.0 * u).min(bottom - py + 2.0 * u)], u);
                    let mut hits = Vec::new();
                    draw_map(pen.hud, &r.map, &trail(r), r.row.map(|x| (x, r.node)), Some((r.next_row(), r.next_nodes(), pick)), ui.hover, &mut hits, w, h, u);
                    if let Some(n) = ui.hover {
                        let state = if r.row.map(|x| (x, r.node)) == Some(n) {
                            "YOU ARE HERE".to_string()
                        } else if let Some(l) = r.path.iter().find(|l| (l.row, l.node) == n) {
                            result_of(l)
                        } else if ui.open_node(n) {
                            "CLICK TO TAKE THIS ROAD".into()
                        } else if n.0 < r.next_row() {
                            "NOT TAKEN".into()
                        } else {
                            "FURTHER ON".into()
                        };
                        tip(pen.hud, &r.map, n, &state, &hits, w, h, u);
                    }
                    *ui.map_hits.borrow_mut() = hits;
                    return;
                }
            }
        }
        Page::Past => {
            let t = adventure::log::totals(&ui.logs);
            pen.head(&format!("{} RUNS, {} WON", t.runs, t.won));
            for (d, n, won) in &t.by_driver {
                let name = crate::launch::drivers().iter().find(|x| x.0 == d).map_or(d.as_str(), |x| x.1);
                pen.line(&format!("{}: {won} OF {n}", name.to_uppercase()), p.ink);
            }
            if !t.top_parts.is_empty() {
                pen.gap();
                pen.small("PARTS IN WON RUNS", 0.8);
                pen.line(&t.top_parts.iter().map(|(n, c)| format!("{} {c}", super::part_title(n))).collect::<Vec<_>>().join(", "), p.ink);
            }
            if !t.top_cards.is_empty() {
                pen.gap();
                pen.small("CARDS IN WON RUNS", 0.8);
                pen.line(&t.top_cards.iter().map(|(n, c)| format!("{} {c}", Card::title_of(n))).collect::<Vec<_>>().join(", "), p.ink);
            }
            if let Some(l) = picked.filter(|(k, _)| *k == PAST).and_then(|(_, i)| ui.logs.get(i)) {
                pen.gap();
                log_lines(&mut pen, l);
            }
        }
        Page::PastRun(i) => {
            if let Some(l) = ui.logs.get(i) {
                log_lines(&mut pen, l);
                pen.gap();
                for n in l.path.iter().rev().take(16) {
                    let res = match (n.place, n.best_lap) {
                        (Some(pl), _) => format!("{}", crate::mission::ordinal(pl)),
                        (None, Some(lap)) => crate::mission::clock(lap),
                        _ => String::new(),
                    };
                    pen.line(&format!("{}  {}  {}", n.row + 1, n.title, res), with_a(p.ink, 0.85));
                }
                let path: Vec<(usize, usize)> = l.path.iter().map(|n| (n.row, n.node)).collect();
                let end = pen.y;
                back(pen.hud, start, [px - 2.5 * u, py - 2.0 * u, pw + 5.0 * u, (end - py + 3.0 * u).min(bottom - py + 2.0 * u)], u);
                let mut hits = Vec::new();
                draw_map(pen.hud, &l.map, &path, path.last().copied(), None, ui.hover, &mut hits, w, h, u);
                if let Some(n) = ui.hover {
                    let state = l.path.iter().find(|x| (x.row, x.node) == n).map_or_else(|| "NOT TAKEN".to_string(), result_of);
                    tip(pen.hud, &l.map, n, &state, &hits, w, h, u);
                }
                *ui.map_hits.borrow_mut() = hits;
                return;
            }
        }
        Page::Challenges(l) => {
            let all = super::ladder::get(l);
            if let Some(c) = picked.filter(|(k, _)| *k == CHALLENGE).and_then(|(_, i)| all.get(i)) {
                pen.head(&c.title);
                pen.para(&c.blurb);
                pen.gap();
                for s in c.lines() {
                    pen.line(&s, p.ink);
                }
                if !c.needs.is_empty() {
                    pen.gap();
                    let names: Vec<String> = c.needs.iter().filter_map(|n| all.iter().find(|x| &x.id == n)).map(|x| x.title.clone()).collect();
                    pen.small(&format!("NEEDS {}", names.join(", ")), 0.7);
                }
            } else {
                let met = all.iter().filter(|c| c.met(&ui.progress, &ui.trophies)).count();
                pen.head(&format!("{met} OF {} MET", all.len()));
                pen.para("Each opens when the ones it needs are met. A cup challenge is met by the cup's trophy at that class or better.");
            }
        }
    }
    let end = pen.y;
    if end > py + 0.5 * u {
        back(pen.hud, start, [px - 2.5 * u, py - 2.0 * u, pw + 5.0 * u, end - py + 3.0 * u], u);
    }
}

/// A dark card behind what was written from `start` on, so it reads over
/// the title's pictures.
fn back(hud: &mut Hud, start: usize, r: [f32; 4], u: f32) {
    let n0 = hud.items.len();
    crate::cards::card_box(hud, r, false, u);
    let card: Vec<_> = hud.items.drain(n0..).collect();
    hud.items.splice(start..start, card);
}

/// The run's numbers: chassis, purse, deck, kart and parts.
fn run_status(pen: &mut Pen, r: &Run) {
    let p = pal();
    pen.small(&format!("CHASSIS {} / {}", r.chassis, adventure::MAX_CHASSIS), 0.85);
    let ink = if r.chassis > 40 { p.apricot } else { p.coral };
    pen.bar(r.chassis as f32, adventure::MAX_CHASSIS as f32, ink);
    pen.line(&format!("PURSE {}   DECK {}   ROW {} OF {}", r.purse, r.deck.len(), r.next_row().min(map::ROWS), map::ROWS), p.ink);
    let d = crate::launch::drivers().iter().find(|x| x.0 == r.driver).map_or(r.driver.as_str(), |x| x.1);
    pen.line(&format!("{} IN THE {}, {}", d.to_uppercase(), adventure::kart_title(&r.kart), r.class.to_uppercase()), with_a(p.ink, 0.8));
    if !r.fitted.is_empty() {
        pen.line(&r.fitted.iter().map(|x| super::part_title(x)).collect::<Vec<_>>().join(", "), with_a(p.ink, 0.8));
    }
}

/// The run's page, on the right: its numbers, then what the picked line is.
fn run_panel(ui: &Ui, r: &Run, picked: Option<(u8, usize)>, pen: &mut Pen, cat: &Catalogue) {
    let p = pal();
    // The end has its own numbers.
    if r.stage != Stage::Over {
        run_status(pen, r);
        pen.gap();
    }
    if ui.sub == Some(Sub::Deck) {
        pen.small("DECK", 0.8);
        pen.line(&r.deck.iter().map(|c| Card::title_of(c)).collect::<Vec<_>>().join(", "), p.ink);
        pen.gap();
        pen.small("CRATE", 0.8);
        for x in &r.parts {
            let fitted = if r.fitted.contains(x) { ", FITTED" } else { "" };
            let about = cat.part(x).map_or("", |q| q.about.as_str());
            pen.line(&format!("{}{fitted}: {about}", super::part_title(x)), with_a(p.ink, 0.85));
        }
        return;
    }
    let node = |row: usize, j: usize, pen: &mut Pen| {
        let Some(n) = r.map.node(row, j) else { return };
        pen.head(&r.node_title(n, cat));
        pen.small(n.kind.title(), 0.8);
        let c = n.conditions();
        if !c.is_empty() {
            pen.line(&c.join(", "), p.ink);
        }
        if let Some(rv) = n.rival.as_deref().and_then(|x| cat.rival(x)) {
            pen.para(&rv.about);
        }
        if let Some(world) = &n.course {
            if n.kind == map::Kind::Trial {
                if let Some(pars) = adventure::pars(world) {
                    pen.line(&format!("BRONZE {}  SILVER {}  GOLD {}", crate::mission::clock(pars[0]), crate::mission::clock(pars[1]), crate::mission::clock(pars[2])), p.ink);
                }
            } else if n.kind != map::Kind::Showdown {
                pen.line(&format!("FINISH {} OR BETTER", crate::mission::ordinal(n.cut)), p.ink);
            }
        }
        if let Some(b) = &n.bounty {
            pen.line(&format!("BOUNTY: {}", b.line()), with_a(p.apricot, 0.95));
        }
        match n.kind {
            map::Kind::Garage => pen.para("Repair, upgrade a card, or scrap one: one of the three."),
            map::Kind::Dealer => pen.para("Cards and parts for purse, a card taken away, a little repair."),
            map::Kind::Roadside => pen.para("Something by the road. It may help."),
            _ => {}
        }
    };
    match (r.stage, picked) {
        (Stage::Map, Some((NODE, j))) => node(r.next_row(), j, pen),
        (Stage::Map, _) | (Stage::Pit | Stage::Racing, None) => {
            if let Some(row) = r.row {
                node(row, r.node, pen);
            }
        }
        (Stage::Pit | Stage::Racing, Some((k, i))) => {
            if let (FIT, Some(x)) = (k, r.parts.get(i)) {
                if let Some(q) = cat.part(x) {
                    pen.head(&q.title);
                    pen.small(&format!("{}{}", q.slot.to_uppercase(), if q.rarity == adventure::catalog::Rarity::Fault { ", FAULTY" } else { "" }), 0.8);
                    pen.para(&q.about);
                }
            } else if let Some(c) = r.race_call(cat) {
                pen.head(&r.current().map_or_else(String::new, |n| r.node_title(n, cat)));
                for o in &c.run.objectives {
                    pen.line(&o.line(), p.ink);
                }
                pen.gap();
                pen.small(&format!("{} LAPS, {} RIVALS", c.laps.unwrap_or(3), c.rivals.unwrap_or(0)), 0.8);
            }
        }
        (Stage::Reward, pick) => {
            for l in &r.offer.lines {
                pen.line(l, p.ink);
            }
            pen.gap();
            match pick {
                Some((CARD, i)) => {
                    if let Some(c) = r.offer.cards.get(i) {
                        card_about(pen, c);
                    }
                }
                Some((PART, i)) => {
                    if let Some(q) = r.offer.parts.get(i).and_then(|x| cat.part(x)) {
                        pen.head(&q.title);
                        pen.small(&q.slot.to_uppercase(), 0.8);
                        pen.para(&q.about);
                    }
                }
                Some((KART, i)) => {
                    if let Some(k) = r.offer.karts.get(i) {
                        pen.head(&adventure::kart_title(k));
                        pen.para("Every part moves across to it.");
                    }
                }
                Some((UPGRADE, i)) => {
                    if let Some(c) = r.deck.get(i) {
                        card_about(pen, &format!("{c}+"));
                    }
                }
                _ => {}
            }
        }
        (Stage::Garage | Stage::Dealer, pick) => {
            if r.stage == Stage::Garage && ui.sub.is_none() {
                pen.para("One of the three: repair, upgrade a card, or scrap a card or a faulty part. LEAVE takes none.");
            }
            if let Some((UPGRADE, i)) = pick {
                if let Some(c) = r.deck.get(i) {
                    card_about(pen, &format!("{c}+"));
                }
            }
            if let (Stage::Dealer, Some((k, i))) = (r.stage, pick) {
                if k == super::BUY_CARD {
                    if let Some((c, _)) = r.stock.cards.get(i) {
                        card_about(pen, c);
                    }
                } else if k == super::BUY_PART {
                    if let Some(q) = r.stock.parts.get(i).and_then(|(x, _)| cat.part(x)) {
                        pen.head(&q.title);
                        pen.small(&q.slot.to_uppercase(), 0.8);
                        pen.para(&q.about);
                    }
                }
            }
        }
        (Stage::Roadside, pick) => {
            if let Some(scene) = r.current().and_then(|n| n.event.as_deref()).and_then(|e| cat.scene(e)) {
                pen.para(&scene.text);
                pen.gap();
                if let Some((ROADSIDE, i)) = pick {
                    if let Some(c) = scene.choices.get(i) {
                        pen.small(&c.label, 0.9);
                        pen.para(&c.about);
                    }
                }
            }
        }
        (Stage::Over, _) => {
            let l = r.to_log();
            log_lines(pen, &l);
            pen.gap();
            for n in r.path.iter().rev().take(4) {
                if !n.note.is_empty() {
                    pen.line(&format!("{}: {}", n.title, n.note), with_a(p.ink, 0.8));
                }
            }
        }
    }
}

/// What a card does, for the panel.
fn card_about(pen: &mut Pen, name: &str) {
    pen.head(&Card::title_of(name));
    let about = match Card::named(name) {
        Some(c) if c.fault == Some(crate::race::run::Fault::Dud) => "A box that gives nothing.".to_string(),
        Some(c) if c.fault == Some(crate::race::run::Fault::Backfire) => "A box that spins you out.".to_string(),
        Some(c) if c.plus => "Upgraded: twice the uses, and a wrench mends twice as much.".to_string(),
        Some(_) => "The item as the race gives it.".to_string(),
        None => String::new(),
    };
    pen.para(&about);
}

fn log_lines(pen: &mut Pen, l: &RunLog) {
    let p = pal();
    let d = crate::launch::drivers().iter().find(|x| x.0 == l.driver).map_or(l.driver.as_str(), |x| x.1);
    pen.head(&format!("{}, {}", l.end.to_uppercase(), d.to_uppercase()));
    pen.small(&format!("{}  {}  {:.0} MIN", super::date(l.started), l.class.to_uppercase(), l.minutes), 0.8);
    pen.line(&format!("{} OF {} ROWS, {} CHASSIS, {} PURSE", l.rows, map::ROWS, l.chassis, l.purse), p.ink);
    pen.line(&format!("THE {}: {}", adventure::kart_title(&l.last.kart), l.last.fitted.iter().map(|x| super::part_title(x)).collect::<Vec<_>>().join(", ")), with_a(p.ink, 0.85));
    pen.line(&l.last.deck.iter().map(|c| Card::title_of(c)).collect::<Vec<_>>().join(", "), with_a(p.ink, 0.7));
}

/// The nodes a run has stood on, in order.
fn trail(r: &Run) -> Vec<(usize, usize)> {
    r.path.iter().map(|n| (n.row, n.node)).collect()
}

/// The map, standing between the list and the panel: the first row at the
/// bottom, roads up to the showdowns. `walked` is lit, `here` starred, and
/// `next` (the row, its open nodes and the picked one) outlined.
/// `hover` is drawn ringed, and each node's rectangle goes into `hits`.
#[allow(clippy::too_many_arguments)]
fn draw_map(
    hud: &mut Hud,
    m: &map::Map,
    walked: &[(usize, usize)],
    here: Option<(usize, usize)>,
    next: Option<(usize, Vec<usize>, Option<usize>)>,
    hover: Option<(usize, usize)>,
    hits: &mut Vec<([f32; 4], (usize, usize))>,
    w: f32,
    h: f32,
    u: f32,
) {
    let p = pal();
    let (x0, x1) = (w * 0.71, w * 0.95);
    let (top, bottom) = (6.0 * u, h - 6.0 * u);
    let rows = m.rows.len().max(1);
    let pitch = (bottom - top) / rows as f32;
    let at = |r: usize, lane: u8| -> (f32, f32) { (x0 + (lane as f32 + 0.5) * (x1 - x0) / map::LANES as f32, bottom - (r as f32 + 0.5) * pitch) };
    hud.rect(x0 - 1.5 * u, top - 1.0 * u, x1 - x0 + 3.0 * u, bottom - top + 2.0 * u, with_a(p.plum, 0.55));
    // The legs' bands, faint: a leg ends on each showdown (an old run's map
    // may have longer legs than a new one's).
    for (r, row) in m.rows.iter().enumerate() {
        if r + 1 < m.rows.len() && row.first().is_some_and(|n| n.kind == map::Kind::Showdown) {
            let y = bottom - (r + 1) as f32 * pitch;
            hud.rect(x0 - 1.0 * u, y.round(), x1 - x0 + 2.0 * u, (0.08 * u).max(1.0), with_a(p.apricot, 0.25));
        }
    }
    let walked_road = |a: (usize, usize), b: (usize, usize)| walked.windows(2).any(|w2| w2[0] == a && w2[1] == b);
    // Roads, as dots.
    for (r, row) in m.rows.iter().enumerate() {
        if r + 1 >= m.rows.len() {
            break;
        }
        for (i, n) in row.iter().enumerate() {
            for &j in &n.to {
                let Some(b) = m.node(r + 1, j) else { continue };
                let (ax, ay) = at(r, n.lane);
                let (bx, by) = at(r + 1, b.lane);
                let lit = walked_road((r, i), (r + 1, j)) || (here == Some((r, i)) && next.as_ref().is_some_and(|x| x.0 == r + 1));
                let ink = if lit { with_a(p.apricot, 0.9) } else { with_a(p.ink, 0.25) };
                let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
                let steps = (len / (0.8 * u)).max(2.0) as usize;
                let d = (0.22 * u).max(1.5);
                for k in 1..steps {
                    let t = k as f32 / steps as f32;
                    hud.rect((ax + (bx - ax) * t - d * 0.5).round(), (ay + (by - ay) * t - d * 0.5).round(), d, d, ink);
                }
            }
        }
    }
    // Nodes.
    let mt = Type::new(Face::CapsBold, 1.3 * u, 0.0);
    for (r, row) in m.rows.iter().enumerate() {
        for (j, n) in row.iter().enumerate() {
            let (cx, cy) = at(r, n.lane);
            let big = n.kind == map::Kind::Showdown;
            let s = if big { 2.6 * u } else { 1.9 * u };
            let walked_here = walked.contains(&(r, j));
            let open = next.as_ref().is_some_and(|x| x.0 == r && x.1.contains(&j));
            let picked = next.as_ref().is_some_and(|x| x.0 == r && x.2 == Some(j));
            let fill = if walked_here {
                with_a(p.rose, 0.75)
            } else if n.kind.races() {
                with_a(p.mauve, 0.45)
            } else {
                with_a(p.plum, 0.9)
            };
            hits.push(([cx - s * 0.5 - 0.4 * u, cy - s * 0.5 - 0.4 * u, s + 0.8 * u, s + 0.8 * u], (r, j)));
            if hover == Some((r, j)) {
                let g = 0.45 * u;
                hud.rect(cx - s * 0.5 - g, cy - s * 0.5 - g, s + 2.0 * g, s + 2.0 * g, with_a(p.ink, 0.45));
            }
            if picked {
                let g = 0.6 * u;
                hud.rect(cx - s * 0.5 - g, cy - s * 0.5 - g, s + 2.0 * g, s + 2.0 * g, with_a(p.apricot, 0.35));
            }
            hud.rect((cx - s * 0.5).round(), (cy - s * 0.5).round(), s.round(), s.round(), fill);
            let edge = if open || picked { with_a(p.apricot, 1.0) } else { with_a(p.ink, 0.3) };
            let e = (0.12 * u).max(1.0);
            let (lx, ly, ss) = ((cx - s * 0.5).round(), (cy - s * 0.5).round(), s.round());
            hud.rect(lx, ly, ss, e, edge);
            hud.rect(lx, ly + ss - e, ss, e, edge);
            hud.rect(lx, ly, e, ss, edge);
            hud.rect(lx + ss - e, ly, e, ss, edge);
            let mark = n.kind.mark();
            let mw = Hud::measure(mt, mark);
            let ink = if walked_here || open { p.ink_value } else { with_a(p.ink, 0.6) };
            hud.set(mt, (cx - mw * 0.5).round(), (cy + mt.cap() * 0.5).round(), Ink::Flat(ink), mark);
            if here == Some((r, j)) {
                hud.star(cx + s * 0.5 + 0.9 * u, cy - s * 0.5, 1.0 * u, p.apricot);
            }
        }
    }
}

/// What came of a walked node, for the map's tip.
fn result_of(l: &adventure::log::NodeLog) -> String {
    match (l.place, l.field, l.best_lap) {
        (Some(pl), Some(f), _) => format!("YOU CAME {} OF {f}", crate::mission::ordinal(pl)),
        (Some(pl), None, _) => format!("YOU CAME {}", crate::mission::ordinal(pl)),
        (None, _, Some(lap)) => format!("BEST LAP {}", crate::mission::clock(lap)),
        _ if !l.note.is_empty() => l.note.to_uppercase(),
        _ => "VISITED".into(),
    }
}

/// The tip beside map node `n`: what kind of node it is and what that
/// means, its course and conditions, and `state` (walked, open, ahead).
#[allow(clippy::too_many_arguments)]
fn tip(hud: &mut Hud, m: &map::Map, n: (usize, usize), state: &str, hits: &[([f32; 4], (usize, usize))], w: f32, h: f32, u: f32) {
    let (Some(node), Some((at, _))) = (m.node(n.0, n.1), hits.iter().find(|(_, x)| *x == n)) else { return };
    let cat = Catalogue::get();
    let p = pal();
    let tw = (w * 0.24).max(30.0 * u);
    let write = |hud: &mut Hud, x: f32, y: f32| -> f32 {
        let mut pen = Pen { hud, x, y, w: tw, u, stop: h };
        pen.small(&format!("{}   {}", node.kind.mark(), node.kind.title()), 0.95);
        let name = adventure::node_title(node, cat);
        if name != node.kind.title() {
            pen.head(&name);
        }
        if matches!(node.kind, map::Kind::Race | map::Kind::Grudge) {
            pen.line(&format!("FINISH {} OR BETTER", crate::mission::ordinal(node.cut)), p.ink);
        }
        let c = node.conditions();
        if !c.is_empty() {
            pen.line(&c.join(", "), p.ink);
        }
        if let Some(b) = &node.bounty {
            pen.line(&format!("BOUNTY: {}", b.line()), with_a(p.apricot, 0.95));
        }
        pen.para(node.kind.hint());
        pen.small(state, 0.95);
        pen.y
    };
    // Written once to measure, then again where it fits: left of the node,
    // level with it, kept on the screen.
    let start = hud.items.len();
    let tall = write(hud, 0.0, 0.0);
    hud.items.truncate(start);
    let pad = 1.6 * u;
    let x = (at[0] - tw - 2.0 * pad - 1.0 * u).max(pad);
    let y = (at[1] - pad).min(h - tall - 3.0 * pad).max(pad);
    write(hud, x, y);
    // Solid under the card's own frame, so the panel doesn't show through.
    let r = [x - pad, y - pad, tw + 2.0 * pad, tall + 2.0 * pad];
    back(hud, start, r, u);
    let n0 = hud.items.len();
    hud.rect(r[0], r[1], r[2], r[3], with_a(p.plum, 0.97));
    let under: Vec<_> = hud.items.drain(n0..).collect();
    hud.items.splice(start..start, under);
}
