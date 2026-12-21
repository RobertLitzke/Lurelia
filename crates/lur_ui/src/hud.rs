//! On-screen text and shapes: a list of instanced quads in pixel coordinates.
//! Text is set from the distance-field atlas in font.rs, so it stays sharp at
//! any size; `text`/`label` keep the old size unit (`s`, pixels per pixel of
//! the original 5x7 font) so callers that lay out with it still fit.

use crate::font::{font, Face, STAR};
use bytemuck::{Pod, Zeroable};

/// A plain filled rectangle.
pub const SOLID: u32 = 127;
/// Draws the image (see IMAGE_PX) over the whole rect instead of a font cell.
pub const MAP: u32 = 1000;
/// Side of the square image glyph MAP shows (a mode's full-screen page,
/// such as a scrapbook page).
pub const IMAGE_PX: usize = 1024;
/// Draws backdrop picture 0 over the whole rect; BACKDROP + 1 draws picture 1.
/// The menus cross-fade screenshots with the two.
pub const BACKDROP: u32 = 1001;
/// The Lurelia logo over the whole rect.
pub const LOGO: u32 = 1003;
/// A cell of the thumbnail sheet over the whole rect: `_pad[0]` is the cell.
/// The menus' cards show world pictures from it.
pub const THUMB: u32 = 1004;
/// The thumbnail sheet: THUMB_COLS x THUMB_ROWS cells of THUMB_W x THUMB_H
/// (16:9), in a THUMB_SHEET square.
pub const THUMB_SHEET: u32 = 2048;
pub const THUMB_W: u32 = 384;
pub const THUMB_H: u32 = 216;
pub const THUMB_COLS: u32 = THUMB_SHEET / THUMB_W;
pub const THUMB_ROWS: u32 = THUMB_SHEET / THUMB_H;
pub const THUMB_CELLS: usize = (THUMB_COLS * THUMB_ROWS) as usize;
/// A glyph from the font atlas: `_pad` holds its cell and edge softness.
pub const TEXT: u32 = 2000;
/// A glyph of the juice layer's lettering, slanted, turned and shaded down
/// its height: `_pad` as for TEXT, and the rest in `color2`, `form` and
/// `span` (`Hud::fancy`).
pub const FANCY: u32 = 2001;
/// A rectangle shading from `color` at the left (GRAD_H) or top (GRAD_V) to
/// the colour packed in `_pad[0]` at the other side.
pub const GRAD_H: u32 = 3000;
pub const GRAD_V: u32 = 3001;
/// Size of each backdrop picture (16:9; menus.rs crops screenshots to fit).
pub const BACKDROP_W: u32 = 1920;
pub const BACKDROP_H: u32 = 1080;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct HudInst {
    pub rect: [f32; 4],
    pub color: [f32; 4],
    pub glyph: u32,
    pub _pad: [u32; 3],
    /// FANCY only, zero for the rest. The colour at the capitals' feet
    /// (`color` is at their heads).
    pub color2: [f32; 4],
    /// Pixels it is grown by all round, its slant, how far it is turned
    /// about its middle (radians), and how far down the rect the baseline is.
    pub form: [f32; 4],
    /// How far down from the capitals' heads (0) to their feet (1) the
    /// rect's top and bottom are.
    pub span: [f32; 4],
}

impl HudInst {
    const ZERO: HudInst = HudInst { rect: [0.0; 4], color: [0.0; 4], glyph: 0, _pad: [0; 3], color2: [0.0; 4], form: [0.0; 4], span: [0.0; 4] };
}

/// One pass of a line of lettering: its type, how far it slants, and how
/// many pixels its letters are grown by (an outline; 0 for the letters
/// themselves).
#[derive(Clone, Copy, Debug)]
pub struct Fancy {
    pub t: Type,
    pub slant: f32,
    pub grow: f32,
}

/// How one letter of it is drawn: how far off its place, its size against
/// its own, how far it is turned, and its colours at its head and its feet.
/// `alpha` is for whoever picks the colours.
#[derive(Clone, Copy, Debug)]
pub struct Letter {
    pub dx: f32,
    pub dy: f32,
    pub scale: f32,
    pub angle: f32,
    pub alpha: f32,
    pub top: [f32; 4],
    pub bottom: [f32; 4],
}

