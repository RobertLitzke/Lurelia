//! Menus and the things they are drawn from. An app makes a list of `Item`s,
//! each with a choice of its own type; these draw them and say where the
//! lines landed, and the app decides what picking one does. Nothing here
//! knows what the choices are. Lurelia's screens are in menu.rs.

use crate::font::{hex, Face};
use crate::hud::{with_a, Hud, Ink, Type};

#[derive(Clone)]
pub struct Item<C> {
    pub label: String,
    /// A setting's value, in a column of its own.
    pub value: Option<String>,
    /// A word or two in italic after the label (the world CONTINUE opens).
    pub note: Option<String>,
    /// A smaller line under the value: what "Default" comes to.
    pub sub: Option<String>,
    /// A colour chip before the value (a gradient stop, a light colour).
    pub swatch: Option<[f32; 3]>,
    /// A sentence or two about what this line does, shown while it is picked.
    pub help: &'static str,
    /// A line whose value is picked from a list that drops down under it,
    /// rather than stepped with the arrows.
    pub drop: bool,
    /// A line drawn as a button -- bigger, in a box, in a row with the other
    /// buttons under the list -- rather than as a row of the list.
    pub button: bool,
    /// A value that stands somewhere other than its default: a small star
    /// before it says so.
    pub changed: bool,
    /// The heading this line is the first under, in an open dropdown.
    pub group: Option<&'static str>,
    /// A line that cannot be picked as things stand (a mutator that clashes
    /// with one already on): drawn faint. Choosing it is the app's to refuse.
    pub dim: bool,
    pub choice: C,
}

impl<C> Item<C> {
    pub fn new(label: &str, choice: C) -> Item<C> {
        Item {
            label: label.to_string(),
            value: None,
            note: None,
            sub: None,
            swatch: None,
            help: "",
            drop: false,
            button: false,
            changed: false,
            group: None,
            dim: false,
            choice,
        }
    }

    /// A line the player opens a list on (the world, the game).
    pub fn drop(label: &str, choice: C, value: String) -> Item<C> {
        Item {
            drop: true,
            ..Item::value(label, choice, value)
        }
    }

    /// GO, BACK: a button in a box under the list.
    pub fn button(label: &str, choice: C) -> Item<C> {
        Item {
            button: true,
            ..Item::new(label, choice)
        }
    }

    pub fn value(label: &str, choice: C, value: String) -> Item<C> {
        Item {
            value: Some(value),
            ..Item::new(label, choice)
        }
    }
}

/// A list of lines with one highlighted. `hits` are the line rectangles from
/// the last draw, for the mouse.
#[derive(Default)]
pub struct Menu {
    pub at: usize,
    pub hits: Vec<[f32; 4]>,
    /// The left and right arrows of each line that has them, so clicking one
    /// steps the value instead of opening the line. Parallel to `hits`,
    /// zero-sized where there is no arrow.
    pub minus: Vec<[f32; 4]>,
    pub plus: Vec<[f32; 4]>,
    /// Where each dropdown line's value stands, so the list that opens can
    /// hang under it. Parallel to `hits`, zero-sized on every other line.
    pub drops: Vec<[f32; 4]>,
    /// An open dropdown's first visible line and how many it shows. The
    /// scroll is its own state rather than a function of the highlight,
    /// because a wheel moves the list without moving the choice.
    pub top: usize,
    pub shown: usize,
    /// The scrollbar's track and its thumb, from the last draw, for the
    /// mouse. Both zero-sized when the whole list fits.
    pub track: [f32; 4],
    pub thumb: [f32; 4],
    /// The race's step names along the top (COURSE, KART, RACE), which a
    /// click goes to. Empty on every other screen.
    pub tabs: Vec<[f32; 4]>,
    /// A row of cards' first card on screen, kept from draw to draw so the
    /// row only scrolls when the highlight goes off one end of it. Worked
    /// out from the highlight alone, the row shifts under a mouse resting
    /// on its first card and rolls back a card a frame.
    pub row_first: usize,
}

