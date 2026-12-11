//! The overhead map (notes/UBERWORLD_PLAN.md, "The overhead map"): the whole
//! world, or every tile of an atlas side by side, north up, for looking at.
//! Each tile's picture is its authors' map (world/atlas.rs: biomes, hill
//! shading, rivers, streets, roofs), drawn once at load and kept beside its
//! build cache (`worldmodels::tile_maps`), so opening the map costs only the
//! crop. Over it go the tiles' names, the named areas and places that fit,
//! and the player. The wheel zooms about the mouse, a left drag pans and a
//! right click shows the whole of it again.

use super::Game;
use crate::world::fields::World;
use glam::Vec2;
use lur_ui::hud::Hud;
use std::sync::Arc;

/// How far in the map goes: 1 shows everything.
const MAX_ZOOM: f32 = 12.0;
/// Past every tile: the dark the authors' atlas map leaves there.
const RIM: [u8; 4] = [22, 30, 40, 255];

/// One tile on the map: where it lies, atlas metres, and its picture.
pub struct Tile {
    pub at: Vec2,
    pub size: f32,
    pub world: Arc<World>,
    /// `px` square RGBA; drawn on first use when the load left it empty (a
    /// single world, whose trees are all in hand).
    img: Arc<Vec<u8>>,
    px: usize,
}

impl Tile {
    pub fn new(world: Arc<World>, at: Vec2, img: Arc<Vec<u8>>) -> Self {
        let px = (img.len() / 4).isqrt();
        Self { at, size: world.f.size, world, img, px }
    }

    fn holds(&self, x: f32, z: f32) -> bool {
        x >= self.at.x && z >= self.at.y && x < self.at.x + self.size && z < self.at.y + self.size
    }
}

#[derive(Default)]
pub struct WorldMap {
    pub open: bool,
    tiles: Vec<Tile>,
    /// The view's middle, atlas metres (None: the middle of everything), and
    /// how far in it is.
    pub centre: Option<Vec2>,
    pub zoom: f32,
    /// Where the mouse is, screen pixels, while the map has it.
    pub cursor: Option<(f32, f32)>,
    /// A left drag: where it started on screen, and the view's middle then.
    drag: Option<((f32, f32), Vec2)>,
    /// Where the map was last drawn on screen (x0, y0, side).
    rect: std::cell::Cell<(f32, f32, f32)>,
    /// The page image is up for the view as it is.
    sent: bool,
    /// When the page image last went up, to send at most ten a second.
    sent_at: Option<std::time::Instant>,
}

impl WorldMap {
    pub fn new(tiles: Vec<Tile>) -> Self {
        Self { tiles, zoom: 1.0, ..Default::default() }
    }

    /// The square holding every tile: its north-west corner and side.
    fn whole(&self) -> (Vec2, f32) {
        let lo = self.tiles.iter().fold(Vec2::splat(f32::MAX), |m, t| m.min(t.at));
        let hi = self.tiles.iter().fold(Vec2::splat(f32::MIN), |m, t| m.max(t.at + Vec2::splat(t.size)));
        if self.tiles.is_empty() {
            return (Vec2::ZERO, 1.0);
        }
        let side = (hi - lo).max_element();
        ((lo + hi) * 0.5 - Vec2::splat(side * 0.5), side)
    }

    /// The part of the atlas the map shows now: north-west corner and side.
    pub fn window(&self) -> (Vec2, f32) {
        let (lo, side) = self.whole();
        let span = side / self.zoom.clamp(1.0, MAX_ZOOM);
        let c = self.centre.unwrap_or(lo + Vec2::splat(side * 0.5));
        let c = c.clamp(lo + Vec2::splat(span * 0.5), lo + Vec2::splat(side - span * 0.5));
        (c - Vec2::splat(span * 0.5), span)
    }