impl Default for Letter {
    fn default() -> Self {
        Letter { dx: 0.0, dy: 0.0, scale: 1.0, angle: 0.0, alpha: 1.0, top: [1.0; 4], bottom: [1.0; 4] }
    }
}

/// How a run of text is set: face, size in pixels per em, and extra letter
/// spacing in ems.
#[derive(Clone, Copy, Debug)]
pub struct Type {
    pub face: Face,
    pub size: f32,
    pub track: f32,
}

impl Type {
    pub fn new(face: Face, size: f32, track: f32) -> Type {
        Type { face, size, track }
    }

    /// Capital height in pixels.
    pub fn cap(&self) -> f32 {
        font().face(self.face).cap * self.size
    }
}

/// Text colour: one colour, or a gradient left to right across the run.
#[derive(Clone, Copy)]
pub enum Ink<'a> {
    Flat([f32; 4]),
    Grad(&'a [[f32; 4]]),
}

/// The old font's size unit: the em and letter spacing that keep a line about
/// as wide and as tall as it was.
fn old_type(s: f32) -> Type {
    Type::new(Face::Caps, 8.2 * s, 0.03)
}

/// The frame-stats panel's monospace type, at about the old font's height.
fn mono_type(s: f32) -> Type {
    Type::new(Face::Mono, 8.0 * s, 0.0)
}

fn pack_rgba(c: [f32; 4]) -> u32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    b(c[0]) | b(c[1]) << 8 | b(c[2]) << 16 | b(c[3]) << 24
}

#[derive(Default)]
pub struct Hud {
    pub items: Vec<HudInst>,
}

