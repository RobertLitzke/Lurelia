//! A real circuit without the GPU, for tests in this crate (lab.rs) and the
//! race's.

use super::bot::Track;
use crate::world::store::Store;
use glam::Vec3;
use std::time::Duration;

/// The world's circuit streamed in at full detail, and its track.
pub fn open(name: &str) -> (Store, Track) {
    struct NoSink;
    impl crate::stream::ChunkSink for NoSink {
        fn upload(&mut self, _origin: Vec3, _scale: f32, _mesh: &crate::mesh::Mesh) -> Option<crate::stream::GpuChunk> {
            None
        }
        fn free(&mut self, _c: &crate::stream::GpuChunk) {}
    }
    crate::worldload::select(name);
    let loaded = crate::worldmodels::load(name, false).expect("world loads");
    let world = loaded.world.clone();
    let race = world.def.race.clone().expect("the world has a race");
    let circuit = world.circuits.iter().find(|c| c.name == race.circuit).expect("its circuit").clone();
    let track = Track::of(&circuit);
    let gen = crate::world::gen::Generator::with_world(world.clone());
    let mut store = Store {
        height_vox: gen.height_vox,
        world_vox: gen.world_vox,
        gravity: world.def.gravity,
        ..Store::default()
    };
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in &circuit.points {
        b = [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)];
    }
    let pad = 24.0;
    let centre = Vec3::new((b[0] + b[2]) * 0.5, circuit.heights.first().copied().unwrap_or(0.0), (b[1] + b[3]) * 0.5);
    let mut streamer = crate::stream::Streamer::new(gen, Default::default(), 128.0, 4);
    streamer.set_smooth(true, Vec3::ZERO);
    streamer.full_box = Some([b[0] - pad, b[1] - pad, b[2] + pad, b[3] + pad]);
    let mut sink = NoSink;
    let began = std::time::Instant::now();
    loop {
        streamer.update(centre, Vec3::NEG_Z, &mut sink, &mut store, Duration::from_millis(20));
        let (full, _) = store.census();
        if streamer.idle() && full > 0 {
            break;
        }
        assert!(began.elapsed().as_secs_f32() < 180.0, "the circuit did not stream in");
        std::thread::sleep(Duration::from_millis(4));
    }
    (store, track)
}