    /// The atlas point under a screen point, if it is on the map.
    fn point_at(&self, (sx, sy): (f32, f32)) -> Option<Vec2> {
        let (x0, y0, side) = self.rect.get();
        if side <= 0.0 || sx < x0 || sy < y0 || sx >= x0 + side || sy >= y0 + side {
            return None;
        }
        let (lo, span) = self.window();
        Some(lo + Vec2::new(sx - x0, sy - y0) / side * span)
    }

    /// The page image for the view: each pixel from the tile holding it.
    fn image(&mut self) -> Vec<u8> {
        for t in &mut self.tiles {
            if t.img.is_empty() {
                t.img = Arc::new(crate::world::atlas::image(&t.world, crate::worldmodels::MAP_PX));
                t.px = crate::worldmodels::MAP_PX;
            }
        }
        let px = lur_ui::hud::IMAGE_PX;
        let (lo, span) = self.window();
        let step = span / px as f32;
        let mut img = vec![0u8; px * px * 4];
        let mut last = 0usize;
        for y in 0..px {
            let wz = lo.y + (y as f32 + 0.5) * step;
            for x in 0..px {
                let wx = lo.x + (x as f32 + 0.5) * step;
                // The tile of the pixel before nearly always holds this one.
                let k = if self.tiles.get(last).is_some_and(|t| t.holds(wx, wz)) { Some(last) } else { self.tiles.iter().position(|t| t.holds(wx, wz)) };
                let c = match k {
                    Some(k) => {
                        last = k;
                        let t = &self.tiles[k];
                        let tx = (((wx - t.at.x) / t.size * t.px as f32) as usize).min(t.px - 1);
                        let tz = (((wz - t.at.y) / t.size * t.px as f32) as usize).min(t.px - 1);
                        let i = (tz * t.px + tx) * 4;
                        [t.img[i], t.img[i + 1], t.img[i + 2], 255]
                    }
                    None => RIM,
                };
                img[(y * px + x) * 4..][..4].copy_from_slice(&c);
            }
        }
        img
    }
}

impl Game {
    /// Open or close the overhead map. It takes the page image, which the
    /// ecology map and the scrapbook use too, so it closes the ecology map
    /// and has the scrapbook's page drawn again after.
    pub fn map_toggle(&mut self) {
        let m = &mut self.world_map;
        if m.tiles.is_empty() {
            self.message = Some(("NO MAP OF THIS WORLD".to_string(), 1.5));
            return;
        }
        m.open = !m.open;
        m.sent = false;
        m.drag = None;
        if m.open {
            if self.eco.map {
                self.eco_toggle_map();
            }
        } else {
            self.camera.page_dirty = true;
        }
    }

    /// The map's page image, when the view has changed since the last one.
    pub(super) fn map_image(&mut self) -> Option<Vec<u8>> {
        let m = &mut self.world_map;
        if !m.open || m.sent {
            return None;
        }
        // While the view is moving, at most ten new pictures a second.
        if m.sent_at.is_some_and(|t| t.elapsed().as_secs_f32() < 0.1) {
            return None;
        }
        m.sent = true;
        m.sent_at = Some(std::time::Instant::now());
        Some(m.image())
    }

    /// The mouse moved while the map is open: note it, and pan on a drag.
    pub fn map_mouse_move(&mut self, x: f32, y: f32) {
        let m = &mut self.world_map;
        m.cursor = Some((x, y));
        let Some(((sx, sy), c)) = m.drag else { return };
        let span = m.window().1;
        let side = m.rect.get().2.max(1.0);
        m.centre = Some(c - Vec2::new(x - sx, y - sy) * (span / side));
        m.sent = false;
    }

    /// A mouse button while the map is open: left drags, right shows the
    /// whole map again. True when the map took it.
    pub fn map_mouse_button(&mut self, left: bool, down: bool) -> bool {
        let m = &mut self.world_map;
        if !m.open {
            return false;
        }
        if left {
            m.drag = match (down, m.cursor) {
                (true, Some(c)) if m.point_at(c).is_some() => {
                    let (lo, span) = m.window();
                    Some((c, lo + Vec2::splat(span * 0.5)))
                }
                _ => None,
            };
        } else if down {
            m.zoom = 1.0;
            m.centre = None;
            m.sent = false;
        }
        true
    }

