//! A plan drawn flat, one pixel a metre: districts tinted, streets grey,
//! buildings red, walls brown. For tuning the generator without rendering
//! the world (`VG_TOWN_SKETCH=dir` writes one per `town` event).

use super::graph::seg_foot;
use super::junction::Layout;
use super::{rank, Edge, Ground, Plan, Style};
use crate::world::city::{City, StreetDef};
use crate::world::material::Mat;
use glam::Vec2;

/// The marks the measures put on a sketch: a red dot on each free end, a
/// green one on each court's end, an orange one on each sharp junction.
/// `write` adds a blue one on what stands in each court.
pub fn metric_dots(m: &super::metrics::Metrics) -> Vec<(Vec2, [u8; 3])> {
    let ends = m.ends_at.iter().map(|&(p, _)| (p, [230, 20, 20]));
    let courts = m.courts_at.iter().map(|&p| (p, [30, 170, 60]));
    // Magenta on each disc (a wider street's round end showing).
    let discs = m.discs_at.iter().map(|&p| (p, [220, 40, 220]));
    // Brown at the start of each steep lane left a ramp.
    let steep = m.steep_at.iter().map(|&p| (p, [140, 70, 20]));
    ends.chain(courts).chain(m.sharp_at.iter().map(|&p| (p, [255, 150, 0]))).chain(discs).chain(steep).collect()
}