impl Menu {
    /// The line under the mouse, if any.
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.hits.iter().position(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3])
    }

    /// -1 on line `i`'s left arrow, 1 on its right arrow, 0 elsewhere.
    pub fn on_arrow(&self, i: usize, x: f32, y: f32) -> i32 {
        let on = |v: &Vec<[f32; 4]>| v.get(i).is_some_and(|r| r[2] > 0.0 && x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]);
        if on(&self.minus) {
            -1
        } else if on(&self.plus) {
            1
        } else {
            0
        }
    }

    /// Move the highlight down or up, wrapping round, and bring it into
    /// view if the list is scrolled away from it.
    pub fn nav(&mut self, n: usize, down: bool) {
        if n > 0 {
            self.at = if down { (self.at + 1) % n } else { (self.at + n - 1) % n };
        }
        self.reveal(n);
    }

    /// Scroll just far enough that the highlighted line is on screen.
    pub fn reveal(&mut self, n: usize) {
        if self.shown == 0 {
            return;
        }
        let max = n.saturating_sub(self.shown);
        if self.at < self.top {
            self.top = self.at;
        } else if self.at >= self.top + self.shown {
            self.top = self.at + 1 - self.shown;
        }
        self.top = self.top.min(max);
    }

    /// Roll an open list by `lines`, positive down.
    pub fn scroll(&mut self, n: usize, lines: i32) {
        let max = n.saturating_sub(self.shown);
        self.top = (self.top as i32 + lines).clamp(0, max as i32) as usize;
    }

    /// Is `(x, y)` on the scrollbar's thumb?
    pub fn on_thumb(&self, x: f32, y: f32) -> bool {
        let t = self.thumb;
        t[3] > 0.0 && x >= t[0] - 2.0 && x < t[0] + t[2] + 2.0 && y >= t[1] && y < t[1] + t[3]
    }

    /// Where a drag of the thumb to `y` puts the top of the list.
    pub fn drag_to(&mut self, n: usize, y: f32) {
        let (ty, th) = (self.track[1], self.track[3]);
        if th <= 0.0 || self.shown == 0 {
            return;
        }
        let max = n.saturating_sub(self.shown);
        let run = (th - self.thumb[3]).max(1.0);
        let f = ((y - self.thumb[3] * 0.5 - ty) / run).clamp(0.0, 1.0);
        self.top = (f * max as f32).round() as usize;
    }
}

/// Pixels per font pixel for the in-game text at this window height.
pub fn scale(h: f32) -> f32 {
    (h / 540.0).floor().clamp(2.0, 4.0)
}

/// The menus' unit: a hundredth of the width of the largest 16:9 area that
/// fits the window, so the layout keeps its proportions at any size.
pub fn unit(w: f32, h: f32) -> f32 {
    w.min(h * 16.0 / 9.0) / 100.0
}

/// The menu colours, from the logo: cream type, its coral-rose-mauve
/// gradient for the selection, apricot stars, a plum-black ground.
pub struct Pal {
    pub ink: [f32; 4],
    pub ink_value: [f32; 4],
    pub lit: [[f32; 4]; 3],
    pub note: [f32; 4],
    pub foot: [f32; 4],
    pub apricot: [f32; 4],
    pub coral: [f32; 4],
    pub rose: [f32; 4],
    pub mauve: [f32; 4],
    pub plum: [f32; 4],
}

pub fn pal() -> &'static Pal {
    static P: std::sync::OnceLock<Pal> = std::sync::OnceLock::new();
    P.get_or_init(|| Pal {
        ink: hex(0xffece4, 0.72),
        ink_value: hex(0xffece4, 0.88),
        lit: [hex(0xffc49a, 1.0), hex(0xff9db8, 1.0), hex(0xe4b0ec, 1.0)],
        note: hex(0xffd9c9, 0.95),
        foot: hex(0xffe1d6, 0.9),
        apricot: hex(0xffad74, 1.0),
        coral: hex(0xff6b4a, 1.0),
        rose: hex(0xe9668e, 1.0),
        mauve: hex(0xa66aa6, 1.0),
        plum: hex(0x1a0e18, 1.0),
    })
}

