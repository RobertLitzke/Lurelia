//! Cards: what the menus under PLAY are made of. A card is a box with a
//! title and whatever its screen draws in it; a screen is a row of them
//! under a heading, with the way here written over the heading and the
//! steps still to come along the top right. The race's screens
//! (racemenu.rs), the ways of playing and the kart events use these.

use crate::menu::{border, button, button_height, button_type, heading_type, italic, line_type, pal, soften, unit, Menu};
use lur_ui::font::Face;
use lur_ui::hud::{with_a, Hud, HudInst, Ink, Type, GRAD_H, GRAD_V};
use std::cell::RefCell;

/// How the menu screens move. The screens draw themselves from scratch each
/// frame and know nothing of time, so what moves is kept here: a screen
/// fades and rises in as it opens, the picked card lifts and lights up over
/// a few frames rather than at once, and the backdrop's shade eases from one
/// screen's to the next. main.rs calls `begin` before drawing a screen and
/// `finish` after; a caller that does neither (the headless shots) gets
/// every screen at rest.
struct Motion {
    now: f32,
    dt: f32,
    opened: f32,
    /// How calm the backdrop is: 0 the slideshow under a light shade, 1
    /// all but hidden.
    shade: f32,
    /// Each hit box of the last draw and how far it is lifted, 0 to 1.
    lifts: Vec<([f32; 4], f32)>,
    /// Where this frame's screen starts in the HUD's list, past its shade.
    content: Option<usize>,
    /// Nothing moves: everything is drawn where it comes to rest.
    still: bool,
}

thread_local! {
    static MOTION: RefCell<Motion> = const {
        RefCell::new(Motion {
            now: 0.0,
            dt: 0.0,
            opened: -10.0,
            shade: 1.0,
            lifts: Vec::new(),
            content: None,
            still: true,
        })
    };
}

/// Seconds a screen takes to come in.
const OPEN_S: f32 = 0.28;
/// How quickly a card lifts and the shade changes: the time to go most of
/// the way (1/e of what is left).
const LIFT_TAU: f32 = 0.07;
const SHADE_TAU: f32 = 0.12;

/// How far toward its target a value eased with time constant `tau` goes
/// in this frame.
fn toward(m: &Motion, tau: f32) -> f32 {
    if m.still {
        1.0
    } else {
        1.0 - (-m.dt / tau).exp()
    }
}

/// A new frame at `t` seconds; `fresh` when the screen has just changed.
pub fn begin(t: f32, fresh: bool) {
    MOTION.with_borrow_mut(|m| {
        m.still = false;
        m.dt = (t - m.now).clamp(0.0, 0.1);
        m.now = t;
        if fresh {
            m.opened = t;
            m.lifts.clear();
        }
        m.content = None;
    });
}

/// For a screen with no cards: whatever calm shade the last one had fades
/// out over the slideshow instead of vanishing.
pub fn shade_out(hud: &mut Hud, w: f32, h: f32) {
    let s = MOTION.with_borrow_mut(|m| {
        let k = toward(m, SHADE_TAU);
        m.shade -= m.shade * k;
        m.shade
    });
    if s > 0.005 {
        hud.rect(0.0, 0.0, w, h, with_a(pal().plum, 0.9 * s));
    }
}

/// Back in the world: no shade is left to fade.
pub fn calm_off() {
    MOTION.with_borrow_mut(|m| m.shade = 0.0);
}

/// How lit the card in `r` is, 0 to 1: eased toward `lit` over the last
/// frames where the card was a hit box, else just `lit`.
pub fn glow(r: [f32; 4], lit: bool) -> f32 {
    MOTION.with_borrow(|m| {
        if m.still {
            return if lit { 1.0 } else { 0.0 };
        }
        m.lifts.iter().find(|(q, _)| (0..4).all(|k| (q[k] - r[k]).abs() < 0.5)).map_or(if lit { 1.0 } else { 0.0 }, |e| e.1)
    })
}

/// Fade one HUD item by `k`, whatever kind it is.
fn fade(i: &mut HudInst, k: f32) {
    i.color[3] *= k;
    i.color2[3] *= k;
    if i.glyph == GRAD_H || i.glyph == GRAD_V {
        let a = ((i._pad[0] >> 24) as f32 * k).round() as u32;
        i._pad[0] = (i._pad[0] & 0x00ff_ffff) | (a.min(255) << 24);
    }
}

