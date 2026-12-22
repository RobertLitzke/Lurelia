//! Swim a player across a world's rivers, bank to bank, and say where it
//! sticks: `WORLD=xtabentun cargo test --release -p lur_play
//! swim_across -- --ignored --nocapture`.

use super::{MoveInput, Player};
use crate::world::store::Store;
use glam::{Vec2, Vec3};
use std::time::Duration;

struct NoSink;
impl crate::stream::ChunkSink for NoSink {
    fn upload(&mut self, _origin: Vec3, _scale: f32, _mesh: &crate::mesh::Mesh) -> Option<crate::stream::GpuChunk> {
        None
    }
    fn free(&mut self, _c: &crate::stream::GpuChunk) {}
}

#[test]
#[ignore]
fn swim_across() {
    let name = lur_base::knob::WORLD.get().unwrap_or("xtabentun").to_string();
    crate::worldload::select(&name);
    let world = crate::worldmodels::load(&name, false).expect("world").world.clone();
    let f = &world.f;
    // Each world's own rivers, or a spread of points: the nearest deep water
    // to each is swum, and a point with none near is passed over.
    let sites = match name.as_str() {
        "xtabentun" => "1120,180 560,690 1300,700 1100,720 400,820".to_string(),
        _ => (1..4).flat_map(|x| (1..4).map(move |z| (x, z))).map(|(x, z)| format!("{},{} ", f.size * x as f32 / 4.0, f.size * z as f32 / 4.0)).collect(),
    };
    for site in sites.split_whitespace() {
        let v: Vec<f32> = site.split(',').filter_map(|s| s.parse().ok()).collect();
        // The wet cell nearest the point asked for, and the way across there:
        // square to the current, or the shortest way when the water is still.
        let wet = |q: Vec2| f.wet_now(q.x, q.y).filter(|w| w.level > f.height(q.x, q.y));
        let at = Vec2::new(v[0], v[1]);
        let Some(mid) = (0..60).flat_map(|r| (0..32).map(move |a| (r, a))).map(|(r, a)| at + Vec2::from_angle(a as f32 * 0.19635) * r as f32).find(|&q| wet(q).is_some_and(|w| w.level - f.height(q.x, q.y) > 1.5)) else {
            println!("{site}: no deep water near");
            continue;
        };
        let across = |d: Vec2| (-60..=60).filter(|&k| wet(mid + d * k as f32).is_some()).count();
        let d = (0..16).map(|k| Vec2::from_angle(k as f32 * 0.19635)).min_by_key(|&d| across(d)).unwrap();
        let edge = |s: f32| (1..90).map(|k| mid + d * s * k as f32 * 0.5).find(|&q| wet(q).is_none()).unwrap_or(mid);
        let (a, b) = (edge(-1.0), edge(1.0));
        println!("{site}: {:.0},{:.0} to {:.0},{:.0}, {:.0} m", a.x, a.y, b.x, b.y, a.distance(b));
        for k in 0..=12 {
            let q = a.lerp(b, k as f32 / 12.0);
            println!("   {:5.1} m bed {:.2} water {:?}", a.distance(q), f.height(q.x, q.y), f.wet_now(q.x, q.y).map(|w| (w.level, w.flow)));
        }
        let gen = crate::world::gen::Generator::with_world(world.clone());
        let mut store = Store { height_vox: gen.height_vox, world_vox: gen.world_vox, gravity: world.def.gravity, ..Store::default() };
        let mut streamer = crate::stream::Streamer::new(gen, Default::default(), 128.0, 4);
        streamer.set_smooth(true, Vec3::ZERO);
        streamer.full_box = Some([a.x.min(b.x) - 40.0, a.y.min(b.y) - 40.0, a.x.max(b.x) + 40.0, a.y.max(b.y) + 40.0]);
        let centre = Vec3::new(mid.x, f.height(mid.x, mid.y), mid.y);
        let began = std::time::Instant::now();
        loop {
            streamer.update(centre, Vec3::NEG_Z, &mut NoSink, &mut store, Duration::from_millis(20));
            if streamer.idle() && store.census().0 > 0 {
                break;
            }
            assert!(began.elapsed().as_secs_f32() < 180.0, "did not stream in");
            std::thread::sleep(Duration::from_millis(4));
        }
        for (from, to) in [(a, b), (b, a)] {
            let dir = (to - from).normalize();
            let start = from + dir * 1.5;
            let mut p = Player::new(Vec3::new(start.x, f.height(start.x, start.y) + 1.0, start.y), (-dir.x).atan2(-dir.y));
            let mut ride = crate::ride::Ride::default();
            let input = MoveInput { forward: true, ..Default::default() };
            let (mut best, mut stuck, mut told) = (0.0f32, 0, 0);
            for i in 0..60 * 60 {
                let water = crate::physics::water_at(Some(&world), f.sea_now(), &store, p.pos);
                p.update(&mut ride, &input, &store, f.sea_now(), water, true, 1.0 / 60.0);
                let went = (Vec2::new(p.pos.x, p.pos.z) - from).dot(dir);
                if went > best + 0.02 {
                    (best, stuck) = (went, 0);
                } else {
                    stuck += 1;
                }
                if stuck == 120 && told < 4 {
                    told += 1;
                    println!("  STUCK at {went:.1} m, {:?} swimming {} vel {:?} water {water:?} {:?}", p.pos, p.swimming, p.body.vel, ride.mode);
                    let ahead = p.pos + Vec3::new(dir.x, 0.0, dir.y) * 0.5;
                    for y in (-6..10).rev() {
                        let c = |q: Vec3| (store.cell((q.x * 4.0).floor() as i32, (q.y * 4.0).floor() as i32 + y, (q.z * 4.0).floor() as i32), store.get((q.x * 4.0).floor() as i32, (q.y * 4.0).floor() as i32 + y, (q.z * 4.0).floor() as i32));
                        println!("     {:+.2} here {:?} ahead {:?}", y as f32 * 0.25, c(p.pos), c(ahead));
                    }
                }
                if went > from.distance(to) + 1.0 {
                    println!("  across in {:.1} s", i as f32 / 60.0);
                    break;
                }
                if i == 60 * 60 - 1 {
                    println!("  NOT ACROSS: best {best:.1} m, now {:?}", p.pos);
                }
            }
        }
    }
}