    /// The wheel over the map: in (up) or out about the point under the
    /// mouse, which stays under it.
    pub fn map_wheel(&mut self, d: f32) {
        let m = &mut self.world_map;
        let under = m.cursor.and_then(|c| m.point_at(c).map(|p| (c, p)));
        let (lo, span) = m.window();
        let side = m.whole().1;
        m.zoom = (m.zoom.max(1.0) * 1.25f32.powf(d.clamp(-4.0, 4.0))).clamp(1.0, MAX_ZOOM);
        let new = side / m.zoom;
        let (x0, y0, px) = m.rect.get();
        m.centre = Some(match under {
            Some(((sx, sy), p)) if px > 0.0 => p - (Vec2::new((sx - x0) / px, (sy - y0) / px) - Vec2::splat(0.5)) * new,
            _ => lo + Vec2::splat(span * 0.5),
        });
        m.sent = false;
    }

    /// The map over the whole screen, with its names and the player.
    pub(super) fn build_world_map(&self, hud: &mut Hud, w: f32, h: f32, s: f32) {
        let m = &self.world_map;
        let white = [1.0, 1.0, 1.0, 0.95];
        let dim = [0.85, 0.9, 0.95, 0.8];
        hud.rect(0.0, 0.0, w, h, [0.02, 0.03, 0.04, 0.94]);
        let pad = (16.0 * s).floor();
        let side = (h - 2.0 * pad).min(w - 2.0 * pad).floor();
        let (x0, y0) = (((w - side) * 0.5).floor(), pad);
        m.rect.set((x0, y0, side));
        hud.page(x0, y0, side, side);
        let (lo, span) = m.window();
        let k = side / span;
        let at = |p: Vec2| Vec2::new(x0 + (p.x - lo.x) * k, y0 + (p.y - lo.y) * k);
        let inside = |q: Vec2, a: f32, b: f32| q.x - a >= x0 && q.y >= y0 && q.x + a < x0 + side && q.y + b < y0 + side;

        // Names, biggest first, each only where it fits, clears the names
        // already down and isn't the same name a little way off (a row of
        // cairns, two ends of one trackway).
        let mut taken: Vec<[f32; 4]> = Vec::new();
        let mut said: Vec<(String, Vec2)> = Vec::new();
        let mut name = |hud: &mut Hud, p: Vec2, text: &str, ls: f32, c: [f32; 4], room: f32| -> bool {
            let text = text.replace('_', " ").to_uppercase();
            let text = text.as_str();
            let tw = Hud::text_width(text, ls);
            let th = 9.0 * ls;
            if tw > room {
                return false;
            }
            let q = at(p);
            let r = [q.x - tw * 0.5 - 3.0, q.y - th * 0.5 - 2.0, q.x + tw * 0.5 + 3.0, q.y + th * 0.5 + 2.0];
            if !inside(Vec2::new(q.x, q.y - th * 0.5), tw * 0.5, th) || taken.iter().any(|o| r[0] < o[2] && o[0] < r[2] && r[1] < o[3] && o[1] < r[3]) {
                return false;
            }
            if said.iter().any(|(n, o)| n == text && o.distance(q) < 240.0 * ls) {
                return false;
            }
            said.push((text.to_string(), q));
            taken.push(r);
            hud.label((q.x - tw * 0.5).floor(), (q.y - th * 0.5).floor(), ls, c, text);
            true
        };
        if m.tiles.len() > 1 {
            for t in &m.tiles {
                let label = t.world.def.name.to_uppercase();
                name(hud, t.at + Vec2::splat(t.size * 0.5), &label, s * 2.4, [1.0, 1.0, 1.0, 0.75], t.size * k);
            }
        }
        // The named stretches of ground, largest first, then the places.
        let mut areas: Vec<(f32, Vec2, f32, &str)> = Vec::new();
        for t in &m.tiles {
            for a in &t.world.areas {
                areas.push((a.area_m2, t.at + (a.lo + a.hi) * 0.5, (a.hi.x - a.lo.x) * k, &a.name));
            }
        }
        areas.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, p, room, n) in areas {
            name(hud, p, n, s * 0.85, [1.0, 0.95, 0.8, 0.9], room * 1.2);
        }
        // Single places only once the view is down to a couple of tiles.
        for t in m.tiles.iter().filter(|_| span <= 2400.0) {
            for p in t.world.pois.iter().filter(|p| !p.name.is_empty()) {
                let q = at(t.at + p.pos);
                if !inside(q, 2.0, 2.0) {
                    continue;
                }
                let ls = s * 0.7;
                let up = t.at + p.pos - Vec2::new(0.0, 9.0 * ls / k);
                if name(hud, up, &p.name, ls, [0.95, 0.95, 0.95, 0.85], f32::MAX) {
                    hud.rect(q.x - 2.0, q.y - 2.0, 4.0, 4.0, [0.1, 0.08, 0.05, 0.9]);
                    hud.rect(q.x - 1.0, q.y - 1.0, 2.0, 2.0, [1.0, 0.9, 0.5, 1.0]);
                }
            }
        }