/// `dots` are drawn last, 3 px in radius, over everything else.
pub fn write(plan: &Plan, ground: &dyn Ground, reach: f32, path: &std::path::Path, dots: &[(Vec2, [u8; 3])]) -> std::io::Result<()> {
    let c = plan.districts.c;
    let n = (reach * 2.0) as usize;
    let lo = c - Vec2::splat(reach);
    let mut px = vec![0u8; n * n * 4];
    let put = |px: &mut Vec<u8>, x: i64, z: i64, col: [u8; 3]| {
        if x >= 0 && z >= 0 && (x as usize) < n && (z as usize) < n {
            let i = (z as usize * n + x as usize) * 4;
            px[i..i + 3].copy_from_slice(&col);
            px[i + 3] = 255;
        }
    };
    for z in 0..n {
        for x in 0..n {
            let p = lo + Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
            let col = if ground.wet(p) {
                [90, 140, 200]
            } else {
                match plan.districts.at(p).map(|d| plan.districts.style(d)) {
                    Some(Style::Maze) => [232, 214, 190],
                    Some(Style::Radial) => [226, 206, 226],
                    Some(Style::Grid) => [214, 222, 236],
                    Some(Style::Suburb) => [214, 236, 206],
                    Some(Style::Village) => [236, 232, 200],
                    Some(Style::Ribbon) => [236, 226, 210],
                    None => [196, 214, 170],
                }
            };
            put(&mut px, x as i64, z as i64, col);
        }
    }
    let fill_disc = |px: &mut Vec<u8>, p: Vec2, r: f32, col: [u8; 3]| {
        let q = p - lo;
        for dz in -(r as i64)..=(r as i64) {
            for dx in -(r as i64)..=(r as i64) {
                if ((dx * dx + dz * dz) as f32) <= r * r {
                    put(px, q.x as i64 + dx, q.y as i64 + dz, col);
                }
            }
        }
    };
    for &(p, r) in &plan.parks {
        fill_disc(&mut px, p, r, [150, 200, 130]);
    }
    for sq in &plan.plazas {
        let reach = sq.r.max(sq.w) + 1.0;
        for dz in -(reach as i64)..=(reach as i64) {
            for dx in -(reach as i64)..=(reach as i64) {
                let p = sq.c + Vec2::new(dx as f32, dz as f32);
                if sq.contains(p, 0.0) {
                    let q = p - lo;
                    put(&mut px, q.x as i64, q.y as i64, [200, 190, 170]);
                }
            }
        }
    }
    for &(a, b) in &plan.piers {
        let n = (a.distance(b) / 0.5) as usize;
        for k in 0..=n {
            let q = a.lerp(b, k as f32 / n.max(1) as f32) - lo;
            for d in -2..=2 {
                put(&mut px, q.x as i64 + d, q.y as i64, [120, 90, 60]);
            }
        }
    }
    let line = |px: &mut Vec<u8>, a: Vec2, b: Vec2, r: f32, col: [u8; 3]| {
        let (l, h) = (a.min(b) - Vec2::splat(r + 1.0) - lo, a.max(b) + Vec2::splat(r + 1.0) - lo);
        for z in l.y.max(0.0) as i64..h.y.min(n as f32) as i64 {
            for x in l.x.max(0.0) as i64..h.x.min(n as f32) as i64 {
                let p = lo + Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
                if seg_foot(a, b, p).0 <= r {
                    put(px, x, z, col);
                }
            }
        }
    };
    // Plan 2 draws the streets as the game will: tapers, pads and arcs,
    // each column asked of the same code (`City::street_at`).
    let drawn = plan.junctions.as_ref().map(|lay| drawn_city(plan, lay));
    match &drawn {
        Some(city) => {
            for z in 0..n {
                for x in 0..n {
                    let p = lo + Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
                    if let Some(col) = street_colour(city.street_at(p.x, p.y)) {
                        put(&mut px, x as i64, z as i64, col);
                    }
                }
            }
        }
        None => {
            for w in plan.ways.iter().filter(|w| w.drawn) {
                for s in w.pts.windows(2) {
                    line(&mut px, s[0], s[1], w.half + w.walk, [200, 200, 200]);
                }
            }
            for w in plan.ways.iter().filter(|w| w.drawn) {
                for s in w.pts.windows(2) {
                    line(&mut px, s[0], s[1], w.half, rank_colour(w.rank));
                }
            }
        }
    }
    // Plan 2: stepped lanes, flights purple with a dark line at each riser
    // and landings pale.
    for st in plan.junctions.iter().flat_map(|lay| lay.steps.iter()) {
        use crate::world::route::stair::Kind;
        for pc in st.pieces.iter().filter(|p| p.stepped()) {
            let flight = matches!(pc.kind, Kind::Flight(_));
            line(&mut px, pc.a, pc.b, st.half, if flight { [120, 80, 160] } else { [200, 180, 220] });
            if let Kind::Flight(n) = pc.kind {
                let len = pc.a.distance(pc.b);
                let (u, g) = ((pc.b - pc.a) / len.max(1e-3), len / n.max(1) as f32);
                let across = Vec2::new(-u.y, u.x) * st.half;
                for i in 0..n {
                    let along = if pc.yb > pc.ya { i as f32 * g } else { (i + 1) as f32 * g };
                    let q = pc.a + u * along;
                    line(&mut px, q - across, q + across, 0.3, [60, 30, 90]);
                }
            }
        }
    }
    // Plan 2: each court's widening in the street's grey with its tree's
    // bed brown, and the paved wedges between sharply meeting streets.
    for ct in plan.courts.iter().filter(|c| c.r > 0.0) {
        fill_disc(&mut px, ct.c, ct.r, [120, 120, 120]);
        if ct.bed > 0.0 {
            fill_disc(&mut px, ct.c, ct.bed, [150, 115, 75]);
        }
    }
    for poly in &plan.wedges {
        let (l, h) = poly.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), &p| (l.min(p), h.max(p)));
        for z in (l.y - lo.y) as i64..=(h.y - lo.y) as i64 {
            for x in (l.x - lo.x) as i64..=(h.x - lo.x) as i64 {
                if super::extent::in_poly(poly, lo + Vec2::new(x as f32 + 0.5, z as f32 + 0.5)) {
                    put(&mut px, x, z, [200, 190, 170]);
                }
            }
        }
    }
    for b in &plan.buildings {
        let poly = &b.poly;
        let (l, h) = poly.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), &p| (l.min(p), h.max(p)));
        for z in (l.y - lo.y) as i64..=(h.y - lo.y) as i64 {
            for x in (l.x - lo.x) as i64..=(h.x - lo.x) as i64 {
                let p = lo + Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
                if super::extent::in_poly(poly, p) {
                    put(&mut px, x, z, [190, 70, 60]);
                }
            }
        }
        for k in 0..poly.len() {
            let (a, bb) = (poly[k], poly[(k + 1) % poly.len()]);
            line(&mut px, a, bb, 0.4, if k == b.front { [255, 230, 80] } else { [110, 40, 35] });
        }
    }
    for p in &plan.paths {
        for s in p.windows(2) {
            line(&mut px, s[0], s[1], 0.7, [175, 140, 95]);
        }
    }
    // Library structures: their turned footprints in purple.
    for s in &plan.sites {
        let h = s.size * 0.5;
        for z in (s.at.y - h.y - lo.y) as i64..(s.at.y + h.y - lo.y) as i64 {
            for x in (s.at.x - h.x - lo.x) as i64..(s.at.x + h.x - lo.x) as i64 {
                put(&mut px, x, z, [120, 60, 150]);
            }
        }
    }
    for b in &plan.boundaries {
        let col = match b.edge {
            Edge::TownWall => [60, 50, 40],
            Edge::FieldWall => [130, 120, 105],
            Edge::Hedge => [60, 100, 50],
            _ => [140, 95, 50],
        };
        for s in b.pts.windows(2) {
            line(&mut px, s[0], s[1], if b.edge == Edge::TownWall { 1.2 } else { 0.5 }, col);
        }
    }
    for &(p, _) in &plan.trees {
        fill_disc(&mut px, p, 1.5, [40, 120, 50]);
    }
    for &(p, col) in dots {
        fill_disc(&mut px, p, 3.0, col);
    }
    // A blue dot on what stands in each court.
    for ct in plan.courts.iter().filter(|c| c.piece) {
        fill_disc(&mut px, ct.c, 2.0, [40, 80, 230]);
    }
    crate::util::save_png(path, n as u32, n as u32, &px)?;
    if let (Some(city), Some(lay)) = (&drawn, &plan.junctions) {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("town_plan.png").replace("_plan.png", "_junctions");
        junction_crops(plan, lay, city, &path.with_file_name(format!("{name}.png")), &path.with_file_name(format!("{name}.txt")))?;
    }
    Ok(())
}