/// After a screen is drawn (its items from `start` on): ease each hit
/// box's lift toward whether it is picked, raise what is drawn inside the
/// lifted ones when `lift`, and while the screen is new, fade and rise it in.
pub fn finish(hud: &mut Hud, menu: &Menu, start: usize, lift: bool, u: f32) {
    MOTION.with_borrow_mut(|m| {
        let k = toward(m, LIFT_TAU);
        let lifts: Vec<([f32; 4], f32)> = menu
            .hits
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let to = if i == menu.at { 1.0 } else { 0.0 };
                let was = m.lifts.get(i).map_or(0.0, |e| e.1);
                (*r, was + (to - was) * k)
            })
            .collect();
        m.lifts = lifts;
        let from = m.content.filter(|c| *c >= start).unwrap_or(start).min(hud.items.len());
        if lift {
            let up: Vec<([f32; 4], f32)> = m.lifts.iter().filter(|(r, l)| r[2] > 0.0 && *l > 0.002).map(|(r, l)| (*r, l * 0.5 * u)).collect();
            if !up.is_empty() {
                for it in &mut hud.items[from..] {
                    let (cx, cy) = (it.rect[0] + it.rect[2] * 0.5, it.rect[1] + it.rect[3] * 0.5);
                    if let Some((_, dy)) = up.iter().find(|(r, _)| cx >= r[0] && cx < r[0] + r[2] && cy >= r[1] && cy < r[1] + r[3]) {
                        it.rect[1] -= dy;
                    }
                }
            }
        }
        if m.still {
            return;
        }
        let x = ((m.now - m.opened) / OPEN_S).clamp(0.0, 1.0);
        if x < 1.0 {
            let e = 1.0 - (1.0 - x).powi(3);
            let dy = (1.0 - e) * 2.2 * u;
            for it in &mut hud.items[from..] {
                fade(it, e);
                it.rect[1] += dy;
            }
        }
    });
}

/// The steps, top right: this one lit and underlined, the others quiet. Each
/// can be clicked to go to it, so their boxes go in `menu.tabs`.
pub fn steps(hud: &mut Hud, menu: &mut Menu, names: &[&str], step: usize, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let st = Type::new(Face::Caps, 1.3 * u, 0.2);
    let gap = 3.0 * u;
    let widths: Vec<f32> = names.iter().map(|s| Hud::measure(st, s)).collect();
    let total = widths.iter().sum::<f32>() + gap * names.len().saturating_sub(1) as f32;
    let mut x = w - 7.0 * u - total;
    let base = 8.0 * u + st.cap();
    menu.tabs.clear();
    for (i, (s, sw)) in names.iter().zip(&widths).enumerate() {
        let ink = if i == step { Ink::Grad(&p.lit) } else { Ink::Flat(with_a(p.ink, 0.7)) };
        hud.set_lit(st, x, base, ink, 0.6, s);
        if i == step {
            hud.rect(x, base + 1.0 * u, *sw, (0.12 * u).max(1.0), with_a(p.apricot, 0.9));
        }
        menu.tabs.push([x - gap * 0.5, base - st.cap() - 1.0 * u, sw + gap, st.cap() + 2.6 * u]);
        x += sw + gap;
    }
}

/// The way to this screen, small over its heading: "PLAY  /  KART".
fn trail(hud: &mut Hud, parts: &[&str], u: f32) {
    if parts.is_empty() {
        return;
    }
    let p = pal();
    let t = Type::new(Face::Caps, 1.15 * u, 0.2);
    let text = parts.join("  /  ");
    hud.set_lit(t, 7.2 * u, 4.6 * u + t.cap(), Ink::Flat(with_a(p.apricot, 0.85)), 0.5, &text);
}

/// What a screen of cards is framed by.
pub struct Frame<'a> {
    /// The screens on the way here, over the heading.
    pub trail: &'a [&'a str],
    pub heading: &'a str,
    /// The steps along the top right and which is this one; none for a
    /// screen that is a step of nothing.
    pub steps: &'a [&'a str],
    pub step: usize,
    pub foot: &'a str,
}

/// The screen's shade, its heading and the way here, the steps along the
/// top, and the foot.
pub fn frame(hud: &mut Hud, menu: &mut Menu, f: &Frame, w: f32, h: f32) {
    frame_over(hud, menu, f, true, w, h);
}