/// "GLASSFALL" or "ESC TO RESUME" as a sentence, for the italic face. Text
/// that already has lower case is left alone.
pub fn soften(s: &str) -> String {
    if s.chars().any(|c| c.is_lowercase()) {
        return s.to_string();
    }
    let lower = s.to_lowercase();
    let mut c = lower.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Menu line type: Cinzel, and its bold for the selected line.
pub fn line_type(u: f32, lit: bool) -> Type {
    Type::new(if lit { Face::CapsBold } else { Face::Caps }, 1.62 * u, 0.15)
}

pub fn italic(u: f32, size: f32) -> Type {
    Type::new(Face::Italic, size * u, 0.01)
}

/// The selection mark in the gutter left of a line: a hairline shading from
/// coral to rose, ending in a star. `mid` is the middle of the capitals.
fn mark(hud: &mut Hud, x: f32, mid: f32, u: f32) {
    let p = pal();
    let r = 0.625 * u;
    hud.star(x - 1.0 * u - r, mid, 2.0 * r, p.apricot);
    let t = (0.09 * u).max(1.0);
    let x1 = x - 2.7 * u;
    hud.grad_h(x1 - 3.0 * u, (mid - t * 0.5).round(), 3.0 * u, t, with_a(p.coral, 0.0), with_a(p.rose, 0.9));
}

/// A small triangle pointing down, for a line whose value opens a list.
/// `mid` is the middle of the capitals, `x` its left edge.
pub fn caret(hud: &mut Hud, x: f32, mid: f32, u: f32, c: [f32; 4]) {
    let t = (0.22 * u).max(1.0);
    let top = (mid - t * 1.5).round();
    for i in 0..3 {
        let wide = (1.5 - 0.5 * i as f32) * u;
        hud.rect((x + (1.5 * u - wide) * 0.5).round(), top + i as f32 * t, wide, t, c);
    }
}

/// How wide a caret is, with the space before it.
pub fn caret_w(u: f32) -> f32 {
    2.6 * u
}

/// The plum shade the left-hand menus sit on.
fn scrim_left(hud: &mut Hud, w: f32, h: f32) {
    let p = pal();
    hud.grad_h(0.0, 0.0, w * 0.40, h, with_a(p.plum, 0.70), with_a(p.plum, 0.34));
    hud.grad_h(w * 0.40, 0.0, w * 0.24, h, with_a(p.plum, 0.34), with_a(p.plum, 0.0));
}

/// A heading in the logo's gradient.
pub fn heading_type(u: f32) -> Type {
    Type::new(Face::CapsBold, 3.4 * u, 0.14)
}

/// The type a button's label is set in, and how tall its box is.
pub fn button_type(u: f32) -> Type {
    Type::new(Face::CapsBold, 2.15 * u, 0.14)
}

pub fn button_height(u: f32) -> f32 {
    (button_type(u).cap() + 3.0 * u).round()
}

/// A border `line` thick just inside the box `r` (x, y, width, height).
pub fn border(hud: &mut Hud, r: [f32; 4], line: f32, c: [f32; 4]) {
    let [x, y, w, h] = r;
    hud.rect(x, y, w, line, c);
    hud.rect(x, y + h - line, w, line, c);
    hud.rect(x, y, line, h, c);
    hud.rect(x + w - line, y, line, h, c);
}

/// A button in its box `r`, its label centred: apricot-edged and in the
/// logo's gradient when it is the one picked (`lit`), a quiet hairline and
/// plain ink when it is not.
pub fn button(hud: &mut Hud, r: [f32; 4], label: &str, lit: bool, u: f32) {
    let p = pal();
    let bt = button_type(u);
    let [bx, by, bw, bh] = r;
    hud.rect(bx, by, bw, bh, with_a(p.plum, if lit { 0.82 } else { 0.5 }));
    border(hud, r, (0.1 * u).max(1.0), if lit { with_a(p.apricot, 0.95) } else { with_a(p.ink, 0.35) });
    let lw = Hud::measure(bt, label);
    let ink = if lit { Ink::Grad(&p.lit) } else { Ink::Flat(p.ink) };
    hud.set_lit(bt, (bx + (bw - lw) * 0.5).floor(), (by + (bh + bt.cap()) * 0.5).round(), ink, if lit { 0.9 } else { 0.7 }, label);
}

/// Where a menu sits: down the left side (title screen and the screens it
/// opens), or centred over the dimmed world (pause menu and its screens).
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Left,
    Centre,
}