        // The player: a ringed dot and a stalk the way they face.
        let p = self.player.pos;
        let q = at(Vec2::new(p.x, p.z));
        if inside(q, 0.0, 0.0) {
            let f = self.player.forward();
            let d = Vec2::new(f.x, f.z).try_normalize().unwrap_or(Vec2::Y);
            for i in 1..=7 {
                let r = q + d * (i as f32 * 2.0 * s);
                hud.rect(r.x - 1.5, r.y - 1.5, 3.0, 3.0, [1.0, 0.25, 0.2, 1.0]);
            }
            let r = 4.0 * s;
            hud.rect(q.x - r - 1.5, q.y - r - 1.5, 2.0 * r + 3.0, 2.0 * r + 3.0, [0.0, 0.0, 0.0, 0.9]);
            hud.rect(q.x - r, q.y - r, 2.0 * r, 2.0 * r, [1.0, 0.25, 0.2, 1.0]);
        }

        // The key, the scale and where the player is, beside the map.
        let lx = (x0 + side + 14.0 * s).floor();
        if lx + 120.0 * s < w {
            let mut y = y0;
            let line = 11.0 * s;
            hud.label(lx, y, s * 1.6, white, "MAP");
            y += line * 2.2;
            let here = self.here().map(|(w, _)| w.def.name.to_uppercase()).unwrap_or_else(|| "PAST THE EDGE".to_string());
            hud.label(lx, y, s, dim, &format!("YOU ARE IN {here}"));
            y += line;
            hud.label(lx, y, s, dim, &format!("{:.0} M ACROSS, ZOOM {:.1}X", span, m.zoom.max(1.0)));
            y += line * 2.0;
            // A scale bar of a round length about a sixth of the view.
            let want = span / 6.0;
            let mag = 10f32.powf(want.log10().floor());
            let len = [1.0, 2.0, 5.0, 10.0].iter().map(|f| f * mag).filter(|l| *l <= want).last().unwrap_or(mag);
            hud.rect(lx, y, len * k, 3.0, white);
            hud.label(lx + len * k + 6.0, y - 4.0 * s, s, dim, &format!("{len:.0} M"));
            y += line * 2.0;
            for l in [";  CLOSE", "WHEEL  ZOOM", "LEFT DRAG  PAN", "RIGHT CLICK  ALL OF IT"] {
                hud.label(lx, y, s, dim, l);
                y += line;
            }
        }
    }
}