/// `frame`, and with `calm` the pictures behind all but hidden: a screen of
/// cards reads badly over a picture moving behind it. What shows instead is
/// plum with a soft wash of the menus' rose and mauve, and the slideshow
/// only as a faint stir. Without it the slideshow shows under a light
/// shade. The shade eases from one screen's to the next.
pub fn frame_over(hud: &mut Hud, menu: &mut Menu, f: &Frame, calm: bool, w: f32, h: f32) {
    let u = unit(w, h);
    let p = pal();
    let s = MOTION.with_borrow_mut(|m| {
        let k = toward(m, SHADE_TAU);
        let to = if calm { 1.0 } else { 0.0 };
        m.shade += (to - m.shade) * k;
        m.shade
    });
    hud.rect(0.0, 0.0, w, h, with_a(p.plum, 0.55 + 0.35 * s));
    if s > 0.005 {
        hud.grad_v(0.0, 0.0, w, h * 0.55, with_a(p.rose, 0.09 * s), with_a(p.rose, 0.0));
        hud.grad_v(0.0, h * 0.45, w, h * 0.55, with_a(p.mauve, 0.0), with_a(p.mauve, 0.12 * s));
        hud.grad_h(0.0, 0.0, w * 0.45, h, with_a(p.apricot, 0.05 * s), with_a(p.apricot, 0.0));
    }
    hud.grad_v(0.0, 0.0, w, 22.0 * u, with_a(p.plum, 0.5), with_a(p.plum, 0.0));
    MOTION.with_borrow_mut(|m| m.content = Some(hud.items.len()));
    trail(hud, f.trail, u);
    let ht = heading_type(u);
    hud.set_lit(ht, 7.0 * u, 8.0 * u + ht.cap(), Ink::Grad(&p.lit), 0.8, f.heading);
    if f.steps.is_empty() {
        menu.tabs.clear();
    } else {
        steps(hud, menu, f.steps, f.step, w, h);
    }
    if !f.foot.is_empty() {
        let nt = italic(u, 1.7);
        let text = soften(f.foot);
        let fw = Hud::measure(nt, &text);
        hud.set_lit(nt, ((w - fw) * 0.5).floor(), h - 3.6 * u, Ink::Flat(p.foot), 0.7, &text);
    }
}

/// A card's box: plum, its edge lit when it is the one picked. `dim` is a
/// card that can't be chosen yet, drawn fainter.
pub fn card_box(hud: &mut Hud, r: [f32; 4], lit: bool, u: f32) {
    let p = pal();
    let [x, y, cw, ch] = r;
    let g = glow(r, lit);
    // A shadow under the card as it lifts; it stays put while the card
    // rises off it (`finish`).
    if g > 0.01 {
        let sd = 0.6 * u;
        hud.grad_v(x + sd, y + ch, cw, 1.4 * u * g, with_a(p.plum, 0.55 * g), with_a(p.plum, 0.0));
        hud.rect(x + cw, y + sd, sd * g, ch, with_a(p.plum, 0.3 * g));
    }
    hud.rect(x, y, cw, ch, with_a(p.plum, 0.66 + 0.22 * g));
    let line = ((0.1 + 0.1 * g) * u).max(1.0);
    let edge = [
        p.ink[0] + (p.apricot[0] - p.ink[0]) * g,
        p.ink[1] + (p.apricot[1] - p.ink[1]) * g,
        p.ink[2] + (p.apricot[2] - p.ink[2]) * g,
        0.28 + 0.67 * g,
    ];
    border(hud, r, line, edge);
    if g > 0.01 {
        hud.grad_v(x, y, cw, 6.0 * u, with_a(p.rose, 0.22 * g), with_a(p.rose, 0.0));
    }
}

/// Where a card's picture has not come in, or there is none: a wash of the
/// menus' colours picked by the name, with its first letter large and faint,
/// so the card looks meant rather than empty.
pub fn no_picture(hud: &mut Hud, x: f32, y: f32, w: f32, h: f32, name: &str, u: f32) {
    let p = pal();
    let hash = name.bytes().fold(2166136261u32, |a, b| (a ^ b as u32).wrapping_mul(16777619));
    let hues = [p.rose, p.mauve, p.coral, p.apricot];
    let (a, b) = (hues[hash as usize % 4], hues[(hash >> 8) as usize % 4]);
    hud.rect(x, y, w, h, with_a(p.plum, 0.85));
    hud.grad_v(x, y, w, h, with_a(a, 0.22), with_a(b, 0.08));
    hud.grad_h(x, y, w * 0.6, h, with_a(p.plum, 0.35), with_a(p.plum, 0.0));
    let letter: String = name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_ascii_uppercase()).into_iter().collect();
    let t = Type::new(Face::CapsBold, (h * 0.55).min(9.0 * u), 0.0);
    let lw = Hud::measure(t, &letter);
    hud.set(t, (x + (w - lw) * 0.5).round(), (y + (h + t.cap()) * 0.5).round(), Ink::Flat(with_a(p.ink, 0.14)), &letter);
    // A few stars, placed by the name, as on the logo.
    for k in 0..3u32 {
        let r = hash.rotate_left(k * 11);
        let sx = x + w * (0.12 + 0.76 * ((r & 0xff) as f32 / 255.0));
        let sy = y + h * (0.15 + 0.7 * (((r >> 8) & 0xff) as f32 / 255.0));
        hud.star(sx, sy, (0.5 + 0.4 * ((r >> 16) & 3) as f32) * u, with_a(p.apricot, 0.35));
    }
}