/// Draw a menu with a heading and a footer line, and record its hit boxes.
pub fn draw_menu<C>(hud: &mut Hud, menu: &mut Menu, heading: &str, items: &[Item<C>], foot: &str, place: Place, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let t = line_type(u, false);
    let size = t.size;
    let cap = t.cap();
    let mut pitch = (1.95 * size).round();
    let vt = italic(u, 2.05);
    let nt = italic(u, 1.7);
    let ht = heading_type(u);
    // Buttons stand in a row of their own under the list, so the table is
    // measured from the list's own lines.
    let rows: Vec<&Item<C>> = items.iter().filter(|i| !i.button).collect();
    let tabled = rows.iter().any(|i| i.value.is_some());
    let label_w = rows.iter().map(|i| Hud::measure(line_type(u, true), &i.label)).fold(0.0, f32::max);
    let value_w = rows
        .iter()
        .filter_map(|i| i.value.as_ref().map(|v| (i.drop, v)))
        .map(|(drop, v)| {
            if drop {
                Hud::measure(vt, v) + caret_w(u)
            } else {
                Hud::measure(vt, &format!("\u{2039}  {v}  \u{203a}"))
            }
        })
        .fold(0.0, f32::max)
        // A line under a value starts where the value's text does.
        .max(rows.iter().filter_map(|i| i.sub.as_ref()).map(|v| Hud::measure(vt, "\u{2039}  ") + Hud::measure(italic(u, 1.55), v)).fold(0.0, f32::max));
    let col_gap = 9.0 * u;
    let table_w = label_w + if tabled { col_gap + value_w } else { 0.0 };
    let cx = (w * 0.5).floor();

    // The buttons stand in a row under the list and must be wholly on screen
    // whatever the list does, so the room the list has is measured from what
    // is left over once they and the footer have theirs.
    let bt = button_type(u);
    let bpx = 3.2 * u;
    let bh = button_height(u);
    let button_space = if items.iter().any(|i| i.button) { bh + 3.2 * u } else { 0.0 };
    let head_h = if heading.is_empty() { 0.0 } else { 6.2 * u };
    let left_top = if heading.is_empty() { 29.0 * u } else { 8.0 * u + ht.cap() + 1.6 * u };
    let room = match place {
        Place::Left => h - 6.0 * u - button_space - left_top,
        Place::Centre => h - 9.0 * u - button_space - head_h - 4.0 * u,
    };
    // A line with a smaller one under its value stands that much taller.
    let st = italic(u, 1.55);
    // Room for the sub line's ascenders clear of the value's descenders
    // (an italic "Off" over "needs a cup's table" ran into it at 1.5).
    let sub_h = (2.4 * u).round();
    let subs = rows.iter().filter(|i| i.sub.is_some()).count() as f32 * sub_h;
    let room_lines = room - subs;
    // A list a little too long for its room closes its lines up before it
    // scrolls: the launch screen's dozen lines are better all in view,
    // tighter, than nine of them and a bar.
    if rows.len() as f32 * pitch > room_lines {
        // Never below 1.5 lines of type, nor above the pitch it had; min()
        // keeps the floor from passing the ceiling when the type is large.
        let least = (1.5 * size).round().min(pitch);
        pitch = (room_lines / rows.len() as f32).floor().clamp(least, pitch);
    }
    let row_h = |i: &Item<C>| pitch + if i.sub.is_some() { sub_h } else { 0.0 };
    // A list too long for the window is scrolled instead of running off the
    // bottom of the screen (`Menu::top`, the wheel and the bar below).
    let shown = rows.len().min((room_lines / pitch).floor().max(3.0) as usize);
    menu.shown = shown;
    menu.top = menu.top.min(rows.len() - shown);
    let first = menu.top;
    let shown_h: f32 = rows[first..first + shown].iter().map(|i| row_h(i)).sum();

    // Heading and where the list starts.
    let list_top = match place {
        Place::Left => {
            scrim_left(hud, w, h);
            if !heading.is_empty() {
                hud.set_lit(ht, 7.0 * u, 8.0 * u + ht.cap(), Ink::Grad(&p.lit), 0.8, heading);
            }
            left_top
        }
        Place::Centre => {
            hud.rect(0.0, 0.0, w, h, with_a(p.plum, 0.6));
            let total = head_h + shown_h + button_space;
            let y0 = ((h - total) * 0.46).max(2.0 * u).floor();
            if !heading.is_empty() {
                let hw = Hud::measure(ht, heading);
                hud.set_lit(ht, cx - hw * 0.5, y0 + ht.cap(), Ink::Grad(&p.lit), 0.8, heading);
                // A rule shading in and out, with a star in the middle.
                let ry = (y0 + 4.6 * u).round();
                let t1 = (0.09 * u).max(1.0);
                hud.grad_h(cx - 7.0 * u, ry, 7.0 * u, t1, with_a(p.apricot, 0.0), with_a(p.apricot, 0.9));
                hud.grad_h(cx, ry, 7.0 * u, t1, with_a(p.apricot, 0.9), with_a(p.apricot, 0.0));
                hud.star(cx, ry + t1 * 0.5, 1.2 * u, p.apricot);
            }
            y0 + head_h
        }
    };

    menu.at = menu.at.min(items.len().saturating_sub(1));
    menu.tabs.clear();
    menu.hits.clear();
    menu.minus.clear();
    menu.plus.clear();
    menu.drops.clear();
    let x_left = match place {
        Place::Left => 7.0 * u,
        Place::Centre => (cx - table_w * 0.5).floor(),
    };
    let mut y_next = list_top;
    for (i, it) in rows.iter().enumerate() {
        // Scrolled out of the window: no line, and a hit box of no size, so
        // the boxes stay parallel to the items for whoever is clicking.
        if i < first || i >= first + shown {
            menu.hits.push([0.0; 4]);
            menu.minus.push([0.0; 4]);
            menu.plus.push([0.0; 4]);
            menu.drops.push([0.0; 4]);
            continue;
        }
        let lit = i == menu.at;
        let ry = y_next.floor();
        let line_h = row_h(it);
        y_next += line_h;
        let base = (ry + 0.62 * size + cap).round();
        let mid = base - cap * 0.5;
        let lt = line_type(u, lit);
        let ink = if it.dim {
            Ink::Flat(with_a(p.ink, if lit { 0.55 } else { 0.35 }))
        } else if lit {
            Ink::Grad(&p.lit)
        } else {
            Ink::Flat(p.ink)
        };
        let halo = if lit { 0.9 } else { 0.7 };
        let lw = Hud::measure(lt, &it.label);
        if place == Place::Centre && !tabled {
            // A centred list: stars either side of the selection.
            let x = (cx - lw * 0.5).floor();
            hud.set_lit(lt, x, base, ink, halo, &it.label);
            if lit {
                hud.star(x - 1.1 * u - 0.625 * u, mid, 1.25 * u, p.apricot);
                hud.star(x + lw + 1.1 * u + 0.625 * u, mid, 1.25 * u, p.apricot);
            }
            menu.hits.push([cx - label_w * 0.5 - 4.0 * u, ry, label_w + 8.0 * u, pitch]);
            menu.minus.push([0.0; 4]);
            menu.plus.push([0.0; 4]);
            menu.drops.push([0.0; 4]);
            continue;
        }
        let x = x_left;
        hud.set_lit(lt, x, base, ink, halo, &it.label);
        if lit {
            mark(hud, x, mid, u);
        }
        let mut right = x + lw;
        if let Some(n) = &it.note {
            let nx = x + lw + 1.1 * u;
            right = nx + hud.set_lit(nt, nx, base, Ink::Flat(p.note), 0.6, n);
        }
        let mut minus = [0.0; 4];
        let mut plus = [0.0; 4];
        let mut drop = [0.0; 4];
        if let (Some(v), true) = (&it.value, it.drop) {
            // A dropdown: the value as it stands, with a caret after it to
            // say a list opens here. No arrows, so a click anywhere on the
            // line opens it.
            let vx = x + label_w + col_gap;
            let ink = if lit { p.apricot } else { p.ink_value };
            let end = vx + hud.set_lit(vt, vx, base, Ink::Flat(ink), 0.6, v);
            caret(hud, end + 1.1 * u, mid, u, with_a(ink, if lit { 0.9 } else { 0.6 }));
            right = end + caret_w(u);
            drop = [vx, ry, (right - vx).max(value_w), pitch];
        } else if let Some(v) = &it.value {
            let vx = x + label_w + col_gap;
            if it.changed {
                hud.star(vx - 1.7 * u, mid, 0.9 * u, with_a(p.apricot, 0.85));
            }
            // Unselected values start where the selected one's text does,
            // after its left arrow, so nothing jumps as the selection moves.
            right = if lit {
                let aw = Hud::measure(vt, "\u{2039}  ") + 1.2 * u;
                minus = [vx - 0.6 * u, ry, aw, line_h];
                let ink = if it.dim { with_a(p.apricot, 0.7) } else { p.apricot };
                let end = vx + hud.set_lit(vt, vx, base, Ink::Flat(ink), 0.6, &format!("\u{2039}  {v}  \u{203a}"));
                plus = [end - aw + 0.6 * u, ry, aw, line_h];
                end
            } else {
                let vx = vx + Hud::measure(vt, "\u{2039}  ") + vt.track * vt.size;
                let ink = if it.dim { with_a(p.ink_value, 0.35) } else { p.ink_value };
                vx + hud.set_lit(vt, vx, base, Ink::Flat(ink), 0.6, v)
            };
            // What the value comes to, under it where the value starts.
            if let Some(sub) = &it.sub {
                let sx = vx + Hud::measure(vt, "\u{2039}  ") + vt.track * vt.size;
                let end = sx + hud.set_lit(st, sx, base + 2.7 * u, Ink::Flat(with_a(p.note, if lit { 0.95 } else { 0.75 })), 0.5, sub);
                right = right.max(end);
            }
        }
        menu.hits.push([x - 6.0 * u, ry, (right - x).max(table_w) + 7.0 * u, line_h]);
        menu.minus.push(minus);
        menu.plus.push(plus);
        menu.drops.push(drop);
    }

    // The buttons: a row under the list, each in a box of its own, bigger
    // than a line so the eye lands on them last.
    let buttons: Vec<(usize, &Item<C>)> = items.iter().enumerate().filter(|(_, i)| i.button).collect();
    if !buttons.is_empty() {
        let gap = 2.2 * u;
        let widths: Vec<f32> = buttons.iter().map(|(_, it)| (Hud::measure(bt, &it.label) + bpx * 2.0).max(16.0 * u)).collect();
        let total: f32 = widths.iter().sum::<f32>() + gap * (buttons.len() as f32 - 1.0);
        // On the left-hand pages the buttons sit on the bottom of the
        // screen, where the eye ends up, rather than wandering up and down
        // with the length of the list. A centred menu keeps them under it.
        let by = match place {
            Place::Left => (h - 6.0 * u - bh).floor(),
            Place::Centre => (list_top + shown_h + 1.6 * u).floor(),
        };
        let mut bx = match place {
            Place::Left => x_left,
            Place::Centre => (cx - total * 0.5).floor(),
        };
        for ((i, it), bw) in buttons.iter().zip(&widths) {
            button(hud, [bx, by, *bw, bh], &it.label, *i == menu.at, u);
            menu.hits.push([bx, by, *bw, bh]);
            menu.minus.push([0.0; 4]);
            menu.plus.push([0.0; 4]);
            menu.drops.push([0.0; 4]);
            bx += bw + gap;
        }
    }

    // A bar beside the list when it runs past its window: it says how much
    // more there is and gives the wheel and the mouse something to drive
    // (`Menu::scroll`, `Menu::drag_to`).
    menu.track = [0.0; 4];
    menu.thumb = [0.0; 4];
    if rows.len() > shown {
        let bw = (0.55 * u).max(3.0);
        let bx = match place {
            Place::Left => x_left + table_w + 1.5 * u,
            Place::Centre => (cx + table_w.max(label_w) * 0.5 + 3.0 * u).floor(),
        };
        let by = list_top;
        let bar_h = shown_h;
        hud.rect(bx, by, bw, bar_h, with_a(p.apricot, 0.16));
        let max = rows.len() - shown;
        let th = (bar_h * shown as f32 / rows.len() as f32).max(2.0 * u);
        let ty = by + (bar_h - th) * first as f32 / max as f32;
        hud.rect(bx, ty, bw, th, with_a(p.apricot, 0.7));
        menu.track = [bx, by, bw, bar_h];
        menu.thumb = [bx, ty, bw, th];
    }

    if !foot.is_empty() {
        let text = soften(foot);
        let fw = Hud::measure(nt, &text);
        match place {
            // Under the list and its buttons, on the shaded side of the
            // screen, where the eye already is. A second line (a world's
            // facts under its sentence) is set quieter.
            Place::Left => {
                let _ = fw;
                let mut lines = text.split('\n');
                let base = h - 3.6 * u;
                if let Some(first) = lines.next() {
                    hud.set_lit(nt, x_left, base, Ink::Flat(p.foot), 0.7, first);
                    hud.star(x_left - 1.0 * u - 0.6 * u, base - nt.size * 0.28, 1.2 * u, p.apricot);
                }
                if let Some(second) = lines.next() {
                    hud.set_lit(italic(u, 1.5), x_left, base + 2.2 * u, Ink::Flat(with_a(p.note, 0.78)), 0.6, second);
                }
            }
            Place::Centre => {
                hud.set_lit(nt, cx - fw * 0.5, h - 5.0 * u, Ink::Flat(p.note), 0.7, &text);
            }
        }
    }
}