fn rank_colour(r: u8) -> [u8; 3] {
    match r {
        rank::MAIN => [70, 70, 80],
        rank::RING => [90, 90, 110],
        rank::COUNTRY => [150, 130, 100],
        rank::QUAY => [80, 110, 140],
        _ => [120, 120, 120],
    }
}

/// The code a sketch's city gives pavement; a carriageway is its rank + 1.
const PAVEMENT: Mat = 60;

fn street_colour(m: Mat) -> Option<[u8; 3]> {
    match m {
        0 => None,
        PAVEMENT => Some([205, 205, 200]),
        m => Some(rank_colour((m - 1) as u8)),
    }
}

/// The plan's streets laid as a city, each surface coded by its way's rank,
/// for drawing.
fn drawn_city(plan: &Plan, lay: &Layout) -> City {
    let mut defs = Vec::new();
    for (wi, w) in plan.ways.iter().enumerate().filter(|(_, w)| w.drawn) {
        for pc in lay.pieces(wi, w) {
            defs.push(StreetDef {
                pts: pc.pts.iter().map(|p| [p.x, p.y]).collect(),
                width: w.half * 2.0,
                mat: (plan.ways[pc.surface].rank as Mat + 1).to_string(),
                walk: w.walk,
                strip: 0.0,
                halves: pc.widths.iter().map(|x| x.half).collect(),
                walks: pc.widths.iter().map(|x| x.walk).collect(),
                cut: pc.cut,
            });
        }
    }
    let mut city = City::default();
    city.pavement = PAVEMENT;
    city.streets = crate::world::city::streets_from(&defs, |m| m.parse::<Mat>().unwrap_or(1));
    city.pads = lay.pads.iter().map(|p| p.map(|&k| plan.ways[k].rank as Mat + 1)).collect();
    city.index();
    city
}