/// A card's title, top left inside it; returns where the card goes on under
/// it.
pub fn title(hud: &mut Hud, r: [f32; 4], text: &str, lit: bool, u: f32) -> f32 {
    let p = pal();
    let pad = 2.4 * u;
    let tt = line_type(u, lit);
    let by = r[1] + pad + tt.cap();
    hud.set_lit(tt, r[0] + pad, by, if lit { Ink::Grad(&p.lit) } else { Ink::Flat(p.ink_value) }, 0.8, text);
    by + 2.0 * u
}

/// Where the cards stand: up to `fit` of them in a row across the middle,
/// the picked one always among them. `prev` is the first card shown last
/// time: the row keeps it and scrolls only as far as brings the pick on.
/// Returns the first shown and each shown card's rectangle.
#[allow(clippy::too_many_arguments)]
pub fn row(n: usize, at: usize, prev: usize, fit: usize, card_w: f32, card_h: f32, top: f32, w: f32, u: f32) -> (usize, Vec<[f32; 4]>) {
    let shown = n.min(fit).max(1);
    let at = at.min(n.saturating_sub(1));
    let mut first = prev.min(n.saturating_sub(shown));
    if at < first {
        first = at;
    } else if at >= first + shown {
        first = at + 1 - shown;
    }
    let gap = 3.0 * u;
    let total = card_w * shown as f32 + gap * (shown - 1) as f32;
    let x0 = ((w - total) * 0.5).floor();
    (first, (0..shown).map(|k| [(x0 + k as f32 * (card_w + gap)).floor(), top, card_w, card_h]).collect())
}

/// How many cards of `card_w` fit across the screen, leaving room either
/// side for the arrows.
pub fn fit(card_w: f32, w: f32, u: f32) -> usize {
    ((w - 16.0 * u) / (card_w + 3.0 * u)).floor().max(1.0) as usize
}

/// Hit boxes for `n` cards, the shown ones in `rects` from `first`.
pub fn hits(menu: &mut Menu, n: usize, first: usize, rects: &[[f32; 4]]) {
    menu.hits = (0..n).map(|i| if i >= first && i < first + rects.len() { rects[i - first] } else { [0.0; 4] }).collect();
    menu.minus.clear();
    menu.plus.clear();
    menu.drops.clear();
    menu.track = [0.0; 4];
    menu.thumb = [0.0; 4];
}

/// Lines of `text` wrapped to `width`, set down from `y`, at most `most`.
#[allow(clippy::too_many_arguments)]
pub fn para(hud: &mut Hud, t: Type, x: f32, y: f32, width: f32, pitch: f32, most: usize, ink: [f32; 4], text: &str) -> f32 {
    let mut y = y;
    let lines = Hud::wrap(t, text, width);
    for (k, line) in lines.iter().take(most).enumerate() {
        // Cut short: the last line shown says there was more.
        let cut = k + 1 == most && lines.len() > most;
        let shown = if cut {
            format!("{}...", line.trim_end_matches(|c: char| c == ',' || c == ':' || c == ' '))
        } else {
            line.clone()
        };
        hud.set_lit(t, x, y, Ink::Flat(ink), 0.6, &shown);
        y += pitch;
    }
    y
}

/// Buttons centred in a line at `by`, after the cards in the hit list (the
/// first is item `n`).
pub fn buttons(hud: &mut Hud, menu: &mut Menu, labels: &[&str], n: usize, by: f32, w: f32, u: f32) {
    let bt = button_type(u);
    let bh = button_height(u);
    let widths: Vec<f32> = labels.iter().map(|l| (Hud::measure(bt, l) + 6.4 * u).max(16.0 * u)).collect();
    let gap = 2.2 * u;
    let mut bx = ((w - widths.iter().sum::<f32>() - gap * labels.len().saturating_sub(1) as f32) * 0.5).floor();
    for (k, (l, bw)) in labels.iter().zip(&widths).enumerate() {
        let r = [bx, by, *bw, bh];
        button(hud, r, l, menu.at == n + k, u);
        menu.hits.push(r);
        bx += bw + gap;
    }
}