/// A dropdown standing open under the line it belongs to: a plum panel of
/// lines, the one in force marked. `anchor` is that line's value rectangle
/// (`Menu::drops`), and the hit boxes recorded are the panel's own, so the
/// mouse works on the list while it is open.
pub fn draw_dropdown<C>(hud: &mut Hud, menu: &mut Menu, items: &[Item<C>], anchor: [f32; 4], in_force: usize, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let lt = Type::new(Face::Caps, 1.5 * u, 0.12);
    let pitch = (2.3 * lt.size).round();
    let pad = 1.4 * u;
    // A list in groups keeps room at the right of each line for the group's
    // name, which stands on the group's first line.
    let gt = italic(u, 1.35);
    let grouped = items.iter().any(|i| i.group.is_some());
    let wide = items.iter().map(|i| Hud::measure(lt, &i.label)).fold(anchor[2], f32::max) + pad * 2.0 + if grouped { 11.0 * u } else { 2.0 * u };
    // Kept on screen: a row near the right edge (the EDIT page's lists) drops
    // a panel that would otherwise hang off it.
    let x = (anchor[0] - pad).min(w - wide - 1.5 * u).max(1.5 * u);
    let y = (anchor[1] + anchor[3] * 0.92).floor();
    // A long list is windowed rather than stretched over the whole screen:
    // as many lines as fit under the one it hangs from, scrolled to keep the
    // line being picked in view.
    let room = ((h - 6.0 * u - y - pad * 2.0) / pitch).floor().max(4.0) as usize;
    let shown = items.len().min(room);
    menu.shown = shown;
    menu.top = menu.top.min(items.len() - shown);
    let first = menu.top;
    let tall = pitch * shown as f32 + pad * 2.0;
    let line = (0.1 * u).max(1.0);
    // Solid: a list that hangs over the EDIT page's panel would otherwise
    // read with that panel's own labels showing through it.
    hud.rect(x, y, wide, tall, with_a(p.plum, 1.0));
    hud.rect(x, y, wide, line, with_a(p.apricot, 0.8));
    hud.rect(x, y + tall - line, wide, line, with_a(p.apricot, 0.5));
    hud.rect(x, y, line, tall, with_a(p.apricot, 0.5));
    hud.rect(x + wide - line, y, line, tall, with_a(p.apricot, 0.5));
    menu.tabs.clear();
    menu.hits.clear();
    menu.minus.clear();
    menu.plus.clear();
    menu.drops.clear();
    for (i, it) in items.iter().enumerate() {
        // Outside the window: no line, and a hit box of no size, so the
        // boxes stay parallel to the items whoever is clicking.
        if i < first || i >= first + shown {
            menu.hits.push([0.0; 4]);
            menu.minus.push([0.0; 4]);
            menu.plus.push([0.0; 4]);
            menu.drops.push([0.0; 4]);
            continue;
        }
        let ry = (y + pad + (i - first) as f32 * pitch).floor();
        let lit = i == menu.at;
        let base = (ry + pitch * 0.74).round();
        if lit {
            hud.grad_h(x + line, ry, wide - line * 2.0, pitch, with_a(p.rose, 0.45), with_a(p.mauve, 0.12));
        }
        let ink = if lit {
            Ink::Grad(&p.lit)
        } else if i == in_force {
            Ink::Flat(p.ink_value)
        } else {
            Ink::Flat(p.ink)
        };
        hud.set_lit(lt, x + pad + 1.0 * u, base, ink, if lit { 0.9 } else { 0.7 }, &it.label);
        if let Some(g) = it.group {
            if i > first {
                hud.rect(x + pad, ry, wide - pad * 2.0, line, with_a(p.apricot, 0.3));
            }
            let gw = Hud::measure(gt, g);
            hud.set_lit(gt, x + wide - pad - 2.6 * u - gw, base, Ink::Flat(with_a(p.note, 0.7)), 0.5, g);
        }
        // The one in force keeps a star, so the list says where it stands.
        if i == in_force {
            hud.star(x + wide - pad - 0.8 * u, base - lt.cap() * 0.5, 1.2 * u, p.apricot);
        }
        menu.hits.push([x, ry, wide, pitch]);
        menu.minus.push([0.0; 4]);
        menu.plus.push([0.0; 4]);
        menu.drops.push([0.0; 4]);
    }
    // A scrollbar down the right edge when the list runs past the window.
    //
    // What was here was a caret at the bottom of the panel, which reads as
    // a button and is not one: it says there is more below without saying
    // how much more or giving you any way to get at it except by walking
    // the highlight down. A bar says both, and the wheel and the thumb both
    // drive it (main.rs).
    menu.track = [0.0; 4];
    menu.thumb = [0.0; 4];
    if items.len() > shown {
        let bw = (0.55 * u).max(3.0);
        let bx = x + wide - line - bw - 0.35 * u;
        let by = y + pad * 0.5;
        let bh = tall - pad;
        hud.rect(bx, by, bw, bh, with_a(p.apricot, 0.16));
        let max = items.len() - shown;
        let th = (bh * shown as f32 / items.len() as f32).max(2.0 * u);
        let ty = by + (bh - th) * first as f32 / max as f32;
        hud.rect(bx, ty, bw, th, with_a(p.apricot, 0.7));
        menu.track = [bx, by, bw, bh];
        menu.thumb = [bx, ty, bw, th];
    }
}