/// Up to four junctions drawn close, 4 px a metre, 48 m across, two by
/// two: hand-overs first, then four-way crossings, then the biggest pads.
/// Their centres go in the `.txt` beside it, in reading order.
fn junction_crops(plan: &Plan, lay: &Layout, city: &City, png: &std::path::Path, txt: &std::path::Path) -> std::io::Result<()> {
    let handover = |n: &super::junction::Node| n.arms.iter().any(|&(w, _)| lay.ways[w].seam.iter().any(|s| s.is_some()));
    let mut picks: Vec<(Vec2, &str)> = Vec::new();
    let add = |p: Vec2, why: &'static str, picks: &mut Vec<(Vec2, &str)>| {
        if picks.len() < 4 && picks.iter().all(|q| q.0.distance(p) > 40.0) {
            picks.push((p, why));
        }
    };
    for n in lay.nodes.iter().filter(|n| n.pad.is_some() && handover(n)) {
        add(n.at, "hand-over", &mut picks);
    }
    for n in lay.nodes.iter().filter(|n| n.pad.is_some() && n.arms.len() >= 4) {
        add(n.at, "crossing", &mut picks);
    }
    let mut by_reach: Vec<&super::junction::Node> = lay.nodes.iter().filter(|n| n.pad.is_some()).collect();
    by_reach.sort_by(|a, b| b.reach.total_cmp(&a.reach));
    for n in by_reach {
        add(n.at, "junction", &mut picks);
    }
    // Two-arm hand-overs (a taper with no junction) if room is left.
    for n in lay.nodes.iter().filter(|n| n.arms.len() == 2 && handover(n)) {
        add(n.at, "taper", &mut picks);
    }
    let (side, scale) = (48.0f32, 4.0f32);
    let cell = (side * scale) as usize;
    let w = cell * 2;
    let mut px = vec![0u8; w * w * 4];
    let mut notes = String::new();
    for (k, &(c, why)) in picks.iter().enumerate() {
        notes += &format!("{} {:.0},{:.0} {why}\n", k + 1, c.x, c.y);
        let (ox, oz) = ((k % 2) * cell, (k / 2) * cell);
        let near: Vec<&super::Building> = plan
            .buildings
            .iter()
            .filter(|b| b.poly.iter().any(|q| (*q - c).abs().max_element() < side))
            .collect();
        for z in 0..cell {
            for x in 0..cell {
                let p = c - Vec2::splat(side * 0.5) + Vec2::new(x as f32 + 0.5, z as f32 + 0.5) / scale;
                let mut col = street_colour(city.street_at(p.x, p.y)).unwrap_or([170, 196, 140]);
                if near.iter().any(|b| super::extent::in_poly(&b.poly, p)) {
                    col = [190, 70, 60];
                }
                // A thin frame round each crop.
                if x == 0 || z == 0 || x == cell - 1 || z == cell - 1 {
                    col = [30, 30, 30];
                }
                let i = ((oz + z) * w + ox + x) * 4;
                px[i..i + 3].copy_from_slice(&col);
                px[i + 3] = 255;
            }
        }
    }
    // Then every junction: where, its arms' ranks (the through road's
    // first), its reach and its plane, for finding one to look at.
    for nd in lay.nodes.iter().filter(|n| n.pad.is_some()) {
        let mut ranks: Vec<String> = nd.arms.iter().map(|&(w, _)| plan.ways[w].rank.to_string()).collect();
        if let Some((a, b)) = nd.through {
            ranks.insert(0, format!("through {}+{} |", plan.ways[nd.arms[a].0].rank, plan.ways[nd.arms[b].0].rank));
        }
        let (h, g) = nd.plane.unwrap_or((0.0, Vec2::ZERO));
        notes += &format!("junction {:.0},{:.0} arms {} reach {:.1} height {:.1} fall {:.3},{:.3} ground slope {:.3}\n", nd.at.x, nd.at.y, ranks.join(" "), nd.reach, h, g.x, g.y, nd.slope);
    }
    // And every node where one way carries on into another of a
    // different rank, with no junction there.
    for nd in lay.nodes.iter().filter(|n| n.arms.len() == 2) {
        let (a, b) = (&plan.ways[nd.arms[0].0], &plan.ways[nd.arms[1].0]);
        if a.rank != b.rank {
            notes += &format!("carry {:.0},{:.0} ranks {} {} widths {:.1}+{:.1} {:.1}+{:.1}\n", nd.at.x, nd.at.y, a.rank, b.rank, a.half, a.walk, b.half, b.walk);
        }
    }
    std::fs::write(txt, notes)?;
    crate::util::save_png(png, w as u32, w as u32, &px)
}