/// Arrows either side of the row when there are cards off it, each with how
/// many: clicking one moves the pick that way. They are the two items after
/// the cards and `extra` buttons.
pub fn more_marks(hud: &mut Hud, menu: &mut Menu, first: usize, n: usize, extra: usize, rects: &[[f32; 4]], u: f32) {
    let p = pal();
    let at = menu.at;
    let shown = rects.len();
    let (Some(a), Some(b)) = (rects.first(), rects.last()) else {
        menu.hits.extend([[0.0; 4]; 2]);
        return;
    };
    let mid = a[1] + a[3] * 0.5;
    let gt = italic(u, 5.0);
    let ct = Type::new(Face::Caps, 1.15 * u, 0.15);
    let mark = |hud: &mut Hud, x: f32, glyph: &str, more: usize, lit: bool| -> [f32; 4] {
        let ink = with_a(p.apricot, if lit { 1.0 } else { 0.8 });
        let gw = Hud::measure(gt, glyph);
        hud.set_lit(gt, (x - gw * 0.5).round(), (mid + gt.cap() * 0.5).round(), Ink::Flat(ink), 0.8, glyph);
        let words = format!("{more} MORE");
        let ww = Hud::measure(ct, &words);
        hud.set_lit(
            ct,
            (x - ww * 0.5).round(),
            (mid + gt.cap() * 0.5 + 2.4 * u).round(),
            Ink::Flat(with_a(p.ink, if lit { 0.9 } else { 0.6 })),
            0.5,
            &words,
        );
        [x - 3.5 * u, mid - 5.0 * u, 7.0 * u, 10.0 * u]
    };
    let left = if first > 0 { mark(hud, a[0] - 3.5 * u, "\u{2039}", first, at == n + extra) } else { [0.0; 4] };
    let right = if first + shown < n {
        mark(hud, b[0] + b[2] + 3.5 * u, "\u{203a}", n - first - shown, at == n + extra + 1)
    } else {
        [0.0; 4]
    };
    menu.hits.push(left);
    menu.hits.push(right);
}

/// A small label over a value, in a card: "TOP SPEED", "38 PTS".
pub fn fact(hud: &mut Hud, x: f32, y: f32, iw: f32, label: &str, value: &str, u: f32) {
    let p = pal();
    let rt = Type::new(Face::Caps, 1.2 * u, 0.15);
    hud.set_lit(rt, x, y, Ink::Flat(with_a(p.apricot, 0.9)), 0.6, label);
    let vt = italic(u, 1.5);
    let vw = Hud::measure(vt, value);
    hud.set_lit(vt, x + iw - vw, y, Ink::Flat(p.ink_value), 0.6, value);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card_screen(hud: &mut Hud, menu: &mut Menu) {
        hud.clear();
        menu.hits = vec![[100.0, 100.0, 200.0, 120.0], [400.0, 100.0, 200.0, 120.0]];
        hud.rect(110.0, 110.0, 20.0, 20.0, [1.0; 4]);
        hud.rect(410.0, 110.0, 20.0, 20.0, [1.0; 4]);
    }

    /// A screen fades and rises in as it opens and is at rest after; the
    /// picked card lifts over a few frames, and what is in the other stays.
    #[test]
    fn screens_come_in_and_cards_lift() {
        let mut hud = Hud::default();
        let mut menu = Menu::default();
        begin(10.0, true);
        card_screen(&mut hud, &mut menu);
        finish(&mut hud, &menu, 0, true, 10.0);
        assert!(hud.items[0].color[3] < 0.05, "a new screen starts faded");
        assert!(hud.items[0].rect[1] > 110.0, "and low");
        let mut t = 10.0;
        for _ in 0..60 {
            t += 1.0 / 60.0;
            begin(t, false);
            card_screen(&mut hud, &mut menu);
            finish(&mut hud, &menu, 0, true, 10.0);
        }
        assert_eq!(hud.items[0].color[3], 1.0, "at rest after a second");
        assert!((hud.items[0].rect[1] - 105.0).abs() < 0.1, "the picked card lifted: {}", hud.items[0].rect[1]);
        assert_eq!(hud.items[1].rect[1], 110.0, "the other card did not");
        assert!(glow(menu.hits[0], false) > 0.99 && glow(menu.hits[1], true) < 0.01);
    }
}