/// Shade the whole screen, for a list standing open over a page: what is
/// behind it reads as behind it, the buttons it hangs across included.
pub fn dim(hud: &mut Hud, w: f32, h: f32) {
    hud.rect(0.0, 0.0, w, h, with_a(pal().plum, 0.5));
}

/// The controls screen: one box per mode (and one for the world), packed
/// into two columns, keys right-aligned in capitals and what they do in
/// italic, over the dimmed world or the title pictures.
pub fn draw_controls(hud: &mut Hud, boxes: &[(&str, Vec<(String, &str)>)], w: f32, h: f32, foot: &str) {
    let u = unit(w, h);
    let p = pal();
    hud.rect(0.0, 0.0, w, h, with_a(p.plum, 0.62));
    let ht = heading_type(u);
    let cx = (w * 0.5).floor();
    let title = "CONTROLS";
    let tw = Hud::measure(ht, title);
    let y0 = (2.0 * u).floor();
    hud.set_lit(ht, cx - tw * 0.5, y0 + ht.cap(), Ink::Grad(&p.lit), 0.8, title);
    let ry = (y0 + 4.6 * u).round();
    let t1 = (0.09 * u).max(1.0);
    hud.grad_h(cx - 7.0 * u, ry, 7.0 * u, t1, with_a(p.apricot, 0.0), with_a(p.apricot, 0.9));
    hud.grad_h(cx, ry, 7.0 * u, t1, with_a(p.apricot, 0.9), with_a(p.apricot, 0.0));
    hud.star(cx, ry + t1 * 0.5, 1.2 * u, p.apricot);

    let top = ry + 3.0 * u;
    let avail = (h - top - 6.0 * u).max(10.0 * u);
    // Two columns, each box in the shorter one so the page stays even.
    let gutter = 2.4 * u;
    let margin = 4.0 * u;
    let pad = 1.4 * u;
    // Lay the boxes out at scale `g`; the whole page shrinks to fit if the
    // longer column runs past the bottom.
    // The first box is the world, and it is always at the head of the left
    // column: the modes flow after it, down that column and then the right.
    let plan = |g: f32| -> (Vec<(usize, f32, f32)>, f32) {
        let (pitch, head) = (2.0 * u * g, 3.0 * u * g);
        let mut col_h = [0.0f32; 2];
        let mut out = Vec::new();
        for (i, (_, rows)) in boxes.iter().enumerate() {
            let bh = pad * g * 2.0 + head + rows.len() as f32 * pitch;
            let c = if i == 0 { 0 } else { usize::from(col_h[1] < col_h[0]) };
            out.push((c, col_h[c], bh));
            col_h[c] += bh + 1.8 * u * g;
        }
        (out, col_h[0].max(col_h[1]))
    };
    let (_, full) = plan(1.0);
    let g = (avail / full.max(1.0)).min(1.0);
    let (laid, _) = plan(g);
    let (pitch, head, pad) = (2.0 * u * g, 3.0 * u * g, pad * g);
    let bt = Type::new(Face::CapsBold, 1.35 * u * g, 0.14);
    let kt = Type::new(Face::Caps, 1.12 * u * g, 0.1);
    let at = Type::new(Face::Italic, 1.5 * u * g, 0.01);
    let gap = 1.2 * u * g;
    // Each box sets its own key column, and every box is as wide as the
    // widest needs, so the two columns line up without a gulf of space
    // inside the short ones.
    let keys: Vec<f32> = boxes.iter().map(|(_, rows)| rows.iter().map(|r| Hud::measure(kt, &r.0)).fold(0.0, f32::max)).collect();
    let col_w = boxes
        .iter()
        .zip(&keys)
        .map(|((title, rows), kw)| {
            let aw = rows.iter().map(|r| Hud::measure(at, &soften(r.1))).fold(0.0, f32::max);
            (pad * 2.0 + kw + gap + aw).max(pad * 2.0 + Hud::measure(bt, title))
        })
        .fold(0.0, f32::max)
        .min((w - margin * 2.0 - gutter) * 0.5);
    for (((c, y, bh), (title, rows)), key_w) in laid.iter().zip(boxes).zip(&keys) {
        let x = (w * 0.5 - col_w - gutter * 0.5 + *c as f32 * (col_w + gutter)).floor();
        let y = (top + y).floor();
        hud.rect(x, y, col_w, *bh, with_a(p.plum, 0.5));
        let line = (0.07 * u).max(1.0);
        hud.rect(x, y, col_w, line, with_a(p.apricot, 0.5));
        hud.set_lit(bt, x + pad, y + pad + bt.cap(), Ink::Flat(p.apricot), 0.7, title);
        let x_mid = (x + pad + *key_w).floor();
        for (i, (k, text)) in rows.iter().enumerate() {
            let base = (y + pad + head + i as f32 * pitch + pitch * 0.72).round();
            hud.set_lit(kt, x_mid - Hud::measure(kt, k), base, Ink::Flat(p.ink_value), 0.6, k);
            hud.set_lit(at, x_mid + gap, base, Ink::Flat(p.note), 0.6, &soften(text));
        }
    }
    let nt = italic(u, 1.7);
    let text = soften(foot);
    let fw = Hud::measure(nt, &text);
    hud.set_lit(nt, cx - fw * 0.5, h - 3.0 * u, Ink::Flat(p.foot), 0.7, &text);
}