/// `c` with its alpha replaced by `a`.
pub fn with_a(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

impl Hud {
    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        self.items.push(HudInst {
            rect: [x, y, w, h],
            color,
            glyph: SOLID,
            _pad: [0; 3],
            ..HudInst::ZERO
        });
    }

    /// A rectangle shading from `a` at the left to `b` at the right.
    pub fn grad_h(&mut self, x: f32, y: f32, w: f32, h: f32, a: [f32; 4], b: [f32; 4]) {
        self.items.push(HudInst {
            rect: [x, y, w, h],
            color: a,
            glyph: GRAD_H,
            _pad: [pack_rgba(b), 0, 0],
            ..HudInst::ZERO
        });
    }

    /// A rectangle shading from `a` at the top to `b` at the bottom.
    pub fn grad_v(&mut self, x: f32, y: f32, w: f32, h: f32, a: [f32; 4], b: [f32; 4]) {
        self.items.push(HudInst {
            rect: [x, y, w, h],
            color: a,
            glyph: GRAD_V,
            _pad: [pack_rgba(b), 0, 0],
            ..HudInst::ZERO
        });
    }

    /// The CPU-drawn page image (render/mod.rs `upload_map`) over the rect.
    pub fn page(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.items.push(HudInst {
            rect: [x, y, w, h],
            color: [1.0; 4],
            glyph: MAP,
            _pad: [0; 3],
            ..HudInst::ZERO
        });
    }

    /// Backdrop picture `slot` (0 or 1) over the rect, faded by `alpha`.
    pub fn backdrop(&mut self, slot: usize, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
        self.items.push(HudInst {
            rect: [x, y, w, h],
            color: [1.0, 1.0, 1.0, alpha],
            glyph: BACKDROP + slot as u32,
            _pad: [0; 3],
            ..HudInst::ZERO
        });
    }

    /// Thumbnail `cell` over the rect, faded by `alpha`.
    pub fn thumb(&mut self, cell: usize, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
        self.thumb_part(cell, x, y, w, h, alpha, [0.0, 0.0, 1.0, 1.0]);
    }

    /// Part of thumbnail `cell` over the rect: `part` is its left, top,
    /// right and bottom as fractions of the cell. A narrow part fills a
    /// portrait rect from a 16:9 picture without stretching it.
    #[allow(clippy::too_many_arguments)]
    pub fn thumb_part(&mut self, cell: usize, x: f32, y: f32, w: f32, h: f32, alpha: f32, part: [f32; 4]) {
        self.items.push(HudInst {
            rect: [x, y, w, h],
            color: [1.0, 1.0, 1.0, alpha],
            glyph: THUMB,
            _pad: [cell as u32, 0, 0],
            span: part,
            ..HudInst::ZERO
        });
    }

    /// The logo with its top-left at (x, y), `w` pixels wide.
    pub fn logo(&mut self, x: f32, y: f32, w: f32, alpha: f32) {
        let (lw, lh) = crate::font::logo_size();
        let h = w * lh as f32 / lw as f32;
        self.items.push(HudInst {
            rect: [x, y, w, h],
            color: [1.0, 1.0, 1.0, alpha],
            glyph: LOGO,
            _pad: [0; 3],
            ..HudInst::ZERO
        });
    }

    /// One atlas glyph; `soft` > 0 grows and blurs it by that many pixels
    /// (for halos behind text).
    fn glyph(&mut self, ch: char, face: Face, size: f32, x: f32, baseline: f32, color: [f32; 4], soft: f32) {
        let f = font();
        let g = f.face(face).glyph(ch);
        if g.cell[2] == 0 {
            return;
        }
        let k = size / f.em;
        self.items.push(HudInst {
            rect: [x + g.ox * k, baseline + g.oy * k, g.cell[2] as f32 * k, g.cell[3] as f32 * k],
            color,
            glyph: TEXT,
            _pad: [g.cell[0] as u32 | (g.cell[1] as u32) << 16, g.cell[2] as u32 | (g.cell[3] as u32) << 16, soft.to_bits()],
            ..HudInst::ZERO
        });
    }

    /// Width of `text` set in `t`, without spacing after the last letter.
    pub fn measure(t: Type, text: &str) -> f32 {
        let f = font();
        let face = f.face(t.face);
        let k = t.size / f.em;
        let mut w = 0.0;
        let mut n = 0;
        for ch in text.chars() {
            w += face.glyph(ch).adv * k;
            n += 1;
        }
        w + t.track * t.size * (n.max(1) - 1) as f32
    }

    /// Break `text` into lines no wider than `width`, set in `t`. A word
    /// wider than the width gets a line to itself rather than being cut.
    pub fn wrap(t: Type, text: &str, width: f32) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && Self::measure(t, &next) > width {
                out.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = next;
            }
        }
        if !line.is_empty() {
            out.push(line);
        }
        out
    }

    fn run(&mut self, t: Type, x: f32, baseline: f32, ink: Ink, soft: f32, text: &str) -> f32 {
        let f = font();
        let face = f.face(t.face);
        let k = t.size / f.em;
        let total = Self::measure(t, text).max(1.0);
        let mut cx = x;
        for ch in text.chars() {
            let adv = face.glyph(ch).adv * k;
            let color = match ink {
                Ink::Flat(c) => c,
                Ink::Grad(stops) => {
                    // The stop colour at the middle of this letter.
                    let u = ((cx + adv * 0.5 - x) / total).clamp(0.0, 1.0) * (stops.len() - 1) as f32;
                    let i = (u.floor() as usize).min(stops.len().saturating_sub(2));
                    let fr = u - i as f32;
                    let (a, b) = (stops[i], stops[(i + 1).min(stops.len() - 1)]);
                    std::array::from_fn(|j| a[j] + (b[j] - a[j]) * fr)
                }
            };
            if ch != ' ' {
                self.glyph(ch, t.face, t.size, cx, baseline, color, soft);
            }
            cx += adv + t.track * t.size;
        }
        cx - x - t.track * t.size
    }

    /// One pass over `text` with its left at `x`: each letter drawn as
    /// `letter` says, given its number.
    pub fn fancy(&mut self, f: Fancy, x: f32, baseline: f32, text: &str, letter: impl Fn(usize) -> Letter) {
        let fo = font();
        let face = fo.face(f.t.face);
        let k = f.t.size / fo.em;
        let cap = f.t.cap().max(1.0);
        let mut pen = x;
        for (i, ch) in text.chars().enumerate() {
            let g = face.glyph(ch);
            let l = letter(i);
            if g.cell[2] != 0 && l.top[3].max(l.bottom[3]) > 0.004 {
                let (w, h) = (g.cell[2] as f32 * k, g.cell[3] as f32 * k);
                let (ox, oy) = (g.ox * k, g.oy * k);
                // Grown about the middle of its capital height.
                let (mx, my) = (pen + g.adv * k * 0.5, baseline - cap * 0.5);
                let s = l.scale;
                let left = mx + (pen + ox - mx) * s + l.dx;
                let top = my + (baseline + oy - my) * s + l.dy;
                self.items.push(HudInst {
                    rect: [left, top, w * s, h * s],
                    color: l.top,
                    glyph: FANCY,
                    _pad: [g.cell[0] as u32 | (g.cell[1] as u32) << 16, g.cell[2] as u32 | (g.cell[3] as u32) << 16, 0],
                    color2: l.bottom,
                    form: [f.grow * s, f.slant, l.angle, -oy * s],
                    span: [1.0 + oy / cap, 1.0 + (oy + h) / cap, 0.0, 0.0],
                });
            }
            pen += g.adv * k + f.t.track * f.t.size;
        }
    }

    /// Set `text` with its baseline at `baseline`; returns the width.
    pub fn set(&mut self, t: Type, x: f32, baseline: f32, ink: Ink, text: &str) -> f32 {
        self.run(t, x, baseline, ink, 0.0, text)
    }

    /// A soft dark halo behind text set at the same place, so it reads over
    /// bright ground without a box. `alpha` is the halo's strength.
    pub fn halo(&mut self, t: Type, x: f32, baseline: f32, alpha: f32, text: &str) {
        let soft = (t.size * 0.18).max(1.5);
        self.run(t, x, baseline, Ink::Flat([0.03, 0.02, 0.03, alpha]), soft, text);
    }

    /// Halo, then the text.
    pub fn set_lit(&mut self, t: Type, x: f32, baseline: f32, ink: Ink, halo: f32, text: &str) -> f32 {
        self.halo(t, x, baseline, halo, text);
        self.set(t, x, baseline, ink, text)
    }

    /// The four-point star centred on (cx, cy), `size` pixels across.
    pub fn star(&mut self, cx: f32, cy: f32, size: f32, color: [f32; 4]) {
        self.glyph(STAR, Face::Caps, size, cx, cy, color, 0.0);
    }

    /// Text in the in-game face with its top-left at (x, y); `s` is the old
    /// font's pixels per pixel. Returns the width drawn.
    pub fn text(&mut self, x: f32, y: f32, s: f32, color: [f32; 4], text: &str) -> f32 {
        let t = old_type(s);
        self.set(t, x, y + 6.4 * s, Ink::Flat(color), text)
    }

    pub fn text_width(text: &str, s: f32) -> f32 {
        Self::measure(old_type(s), text)
    }

    /// Text with a soft dark halo, readable on any background.
    pub fn label(&mut self, x: f32, y: f32, s: f32, color: [f32; 4], text: &str) -> f32 {
        let t = old_type(s);
        self.halo(t, x, y + 6.4 * s, color[3] * 0.5, text);
        self.text(x, y, s, color, text)
    }

    /// `label` in the monospace face, for columns of numbers.
    pub fn mono_label(&mut self, x: f32, y: f32, s: f32, color: [f32; 4], text: &str) -> f32 {
        let t = mono_type(s);
        self.halo(t, x, y + 6.4 * s, color[3] * 0.5, text);
        self.set(t, x, y + 6.4 * s, Ink::Flat(color), text)
    }

    pub fn mono_width(text: &str, s: f32) -> f32 {
        Self::measure(mono_type(s), text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Old-unit text stays within about a third of the 5x7 font's width, so
    /// layouts built on it still fit.
    #[test]
    fn old_unit_width_is_close() {
        let s = 2.0;
        let line = "CLICK SHUTTER   RIGHT CLICK FRAME   WHEEL ZOOM";
        let old = line.chars().count() as f32 * 6.0 * s;
        let new = Hud::text_width(line, s);
        assert!(new > old * 0.7 && new < old * 1.35, "old {old} new {new}");
    }

    #[test]
    fn measure_matches_set() {
        let mut h = Hud::default();
        let t = Type::new(Face::Italic, 30.0, 0.02);
        let w = h.set(t, 10.0, 50.0, Ink::Flat([1.0; 4]), "Glassfall");
        assert!((w - Hud::measure(t, "Glassfall")).abs() < 0.01);
        assert_eq!(h.items.len(), 9);
    }
}
