//! The renderer. Terrain is one big buffer of packed quads that the vertex shader
//! expands; each frame the CPU culls chunks and face directions, writes indirect
//! draw arguments, and the whole terrain goes out in one multi-draw call per pass.

pub mod adapt;
pub mod daylight;
pub mod exp;
pub mod foliage;
pub mod horizon;
pub mod particles;
pub mod recipes;
pub mod shaders;
pub mod signs;
pub mod sprite_litter;
pub mod sprite_plants;
pub mod sprite_tex;
pub mod texopts;
pub mod texsets;
pub mod textures;
use lur_render::occlusion;
pub use lur_scene::{lamps, overlay};
pub use lur_ui::{font, hud};

use crate::mesh::Mesh;
use crate::stream::{ChunkSink, GpuChunk, Streamer};
use crate::world::material::{self, Mat, IDS};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
pub use crate::world::grade::{self, Grade};
use hud::Hud;
use lur_render::alloc::RangeAlloc;
use lur_render::cull::aabb_in_frustum;
pub use lur_render::cull::{frustum_planes, sphere_in_frustum};
pub use lur_render::gpu::{read_texture, Gpu};
use lur_render::gpu::{bgl_entry, pipeline, shader, storage_ro, tex_ty, uniform, PipeDesc, DEPTH, HDR};
use lur_render::pass::full_screen;
use lur_render::prof::{FrameTimer, GpuCounts, GpuProf};
use lur_render::{draw_main, draw_shadows, Feature, Frame, HudPass, SceneTargets, ShadowJob, ShadowMaps, ShadowView, Step};
use std::time::Instant;
use wgpu::util::DeviceExt;

/// Most terrain quads (16 bytes each) the buffer may hold: 1 GiB. The real size is
/// this or what the device allows, whichever is less (`quad_capacity`). 256 MB was
/// full at the spawn of a dense 6.4 km city world, and chunks loaded after that were dropped.
pub const MAX_QUADS: u32 = 64 * 1024 * 1024;

/// Quads the terrain buffer holds on this device.
fn quad_capacity(device: &wgpu::Device) -> u32 {
    let l = device.limits();
    let bytes = l.max_buffer_size.min(l.max_storage_buffer_binding_size as u64);
    (bytes / 16).min(MAX_QUADS as u64) as u32
}
pub const MAX_SLOTS: u32 = 65536;
/// Cells across the mist map (see `set_mist`).
pub const MIST_N: u32 = 256;
/// Every loaded model's quads, stored once (16 bytes each). Raised from 1 << 18 when
/// creatures moved to finer voxels (docs/CREATURES.md "Model resolution and decimation").
pub const MAX_ENTITY_QUADS: u32 = 1 << 20;
pub const MAX_INSTANCES: u32 = 8192;
/// Side of the site map (`set_site`): how lush the ground grows, for its colour.
pub const SITE_N: u32 = 256;

/// Most river surface cells a world can draw (one quad per 1 m cell).
pub const RIVER_CAP: usize = 1 << 18;
/// Pieces of spray (mist puffs and droplets) per waterfall; vs_spray in
/// scene.wgsl splits them.
const SPRAY: u32 = 96;

/// Vertices along a side of the open sea's mesh when it has a swell
/// (`vs_water`, `SEA_GRID` in scene.wgsl is the same).
pub const SEA_GRID: u32 = 192;

/// Most waterfalls a world can throw spray from.
pub const SPRAY_CAP: usize = 4096;
const MAX_DRAWS: u64 = MAX_SLOTS as u64 * 6 + MAX_SLOTS as u64 * 9 + MAX_SLOTS as u64;

/// Quads (terrain and sprites) are drawn indexed, four vertices each, with one
/// shared index buffer of (0, 1, 2) (0, 2, 3) patterns and each draw's start as
/// its base vertex. Drawn as six separate vertices each, every corner but one
/// pair ran the vertex shader twice; terrain is bound by vertex work.
const QUAD_INDEX: u32 = 1 << 17;

/// One indirect indexed draw: index count, instances, first index, base vertex,
/// first instance.
type Draw = [u32; 5];

/// Put draws in near-to-far order, so the depth test can reject what is
/// behind them before shading. Sorting ten thousand of them outright cost
/// 0.34 ms a frame; counting them into buckets four metres deep gives the
/// same order as far as the depth test can tell, in two passes. The key each
/// draw carries is its squared distance from the camera.
fn near_to_far(src: &mut Vec<(f32, Draw, u32)>, scratch: &mut Vec<(f32, Draw, u32)>) {
    /// Buckets, and how deep each is in metres: 2 km of them.
    const N: usize = 512;
    const DEPTH: f32 = 4.0;
    if src.len() < 256 {
        src.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        return;
    }
    let at = |d2: f32| ((d2.sqrt() * (1.0 / DEPTH)) as usize).min(N - 1);
    let mut start = [0u32; N];
    for (d, _, _) in src.iter() {
        start[at(*d)] += 1;
    }
    let mut sum = 0;
    for c in start.iter_mut() {
        let n = *c;
        *c = sum;
        sum += n;
    }
    scratch.clear();
    scratch.resize(src.len(), (0.0, [0; 5], 0));
    for e in src.iter() {
        let b = at(e.0);
        scratch[start[b] as usize] = *e;
        start[b] += 1;
    }
    std::mem::swap(src, scratch);
}

/// The draw for `n` quads from quad `start` of the terrain buffer.
/// Whether whole columns are thrown out before their chunks are walked
/// (VOXEL_COLUMN_CULL=0 turns it off).
fn column_cull() -> bool {
    !lur_base::knob::VOXEL_COLUMN_CULL.off()
}

fn qdraw(n: u32, start: u32) -> Draw {
    debug_assert!(n <= QUAD_INDEX);
    [n.min(QUAD_INDEX) * 6, 1, 0, start * 4, 0]
}

/// The painted moss's rule before a world sets one (`set_moss`): no shade by
/// facing and the materials' shares as written.
const NO_MOSS_RULE: [f32; 4] = [0.0, -1.0, 0.0, 1.0];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    /// The engine's own numbers, which its shaders read. In Lurelia `fog` is
    /// the density, the sea's surface, 1 under water and the world's size,
    /// and `style.x` is 1 for the calm style.
    frame: Frame,
    box_min: [f32; 4],
    box_max: [f32; 4],
    /// rgb = light the air scatters toward the viewer near the sun, w = how much.
    glow: [f32; 4],
    /// xyz = toward the real sun (the key light may be the moon), w = night.
    air_sun: [f32; 4],
    /// x = biome mist multiplier, y = mist everywhere, z = mist height (m), w = 1 if any.
    mist: [f32; 4],
    /// Water colours, linear: world shallow, deep, then two alternates
    /// (shallow, deep); w = 1 where set. The mist map's b and a hold each
    /// alternate's share.
    water: [[f32; 4]; 6],
    /// x = how many lamps are in the lamp buffer this frame (lur_scene/src/lamps.rs);
    /// y = 1 while the polish map has marks (polish.rs);
    /// z = the sun's azimuth in the skyline map's layers (horizon.rs);
    /// w = the hour, for the lamps that go out at one.
    lamps: [f32; 4],
    /// The weather (world/weather.rs `Sky::uniform`): x = cloud cover added
    /// to the deck, y = rain, z = snow, w = the wind's multiplier.
    weather: [f32; 4],
    /// The season (world/season.rs `Phase::uniform`): xyz = the multiply on
    /// every green thing, w = how far the grass has gone over to straw.
    /// Summer is 1, 1, 1, 0 and moves nothing.
    season: [f32; 4],
    /// The northern lights (world/aurora.rs `uniform`): x = brightness,
    /// y = how far overhead, z = the night's layout. All zero on most worlds.
    aurora: [f32; 4],
    /// Under water (docs/UNDERWATER.md): x = the water surface over the
    /// camera (the sea's when it is not under), y = visibility in metres,
    /// z = sunlight falloff per metre of depth, w = 1 under inland water.
    under: [f32; 4],
    /// x = snow on upward faces, 0 to 1 (`FrameParams::snow_cover`);
    /// y = 1 for a map in space (`FrameParams::space`);
    /// z = rime in the creatures' coats (`FrameParams::frost_coats`);
    /// w = 1 to take the snow on upward faces from the site map's g
    /// instead of x (`set_tile_snow`).
    snow: [f32; 4],
    /// The EDIT page's platform (`FrameParams::studio`): x, z of its middle,
    /// half its side with the bank, w = 1 while it is laid.
    studio: [f32; 4],
    /// What the weather has left on the ground (`FrameParams::damp`): x =
    /// wet, y = standing water, z = frost in shade, w = frost in sun.
    damp: [f32; 4],
    /// Lightning (`FrameParams::bolt`): where it comes to ground, its seed,
    /// how bright it is now.
    bolt: [f32; 4],
    /// The tide (world/tide.rs): x = how far the sea has fallen from high
    /// water, y = the range, z = high water, w = 1 with a tide.
    tide: [f32; 4],
    /// The surf (world/surf.rs): x = breaker height on a fair day, y = wave
    /// length, z = period, w = 1 with surf.
    surf: [f32; 4],
    /// The swell (world/surf.rs): x, z = the way it runs, z = crest to
    /// trough on a fair day, w = the longest wave's length; z = 0 for none.
    swell: [f32; 4],
    /// The EXPERIMENTS switches (render/exp.rs), slot i at [i / 4][i % 4].
    exp: [[f32; 4]; exp::SLOTS / 4],
    /// The baked cloud shadow (`CloudMap`): where its corner lies in the
    /// drifting cloud field, how wide it is, 1 once baked.
    cloud_map: [f32; 4],
    /// x = where full detail ends, y = where the 50 cm ring ends (m);
    /// z = the cross-fades' clock now, w = how long one takes (s).
    levels: [f32; 4],
    /// The painted moss's rule (`set_moss`, world/moss.rs `uniform`): xy
    /// the shadiest facing (x, z), z the shade-by-facing strength, w what
    /// a material's painted share is multiplied by.
    moss: [f32; 4],
    /// The cave the camera is in (`FrameParams::cave`, world/cave.rs):
    /// [fill rgb times its level, how far in 0 to 1], [fog rgb, fog per
    /// metre], [floor lift, wet, occlusion strength, exposure]. All zero outside.
    cave: [[f32; 4]; 3],
    /// The lantern the player carries (`FrameParams::lantern`).
    lantern: [[f32; 4]; 2],
    /// Holes in the land the sun reaches down (`FrameParams::openings`).
    openings: [[f32; 4]; 2 * OPENINGS],
}

/// How many skylights and shafts the scene shader is told of: the nearest
/// to the camera (`FrameParams::openings`).
pub const OPENINGS: usize = 8;

/// The cloud shadow's field baked into a texture, so the land reads one
/// texel for its cloud shadow instead of four octaves of noise (0.25-0.5 ms
/// from the air at 1440p). The field only drifts, so the bake is laid out in the
/// drifting frame and holds while the camera and the drift stay inside the
/// middle half of it; then it is baked again round where they are.
pub const CLOUD_MAP_N: u32 = 1024;
pub const CLOUD_MAP_M: f32 = 4096.0;
// The shader's own (scene.wgsl): the cloud plane's height and the drift.
const CLOUD_Y: f32 = 900.0;

/// The sky's colour by direction, baked every frame, so the haze in front
/// of a terrain pixel reads one texel instead of working the sky out
/// (common.wgsl `haze_sky`; 0.2 to 0.4 ms at 1440p). The way round runs
/// across and the height up, with the rows gathered at the horizon
/// (`sky_map_uv`); an odd height puts the horizon on a row's centre.
pub const SKY_MAP_W: u32 = 512;
pub const SKY_MAP_H: u32 = 129;

struct SkyMap {
    view: wgpu::TextureView,
    pipe: wgpu::RenderPipeline,
    /// What the sky's colour reads besides the frame: the scene's sampler
    /// and the look's strips and knobs, at their places in the scene's group.
    bg: wgpu::BindGroup,
}

struct CloudMap {
    tex: wgpu::Texture,
    pipe: wgpu::RenderPipeline,
    /// The corner baked, or None.
    at: Option<[f32; 2]>,
}

impl CloudMap {
    /// Where the camera's own patch of shadow falls in the drifting field.
    fn centre(cam: Vec3, sun: Vec3, time: f32) -> [f32; 2] {
        let up = (CLOUD_Y - cam.y).max(0.0) / sun.y.max(0.05);
        [cam.x + sun.x * up + 311.0 + time * 2.0, cam.z + sun.z * up - 97.0 + time * 0.7]
    }

    /// The corner to bake at this frame, if the last bake no longer covers
    /// the middle of what is seen.
    fn rebake(&self, cam: Vec3, sun: Vec3, time: f32) -> Option<[f32; 2]> {
        let c = Self::centre(cam, sun, time);
        let half = CLOUD_MAP_M * 0.5;
        match self.at {
            Some([x, z]) if (c[0] - x - half).abs() < CLOUD_MAP_M * 0.25 && (c[1] - z - half).abs() < CLOUD_MAP_M * 0.25 => None,
            _ => Some([c[0] - half, c[1] - half]),
        }
    }
}

pub use crate::world::drawn::{map_side, Instance, ModelMeshes, RiverQuad, ScreenFx, Spray, FIXED_SLOTS, GLASS, HEIGHTS_N};
pub use crate::world::{plates, polish};
pub use crate::world::look::{look, Look, Style};

/// Everything about the camera and scene the renderer needs for one frame.
/// Screen-space reflections in standing water (post.wgsl `mirror`):
/// VOXEL_SSR=0 turns them off for a comparison.
fn reflections_on() -> bool {
    !lur_base::knob::VOXEL_SSR.off()
}

/// One atlas tile's own light and water, which the renderer blends by
/// where the camera stands (`set_tiles`).
#[derive(Clone, Debug)]
pub struct TileEnv {
    /// The tile's north-west corner and side, in metres.
    pub at: glam::Vec2,
    pub size: f32,
    /// The look and grade of each style, in `Style` order.
    pub looks: Vec<(Look, Grade)>,
    pub under: crate::world::fields::Underwater,
    /// As `set_tide` and `set_surf` take them: 0 and zeros for none.
    pub tide: f32,
    pub surf: [f32; 4],
    pub swell: [f32; 4],
}

pub use crate::world::drawn::SEAM_BAND;

pub struct FrameParams<'a> {
    pub view: Mat4,
    pub proj: Mat4,
    pub cam_pos: Vec3,
    pub cam_fwd: Vec3,
    pub time: f32,
    pub underwater: bool,
    /// The open sea's surface now: high water (`set_world`) less the tide
    /// (world/tide.rs).
    pub sea: f32,
    /// The water surface over the camera (the sea level when it is dry).
    pub water_level: f32,
    pub highlight: Option<(Vec3, Vec3)>,
    /// Lines a mode draws into the world this frame (overlay.rs).
    pub overlay: &'a overlay::Overlay,
    /// A race's polished racing line, every mark so far (polish.rs).
    pub polish: &'a polish::Marks,
    /// Sign boards and lettering near the camera (plates.rs).
    pub plates: &'a plates::Plates,
    /// Prints and trampled grass (creatures/sign.rs, signs.rs).
    pub marks: &'a crate::creatures::sign::Marks,
    /// Dust, splashes, chips and falling leaves (fx/ packs them, particles.rs draws them).
    pub particles: &'a dyn lur_scene::particles::ParticleSource,
    /// The point lights near the camera (lamps.rs), for roofed places.
    pub lamps: &'a lamps::Lamps,
    /// Entity instances, sorted by model index.
    pub entities: &'a [(usize, Instance)],
    pub shadows: bool,
    /// Creatures drawn as their decimated meshes rather than voxels
    /// (`Settings::smooth_creatures`).
    pub decimated: bool,
    /// Feather cards on faceted animals (`Settings::feathers`): off, models
    /// with `ModelMeshes::cards` draw nothing.
    pub feathers: bool,
    pub style: Style,
    /// Sloped ground and rounded trees: tilted quads can face away from their
    /// direction, so they are drawn whenever they might show.
    pub slopes: bool,
    /// The juice layer's part of the post pass: blur, streaks, fringes and
    /// the edges' colour.
    pub screen: ScreenFx,
    /// Time of day in hours (see daylight.rs).
    pub hour: f32,
    /// The weather (world/weather.rs): the light, the cloud deck, the haze,
    /// the wind and the falling rain or snow.
    pub sky: crate::world::weather::Sky,
    /// The season (world/season.rs): the palette, and the colour of every
    /// growing thing.
    pub season: crate::world::season::Phase,
    /// How much snow lies on whatever faces up (tree tops, ledges, roofs),
    /// 0 to 1: the season's lying snow, or a snowbound world's own floor.
    pub snow_cover: f32,
    /// In an atlas, `snow_cover` for each tile (`set_tiles` order), which
    /// then decides it place by place (`Renderer::set_tile_snow`); empty
    /// for a single world.
    pub tile_snow: Vec<f32>,
    /// Rime in every creature's coat, 0 to 1 (world.json `frost_coats`).
    pub frost_coats: f32,
    /// What the weather has left on the ground (world/damp.rs `uniform`):
    /// wet, standing water, frost in shade, frost in sun.
    pub damp: [f32; 4],
    /// Mist added everywhere for the fog lying in the hollows after a clear
    /// night (world/damp.rs `mist`).
    pub ground_fog: f32,
    /// Lightning (world/lightning.rs `uniform`): where it comes to ground,
    /// its seed and how bright it is now; all zero between strikes.
    pub bolt: [f32; 4],
    /// The heat mirage, 0 to 1 (post.wgsl `mirage`).
    pub mirage: f32,
    /// The level of the ground the mirage lies over, metres: the ground
    /// under the camera.
    pub mirage_floor: f32,
    /// The camera's lens and viewfinder (src/camera), when it is up.
    pub lens: Option<LensFx>,
    /// A map floating in space (world.json `space`): the sky is black with
    /// stars all the way round, and has no clouds or mist.
    pub space: bool,
    /// Draw with the default grade rather than the style's own: the EDIT
    /// page's studio, so a world's look cannot tint what is being edited.
    pub plain_grade: bool,
    /// The EDIT page's platform while it is laid: the middle and half the
    /// side, bank included. It is cut down into the land and open to the sky,
    /// so the sun is not stopped at the land over it (scene.wgsl
    /// `under_land`).
    pub studio: Option<(f32, f32, f32)>,
    /// The world drawn mirrored left to right (a race's MIRROR): the post
    /// pass turns the finished 3D image over, and the HUD drawn after it
    /// stays the right way round.
    pub mirror: bool,
    /// The cave the camera is in, as the scene shader reads it (`Globals::cave`):
    /// all zero outside any cave of a kind, which leaves the light as it was.
    pub cave: [[f32; 4]; 3],
    /// The lantern the player carries: [where it is, metres it reaches],
    /// [its colour times its strength, 0]. A reach of 0 is no lantern.
    /// Unlike a placed lamp it is not one of the lamp buffer's 1024, and it
    /// lights whether or not the lamps are on.
    pub lantern: [[f32; 4]; 2],
    /// Skylights and shafts, nearest the camera first: for each, [x, z,
    /// radius, the height of its mouth], [the height of its foot, 0, 0, 0],
    /// atlas metres. A radius of 0 ends the list. The sun goes down them
    /// into the caves under the land, which the height field otherwise
    /// keeps dark (scene.wgsl `through_opening`).
    pub openings: [[f32; 4]; 2 * OPENINGS],
}

/// The camera's lens for the post pass (post.wgsl `Lens`): the viewfinder in
/// uv, the focus distance, blur at infinity and its cap in pixels at 1080
/// tall, and the blur outside the frame (0 for a photo, which has no mask).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct LensFx {
    pub frame: [f32; 4],
    pub focus_m: f32,
    pub blur_inf: f32,
    pub blur_max: f32,
    pub mask: f32,
}

#[derive(Default, Clone, Debug)]
pub struct FrameStats {
    pub draws: u32,
    pub shadow_draws: u32,
    pub quads: u64,
    pub shadow_quads: u64,
    pub chunks_visible: u32,
    /// Grass, flower and leaf sprites drawn (see foliage.rs).
    pub sprites: u64,
    /// Creature and other entity models drawn, and their quads in total.
    pub entities: u32,
    pub entity_quads: u64,
    pub cpu_ms: f32,
    /// Of `cpu_ms`, the time spent deciding what to draw: the walk over the
    /// loaded chunks and the sort (`draw_view`, "Cull and build indirect draws").
    pub drawlist_ms: f32,
    /// This frame drew every chunk in view, hidden or not: the camera had
    /// moved too far since the depth the occlusion test reads was drawn
    /// (`lur_render::occlusion`), or there was none yet.
    pub cull_skipped: bool,
    /// With VOXEL_DRAW_KINDS=1: terrain quads sent to the GPU this frame by
    /// distance band (`BANDS`) and kind (`stream::KIND_*`), before occlusion
    /// culling, and sprites by band and run (fill, grass, leaves and the
    /// rest, stalks, far cover).
    pub kind_quads: [[u64; crate::stream::KINDS]; BANDS.len()],
    pub band_sprites: [[u64; 5]; BANDS.len()],
}

/// The far ends of the distance bands the draw counts are split into,
/// metres from the camera to a chunk's middle.
pub const BANDS: [f32; 6] = [48.0, 96.0, 128.0, 256.0, 512.0, f32::INFINITY];

fn band(dist2: f32) -> usize {
    let d = dist2.sqrt();
    BANDS.iter().position(|&b| d < b).unwrap_or(BANDS.len() - 1)
}

/// Quads uploaded so far by (kind, material), stems and ground only, with
/// VOXEL_DRAW_KINDS=1: what the kinds are made of.
static KIND_MATS: std::sync::Mutex<std::collections::BTreeMap<(u8, Mat), u64>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// The materials with most quads uploaded so far in `kind`, most first.
pub fn kind_materials(kind: usize, n: usize) -> Vec<(String, u64)> {
    let mut v: Vec<(String, u64)> = KIND_MATS
        .lock()
        .unwrap()
        .iter()
        .filter(|((k, _), _)| *k as usize == kind)
        .map(|((_, m), &c)| (crate::world::matlib::name(*m).unwrap_or(material::name(*m)).to_string(), c))
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.truncate(n);
    v
}

/// VOXEL_DRAW_KINDS=1: count what is drawn by kind and distance (FrameStats).
pub fn draw_kinds() -> bool {
    lur_base::knob::VOXEL_DRAW_KINDS.on()
}

pub struct Sun {
    pub dir: Vec3,
    pub color: Vec3,
    pub intensity: f32,
}

impl Default for Sun {
    fn default() -> Self {
        Self {
            dir: Vec3::new(-0.52, 0.6, 0.6).normalize(),
            color: Vec3::new(1.0, 0.89, 0.74),
            intensity: 2.3,
        }
    }
}

/// GPU side of the terrain: the quad buffer, its allocator and chunk slots.
pub struct TerrainBuffers {
    queue: wgpu::Queue,
    quad_buf: wgpu::Buffer,
    chunk_buf: wgpu::Buffer,
    alloc: RangeAlloc,
    free_slots: Vec<u32>,
    next_slot: u32,
    scratch: Vec<[u32; 4]>,
    pub full_warned: bool,
    /// Uploads so far and the nanoseconds their searches for room in the
    /// quad buffer took (`RangeAlloc::alloc` walks its free list).
    pub allocs: u64,
    pub alloc_ns: u64,
    /// Bumped on every upload or free, so cached shadow maps know to redraw.
    pub changes: u64,
    /// Slots whose cross-fade is written into their second row (`set_fades`).
    fades: crate::util::FxHashMap<u32, f32>,
    /// Last frame's `fades`, kept for its room.
    fades_was: crate::util::FxHashMap<u32, f32>,
    /// When the fades' clock began (`fade_clock`).
    epoch: std::time::Instant,
}

impl TerrainBuffers {
    /// Seconds on the fades' clock at `t`. It starts at one, so that a
    /// start time is never the 0 that means no fade.
    fn fade_clock(&self, t: std::time::Instant) -> f32 {
        1.0 + t.saturating_duration_since(self.epoch).as_secs_f32()
    }

    /// Write when each fading slot's cross-fade began into its second row
    /// (y), and put back 0 in the ones that were fading last frame and are
    /// not now. Positive: fading in; negative: fading out. `vs_terrain`
    /// works out how far along it is from the frame's clock
    /// (`Globals::levels`), so a slot is written when its fade starts and
    /// when it ends and not on the frames between.
    fn set_fades(&mut self, now: &[(u32, f32)]) {
        let mut next = std::mem::take(&mut self.fades_was);
        next.clear();
        for &(slot, v) in now {
            if self.fades.get(&slot) != Some(&v) {
                self.queue.write_buffer(&self.chunk_buf, slot as u64 * 32 + 20, bytemuck::bytes_of(&v));
            }
            next.insert(slot, v);
        }
        for (&slot, _) in self.fades.iter().filter(|(s, _)| !next.contains_key(*s)) {
            self.queue.write_buffer(&self.chunk_buf, slot as u64 * 32 + 20, bytemuck::bytes_of(&0.0f32));
        }
        self.fades_was = std::mem::replace(&mut self.fades, next);
    }

    /// Forget every chunk (a new world): the old ones are never freed one by one.
    fn reset(&mut self) {
        self.alloc = RangeAlloc::new(self.alloc.capacity);
        self.free_slots.clear();
        self.next_slot = 0;
        self.full_warned = false;
        self.changes += 1;
    }

    pub fn used_quads(&self) -> u64 {
        self.alloc.used
    }
    pub fn slots_used(&self) -> u32 {
        self.next_slot - self.free_slots.len() as u32
    }
    /// Free ranges in the quad buffer; a rising count means fragmentation.
    pub fn free_ranges(&self) -> usize {
        self.alloc.fragments()
    }
}

impl ChunkSink for TerrainBuffers {
    fn upload(&mut self, origin: Vec3, scale: f32, mesh: &Mesh) -> Option<GpuChunk> {
        // The material palette goes first, eight ids a record, then the six
        // face groups, then the sprites, then the glass, in one allocation.
        let ids = &mesh.palette.ids;
        static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if mesh.palette.over > 0 && !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
            eprintln!("a chunk at {origin} uses more than 255 materials: {} faces drawn in its first (said once)", mesh.palette.over);
        }
        let pal = ids.len().div_ceil(8) as u32;
        let n = (mesh.quads.len() + mesh.sprites.len() + mesh.glass.len()) as u32 + pal;
        let t = std::time::Instant::now();
        let found = self.alloc.alloc(n);
        self.allocs += 1;
        self.alloc_ns += t.elapsed().as_nanos() as u64;
        let Some(start) = found else {
            if !self.full_warned {
                eprintln!("terrain quad buffer full ({} quads); dropping chunks", self.alloc.capacity);
                self.full_warned = true;
            }
            return None;
        };
        let slot = match self.free_slots.pop() {
            Some(s) => s,
            None if self.next_slot < MAX_SLOTS => {
                self.next_slot += 1;
                self.next_slot - 1
            }
            None => {
                self.alloc.free(start, n);
                return None;
            }
        };
        let offset = start + pal;
        self.changes += 1;
        let id = |k: usize| ids.get(k).copied().unwrap_or(0) as u32;
        let records = (0..pal as usize)
            .map(|r| -> [u32; 4] { std::array::from_fn(|j| id(r * 8 + j * 2) | id(r * 8 + j * 2 + 1) << 16) })
            .chain(mesh.quads.iter().chain(&mesh.sprites).chain(&mesh.glass).map(|q| [q[0], (q[1] & 0xffff) | slot << crate::mesh::quad::SLOT_SHIFT, q[2], q[3]]));
        // Each record gets its slot on the way into the queue's own staging
        // memory, so the quads are copied once here and not twice.
        match std::num::NonZeroU64::new(n as u64 * 16).and_then(|size| self.queue.write_buffer_with(&self.quad_buf, start as u64 * 16, size)) {
            Some(mut view) => {
                for (dst, r) in view.chunks_exact_mut(16).zip(records) {
                    dst.copy_from_slice(bytemuck::bytes_of(&r));
                }
            }
            None => {
                self.scratch.clear();
                self.scratch.extend(records);
                self.queue.write_buffer(&self.quad_buf, start as u64 * 16, bytemuck::cast_slice(&self.scratch));
            }
        }
        // Two rows a slot: where it is and its scale, then where its
        // palette starts (common.wgsl `chunk_mat`).
        let row = [origin.x, origin.y, origin.z, scale, f32::from_bits(start), 0.0, 0.0, 0.0];
        self.queue.write_buffer(&self.chunk_buf, slot as u64 * 32, bytemuck::cast_slice(&row));
        // The row just written has no fade in it, whatever the slot's last
        // chunk had: `set_fades` must write this one's again.
        self.fades.remove(&slot);
        let size = 32.0 * scale;
        // Sloped and rounded corners move up to a voxel, so the box grows by one.
        let slack = Vec3::splat(scale);
        // Kelp rises from its holdfast to the surface, lies along it and
        // sways (sprites.rs STRAND): the box reaches as high as the longest
        // strand could, and as far to the sides, or a chunk on the bed would
        // be culled while its canopy is in view.
        let mut reach = Vec3::ZERO;
        for q in mesh.sprites.iter().filter(|q| (q[1] >> 8) & 255 == crate::mesh::sprites::STRAND) {
            let y = (((q[0] >> 20) & 2047) as f32 / 16.0 - 2.0) * scale;
            let len = ((q[2] >> 16) & 255) as f32 / 8.0;
            reach = reach.max(Vec3::new(len, y + len - size, len));
        }
        let (lo, hi) = (Vec3::new(reach.x, 0.0, reach.z), reach.max(Vec3::ZERO));
        let mut kinds = [[0u32; crate::stream::KINDS]; 6];
        if draw_kinds() {
            use crate::mesh::quad;
            let mut at = 0usize;
            for d in 0..6 {
                for q in &mesh.quads[at..at + mesh.dir_counts[d] as usize] {
                    let m = ids.get((q[1] & 255) as usize).copied().unwrap_or(0);
                    use crate::world::matlib::{flag, has};
                    let k = if q[0] >> quad::BLOCK_BIT & 1 == 1 || has(m, flag::FOLIAGE) || has(m, flag::GROWS) {
                        crate::stream::KIND_CROWN
                    } else if q[0] >> quad::TUBE_BIT & 1 == 1 || (q[0] >> quad::ROUND_BIT & 1 == 1 && !has(m, flag::FACET)) {
                        crate::stream::KIND_STEM
                    } else {
                        crate::stream::KIND_GROUND
                    };
                    kinds[d][k] += 1;
                    if k != crate::stream::KIND_CROWN {
                        *KIND_MATS.lock().unwrap().entry((k as u8, m)).or_insert(0) += 1;
                    }
                }
                at += mesh.dir_counts[d] as usize;
            }
        }
        Some(GpuChunk {
            kinds,
            cy: 0,
            slot,
            offset,
            pal,
            dir_counts: mesh.dir_counts,
            tails: mesh.tails,
            rtails: mesh.rtails,
            sprites: mesh.sprites.len() as u32,
            sprite_fill: mesh.sprite_fill,
            sprite_grass: mesh.sprite_grass,
            sprite_patch: mesh.sprite_patch,
            sprite_stalk: mesh.sprite_stalk,
            glass: mesh.glass.len() as u32,
            min: origin - slack - lo,
            max: origin + Vec3::splat(size) + slack + hi,
        })
    }

    fn free(&mut self, c: &GpuChunk) {
        self.changes += 1;
        self.alloc.free(c.offset - c.pal, c.quads() + c.pal);
        self.free_slots.push(c.slot);
    }
}

/// The brightness, before exposure, that starts to glow: over what a sunlit
/// pale surface reaches, so daylight ground and walls stay clean and only
/// the sun, glints, lamps and lit glass spread.
const BLOOM_FROM: f32 = 1.2;
/// How far the eye may open up at night outside (render/adapt.rs): a
/// little, so a moonlit field reads, but night still looks like night.
const NIGHT_OPEN: f32 = 1.3;

struct Targets {
    scene: SceneTargets,
    post_bg: wgpu::BindGroup,
    /// Sun rays at half resolution (see post.wgsl fs_rays), and the bind
    /// group the rays pass reads the scene through.
    rays: wgpu::TextureView,
    rays_bg: wgpu::BindGroup,
    /// The glow of what is bright in the scene, which the post pass adds.
    bloom: lur_render::bloom::Bloom,
    /// How dark the eye has got used to (render/adapt.rs). Made with the
    /// targets, so a resize starts it afresh.
    adapt: adapt::Adapt,
}

/// What make_targets needs besides the size.
struct TargetLayouts {
    post_bgl: wgpu::BindGroupLayout,
    rays_bgl: wgpu::BindGroupLayout,
    post_buf: wgpu::Buffer,
    shaft_buf: wgpu::Buffer,
    lens_buf: wgpu::Buffer,
    grade_buf: wgpu::Buffer,
    grade_view: wgpu::TextureView,
    linear: wgpu::Sampler,
}

/// Which slice of a cycle a chunk belongs to (stable while it stays loaded).
fn chunk_slice(min: Vec3, n: u32) -> u32 {
    let (x, y, z) = ((min.x / 8.0).floor() as i64, (min.y / 8.0).floor() as i64, (min.z / 8.0).floor() as i64);
    let h = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ z.wrapping_mul(83_492_791)) as u64;
    ((h ^ (h >> 17)) % n as u64) as u32
}

/// IEEE half-precision bits for `v` (rounded toward zero; plenty for mist).
fn f16_bits(v: f32) -> u16 {
    let b = v.to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let e = ((b >> 23) & 0xff) as i32 - 127 + 15;
    if e <= 0 {
        return sign;
    }
    if e >= 31 {
        return sign | 0x7c00;
    }
    sign | ((e as u16) << 10) | ((b >> 13) & 0x3ff) as u16
}

/// How high a mist bank reaches above the ground under it (metres, e-folding).
const MIST_HEIGHT: f32 = 7.0;

/// The ground mist lies on, per mist-map cell: the land smoothed over about
/// 30 m (so banks fill hollows rather than tracing every bump), never below
/// the sea.
fn mist_ground(heights: &[f32], hn: usize, m: usize, sea: f32, size: f32) -> Vec<f32> {
    let mut g = vec![sea; m * m];
    for z in 0..m {
        for x in 0..m {
            let sx = ((x as f32 + 0.5) / m as f32 * hn as f32) as usize;
            let sz = ((z as f32 + 0.5) / m as f32 * hn as f32) as usize;
            if let Some(h) = heights.get(sz.min(hn - 1) * hn + sx.min(hn - 1)) {
                g[z * m + x] = h.max(sea);
            }
        }
    }
    let r = ((30.0 / (size / m as f32)) as i32).max(1);
    crate::util::blur(&mut g, m, r);
    g
}

pub struct ModelRange {
    pub offset: u32,
    pub count: u32,
    /// A creature model's other levels (models.rs `Lods`): the 2x2x2 voxel
    /// mesh as quads, and the decimated near and far meshes as vertices,
    /// each (offset, count) in the entity buffer. Counts of 0 when it has
    /// none.
    pub coarse: (u32, u32),
    pub near: (u32, u32),
    pub far: (u32, u32),
    /// It has see-through colours (`defs::clear_of`): always drawn by the
    /// fade pipeline, which drops their pixels in a screen door.
    pub clear: bool,
    /// A faceted animal's part (models.rs `Lods::faceted`): its triangles in
    /// voxel mode as well.
    pub faceted: bool,
    /// Feather cards (`ModelMeshes::cards`): `near` drawn by the feather
    /// pipeline, up close only, casting no shadow.
    pub cards: bool,
}

/// Which of a model's meshes an instance draws (`Renderer::lod_of`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lod {
    /// The model's own quads.
    Square,
    /// The 2x2x2 voxel mesh: voxel mode, far.
    Coarse,
    /// The decimated meshes: decimated mode, near and far.
    Near,
    Far,
}

/// How an entity is drawn: whole, dissolving in or out (`Instance::fade`),
/// or see-through (`models::GLASS`). Sorted in this order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Solid,
    Fade,
    Glass,
}

impl Kind {
    fn of(bits: u64) -> Kind {
        match bits {
            0 => Kind::Solid,
            1 => Kind::Fade,
            _ => Kind::Glass,
        }
    }
}

/// The switch between a creature's near and far meshes, in pixels one model
/// voxel covers on screen: a sauropod and a sparrow switch at the same
/// apparent detail, not the same distance. The decimated levels look alike
/// from about 96 px across (docs/CREATURES.md); square voxels hold up to
/// about 48 px across before the 2x2x2 merge shows, about one pixel a voxel.
pub const DECIMATED_SWITCH_PX: f32 = 2.0;
pub const VOXEL_SWITCH_PX: f32 = 1.0;

/// The parts of the frame that `VOXEL_GPU_PROFILE` times.
const PROF_POINTS: [&str; 9] = ["start", "shadows", "terrain", "creatures", "sprites", "sky", "motes", "water", "post"];
/// The parts `GpuCounts` counts, in its query order.
const COUNT_PARTS: [&str; 2] = ["terrain", "sprites"];

/// What a view other than the first keeps of its own from one frame to the
/// next: its targets at its own size, the depth pyramid its culling reads
/// (built from its last frame), and its shadow cascades, which are cached
/// around where it looked from. `Renderer::render_view` swaps one in for the
/// frame it draws and back out after, so the frame's code only ever sees the
/// renderer's own fields.
struct ViewSlot {
    width: u32,
    height: u32,
    targets: Targets,
    occlusion: occlusion::Occlusion,
    shadow: ShadowMaps,
}

pub struct Renderer {
    /// This frame's fading slots, kept for its room (`set_fades`).
    fade_scratch: Vec<(u32, f32)>,
    prof: Option<GpuProf>,
    /// The first view's GPU time a frame, for the stats panel; it times
    /// only while `timer_on` (`set_gpu_timer`).
    timer: Option<FrameTimer>,
    timer_on: bool,
    /// What the terrain and sprites made the GPU do (VOXEL_GPU_STATS=1).
    counts: Option<GpuCounts>,
    /// Material id -> texture layers and flags, re-uploaded when a world
    /// installs its own ids (`matlib::generation`).
    mat_buf: wgpu::Buffer,
    mat_gen: u32,
    /// The light for each Style, by its index.
    looks: [Look; 2],
    /// Each style's gradient strips and grade knobs, and the one last sent to
    /// the GPU, so an edit on the LOOK page shows on the next frame.
    grades: [Grade; 2],
    grade_tex: wgpu::Texture,
    grade_sent: Option<(usize, Grade)>,
    /// The grade last sent asks for bloom, so its passes are drawn.
    bloom_on: bool,
    heights_tex: wgpu::Texture,
    palette_buf: wgpu::Buffer,
    mist_tex: wgpu::Texture,
    horizon_tex: wgpu::Texture,
    /// The polish map, which race its marks are of, and how many are sent.
    polish_tex: wgpu::Texture,
    /// How lush the ground grows by its site (`set_site`).
    site_tex: wgpu::Texture,
    /// The land's slope at each heightmap texel (`slopes`), for land_normal.
    slope_tex: wgpu::Texture,
    cloud: CloudMap,
    sky_map: SkyMap,
    polish_race: u32,
    polish_sent: usize,
    mist_base: Vec<f32>,
    water: [[f32; 4]; 6],
    /// Each biome water colour's share per cell (Generator::water_grid), and
    /// cells across: what colours the water round a swimmer.
    water_shares: (Vec<[f32; 2]>, usize),
    /// True once a world with misty biomes has set the mist map.
    mist_any: bool,
    air: daylight::Air,
    device: wgpu::Device,
    queue: wgpu::Queue,
    multi_draw: bool,
    /// The size of the view being drawn: the whole window with one view,
    /// its part of the window with more (`render_view`).
    pub width: u32,
    pub height: u32,
    /// The window's size, which the views are laid out in.
    surface: (u32, u32),
    /// Views 1 and up, made the first time each is drawn. View 0 is the
    /// renderer's own fields.
    views: Vec<Option<ViewSlot>>,
    msaa: u32,
    pub terrain: TerrainBuffers,
    pub sun: Sun,
    globals_buf: wgpu::Buffer,
    indirect_buf: wgpu::Buffer,
    einst_buf: wgpu::Buffer,
    equad_buf: wgpu::Buffer,
    frame_bg: wgpu::BindGroup,
    /// Group 2: everything of Lurelia's that its shaders read.
    data_bg: wgpu::BindGroup,
    shadow: ShadowMaps,
    hud: HudPass,
    targets: Targets,
    p_sky: wgpu::RenderPipeline,
    p_terrain: wgpu::RenderPipeline,
    /// The same for chunks in a level swap's cross-fade (CROSSFADE).
    p_terrain_fade: wgpu::RenderPipeline,
    p_entity: wgpu::RenderPipeline,
    /// Entities drawn see-through (`models::GLASS`): blended, writing no depth.
    p_entity_glass: wgpu::RenderPipeline,
    p_terrain_glass: wgpu::RenderPipeline,
    /// Entities part dissolved (`Instance::fade`): opaque, dropping pixels.
    p_entity_fade: wgpu::RenderPipeline,
    p_water: wgpu::RenderPipeline,
    p_water_basin: wgpu::RenderPipeline,
    p_river: wgpu::RenderPipeline,
    p_fall: wgpu::RenderPipeline,
    p_spray: wgpu::RenderPipeline,
    river_buf: wgpu::Buffer,
    spray_buf: wgpu::Buffer,
    river_n: u32,
    /// Waterfall sheet quads and spray spots, after the river cells.
    fall_n: u32,
    spray_n: u32,
    p_box: wgpu::RenderPipeline,
    p_overlay: wgpu::RenderPipeline,
    p_overlay_top: wgpu::RenderPipeline,
    overlay_buf: wgpu::Buffer,
    overlay_lines: Vec<overlay::Line>,
    lamp_buf: wgpu::Buffer,
    lamp_n: u32,
    p_plate: wgpu::RenderPipeline,
    plate_buf: wgpu::Buffer,
    plate_n: u32,
    p_shadow_terrain: wgpu::RenderPipeline,
    p_shadow_entity: wgpu::RenderPipeline,
    p_shadow_entity_tri: wgpu::RenderPipeline,
    p_entity_tri: wgpu::RenderPipeline,
    p_entity_tri_glass: wgpu::RenderPipeline,
    p_entity_tri_fade: wgpu::RenderPipeline,
    /// Feather cards: alpha-cut, two-sided (scene.wgsl `fs_entity_feather`).
    p_entity_feather: wgpu::RenderPipeline,
    /// This frame's `FrameParams::decimated` and `FrameParams::feathers`.
    decimated: bool,
    feathers: bool,
    /// This frame's draw order of the entities: a sort key, the entity's
    /// index and the level it draws.
    ent_order: Vec<(u64, u32, Lod)>,
    p_post: wgpu::RenderPipeline,
    p_rays: wgpu::RenderPipeline,
    tl: TargetLayouts,
    foliage: foliage::Foliage,
    particles: particles::Particles,
    /// Prints on the ground (creatures/sign.rs, signs.rs).
    signs: signs::Signs,
    models: Vec<ModelRange>,
    draws: Vec<Draw>,
    /// Main-pass draws with their distance and their chunk's index in
    /// `cull_boxes`.
    main_list: Vec<(f32, Draw, u32)>,
    shadow_lists: [Vec<Draw>; 3],
    occlusion: occlusion::Occlusion,
    /// This frame's visible chunks' boxes (min, max), and for every draw the
    /// box it belongs to (occlusion::NO_CHUNK for shadow draws).
    cull_boxes: Vec<[f32; 8]>,
    cull_owner: Vec<u32>,
    sprite_list: Vec<(f32, Draw, u32)>,
    /// Scratch for `near_to_far`.
    draw_order: Vec<(f32, Draw, u32)>,
    quad_index: wgpu::Buffer,
    /// The open sea's mesh, two triangles a cell (`vs_water`).
    sea_index: wgpu::Buffer,
    inst_scratch: Vec<Instance>,
    /// Entity draws: model, first instance, count, how they are drawn
    /// (`Kind`) and at what level.
    runs: Vec<(usize, u32, u32, Kind, Lod)>,
    world_size: f32,
    /// High water: the sea level the world was built against.
    sea_level: f32,
    /// Metres between high and low water (`set_tide`); 0 for a still sea.
    tide_range: f32,
    /// The surf (`set_surf`, world/surf.rs): height, length, period, on.
    surf: [f32; 4],
    /// The swell (`set_surf`): heading x, z, height, length; height 0 for none.
    swell: [f32; 4],
    /// The painted moss's rule (`set_moss`).
    moss: [f32; 4],
    /// The world's underwater visibility (m) and light falloff (/m).
    under: [f32; 2],
    /// An atlas's tiles (`set_tiles`), and each one's share of the blend
    /// last applied; empty for a single world.
    tiles: Vec<TileEnv>,
    tile_w: Vec<f32>,
    /// Each tile's snow on upward faces, 0 to 1 (`set_tile_snow`), baked
    /// into the site map's g channel; empty unless an atlas set it, and then
    /// the shader reads the map instead of `FrameParams::snow_cover`.
    tile_snow: Vec<f32>,
    /// The site map as last uploaded, so the snow can be redrawn on it.
    site_px: Vec<u8>,
    /// Sized to `matlib::layer_count` at the last install; a world's own ids
    /// can change the count (grain copies), and then it is made again.
    blocks: wgpu::Texture,
    blocks_samp: wgpu::Sampler,
    data_bgl: wgpu::BindGroupLayout,
    post_buf: wgpu::Buffer,
    shaft_buf: wgpu::Buffer,
    lens_buf: wgpu::Buffer,
    style: Style,
}

/// What the data bind group points at; it is made again when the block
/// texture array is replaced.
struct SceneRes<'a> {
    quads: &'a wgpu::Buffer,
    chunks: &'a wgpu::Buffer,
    mats: &'a wgpu::Buffer,
    blocks: &'a wgpu::TextureView,
    blocks_samp: &'a wgpu::Sampler,
    heights: &'a wgpu::TextureView,
    palette: &'a wgpu::Buffer,
    equads: &'a wgpu::Buffer,
    einst: &'a wgpu::Buffer,
    mist: &'a wgpu::TextureView,
    /// The land's skyline and sky openness (horizon.rs).
    horizon: &'a wgpu::TextureView,
    overlay: &'a wgpu::Buffer,
    lamps: &'a wgpu::Buffer,
    rivers: &'a wgpu::Buffer,
    /// Where the waterfalls land (`Spray`).
    sprays: &'a wgpu::Buffer,
    /// The look's gradient strips (grade.rs) and the knobs that go with them.
    grade_strip: &'a wgpu::TextureView,
    grade: &'a wgpu::Buffer,
    /// Sign boards and lettering (plates.rs), with the HUD's font atlas.
    plates: &'a wgpu::Buffer,
    font_atlas: &'a wgpu::TextureView,
    font_samp: &'a wgpu::Sampler,
    /// A race's polished line (polish.rs).
    polish: &'a wgpu::TextureView,
    /// How lush the ground grows by its site (`set_site`).
    site: &'a wgpu::TextureView,
    slopes: &'a wgpu::TextureView,
    clouds: &'a wgpu::TextureView,
    /// The sky's colour by direction (`SkyMap`).
    sky: &'a wgpu::TextureView,
}

fn data_bind_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, r: &SceneRes) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: r.quads.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: r.chunks.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: r.mats.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(r.blocks),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::Sampler(r.blocks_samp),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::TextureView(r.heights),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: r.palette.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 8,
                resource: r.equads.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 9,
                resource: r.einst.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 10,
                resource: wgpu::BindingResource::TextureView(r.mist),
            },
            wgpu::BindGroupEntry {
                binding: 11,
                resource: r.overlay.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 12,
                resource: r.rivers.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 13,
                resource: wgpu::BindingResource::TextureView(r.grade_strip),
            },
            wgpu::BindGroupEntry {
                binding: 14,
                resource: r.grade.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 15,
                resource: r.plates.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 16,
                resource: wgpu::BindingResource::TextureView(r.font_atlas),
            },
            wgpu::BindGroupEntry {
                binding: 17,
                resource: wgpu::BindingResource::Sampler(r.font_samp),
            },
            wgpu::BindGroupEntry {
                binding: 18,
                resource: wgpu::BindingResource::TextureView(r.horizon),
            },
            wgpu::BindGroupEntry {
                binding: 19,
                resource: r.lamps.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 20,
                resource: r.sprays.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 21,
                resource: wgpu::BindingResource::TextureView(r.polish),
            },
            wgpu::BindGroupEntry {
                binding: 22,
                resource: wgpu::BindingResource::TextureView(r.site),
            },
            wgpu::BindGroupEntry {
                binding: 23,
                resource: wgpu::BindingResource::TextureView(r.slopes),
            },
            wgpu::BindGroupEntry {
                binding: 24,
                resource: wgpu::BindingResource::TextureView(r.clouds),
            },
            wgpu::BindGroupEntry {
                binding: 25,
                resource: wgpu::BindingResource::TextureView(r.sky),
            },
        ],
    })
}

/// The land's slope at each texel of an `n` square heightmap: x = the
/// height one texel on minus one texel back along x, y the same along z
/// (held at the edges). Bilinear between texels it is exactly the difference
/// of two bilinear heights a texel either side, which is what land_normal
/// (scene.wgsl) took from sixteen loads of the heightmap.
fn slopes(heights: &[f32], n: usize) -> Vec<[f32; 2]> {
    let h = |x: usize, z: usize| heights[z * n + x];
    (0..n * n)
        .map(|i| {
            let (x, z) = (i % n, i / n);
            [h((x + 1).min(n - 1), z) - h(x.saturating_sub(1), z), h(x, (z + 1).min(n - 1)) - h(x, z.saturating_sub(1))]
        })
        .collect()
}

/// The block texture array, one layer per `matlib::layer_count`.
pub use crate::world::drawn::{WATER_DEEP, WATER_SHALLOW};

/// A blank polish map `side` texels square (polish.rs).
/// A square map over the world, `layers` deep, that `set_world` and the
/// other setters write whole.
fn map_texture(device: &wgpu::Device, label: &str, side: u32, layers: u32, format: wgpu::TextureFormat) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: layers,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn polish_texture(device: &wgpu::Device, side: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("polish"),
        size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn make_blocks(device: &wgpu::Device, layers: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("blocks"),
        size: wgpu::Extent3d {
            width: textures::SIZE as u32,
            height: textures::SIZE as u32,
            depth_or_array_layers: layers.max(1),
        },
        mip_level_count: textures::MIPS,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn blocks_view(tex: &wgpu::Texture) -> wgpu::TextureView {
    tex.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

fn upload_blocks(queue: &wgpu::Queue, tex: &wgpu::Texture, style: Style) {
    let mips = textures::take_or_build(style == Style::Saturated);
    for (m, level) in mips.iter().enumerate() {
        let s = (textures::SIZE >> m) as u32;
        for (l, data) in level.iter().enumerate() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: tex,
                    mip_level: m as u32,
                    origin: wgpu::Origin3d { x: 0, y: 0, z: l as u32 },
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * s),
                    rows_per_image: Some(s),
                },
                wgpu::Extent3d {
                    width: s,
                    height: s,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
}

/// Index into Mesh::tails of the tilted quads of group `d` that could face a
/// camera behind the face plane of the box (min, max). A quad leaning at most
/// angle a from the axis can face the camera only if the camera is behind the
/// plane by less than tan(a) times its distance, across the plane, to the far
/// side of the box.
fn lean_needed(d: usize, cam: Vec3, min: Vec3, max: Vec3) -> usize {
    let a = d / 2;
    let behind = if d % 2 == 0 { min[a] - cam[a] } else { cam[a] - max[a] };
    let far = |i: usize| (cam[i] - min[i]).abs().max((cam[i] - max[i]).abs());
    let (u, v) = ((a + 1) % 3, (a + 2) % 3);
    let across = (far(u).powi(2) + far(v).powi(2)).sqrt();
    crate::mesh::LEANS.iter().take_while(|(_, tan)| behind >= tan * across).count()
}

impl Renderer {
    /// The device resources, with no world yet: `set_world` gives it one.
    /// `want_msaa` is the wanted sample count (1, 2 or 4); the highest the
    /// adapter supports at or below it is used.
    pub fn new(gpu: &Gpu, out_format: wgpu::TextureFormat, width: u32, height: u32, want_msaa: u32) -> Self {
        let t = Instant::now();
        let before = lur_render::gpu::build_ms();
        // Every pipeline is made in `make`, so the cache on disk is read
        // before it and written after (lur_render/gpu.rs).
        gpu.use_pipeline_cache(&crate::library::data_root().join("cache").join("pipelines"));
        let r = Self::make(gpu, out_format, width, height, want_msaa);
        gpu.save_pipeline_cache();
        if lur_base::knob::VOXEL_TIMING.is_set() {
            let now = lur_render::gpu::build_ms();
            eprintln!("renderer made in {:.0} ms (shader modules {:.0}, pipelines {:.0})", t.elapsed().as_secs_f32() * 1000.0, now.0 - before.0, now.1 - before.1);
        }
        r
    }

    fn make(gpu: &Gpu, out_format: wgpu::TextureFormat, width: u32, height: u32, want_msaa: u32) -> Self {
        let (heights_n, world_size, sea_level) = (HEIGHTS_N, 512.0, 0.0);
        let heights = vec![0.0f32; (HEIGHTS_N * HEIGHTS_N) as usize];
        let device = gpu.device.clone();
        let queue = gpu.queue.clone();
        let msaa = gpu.samples(want_msaa);

        let buf = |label: &str, size: u64, usage: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let st = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let quad_cap = quad_capacity(&device);
        let quad_buf = buf("terrain quads", quad_cap as u64 * 16, st);
        let chunk_buf = buf("chunk origins", MAX_SLOTS as u64 * 32, st);
        let globals_buf = buf("globals", std::mem::size_of::<Globals>() as u64, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        // STORAGE: the occlusion pass turns off hidden chunks' draws in place.
        let indirect_buf = buf("indirect", MAX_DRAWS * 20, wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::STORAGE);
        let quad_index = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quad index"),
            contents: bytemuck::cast_slice(&(0..QUAD_INDEX).flat_map(|k| [4 * k, 4 * k + 1, 4 * k + 2, 4 * k, 4 * k + 2, 4 * k + 3]).collect::<Vec<u32>>()),
            usage: wgpu::BufferUsages::INDEX,
        });
        // The cells' corners in the order `quad_corner` gives them.
        let sea_cells = (0..SEA_GRID - 1).flat_map(|z| (0..SEA_GRID - 1).map(move |x| z * SEA_GRID + x));
        let sea_index = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("sea index"),
            contents: bytemuck::cast_slice(&sea_cells.flat_map(|a| [a, a + 1, a + SEA_GRID + 1, a, a + SEA_GRID + 1, a + SEA_GRID]).collect::<Vec<u32>>()),
            usage: wgpu::BufferUsages::INDEX,
        });
        let einst_buf = buf("entity instances", MAX_INSTANCES as u64 * std::mem::size_of::<Instance>() as u64, st);
        let overlay_buf = buf("overlay lines", (overlay::MAX_LINES * std::mem::size_of::<overlay::Line>()) as u64, st);
        let lamp_buf = buf("lamps", lamps::LAMPS_AT + (lamps::MAX * std::mem::size_of::<lamps::Lamp>()) as u64, st);
        let plate_buf = buf("sign plates", (plates::MAX_PLATES * std::mem::size_of::<plates::Plate>()) as u64, st);
        let river_buf = buf("river surface", (RIVER_CAP * std::mem::size_of::<RiverQuad>()) as u64, st);
        let spray_buf = buf("waterfall spray", (SPRAY_CAP * std::mem::size_of::<Spray>()) as u64, st);
        let equad_buf = buf("entity quads", MAX_ENTITY_QUADS as u64 * 16, st);

        // Material table: (top, side, bottom) texture layer per material.
        let mat_gen = crate::world::matlib::generation();
        let mat_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("materials"),
            contents: bytemuck::cast_slice(&material_rows()),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });
        // Filled by set_models.
        let palette_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("palette"),
            contents: bytemuck::cast_slice(&[[0.0f32; 4]; FIXED_SLOTS]),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });

        // Block textures.
        let tex = make_blocks(&device, crate::world::matlib::layer_count());
        upload_blocks(&queue, &tex, Style::Classic);
        let tex_view = blocks_view(&tex);
        let samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("blocks"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            anisotropy_clamp: 16,
            ..Default::default()
        });

        // Heightmap for the water shader.
        let hm = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("heightmap"),
                size: wgpu::Extent3d {
                    width: heights_n,
                    height: heights_n,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                // r = the ground, g = 1 over a hollow below sea level the
                // open sea cannot reach (world/tide.rs), b = metres seaward
                // of the high-water coast, a = how open the sea is there
                // (world/surf.rs). See `set_world`.
                format: wgpu::TextureFormat::Rgba32Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            bytemuck::cast_slice(&heights.iter().flat_map(|h| [*h, 0.0, 0.0, 0.0]).collect::<Vec<f32>>()),
        );
        let hm_view = hm.create_view(&Default::default());

        // Mist map: r = how misty the biomes are around each cell (set_mist),
        // g = the ground the mist lies on, smoothed, so a bank follows the land.
        let mist_base = mist_ground(&heights, heights_n as usize, MIST_N as usize, sea_level, world_size);
        let mist_tex = map_texture(&device, "mist", MIST_N, 1, wgpu::TextureFormat::Rgba16Float);
        let mist_view = mist_tex.create_view(&Default::default());
        // A race's polished line (polish.rs): one blank texel until a race
        // lays some (`upload_polish`).
        let polish_tex = polish_texture(&device, 1);
        let polish_view = polish_tex.create_view(&Default::default());
        // The site map: r how lush the ground grows, a 1 where a world set
        // it. All zero until then, which the shader reads as ordinary ground.
        let site_tex = map_texture(&device, "site", SITE_N, 1, wgpu::TextureFormat::Rgba8Unorm);
        let site_view = site_tex.create_view(&Default::default());
        let slope_tex = map_texture(&device, "slopes", heights_n, 1, wgpu::TextureFormat::Rg32Float);
        let slope_view = slope_tex.create_view(&Default::default());
        let cloud_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cloud map"),
            size: wgpu::Extent3d {
                width: CLOUD_MAP_N,
                height: CLOUD_MAP_N,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let cloud_view = cloud_tex.create_view(&Default::default());
        let sky_view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("sky map"),
                size: wgpu::Extent3d {
                    width: SKY_MAP_W,
                    height: SKY_MAP_H,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default());

        // The land's skyline per compass direction, and how much sky each
        // cell of the world can see (horizon.rs). Baked in set_world; until
        // then the world is flat and open.
        let horizon_tex = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("horizon"),
                size: wgpu::Extent3d {
                    width: horizon::HORIZON_N,
                    height: horizon::HORIZON_N,
                    depth_or_array_layers: horizon::LAYERS,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &horizon::blank(),
        );
        let horizon_view = horizon_tex.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });

        use wgpu::TextureViewDimension as Dim;
        let shadow = ShadowMaps::new(&device, &queue);
        let hud = HudPass::new(&device, &queue, out_format);
        let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[bgl_entry(0, uniform(false))],
        });
        let frame_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame"),
            layout: &frame_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });
        let data_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene"),
            entries: &[
                bgl_entry(1, storage_ro()),
                bgl_entry(2, storage_ro()),
                bgl_entry(3, storage_ro()),
                bgl_entry(4, tex_ty(Dim::D2Array, true)),
                bgl_entry(5, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(6, tex_ty(Dim::D2, false)),
                bgl_entry(7, storage_ro()),
                bgl_entry(8, storage_ro()),
                bgl_entry(9, storage_ro()),
                bgl_entry(10, tex_ty(Dim::D2, true)),
                bgl_entry(11, storage_ro()),
                bgl_entry(12, storage_ro()),
                bgl_entry(13, tex_ty(Dim::D2, true)),
                bgl_entry(14, uniform(false)),
                bgl_entry(15, storage_ro()),
                bgl_entry(16, tex_ty(Dim::D2, true)),
                bgl_entry(17, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(18, tex_ty(Dim::D2Array, true)),
                bgl_entry(19, storage_ro()),
                bgl_entry(20, storage_ro()),
                bgl_entry(21, tex_ty(Dim::D2, true)),
                bgl_entry(22, tex_ty(Dim::D2, true)),
                bgl_entry(23, tex_ty(Dim::D2, false)),
                bgl_entry(24, tex_ty(Dim::D2, true)),
                bgl_entry(25, tex_ty(Dim::D2, true)),
            ],
        });
        let post_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post"),
            entries: &[
                bgl_entry(0, tex_ty(Dim::D2, false)),
                bgl_entry(1, uniform(false)),
                bgl_entry(2, uniform(false)),
                bgl_entry(
                    3,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: Dim::D2,
                        multisampled: msaa > 1,
                    },
                ),
                bgl_entry(4, tex_ty(Dim::D2, true)),
                bgl_entry(5, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(6, uniform(false)),
                bgl_entry(7, tex_ty(Dim::D2, true)),
                bgl_entry(8, uniform(false)),
                bgl_entry(9, tex_ty(Dim::D2, true)),
            ],
        });
        let rays_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rays"),
            entries: &[bgl_entry(0, tex_ty(Dim::D2, false)), bgl_entry(2, uniform(false))],
        });
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear clamp"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // Sun rays in post: the sun's screen position (uv), strength, and 0.
        let shaft_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sun shafts"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let post_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("post"),
            // Six vec4s and two matrices: the style and speed, the streaks,
            // the weather, the camera's heading, the mirage and reflections,
            // the camera; then the view-projection and its inverse, and three
            // vec4s of juice, and where the view's corner is in the window
            // (post.wgsl `Post`).
            size: 96 + 128 + 48 + 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let lens_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lens"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        lens_buf.slice(..).get_mapped_range_mut().fill(0);
        lens_buf.unmap();
        // The look's gradient strips: row 0 by distance (the haze, the low sky
        // and the shadowed light), row 1 by luminance (the grade). Both the
        // scene and the post pass read them.
        let grade_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("grade strip"),
            size: wgpu::Extent3d {
                width: grade::STRIP_N,
                height: grade::STRIP_ROWS,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: HDR,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let grade_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("grade"),
            size: 96,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let data_bg = data_bind_group(
            &device,
            &data_bgl,
            &SceneRes {
                quads: &quad_buf,
                chunks: &chunk_buf,
                mats: &mat_buf,
                blocks: &tex_view,
                blocks_samp: &samp,
                heights: &hm_view,
                palette: &palette_buf,
                equads: &equad_buf,
                einst: &einst_buf,
                mist: &mist_view,
                horizon: &horizon_view,
                overlay: &overlay_buf,
                lamps: &lamp_buf,
                rivers: &river_buf,
                sprays: &spray_buf,
                plates: &plate_buf,
                font_atlas: &hud.atlas,
                font_samp: &hud.atlas_samp,
                grade_strip: &grade_tex.create_view(&Default::default()),
                grade: &grade_buf,
                polish: &polish_view,
                site: &site_view,
                slopes: &slope_view,
                clouds: &cloud_view,
                sky: &sky_view,
            },
        );
        let scene_mod = shader(&device, "scene", shaders::scene());
        let shadow_mod = shader(&device, "shadow", shaders::shadow());
        let post_mod = shader(&device, "post", shaders::post(msaa > 1));

        let layout = |bgls: &[&wgpu::BindGroupLayout]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: bgls,
                push_constant_ranges: &[],
            })
        };
        // The groups every scene pipeline starts with.
        let scene = [&frame_bgl, &shadow.lit_bgl, &data_bgl];
        let scene_layout = layout(&scene);
        let foliage = foliage::Foliage::new(&device, &queue, scene, msaa);
        let particles = particles::Particles::new(&device, scene, msaa);
        let signs = signs::Signs::new(&device, scene, msaa);
        let shadow_layout = layout(&[&frame_bgl, &shadow.cascade_bgl, &data_bgl]);
        let cloud_pipe = pipeline(
            &device,
            PipeDesc {
                label: "cloud map",
                layout: &layout(&[&frame_bgl]),
                module: &scene_mod,
                buffers: &[],
                vs: "vs_fullscreen",
                fs: Some("fs_cloud_bake"),
                color: Some((wgpu::TextureFormat::R16Float, None)),
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull: None,
                depth: None,
                samples: 1,
            },
        );
        // The sky bake reads the frame and, from the scene's group, only
        // the sampler and the look: it cannot be handed the whole group,
        // which holds the map it draws into.
        let sky_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sky map"),
            entries: &[
                bgl_entry(5, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(13, tex_ty(Dim::D2, true)),
                bgl_entry(14, uniform(false)),
            ],
        });
        let sky_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sky map"),
            layout: &sky_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&samp),
                },
                wgpu::BindGroupEntry {
                    binding: 13,
                    resource: wgpu::BindingResource::TextureView(&grade_tex.create_view(&Default::default())),
                },
                wgpu::BindGroupEntry {
                    binding: 14,
                    resource: grade_buf.as_entire_binding(),
                },
            ],
        });
        let sky_pipe = pipeline(
            &device,
            PipeDesc {
                label: "sky map",
                layout: &layout(&[&frame_bgl, &shadow.lit_bgl, &sky_bgl]),
                module: &scene_mod,
                buffers: &[],
                vs: "vs_fullscreen",
                fs: Some("fs_sky_bake"),
                color: Some((wgpu::TextureFormat::Rgba16Float, None)),
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull: None,
                depth: None,
                samples: 1,
            },
        );
        let post_layout = layout(&[&post_bgl]);

        let nobias = wgpu::DepthBiasState::default();
        let ge = wgpu::CompareFunction::GreaterEqual;
        let tri = wgpu::PrimitiveTopology::TriangleList;
        let blend = Some(wgpu::BlendState::ALPHA_BLENDING);
        let draw = |label, vs, fs, cull, depth, blend, topology| {
            pipeline(
                &device,
                PipeDesc {
                    label,
                    layout: &scene_layout,
                    module: &scene_mod,
                    buffers: &[],
                    vs,
                    fs: Some(fs),
                    color: Some((lur_render::gpu::scene_format(), blend)),
                    topology,
                    cull,
                    depth: Some(depth),
                    samples: msaa,
                },
            )
        };
        // The sky is drawn after the land, sprites and creatures, only where the
        // depth is still clear (reversed depth: 0 is infinitely far). Drawn first
        // it shaded every pixel, clouds and all, mostly to be painted over.
        let p_sky = draw("sky", "vs_fullscreen", "fs_sky", None, (false, ge, nobias), None, tri);
        let p_terrain = draw("terrain", "vs_terrain", "fs_terrain", Some(wgpu::Face::Back), (true, ge, nobias), None, tri);
        // Window glass: blended over what is behind it, keeping the scene's
        // alpha (post.wgsl reads it as the water's mirror mark).
        let glass_blend = Some(wgpu::BlendState {
            color: wgpu::BlendState::ALPHA_BLENDING.color,
            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
        });
        let p_terrain_glass = draw("terrain glass", "vs_terrain", "fs_terrain_glass", Some(wgpu::Face::Back), (false, ge, nobias), glass_blend, tri);
        let p_terrain_fade = draw("terrain fade", "vs_terrain", "fs_terrain_fade", Some(wgpu::Face::Back), (true, ge, nobias), None, tri);
        let p_entity = draw("entity", "vs_entity", "fs_entity", Some(wgpu::Face::Back), (true, ge, nobias), None, tri);
        let p_entity_glass = draw("entity glass", "vs_entity", "fs_entity_glass", Some(wgpu::Face::Back), (false, ge, nobias), blend, tri);
        let p_entity_tri = draw("entity tri", "vs_entity_tri", "fs_entity", Some(wgpu::Face::Back), (true, ge, nobias), None, tri);
        let p_entity_tri_glass = draw("entity tri glass", "vs_entity_tri", "fs_entity_glass", Some(wgpu::Face::Back), (false, ge, nobias), blend, tri);
        let p_entity_fade = draw("entity fade", "vs_entity", "fs_entity_fade", Some(wgpu::Face::Back), (true, ge, nobias), None, tri);
        // Both sides: through what has been eaten off a carcass its far side
        // shows. The shader drops the backs of everything else.
        let p_entity_tri_fade = draw("entity tri fade", "vs_entity_tri", "fs_entity_fade", None, (true, ge, nobias), None, tri);
        let p_entity_feather = draw("entity feather", "vs_entity_feather", "fs_entity_feather", None, (true, ge, nobias), None, tri);
        // Water blends its colour over the bed as usual, but adds its
        // coverage to the bed's alpha rather than blending it: alpha over 1
        // is what marks a mirror for the reflections in post (post.wgsl
        // `mirror`).
        let water_blend = Some(wgpu::BlendState {
            color: wgpu::BlendState::ALPHA_BLENDING.color,
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let p_water = draw("water", "vs_water", "fs_water", None, (false, ge, nobias), water_blend, tri);
        // The high-water plane over hollows the open sea cannot reach (with a
        // tide) writes its depth, so the reflections in post.wgsl take it as
        // a pool at its own surface rather than the open sea's level.
        let p_water_basin = draw("water basin", "vs_water", "fs_water", None, (true, ge, nobias), water_blend, tri);
        // Rivers and lakes write their depth for the same reason: without it
        // the buffer holds the bed, and the reflections were cast from a metre
        // or two under the surface, where the banks hid most of what the
        // water should show and the rest came and went with the ripple.
        let p_river = draw("river", "vs_river", "fs_water", None, (true, ge, nobias), water_blend, tri);
        let p_fall = draw("waterfall", "vs_fall", "fs_fall", None, (false, ge, nobias), blend, tri);
        let p_spray = draw("spray", "vs_spray", "fs_spray", None, (false, ge, nobias), blend, tri);
        let p_box = draw("box", "vs_box", "fs_box", None, (false, ge, nobias), blend, wgpu::PrimitiveTopology::LineList);
        let p_overlay = draw("overlay", "vs_overlay", "fs_overlay", None, (false, ge, nobias), blend, tri);
        let p_overlay_top = draw("overlay on top", "vs_overlay", "fs_overlay", None, (false, wgpu::CompareFunction::Always, nobias), blend, tri);
        // Sign boards and letters: depth-tested against the world but writing
        // no depth, so the letters sit over the board they stand on.
        let p_plate = draw("plates", "vs_plate", "fs_plate", None, (true, ge, nobias), blend, tri);
        // Measured 2026-11-21 against none at all: it moves shadow edges by a
        // few pixels at most, and without it leaf crowns speckle.
        let sbias = wgpu::DepthBiasState {
            constant: 2,
            slope_scale: 1.5,
            clamp: 0.0,
        };
        let shadow_pipe = |label, vs, fs, cull| {
            pipeline(
                &device,
                PipeDesc {
                    label,
                    layout: &shadow_layout,
                    module: &shadow_mod,
                    buffers: &[],
                    vs,
                    fs,
                    color: None,
                    topology: tri,
                    cull,
                    depth: Some((true, wgpu::CompareFunction::LessEqual, sbias)),
                    samples: 1,
                },
            )
        };
        // Terrain draws only faces turned away from the sun (see back_dirs), so
        // culling faces that point at the light changes nothing for flat ground
        // and keeps sunlit slopes out of the map.
        let p_shadow_terrain = shadow_pipe("shadow terrain", "vs_shadow_terrain", None, Some(wgpu::Face::Front));
        // Entities too cast from the faces turned from the light: their
        // models are closed (the scene pass culls their back faces), so a lit
        // face is compared against the far side of its own body and can take
        // the tight shadow bias (scene.wgsl SHADOW_TIGHT).
        let p_shadow_entity = shadow_pipe("shadow entity", "vs_shadow_entity", Some("fs_shadow_entity"), if lur_base::knob::VOXEL_SHADOW_BIAS.is("legacy") { None } else { Some(wgpu::Face::Front) });
        let p_shadow_entity_tri = shadow_pipe("shadow entity tri", "vs_shadow_entity_tri", Some("fs_shadow_entity"), Some(wgpu::Face::Front));
        let p_rays = pipeline(
            &device,
            PipeDesc {
                label: "rays",
                layout: &layout(&[&rays_bgl]),
                module: &post_mod,
                buffers: &[],
                vs: "vs_post",
                fs: Some("fs_rays"),
                color: Some((HDR, None)),
                topology: tri,
                cull: None,
                depth: None,
                samples: 1,
            },
        );
        let p_post = pipeline(
            &device,
            PipeDesc {
                label: "post",
                layout: &post_layout,
                module: &post_mod,
                buffers: &[],
                vs: "vs_post",
                fs: Some("fs_post"),
                color: Some((out_format, None)),
                topology: tri,
                cull: None,
                depth: None,
                samples: 1,
            },
        );
        let tl = TargetLayouts {
            post_bgl: post_bgl.clone(),
            rays_bgl,
            post_buf: post_buf.clone(),
            shaft_buf: shaft_buf.clone(),
            lens_buf: lens_buf.clone(),
            grade_buf: grade_buf.clone(),
            grade_view: grade_tex.create_view(&Default::default()),
            linear,
        };
        let targets = Self::make_targets(&device, &queue, &tl, width, height, msaa);
        let mut occlusion = occlusion::Occlusion::new(&device, msaa > 1, MAX_SLOTS as u64, MAX_DRAWS);
        occlusion.resize(&device, width, height, &targets.scene.depth, &indirect_buf);
        Self {
            heights_tex: hm,
            palette_buf,
            terrain: TerrainBuffers {
                queue: queue.clone(),
                quad_buf,
                chunk_buf,
                alloc: RangeAlloc::new(quad_cap),
                free_slots: Vec::new(),
                next_slot: 0,
                scratch: Vec::new(),
                full_warned: false,
                allocs: 0,
                alloc_ns: 0,
                changes: 0,
                fades: Default::default(),
                fades_was: Default::default(),
                epoch: std::time::Instant::now(),
            },
            fade_scratch: Vec::new(),
            prof: if gpu.timestamps { Some(GpuProf::new(&device, &queue, &PROF_POINTS)) } else { None },
            timer: gpu.frame_timer.then(|| FrameTimer::new(&device, &queue)),
            timer_on: false,
            counts: gpu.pipeline_stats.then(|| GpuCounts::new(&device, &COUNT_PARTS)),
            mist_tex,
            horizon_tex,
            polish_tex,
            site_tex,
            slope_tex,
            cloud: CloudMap { tex: cloud_tex, pipe: cloud_pipe, at: None },
            sky_map: SkyMap { view: sky_view, pipe: sky_pipe, bg: sky_bg },
            tile_snow: Vec::new(),
            site_px: Vec::new(),
            polish_race: u32::MAX,
            polish_sent: 0,
            mist_base,
            water: [[0.0; 4]; 6],
            water_shares: (Vec::new(), 0),
            mist_any: false,
            air: daylight::apply(look(Style::Classic), &Sun::default(), crate::world::clock::START).2,
            looks: [look(Style::Classic), look(Style::Saturated)],
            grades: {
                let env = lur_base::knob::VOXEL_GRADE.get().unwrap_or_default();
                let mut classic = Grade::classic();
                let mut saturated = Grade::default();
                classic.apply_env(&env);
                saturated.apply_env(&env);
                [classic, saturated]
            },
            grade_tex,
            grade_sent: None,
            bloom_on: false,
            device,
            queue,
            multi_draw: gpu.multi_draw,
            width,
            height,
            surface: (width, height),
            views: Vec::new(),
            msaa,
            sun: Sun::default(),
            globals_buf,
            indirect_buf,
            einst_buf,
            equad_buf,
            frame_bg,
            data_bg,
            shadow,
            hud,
            targets,
            p_sky,
            p_terrain,
            p_terrain_fade,
            p_entity,
            p_entity_glass,
            p_terrain_glass,
            p_entity_fade,
            p_water,
            p_water_basin,
            p_river,
            p_fall,
            p_spray,
            river_buf,
            spray_buf,
            river_n: 0,
            fall_n: 0,
            spray_n: 0,
            p_box,
            p_overlay,
            p_overlay_top,
            overlay_buf,
            overlay_lines: Vec::new(),
            lamp_buf,
            lamp_n: 0,
            p_plate,
            plate_buf,
            plate_n: 0,
            p_shadow_terrain,
            p_shadow_entity,
            p_shadow_entity_tri,
            p_entity_tri,
            p_entity_tri_glass,
            p_entity_tri_fade,
            p_entity_feather,
            decimated: true,
            feathers: true,
            ent_order: Vec::new(),
            p_post,
            p_rays,
            tl,
            foliage,
            particles,
            signs,
            models: Vec::new(),
            draws: Vec::new(),
            quad_index,
            sea_index,
            main_list: Vec::new(),
            sprite_list: Vec::new(),
            shadow_lists: Default::default(),
            occlusion,
            cull_boxes: Vec::new(),
            cull_owner: Vec::new(),
            inst_scratch: Vec::new(),
            runs: Vec::new(),
            draw_order: Vec::new(),
            world_size,
            sea_level,
            tide_range: 0.0,
            surf: [0.0; 4],
            swell: [0.0; 4],
            moss: NO_MOSS_RULE,
            under: [14.0, 0.16],
            tiles: Vec::new(),
            tile_w: Vec::new(),
            blocks: tex,
            blocks_samp: samp,
            data_bgl,
            post_buf,
            shaft_buf,
            lens_buf,
            style: Style::Classic,
            mat_buf: mat_buf.clone(),
            mat_gen,
        }
    }

    fn make_targets(device: &wgpu::Device, queue: &wgpu::Queue, tl: &TargetLayouts, w: u32, h: u32, msaa: u32) -> Targets {
        let scene = SceneTargets::new(device, w, h, msaa);
        let (hdr, depth) = (&scene.hdr, &scene.depth);
        let bloom = lur_render::bloom::Bloom::from_brightness(device, queue, w, h, hdr, BLOOM_FROM);
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let rays = lur_render::targets::texture(device, "rays", w.div_ceil(2), h.div_ceil(2), HDR, 1, usage);
        let post_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post"),
            layout: &tl.post_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(hdr),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: tl.post_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: tl.shaft_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&rays),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&tl.linear),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: tl.lens_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(&tl.grade_view),
                },
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: tl.grade_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: wgpu::BindingResource::TextureView(bloom.out()),
                },
            ],
        });
        let rays_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rays"),
            layout: &tl.rays_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(hdr),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: tl.shaft_buf.as_entire_binding(),
                },
            ],
        });
        let adapt = adapt::Adapt::new(device, &scene.hdr);
        Targets {
            scene,
            post_bg,
            rays,
            rays_bg,
            bloom,
            adapt,
        }
    }

    /// Replace the page image (sRGB RGBA, IMAGE_PX square).
    pub fn upload_map(&self, rgba: &[u8]) {
        self.hud.upload_map(rgba);
    }

    /// Put a picture in thumbnail `cell` (hud::THUMB): sRGB RGBA, THUMB_W x THUMB_H.
    pub fn upload_thumb(&self, cell: usize, rgba: &[u8]) {
        self.hud.upload_thumb(cell, rgba);
    }

    /// Replace backdrop picture `slot` (0 or 1): sRGB RGBA, BACKDROP_W x BACKDROP_H.
    pub fn upload_backdrop(&self, slot: usize, rgba: &[u8]) {
        self.hud.upload_backdrop(slot, rgba);
    }

    /// Draw only the HUD over black: the menus and the loading screen, when
    /// there is no world to draw behind them.
    pub fn render_ui(&mut self, hud: &Hud, target: &wgpu::TextureView) {
        self.hud.render_alone(hud, self.surface.0, self.surface.1, target);
    }

    /// Draw only the HUD, over the whole window and what is drawn there.
    pub fn render_ui_over(&mut self, hud: &Hud, target: &wgpu::TextureView) {
        self.hud.render_over(hud, self.surface.0, self.surface.1, target);
    }

    /// The window is now `w` by `h`. The first view is sized to it; a view
    /// given a part of the window is sized to that part when it is drawn.
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.surface = (w, h);
        self.fit(w, h);
    }

    /// The window's size.
    pub fn surface(&self) -> (u32, u32) {
        self.surface
    }

    /// The view being drawn's targets and depth pyramid at `w` by `h`.
    fn fit(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 || (w == self.width && h == self.height) {
            return;
        }
        self.width = w;
        self.height = h;
        self.targets = Self::make_targets(&self.device, &self.queue, &self.tl, w, h, self.msaa);
        self.occlusion.resize(&self.device, w, h, &self.targets.scene.depth, &self.indirect_buf);
    }

    /// Swap view `v`'s own state (v 1 and up) with the renderer's fields,
    /// making it first if this is its first frame. Called again with the
    /// same `v`, it puts both back.
    fn swap_view(&mut self, v: usize) {
        if v == 0 {
            return;
        }
        if self.views.len() < v {
            self.views.resize_with(v, || None);
        }
        let slot = self.views[v - 1].get_or_insert_with(|| {
            let (w, h) = (self.width.max(1), self.height.max(1));
            let targets = Self::make_targets(&self.device, &self.queue, &self.tl, w, h, self.msaa);
            let mut occlusion = occlusion::Occlusion::new(&self.device, self.msaa > 1, MAX_SLOTS as u64, MAX_DRAWS);
            occlusion.resize(&self.device, w, h, &targets.scene.depth, &self.indirect_buf);
            occlusion.on = self.occlusion.on;
            ViewSlot { width: w, height: h, targets, occlusion, shadow: ShadowMaps::new(&self.device, &self.queue) }
        });
        std::mem::swap(&mut self.width, &mut slot.width);
        std::mem::swap(&mut self.height, &mut slot.height);
        std::mem::swap(&mut self.targets, &mut slot.targets);
        std::mem::swap(&mut self.occlusion, &mut slot.occlusion);
        std::mem::swap(&mut self.shadow, &mut slot.shadow);
    }

    /// Draw a frame from one camera over the whole window.
    pub fn render(&mut self, streamer: &Streamer, p: &FrameParams, hud: &Hud, target: &wgpu::TextureView) -> FrameStats {
        let (w, h) = self.surface;
        self.render_view(0, [0, 0, w, h], streamer, p, hud, target)
    }

    /// Draw view `v` of this frame into `rect` (x, y, width, height in
    /// pixels) of `target`, with `hud` over it in the view's own pixels.
    ///
    /// Each view keeps what it needs from its last frame apart from the
    /// others' (`ViewSlot`): culling against another camera's depth, or
    /// shadow cascades cached round another place, would be wrong or redrawn
    /// whole every frame. Everything else the views share, and each is sent
    /// to the GPU as its own submission, so the buffers they share are
    /// written again for each one. View 0 clears the window; the others draw
    /// over what is there. Draw them in order, 0 first.
    #[allow(clippy::too_many_arguments)]
    pub fn render_view(&mut self, v: usize, rect: [u32; 4], streamer: &Streamer, p: &FrameParams, hud: &Hud, target: &wgpu::TextureView) -> FrameStats {
        self.swap_view(v);
        self.fit(rect[2], rect[3]);
        let stats = self.draw_view(v, rect, streamer, p, hud, target);
        self.swap_view(v);
        stats
    }

    pub fn msaa(&self) -> u32 {
        self.msaa
    }

    /// How many times each outer shadow cascade has had to be redrawn whole
    /// since startup (a hitch of a million quads or more; see `SLICES`).
    pub fn cascade_redraws(&self) -> [u64; 2] {
        self.shadow.redraws()
    }

    /// Upload entity models (each at most 32^3 model voxels) once at startup.
    /// Set how misty the land is: `mist` is `n` x `n` cells over the world,
    /// 0 (clear) to 1 (thick banks), from the biomes (Generator::mist_grid).
    /// Show a world: its heightmap (HEIGHTS_N square, metres, for the water and
    /// the mist), size and sea level (high water). `shore` is HEIGHTS_N square
    /// too, or empty: per texel 1 where the ground is a hollow below sea level
    /// the open sea cannot reach (`Fields::basin_grid`), metres seaward of the
    /// coast and how open the sea is (`surf::shore_grid`). Every terrain chunk
    /// of the last world is dropped; call set_tide, set_surf, set_mist and
    /// set_models after.
    pub fn set_world(&mut self, heights: &[f32], shore: &[[f32; 3]], world_size: f32, sea_level: f32) {
        // The last world's polish goes at the next frame.
        self.polish_race = u32::MAX;
        let n = map_side(HEIGHTS_N, world_size);
        assert_eq!(heights.len(), (n * n) as usize, "heightmap must be map_side(HEIGHTS_N) square");
        // An atlas's maps are larger than one world's (`map_side`); the
        // next single world puts them back.
        if self.heights_tex.width() != n {
            let side = |base: u32| map_side(base, world_size);
            use wgpu::TextureFormat as F;
            self.heights_tex = map_texture(&self.device, "heightmap", n, 1, F::Rgba32Float);
            self.mist_tex = map_texture(&self.device, "mist", side(MIST_N), 1, F::Rgba16Float);
            self.site_tex = map_texture(&self.device, "site", side(SITE_N), 1, F::Rgba8Unorm);
            self.slope_tex = map_texture(&self.device, "slopes", n, 1, F::Rg32Float);
            self.horizon_tex = map_texture(&self.device, "horizon", side(horizon::HORIZON_N), horizon::LAYERS, F::R8Unorm);
            self.rebuild_scene_bg();
        }
        let texels: Vec<f32> = heights
            .iter()
            .enumerate()
            .flat_map(|(i, h)| {
                let [b, s, o] = shore.get(i).copied().unwrap_or([0.0; 3]);
                [*h, b, s, o]
            })
            .collect();
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.heights_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&texels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(16 * n),
                rows_per_image: Some(n),
            },
            wgpu::Extent3d {
                width: n,
                height: n,
                depth_or_array_layers: 1,
            },
        );
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.slope_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&slopes(heights, n as usize)),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(8 * n),
                rows_per_image: Some(n),
            },
            wgpu::Extent3d {
                width: n,
                height: n,
                depth_or_array_layers: 1,
            },
        );
        self.mist_base = mist_ground(heights, n as usize, self.mist_tex.width() as usize, sea_level, world_size);
        // The skyline and sky openness of this land (horizon.rs): what
        // shadows the distance, where the cascades cannot reach.
        let t = std::time::Instant::now();
        let hside = self.horizon_tex.width();
        let hz = horizon::take_or_bake(heights, n as usize, world_size, hside as usize);
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.horizon_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &hz,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(hside),
                rows_per_image: Some(hside),
            },
            wgpu::Extent3d {
                width: hside,
                height: hside,
                depth_or_array_layers: horizon::LAYERS,
            },
        );
        if lur_base::knob::VOXEL_TIMING.is_set() {
            eprintln!("horizon map baked or waited for, and handed over, in {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
        }
        self.occlusion.reset();
        self.world_size = world_size;
        self.sea_level = sea_level;
        self.tide_range = 0.0;
        self.surf = [0.0; 4];
        self.swell = [0.0; 4];
        self.moss = NO_MOSS_RULE;
        self.terrain.reset();
        self.river_n = 0;
        self.fall_n = 0;
        self.spray_n = 0;
        self.tiles.clear();
        self.tile_w.clear();
        self.tile_snow.clear();
    }

    /// The rivers' water surface (`world::rivers::surface`) and the
    /// waterfalls' sheets, which share a buffer, and where each fall lands;
    /// empty for none.
    pub fn set_rivers(&mut self, quads: &[RiverQuad], falls: &[RiverQuad], spray: &[Spray]) {
        let all: Vec<RiverQuad> = quads.iter().chain(falls).copied().collect();
        if all.len() > RIVER_CAP {
            eprintln!("rivers: {} surface cells and fall pieces, drawing none past {RIVER_CAP}", all.len());
        }
        let n = all.len().min(RIVER_CAP);
        if n > 0 {
            self.queue.write_buffer(&self.river_buf, 0, bytemuck::cast_slice(&all[..n]));
        }
        self.river_n = quads.len().min(n) as u32;
        self.fall_n = falls.len().min(n - self.river_n as usize) as u32;
        self.spray_n = spray.len().min(SPRAY_CAP) as u32;
        if self.spray_n > 0 {
            self.queue.write_buffer(&self.spray_buf, 0, bytemuck::cast_slice(&spray[..self.spray_n as usize]));
        }
    }

    /// Replace the light a style is drawn in.
    pub fn set_look(&mut self, style: Style, look: Look) {
        self.looks[style as usize] = look;
    }

    pub fn look_of(&self, style: Style) -> Look {
        self.looks[style as usize]
    }

    /// The light and the grade of a style, to edit in place (the LOOK page).
    /// Both are uploaded on the next frame.
    pub fn look_and_grade_mut(&mut self, style: Style) -> (&mut Look, &mut Grade) {
        let i = style as usize;
        (&mut self.looks[i], &mut self.grades[i])
    }

    /// Replace a style's grade (its gradient strips and knobs).
    pub fn set_grade(&mut self, style: Style, grade: Grade) {
        self.grades[style as usize] = grade;
    }

    pub fn grade_of(&self, style: Style) -> &Grade {
        &self.grades[style as usize]
    }

    /// Send this style's grade: the knobs every frame (they are a few bytes),
    /// the strip only when its stops changed.
    /// Send the style's grade, with the weather's and the season's own
    /// exposure and saturation over it (world/weather.rs, world/season.rs): a
    /// wet day is darker and greyer, a hot one brighter and bolder, winter
    /// paler, and fair summer weather multiplies by one. Only the copy on the
    /// GPU is touched, so the LOOK page still edits the style's own.
    fn upload_grade(&mut self, style: Style, sky: &crate::world::weather::Sky, season: &crate::world::season::Phase, plain: bool, open: f32) {
        let i = style as usize;
        let g = if plain { Grade::default() } else { self.grades[i].clone() };
        let u = g.uniform();
        // Its 22 knobs, then (`gd.f.z`) how far the eye may open up; the
        // last slot (`gd.f.w`) is the adapted brightness, which the GPU
        // copies in (adapt.rs), so it is not written here.
        let mut u: Vec<f32> = u.into_iter().chain([open]).collect();
        u[10] *= (sky.brightness * season.brightness).max(0.0);
        u[13] *= (sky.saturation * season.saturation).max(0.0);
        self.bloom_on = g.bloom > 0.0;
        self.queue.write_buffer(&self.tl.grade_buf, 0, bytemuck::cast_slice(&u));
        if self.grade_sent.as_ref().is_some_and(|(s, sent)| *s == i && sent.ramp == g.ramp && sent.map == g.map) {
            return;
        }
        let px: Vec<u16> = g.strip().iter().flat_map(|c| c.iter().map(|v| f16_bits(*v)).collect::<Vec<_>>()).collect();
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.grade_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&px),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(grade::STRIP_N * 8),
                rows_per_image: Some(grade::STRIP_ROWS),
            },
            wgpu::Extent3d {
                width: grade::STRIP_N,
                height: grade::STRIP_ROWS,
                depth_or_array_layers: 1,
            },
        );
        self.grade_sent = Some((i, g));
    }

    /// Water colours (Generator::water_grid) and each alternate's share per
    /// cell of an n x n grid go in with the mist, in the mist map's b and a.
    /// The tide's range in metres (world/tide.rs); 0, the default after
    /// `set_world`, is a still sea.
    pub fn set_tide(&mut self, range: f32) {
        self.tide_range = range.max(0.0);
    }

    /// The surf breaking on this world's shores and the swell on its open
    /// sea (world/surf.rs); none after `set_world`.
    pub fn set_surf(&mut self, s: [f32; 4], swell: [f32; 4]) {
        self.surf = s;
        self.swell = swell;
    }

    /// Where the moss painted over a material's faces lies (world/moss.rs
    /// `uniform`): the shadiest facing, the shade-by-facing strength and the
    /// share's multiplier. `NO_MOSS_RULE` after `set_world`.
    pub fn set_moss(&mut self, m: [f32; 4]) {
        self.moss = m;
    }

    fn tide_on(&self) -> bool {
        self.tide_range > 0.0
    }

    /// The world's underwater visibility and light falloff.
    pub fn set_underwater(&mut self, u: crate::world::fields::Underwater) {
        self.under = [u.visibility.max(1.0), u.light.max(0.0)];
    }

    /// An atlas's tiles, each with its own light and water; none for a
    /// single world. While there are two or more, each frame blends them by
    /// where the camera is (`follow_tiles`) over whatever the set_look,
    /// set_grade, set_underwater, set_tide and set_surf calls left.
    pub fn set_tiles(&mut self, tiles: Vec<TileEnv>) {
        self.tiles = tiles;
        self.tile_w.clear();
        self.tile_snow.clear();
    }

    /// How much snow lies on upward faces in each tile (`set_tiles` order),
    /// 0 to 1. The shares cross each seam as everything else does, baked into
    /// the site map, so a snowy tile's dusting thins out into a bare one
    /// whichever side the camera stands on. Ignored without tiles; the map
    /// is drawn again only when a tile's snow has moved.
    pub fn set_tile_snow(&mut self, cover: &[f32]) {
        if self.tiles.len() < 2 || cover.len() != self.tiles.len() {
            self.tile_snow.clear();
            return;
        }
        if self.tile_snow.len() == cover.len() && self.tile_snow.iter().zip(cover).all(|(a, b)| (a - b).abs() < 0.01) {
            return;
        }
        self.tile_snow = cover.to_vec();
        self.upload_site();
    }

    /// Write the site map: `site_px` with the tiles' snow in g.
    fn upload_site(&mut self) {
        let m = self.site_tex.width() as usize;
        if self.site_px.len() != m * m * 4 {
            self.site_px = vec![0u8; m * m * 4];
        }
        if !self.tile_snow.is_empty() {
            let rects: Vec<(glam::Vec2, f32)> = self.tiles.iter().map(|t| (t.at, t.size)).collect();
            let side = self.world_size / m as f32;
            for z in 0..m {
                for x in 0..m {
                    let p = glam::Vec2::new((x as f32 + 0.5) * side, (z as f32 + 0.5) * side);
                    let w = crate::world::drawn::seam_shares(&rects, p);
                    let s: f32 = w.iter().zip(&self.tile_snow).map(|(w, s)| w * s).sum();
                    self.site_px[(z * m + x) * 4 + 1] = (s.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.site_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.site_px,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(m as u32 * 4),
                rows_per_image: Some(m as u32),
            },
            wgpu::Extent3d {
                width: m as u32,
                height: m as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Each tile's share at `cam`: eased from none `SEAM_BAND` outside its
    /// edge to all of it `SEAM_BAND` inside, so at a seam the two sides are
    /// half and half, and off every tile the nearest one holds.
    fn tile_shares(&self, cam: Vec3) -> Vec<f32> {
        let rects: Vec<(glam::Vec2, f32)> = self.tiles.iter().map(|t| (t.at, t.size)).collect();
        crate::world::drawn::seam_shares(&rects, glam::Vec2::new(cam.x, cam.z))
    }

    /// Blend the tiles' light and water for a camera at `cam`, when its
    /// shares have moved since the last blend: standing still, or deep in
    /// one tile, leaves what the LOOK page set alone.
    fn follow_tiles(&mut self, cam: Vec3) {
        if self.tiles.len() < 2 {
            return;
        }
        let w = self.tile_shares(cam);
        if w.len() == self.tile_w.len() && w.iter().zip(&self.tile_w).all(|(a, b)| (a - b).abs() < 0.002) {
            return;
        }
        // A running weighted mean: each tile in turn pulls the blend its
        // share of the total so far.
        let mut total = 0.0;
        let mut first = true;
        for (t, &share) in self.tiles.iter().zip(&w) {
            if share <= 0.0 {
                continue;
            }
            total += share;
            let f = if first { 1.0 } else { share / total };
            first = false;
            for (s, (look, grade)) in t.looks.iter().enumerate().take(self.looks.len()) {
                self.looks[s] = self.looks[s].lerp(look, f);
                self.grades[s] = if f >= 1.0 { grade.clone() } else { self.grades[s].lerp(grade, f) };
            }
            let mix = |a: f32, b: f32| a + (b - a) * f;
            self.under = [mix(self.under[0], t.under.visibility.max(1.0)), mix(self.under[1], t.under.light.max(0.0))];
            self.tide_range = mix(self.tide_range, t.tide.max(0.0));
            self.surf = std::array::from_fn(|k| mix(self.surf[k], t.surf[k]));
            self.swell = std::array::from_fn(|k| mix(self.swell[k], t.swell[k]));
        }
        self.tile_w = w;
    }

    /// The water colours with the world's own leaned toward the biome
    /// colours the water at `cam` takes (a grotto's pool), for a swimmer:
    /// the colour round them is drawn from the world's pair.
    fn water_round(&self, cam: Vec3) -> [[f32; 4]; 6] {
        let mut w = self.water;
        let (shares, n) = (&self.water_shares.0, self.water_shares.1);
        if n == 0 || self.world_size <= 0.0 {
            return w;
        }
        let cell = |v: f32| ((v / self.world_size * n as f32) as i32).clamp(0, n as i32 - 1) as usize;
        let Some(s) = shares.get(cell(cam.z) * n + cell(cam.x)) else {
            return w;
        };
        // The engine's own colours where the world sets none.
        let own = |c: [f32; 3]| [c[0], c[1], c[2], 1.0];
        let mut sh = if w[0][3] > 0.5 { w[0] } else { own(WATER_SHALLOW) };
        let mut dp = if w[1][3] > 0.5 { w[1] } else { own(WATER_DEEP) };
        for (k, share) in s.iter().enumerate() {
            let (a, b) = (w[2 + k * 2], w[3 + k * 2]);
            if a[3] > 0.5 && *share > 0.0 {
                for c in 0..3 {
                    sh[c] += (a[c] - sh[c]) * share;
                    dp[c] += (b[c] - dp[c]) * share;
                }
            }
        }
        sh[3] = 1.0;
        dp[3] = 1.0;
        w[0] = sh;
        w[1] = dp;
        w
    }

    /// How lush the ground grows across the world (world/site.rs
    /// `Site::lush_grid`, `n` square, 128 ordinary), which tilts the colour
    /// of grassy ground toward green or ochre; None for a world without site
    /// fields, which leaves every colour as it was. `shade`, the land's shade
    /// (`GenWorld::shade_grid`, 0 for unknown), goes in b for lingering snow.
    pub fn set_site(&mut self, lush: Option<&[u8]>, shade: Option<&[u8]>, n: usize) {
        let m = self.site_tex.width() as usize;
        let mut px = vec![0u8; m * m * 4];
        if let Some(s) = shade.filter(|s| s.len() == n * n && n > 0) {
            for z in 0..m {
                for x in 0..m {
                    let sx = ((x as f32 + 0.5) / m as f32 * n as f32) as usize;
                    let sz = ((z as f32 + 0.5) / m as f32 * n as f32) as usize;
                    px[(z * m + x) * 4 + 2] = s[sz.min(n - 1) * n + sx.min(n - 1)];
                }
            }
        }
        if let Some(l) = lush.filter(|l| l.len() == n * n && n > 0) {
            for z in 0..m {
                for x in 0..m {
                    let sx = ((x as f32 + 0.5) / m as f32 * n as f32) as usize;
                    let sz = ((z as f32 + 0.5) / m as f32 * n as f32) as usize;
                    let i = (z * m + x) * 4;
                    px[i] = l[sz.min(n - 1) * n + sx.min(n - 1)];
                    px[i + 3] = 255;
                }
            }
        }
        self.site_px = px;
        self.upload_site();
    }

    pub fn set_mist(&mut self, mist: &[f32], n: usize, water: ([[f32; 4]; 6], Vec<[f32; 2]>)) {
        self.water = water.0;
        let shares = water.1;
        self.water_shares = (shares.clone(), n);
        let m = self.mist_tex.width() as usize;
        let mut px = vec![0u16; m * m * 4];
        for z in 0..m {
            for x in 0..m {
                let sx = ((x as f32 + 0.5) / m as f32 * n as f32) as usize;
                let sz = ((z as f32 + 0.5) / m as f32 * n as f32) as usize;
                let v = mist.get(sz.min(n - 1) * n + sx.min(n - 1)).copied().unwrap_or(0.0);
                let i = (z * m + x) * 4;
                px[i] = f16_bits(v);
                px[i + 1] = f16_bits(self.mist_base[z * m + x]);
                if let Some(s) = shares.get(sz.min(n - 1) * n + sx.min(n - 1)) {
                    px[i + 2] = f16_bits(s[0]);
                    px[i + 3] = f16_bits(s[1]);
                }
            }
        }
        self.mist_any = mist.iter().any(|v| *v > 0.001);
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.mist_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&px),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(m as u32 * 8),
                rows_per_image: Some(m as u32),
            },
            wgpu::Extent3d {
                width: m as u32,
                height: m as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    /// A new material table is installed: its recipes may differ and their
    /// number may too, so build the block layers again for the current style,
    /// in a new array (and scene bind group) when the count changed.
    fn reload_blocks(&mut self) {
        let layers = crate::world::matlib::layer_count().max(1);
        if layers != self.blocks.depth_or_array_layers() {
            self.blocks = make_blocks(&self.device, layers);
            self.rebuild_scene_bg();
        }
        upload_blocks(&self.queue, &self.blocks, self.style);
    }

    /// Make the scene bind group again, after one of the resources in it
    /// was replaced (the block array, the palette, the polish map).
    fn rebuild_scene_bg(&mut self) {
        {
            let blocks = blocks_view(&self.blocks);
            let heights = self.heights_tex.create_view(&Default::default());
            let mist = self.mist_tex.create_view(&Default::default());
            let horizon = self.horizon_tex.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            });
            self.data_bg = data_bind_group(
                &self.device,
                &self.data_bgl,
                &SceneRes {
                    quads: &self.terrain.quad_buf,
                    chunks: &self.terrain.chunk_buf,
                    mats: &self.mat_buf,
                    blocks: &blocks,
                    blocks_samp: &self.blocks_samp,
                    heights: &heights,
                    palette: &self.palette_buf,
                    equads: &self.equad_buf,
                    einst: &self.einst_buf,
                    mist: &mist,
                    horizon: &horizon,
                    overlay: &self.overlay_buf,
                    lamps: &self.lamp_buf,
                    rivers: &self.river_buf,
                    sprays: &self.spray_buf,
                    plates: &self.plate_buf,
                    font_atlas: &self.hud.atlas,
                    font_samp: &self.hud.atlas_samp,
                    grade_strip: &self.grade_tex.create_view(&Default::default()),
                    grade: &self.tl.grade_buf,
                    polish: &self.polish_tex.create_view(&Default::default()),
                    site: &self.site_tex.create_view(&Default::default()),
                    slopes: &self.slope_tex.create_view(&Default::default()),
                    clouds: &self.cloud.tex.create_view(&Default::default()),
                    sky: &self.sky_map.view,
                },
            );
        }
    }

    /// Send the GPU the polish marks it hasn't had (polish.rs): all of them
    /// over a blank map when a new race (or a new world) started. The map
    /// is one blank texel until there is a mark to draw, and then a texel
    /// to the metre of this world (`polish::side`).
    fn upload_polish(&mut self, m: &polish::Marks) {
        if m.race != self.polish_race || m.marks.len() < self.polish_sent {
            self.polish_race = m.race;
            self.polish_sent = 0;
            if self.polish_tex.width() != 1 {
                self.polish_tex = polish_texture(&self.device, 1);
                self.rebuild_scene_bg();
            }
        }
        if self.polish_sent == m.marks.len() {
            return;
        }
        let side = polish::side(self.world_size, self.device.limits().max_texture_dimension_2d);
        if self.polish_tex.width() != side {
            self.polish_tex = polish_texture(&self.device, side);
            self.rebuild_scene_bg();
        }
        for mark in &m.marks[self.polish_sent..] {
            let Some(([x0, x1], [z0, z1])) = polish::texels(mark, self.world_size, side) else { continue };
            let (w, h) = (x1 - x0, z1 - z0);
            let px: Vec<u8> = std::iter::repeat_n(polish::texel(mark), (w * h) as usize).flatten().collect();
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.polish_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: x0, y: z0, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                &px,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        }
        self.polish_sent = m.marks.len();
    }

    /// Upload the entity palette alone: the fixed block and every model's
    /// block (models::FIXED_SLOTS). The buffer grows to fit, so a world has
    /// no limit on its colours. The EDIT page paints a creature's colours
    /// without rebuilding a thing, and re-sending every mesh for that would
    /// be the one expensive part left.
    pub fn set_palette(&mut self, palette: &[[f32; 4]]) {
        let bytes = std::mem::size_of_val(palette) as u64;
        if bytes > self.palette_buf.size() {
            // Room to spare, so the EDIT page adding a colour or two does not
            // make a new buffer each time.
            self.palette_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("palette"),
                size: bytes.next_power_of_two(),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.rebuild_scene_bg();
        }
        self.queue.write_buffer(&self.palette_buf, 0, bytemuck::cast_slice(palette));
    }

    /// Upload the entity models and their palette. Each model's palette
    /// block goes into the top half of its quads' second word, which an
    /// entity quad leaves free (mesh/quad.rs) and `vs_entity` adds to the
    /// voxel's slot.
    pub fn set_models<'a>(&mut self, models: impl IntoIterator<Item = ModelMeshes<'a>>, palette: &[[f32; 4]]) {
        self.set_palette(palette);
        let mut all: Vec<[u32; 4]> = Vec::new();
        self.models.clear();
        for m in models {
            assert!(m.block <= 0xffff, "palette block {} past what a quad holds", m.block);
            let quads = |q: &[[u32; 4]], all: &mut Vec<[u32; 4]>| -> (u32, u32) {
                let at = all.len() as u32;
                all.extend(q.iter().map(|q| [q[0], (q[1] & 0xffff) | m.block << crate::mesh::quad::SLOT_SHIFT, q[2], q[3]]));
                (at, q.len() as u32)
            };
            // A decimated mesh's vertex keeps its palette block where a quad
            // does, in the top half of its second word.
            let verts = |v: &[[u32; 4]], all: &mut Vec<[u32; 4]>| -> (u32, u32) {
                let at = all.len() as u32;
                all.extend(v.iter().map(|v| [v[0], (v[1] & 0xffff) | m.block << 16, v[2], v[3]]));
                (at, v.len() as u32)
            };
            let (offset, count) = quads(m.square, &mut all);
            let (coarse, near, far) = (quads(m.coarse, &mut all), verts(m.near, &mut all), verts(m.far, &mut all));
            // See-through if any voxel's palette row says so, in the square
            // quads (slot in the second word's low byte) or the decimated
            // mesh (the fourth word's).
            let base = material::PALETTE_BASE as u32;
            let see = |mat: u32| palette.get((mat.max(base) - base + m.block) as usize).is_some_and(|p| lur_world::defs::clear_of(*p).is_some());
            let clear = m.square.iter().any(|q| see(q[1] & 255)) || m.near.iter().any(|v| see(v[3] & 255));
            self.models.push(ModelRange { offset, count, coarse, near, far, clear, faceted: m.faceted, cards: m.cards });
        }
        // The buffer grows to hold them: a world's creatures with all their
        // levels are a few times what their square models alone were.
        let bytes = (all.len() * 16) as u64;
        if bytes > self.equad_buf.size() {
            self.equad_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("entity quads"),
                size: bytes.next_power_of_two(),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.rebuild_scene_bg();
        }
        self.queue.write_buffer(&self.equad_buf, 0, bytemuck::cast_slice(&all));
    }

    /// The level an instance of model `m` draws at, by how many pixels one
    /// of its voxels covers at its distance (`px_per_m`: the pixels a metre
    /// covers a metre away).
    fn lod_of(&self, m: usize, inst: &Instance, cam: Vec3, px_per_m: f32) -> Lod {
        let Some(r) = self.models.get(m) else { return Lod::Square };
        if r.near.1 == 0 && r.coarse.1 == 0 {
            return Lod::Square;
        }
        let d = (Vec3::new(inst.pos_yaw[0], inst.pos_yaw[1], inst.pos_yaw[2]) - cam).length().max(0.01);
        let px = inst.info[0].abs() * px_per_m / d;
        // Feather cards draw up close or not at all (their far is empty).
        if r.cards {
            return if self.feathers && px >= DECIMATED_SWITCH_PX { Lod::Near } else { Lod::Far };
        }
        if (self.decimated || r.faceted) && r.near.1 > 0 {
            if px >= DECIMATED_SWITCH_PX || r.far.1 == 0 {
                Lod::Near
            } else {
                Lod::Far
            }
        } else if px < VOXEL_SWITCH_PX && r.coarse.1 > 0 {
            Lod::Coarse
        } else {
            Lod::Square
        }
    }

    /// What a run of instances at a level draws: the vertex range (six a
    /// quad, three a triangle) and whether it is triangles.
    fn lod_range(r: &ModelRange, lod: Lod) -> (u32, u32, bool) {
        match lod {
            Lod::Square => (r.offset * 6, (r.offset + r.count) * 6, false),
            Lod::Coarse => (r.coarse.0 * 6, (r.coarse.0 + r.coarse.1) * 6, false),
            Lod::Near => (r.near.0, r.near.0 + r.near.1, true),
            Lod::Far => (r.far.0, r.far.0 + r.far.1, true),
        }
    }

    /// The cheapest level of the mode in use, which is what shadows cast.
    fn shadow_lod(r: &ModelRange, lod: Lod) -> Lod {
        match lod {
            Lod::Near | Lod::Far if r.far.1 > 0 => Lod::Far,
            Lod::Square | Lod::Coarse if r.coarse.1 > 0 => Lod::Coarse,
            l => l,
        }
    }

    fn draw_view(&mut self, v: usize, rect: [u32; 4], streamer: &Streamer, p: &FrameParams, hud: &Hud, target: &wgpu::TextureView) -> FrameStats {
        let t0 = Instant::now();
        // The GPU timers and counters follow one submission a frame: the
        // first view's.
        let first = v == 0;
        let mut stats = FrameStats::default();
        self.follow_tiles(p.cam_pos);
        self.set_tile_snow(&p.tile_snow);
        let view_proj = p.proj * p.view;
        let shadows = p.shadows;
        self.upload_polish(p.polish);
        // New materials and a new style together (the first frame of a
        // world) paint the blocks once, in the new style.
        let restyle = p.style != self.style;
        self.style = p.style;
        if crate::world::matlib::generation() != self.mat_gen {
            self.mat_gen = crate::world::matlib::generation();
            self.queue.write_buffer(&self.mat_buf, 0, bytemuck::cast_slice(&material_rows()));
            self.reload_blocks();
        } else if restyle {
            upload_blocks(&self.queue, &self.blocks, self.style);
        }
        // How far the eye may open up in the dark (render/adapt.rs): to
        // the cave's kind's exposure as far as the camera is in a cave of a
        // kind (`FrameParams::cave`), a little at night outside, and not at
        // all by day outside, where the grades are tuned as they are.
        let sun_y = crate::world::clock::sun_dir(p.hour).y;
        let night = 1.0 - ((sun_y + 0.12) / 0.18).clamp(0.0, 1.0);
        let night = night * night * (3.0 - 2.0 * night);
        let open = 1.0 + (NIGHT_OPEN - 1.0) * night;
        let cap = open + (p.cave[2][3].max(1.0) - open) * p.cave[0][3];
        self.upload_grade(self.style, &p.sky, &p.season, p.plain_grade, if p.space { 1.0 } else { cap });
        // 1 for the saturated style's soft path (shaders still call it calm).
        let calm = if self.style == Style::Saturated { 1.0f32 } else { 0.0 };
        // z: the projection's near distance, to turn reversed depth into metres.
        let near = p.proj.w_axis.z;
        // This frame's sun first: the grade and the rays read it.
        let (mut lk, mut sun, mut air) = daylight::apply(self.looks[self.style as usize], &Sun::default(), p.hour);
        if self.style == Style::Saturated {
            daylight::palette_study(&mut lk, &mut sun, &mut air);
        }
        // The weather, over whatever the hour decided (world/weather.rs),
        // and the season's own warm or cool over that (world/season.rs).
        daylight::weather(&mut lk, &mut sun, &mut air, &p.sky);
        // A lightning flash lights the whole sky, and so the land under it,
        // a cold blue-white for as long as the stroke lasts.
        let flash = p.bolt[3].clamp(0.0, 1.0);
        if flash > 0.0 {
            for (c, k) in [(&mut lk.zenith, 0.45), (&mut lk.horizon, 0.6), (&mut lk.ambient, 0.4)] {
                c[0] += 0.7 * k * flash;
                c[1] += 0.76 * k * flash;
                c[2] += 1.0 * k * flash;
            }
        }
        // Fog lying in the hollows after a clear, still night (world/damp.rs).
        air.mist_floor += p.ground_fog;
        air.warmth += p.season.warmth;
        self.sun = sun;
        self.air = air;
        // post.wgsl `Post`: the style, then the streaks and a wrapped clock
        // for them (they move along their rays).
        // Filled whole and written once: the five parts used to be five
        // writes, each with its own staging allocation.
        let mut post = [0.0f32; 72];
        post[..24].copy_from_slice(&[
                calm,
                p.screen.blur.clamp(0.0, 1.0),
                near,
                self.air.warmth,
                p.screen.streaks.clamp(0.0, 1.0),
                p.time.rem_euclid(64.0),
                p.mirage_floor,
                0.0,
                // The weather's falling stuff, where the camera is looking so
                // it sweeps past as you turn, and the horizon colour the rain
                // is lit by (post.wgsl `precipitation`).
                p.sky.rain.clamp(0.0, 1.0),
                p.sky.snow.clamp(0.0, 1.0),
                p.sky.wind.max(0.0),
                p.cam_fwd.z.atan2(p.cam_fwd.x),
                p.cam_fwd.y,
                lk.horizon[0],
                lk.horizon[1],
                lk.horizon[2],
                // The mirage and the reflections (post.wgsl `mirage`, `mirror`).
                p.cam_fwd.y.clamp(-1.0, 1.0).asin(),
                1.0 / p.proj.y_axis.y.max(1e-4),
                if p.underwater { 0.0 } else { p.mirage.clamp(0.0, 1.0) },
                if p.underwater || !reflections_on() { 0.0 } else { 1.0 },
                p.cam_pos.x,
                p.cam_pos.y,
                p.cam_pos.z,
                p.sea,
        ]);
        let vp = p.proj * p.view;
        post[24..40].copy_from_slice(&vp.to_cols_array());
        post[40..56].copy_from_slice(&vp.inverse().to_cols_array());
        let j = &p.screen;
        post[56..60].copy_from_slice(&j.tint);
        post[60..64].copy_from_slice(&[j.lean[0], j.lean[1], j.fringe, 0.0]);
        post[64..68].copy_from_slice(&[j.drain, j.dark, j.warmth, 0.0]);
        // Where the view's corner is in the window, which the post pass
        // takes off its pixel positions to read the view's own targets.
        post[68..70].copy_from_slice(&[rect[0] as f32, rect[1] as f32]);
        // Mirrored, and the view's width to turn it over in (post.wgsl).
        post[70..72].copy_from_slice(&[if p.mirror { 1.0 } else { 0.0 }, rect[2] as f32]);
        self.queue.write_buffer(&self.post_buf, 0, bytemuck::cast_slice(&post));
        let l = p.lens.unwrap_or_default();
        let lens = [l.frame[0], l.frame[1], l.frame[2], l.frame[3], l.focus_m, l.blur_inf, l.blur_max, l.mask];
        self.queue.write_buffer(&self.lens_buf, 0, bytemuck::cast_slice(&lens));
        let shafts = foliage::sun_shafts(p.proj * p.view, p.cam_pos, self.sun.dir, self.sun.intensity, p.time, p.underwater, self.air.night);
        self.queue.write_buffer(&self.shaft_buf, 0, bytemuck::cast_slice(&shafts));

        let jobs = self.shadow.plan(&ShadowView {
            focus: p.cam_pos,
            sun: self.sun.dir,
            axis: daylight::path_axis(),
            changes: self.terrain.changes,
            soft: crate::world::clock::path().shadow_soft,
            on: shadows,
        });

        // Cull and build indirect draws.
        let t_dl = Instant::now();
        let planes = frustum_planes(view_proj);
        let cam = p.cam_pos;
        let sun = self.sun.dir;
        let back_dirs: [bool; 6] = std::array::from_fn(|d| crate::mesh::dir_normal(d).dot(sun) < 0.0);
        // For the other directions, the tilted quads that could still face away
        // from the sun: a class leaning at most b can when the axis is more than
        // 90 - b degrees from the sun.
        let shadow_lean: [usize; 6] = std::array::from_fn(|d| {
            let a = crate::mesh::dir_normal(d).dot(sun).clamp(-1.0, 1.0).acos();
            crate::mesh::LEANS.iter().take_while(|(cos, _)| a + cos.acos() <= std::f32::consts::FRAC_PI_2).count()
        });
        self.draws.clear();
        // Main-pass draws carry their distance so they can go out front to back,
        // letting the depth test reject hidden fragments before shading.
        let mut main = std::mem::take(&mut self.main_list);
        let mut sprite_list = std::mem::take(&mut self.sprite_list);
        sprite_list.clear();
        // Window glass, after the sprites: drawn far to near over the rest.
        let mut glass_list: Vec<(f32, Draw, u32)> = Vec::new();
        let mut boxes = std::mem::take(&mut self.cull_boxes);
        boxes.clear();
        let mut shadow_lists = std::mem::take(&mut self.shadow_lists);
        main.clear();
        for l in &mut shadow_lists {
            l.clear();
        }
        // A column's whole footprint is tested before any of its chunks:
        // every chunk in it stands in the same 8 m (or coarser) square, so
        // one plane test throws out the columns to the side and behind
        // instead of one per chunk. At a 256 m radius that is about 7,800
        // columns walked for 3,400 visible chunks, and most of the walk used
        // to be spent proving the same column invisible two or three times.
        // The box is as tall as the world, which is conservative: a column
        // kept by it is still culled chunk by chunk below.
        let col_hi = streamer.world_height_m();
        // Under water nothing past about five visibilities shows (the haze
        // has hidden 99% of it), so those chunks are not drawn at all; this
        // is what pays for dense coral. Shadows still use the full test.
        let far = if p.underwater { self.under[0] * 5.0 } else { f32::INFINITY };
        let near_enough = |min: Vec3, max: Vec3| cam.clamp(min, max).distance(cam) <= far;
        // Level swaps under the CROSSFADE experiment: the columns going out
        // are drawn too, dithered against the ones coming in.
        {
            let mut now = std::mem::take(&mut self.fade_scratch);
            now.clear();
            for (_, list, t) in &streamer.fading {
                let v = -self.terrain.fade_clock(*t);
                now.extend(list.iter().map(|c| (c.slot, v)));
            }
            for (k, t) in &streamer.fading_in {
                if let Some(list) = streamer.loaded.get(k) {
                    let v = self.terrain.fade_clock(*t);
                    now.extend(list.iter().map(|c| (c.slot, v)));
                }
            }
            self.terrain.set_fades(&now);
            self.fade_scratch = now;
        }
        let drawn = streamer.drawn.iter().filter_map(|(k, fading)| streamer.loaded.get(k).map(|l| (k, l, *fading)));
        let mut fade_main = Vec::new();
        for (key, list, fading) in drawn.chain(streamer.fading.iter().map(|(k, l, _)| (k, l, true))) {
            let dest = if fading { &mut fade_main } else { &mut main };
            let (c0, c1) = key.footprint_m();
            // The same slack a chunk box gets: a sloped or rounded corner
            // moves up to a voxel, so geometry can hang a voxel outside the
            // footprint (TerrainBuffers::upload).
            let slack = key.size_m() / 32.0;
            let cmin = Vec3::new(c0.x - slack, -slack, c0.y - slack);
            let cmax = Vec3::new(c1.x + slack, col_hi + slack, c1.y + slack);
            let col_seen = aabb_in_frustum(&planes, cmin, cmax) && near_enough(cmin, cmax);
            // Shadow casters need the same test against each job's sphere, or
            // a column behind the camera would be walked for its shadows
            // alone. A sphere test against the whole footprint is cheap and
            // the chunk loop below repeats it exactly.
            let col_casts = shadows
                && jobs.iter().any(|j| j.reached_by(sun, (cmin + cmax) * 0.5, (cmax - cmin).length() * 0.5));
            // VOXEL_COLUMN_CULL=0 keeps every column, for checking that the
            // test changes nothing but the time it takes.
            let (col_seen, col_casts) = if column_cull() { (col_seen, col_casts) } else { (true, shadows) };
            if !col_seen && !col_casts {
                continue;
            }
            for c in list {
                let visible = col_seen && aabb_in_frustum(&planes, c.min, c.max) && near_enough(c.min, c.max);
                if visible {
                    stats.chunks_visible += 1;
                }
                let mut off = c.offset;
                let mut dir_off = [0u32; 6];
                for d in 0..6 {
                    dir_off[d] = off;
                    off += c.dir_counts[d];
                }
                if visible {
                    let dist = ((c.min + c.max) * 0.5 - cam).length_squared();
                    let bi = boxes.len() as u32;
                    boxes.push([c.min.x, c.min.y, c.min.z, 0.0, c.max.x, c.max.y, c.max.z, 0.0]);
                    // Sprites sit after the six face groups, where `off` now points.
                    // Fill tufts come first, then the other grass: further off a
                    // chunk skips the runs that have shrunk to nothing by then.
                    // The far grass patches come last: near chunks leave them off,
                    // and past the leaves a chunk draws only them.
                    // A chunk fading out of a level swap leaves its glass
                    // to the one coming in, or the pane would be drawn twice.
                    if c.glass > 0 && !fading {
                        glass_list.push((dist, qdraw(c.glass, off + c.sprites), bi));
                    }
                    let far = foliage::FAR.max(foliage::PATCH_FAR).max(foliage::STALK_FAR);
                    if self.foliage.on && c.sprites > 0 && dist < far * far {
                        let ranges = self.foliage.ranges;
                        let near = foliage::FILL_FADE[1] * exp::get(exp::FILL_REACH) + (foliage::NEAR - foliage::FILL_FADE[1]);
                        let skip = if !ranges || dist < near * near {
                            0
                        } else if dist < foliage::GRASS_FAR * foliage::GRASS_FAR {
                            c.sprite_fill
                        } else if dist < foliage::FAR * foliage::FAR {
                            c.sprite_fill + c.sprite_grass
                        } else {
                            // Past the leaves: the stalks and the far patches.
                            c.sprites - c.sprite_patch - c.sprite_stalk
                        };
                        // The far cover is left off only when the whole chunk
                        // is nearer than where it grows in. Judged by the
                        // centre, a coarse chunk (16 to 256 m across) still
                        // standing in under the camera while the full detail
                        // loads dropped all its cover, out to its far side:
                        // bare ground near, cover further off.
                        let reach = (cam - c.min).abs().max((cam - c.max).abs()).length();
                        let patch_from = foliage::PATCH_FADE[0];
                        let end = if ranges && reach < patch_from { c.sprites - c.sprite_patch } else { c.sprites };
                        let n = end.saturating_sub(skip);
                        if n > 0 {
                            sprite_list.push((dist, qdraw(n, off + skip), bi));
                            stats.sprites += n as u64;
                            if draw_kinds() {
                                // The runs in order: fill, grass, the rest, stalks, far cover.
                                let rest = c.sprites - c.sprite_fill - c.sprite_grass - c.sprite_stalk - c.sprite_patch;
                                let mut a = 0;
                                for (k, len) in [c.sprite_fill, c.sprite_grass, rest, c.sprite_stalk, c.sprite_patch].into_iter().enumerate() {
                                    let (lo, hi) = (a.max(skip), (a + len).min(end));
                                    stats.band_sprites[band(dist)][k] += hi.saturating_sub(lo) as u64;
                                    a += len;
                                }
                            }
                        }
                    }
                    for d in 0..6 {
                        let n = c.dir_counts[d];
                        if n == 0 {
                            continue;
                        }
                        let faces = match d {
                            0 => cam.x > c.min.x,
                            1 => cam.x < c.max.x,
                            2 => cam.y > c.min.y,
                            3 => cam.y < c.max.y,
                            4 => cam.z > c.min.z,
                            _ => cam.z < c.max.z,
                        };
                        if faces {
                            dest.push((dist, qdraw(n, dir_off[d]), bi));
                            stats.quads += n as u64;
                            if draw_kinds() {
                                for (k, &m) in c.kinds[d].iter().enumerate() {
                                    stats.kind_quads[band(dist)][k] += m as u64;
                                }
                            }
                        } else if p.slopes && c.tails[0][d] + c.rtails[0][d] > 0 {
                            // Tilted quads (sloped ground, rounded trees) can face a
                            // camera on the far side of the group's plane, e.g. a
                            // hillside above the eye seen from below, as far behind
                            // as their lean allows. Sloped quads end the group;
                            // rounded ones end just before them (see Mesh::tails).
                            let lean = lean_needed(d, cam, c.min, c.max);
                            let (t, r) = (c.tails[lean][d], c.rtails[lean][d]);
                            let sloped_start = dir_off[d] + n - c.tails[0][d];
                            for (start, k) in [(dir_off[d] + n - t, t), (sloped_start - r, r)] {
                                if k > 0 {
                                    dest.push((dist, qdraw(k, start), bi));
                                    stats.quads += k as u64;
                                }
                            }
                            if draw_kinds() {
                                // Sloped tails are ground; rounded ones split
                                // between crown and stem as the group does.
                                let b = band(dist);
                                stats.kind_quads[b][crate::stream::KIND_GROUND] += t as u64;
                                let (cr, st) = (c.kinds[d][crate::stream::KIND_CROWN], c.kinds[d][crate::stream::KIND_STEM]);
                                let crown = if cr + st > 0 { r as u64 * cr as u64 / (cr + st) as u64 } else { 0 };
                                stats.kind_quads[b][crate::stream::KIND_CROWN] += crown;
                                stats.kind_quads[b][crate::stream::KIND_STEM] += r as u64 - crown;
                            }
                        }
                    }
                }
                if col_casts {
                    let centre = (c.min + c.max) * 0.5;
                    let rc = (c.max - c.min).length() * 0.5;
                    for (ci, job) in jobs.iter().enumerate() {
                        if !job.reached_by(sun, centre, rc) {
                            continue;
                        }
                        // The slice hash costs a division, so only for the
                        // chunks the cascade reaches at all.
                        if let Some((k, n)) = job.slice {
                            if chunk_slice(c.min, n) != k {
                                continue;
                            }
                        }
                        for d in 0..6 {
                            // Directions facing away from the sun cast shadows; of
                            // the others, only sloped quads (kept at the end of the
                            // group) can, and the pipeline culls the ones that face
                            // the sun. Rounded trees are drawn as their square voxel
                            // faces here (see the shadow shader), so theirs come
                            // only from the directions facing away.
                            let n = c.dir_counts[d];
                            let (start, n) = if back_dirs[d] {
                                (dir_off[d], n)
                            } else if p.slopes {
                                let t = c.tails[shadow_lean[d]][d];
                                (dir_off[d] + n - t, t)
                            } else {
                                (0, 0)
                            };
                            if n > 0 {
                                shadow_lists[ci].push(qdraw(n, start));
                                stats.shadow_quads += n as u64;
                            }
                        }
                    }
                }
            }
        }
        let mut order = std::mem::take(&mut self.draw_order);
        near_to_far(&mut main, &mut order);
        // The fading chunks last, for their own pipeline.
        let fade_from = main.len() as u32;
        main.append(&mut fade_main);
        self.draws.extend(main.iter().map(|(_, d, _)| *d));
        let main_count = self.draws.len() as u32;
        let mut shadow_ranges = [(0u32, 0u32); 3];
        for (i, l) in shadow_lists.iter().enumerate() {
            shadow_ranges[i] = (self.draws.len() as u32, l.len() as u32);
            self.draws.extend_from_slice(l);
        }
        self.shadow_lists = shadow_lists;
        stats.draws = main_count;
        stats.shadow_draws = self.draws.len() as u32 - main_count;
        near_to_far(&mut sprite_list, &mut order);
        self.draw_order = order;
        let sprite_range = (self.draws.len() as u32, sprite_list.len() as u32);
        self.draws.extend(sprite_list.iter().map(|(_, d, _)| *d));
        glass_list.sort_by(|a, b| b.0.total_cmp(&a.0));
        let glass_range = (self.draws.len() as u32, glass_list.len() as u32);
        self.draws.extend(glass_list.iter().map(|(_, d, _)| *d));
        let n_draws = (self.draws.len() as u64).min(MAX_DRAWS) as usize;
        if n_draws > 0 {
            self.queue.write_buffer(&self.indirect_buf, 0, bytemuck::cast_slice(&self.draws[..n_draws]));
        }
        stats.drawlist_ms = t_dl.elapsed().as_secs_f32() * 1000.0;
        let culling = self.occlusion.ready(cam);
        stats.cull_skipped = self.occlusion.on && !culling;
        let mut owner = std::mem::take(&mut self.cull_owner);
        owner.clear();
        if culling {
            owner.extend(main.iter().map(|m| m.2));
            owner.resize(sprite_range.0 as usize, occlusion::NO_CHUNK);
            owner.extend(sprite_list.iter().map(|m| m.2));
            owner.extend(glass_list.iter().map(|m| m.2));
            owner.truncate(n_draws);
        }

        // Globals.
        let (bmin, bmax, bon) = match p.highlight {
            Some((a, b)) => (a, b, 1.0),
            None => (Vec3::ZERO, Vec3::ZERO, 0.0),
        };
        let s = &self.sun;
        let overlay_tested = p.overlay.packed(&mut self.overlay_lines);
        if !self.overlay_lines.is_empty() {
            self.queue.write_buffer(&self.overlay_buf, 0, bytemuck::cast_slice(&self.overlay_lines));
        }
        self.lamp_n = p.lamps.len().min(lamps::MAX) as u32;
        if self.lamp_n > 0 {
            let grid = p.lamps.grid();
            self.queue.write_buffer(&self.lamp_buf, 0, bytemuck::cast_slice(&grid.head));
            self.queue.write_buffer(&self.lamp_buf, 16, bytemuck::cast_slice(&grid.cells));
            if !grid.index.is_empty() {
                self.queue.write_buffer(&self.lamp_buf, 16 + (lamps::SIDE * lamps::SIDE * 4) as u64, bytemuck::cast_slice(&grid.index));
            }
            self.queue.write_buffer(&self.lamp_buf, lamps::LAMPS_AT, bytemuck::cast_slice(&p.lamps.packed()[..self.lamp_n as usize]));
        }
        self.plate_n = p.plates.len() as u32;
        if self.plate_n > 0 {
            self.queue.write_buffer(&self.plate_buf, 0, bytemuck::cast_slice(p.plates.packed()));
        }
        self.particles.upload(&self.queue, p.particles, p.cam_pos);
        self.signs.upload(&self.queue, p.marks, p.cam_pos);
        self.foliage.upload_trample(&self.queue, p.marks, p.cam_pos);
        let au = crate::world::aurora::uniform(p.hour);
        let sea_now = if self.tide_on() { p.sea } else { self.sea_level };
        let cloud_bake = self.cloud.rebake(cam, s.dir, p.time);
        let mut frame = Frame::zeroed();
        frame.set_camera(view_proj, cam, p.cam_fwd, cam, false, p.time);
        frame.set_screen(self.width, self.height);
        frame.sun_dir = [s.dir.x, s.dir.y, s.dir.z, 0.0];
        frame.sun_color = [s.color.x * lk.sun_tint.x, s.color.y * lk.sun_tint.y, s.color.z * lk.sun_tint.z, s.intensity * lk.sun_gain];
        frame.sky_zenith = [lk.zenith[0], lk.zenith[1], lk.zenith[2], 0.0];
        frame.sky_horizon = [lk.horizon[0], lk.horizon[1], lk.horizon[2], 0.0];
        frame.ground_color = [lk.ground[0], lk.ground[1], lk.ground[2], 0.0];
        frame.fog = [lk.fog_density, sea_now, if p.underwater { 1.0 } else { 0.0 }, self.world_size];
        frame.style = [calm, 0.0, 0.0, 0.0];
        // The northern lights put a faint green into the sky's fill.
        frame.sky_ambient = [lk.ambient[0] + 0.006 * au[0], lk.ambient[1] + 0.03 * au[0], lk.ambient[2] + 0.014 * au[0], 0.0];
        self.shadow.fill(&mut frame);
        let globals = Globals {
            frame,
            box_min: [bmin.x, bmin.y, bmin.z, bon],
            box_max: [bmax.x, bmax.y, bmax.z, 0.0],
            glow: [self.air.glow.x, self.air.glow.y, self.air.glow.z, self.air.inscatter],
            air_sun: [self.air.sun.x, self.air.sun.y, self.air.sun.z, self.air.night],
            mist: [self.air.mist_scale, self.air.mist_floor, MIST_HEIGHT, if self.mist_any { 1.0 } else { 0.0 }],
            water: if p.underwater { self.water_round(p.cam_pos) } else { self.water },
            // y: the polish map has marks (`upload_polish` makes it wider
            // than its one blank texel for the first of them).
            // z: the sun's azimuth in the skyline map's layers, 0 along +Z
            // and round through +X (scene.wgsl `horizon_shadow`).
            lamps: [
                self.lamp_n as f32,
                if self.polish_tex.width() > 1 { 1.0 } else { 0.0 },
                (s.dir.x.atan2(s.dir.z) / std::f32::consts::TAU * horizon::AZIMUTHS as f32).rem_euclid(horizon::AZIMUTHS as f32),
                p.hour,
            ],
            weather: p.sky.uniform(),
            season: p.season.uniform(),
            aurora: au,
            under: [p.water_level, self.under[0], self.under[1], if p.water_level > sea_now + 0.05 { 1.0 } else { 0.0 }],
            snow: [p.snow_cover, if p.space { 1.0 } else { 0.0 }, p.frost_coats, if self.tile_snow.is_empty() { 0.0 } else { 1.0 }],
            studio: p.studio.map_or([0.0; 4], |(x, z, half)| [x, z, half, 1.0]),
            damp: if p.space { [0.0; 4] } else { p.damp },
            bolt: p.bolt,
            tide: [self.sea_level - sea_now, self.tide_range, self.sea_level, if self.tide_on() { 1.0 } else { 0.0 }],
            surf: if p.space { [0.0; 4] } else { self.surf },
            swell: if p.space { [0.0; 4] } else { self.swell },
            exp: exp::uniform(),
            cloud_map: match cloud_bake.or(self.cloud.at) {
                Some([x, z]) => [x, z, CLOUD_MAP_M, 1.0],
                _ => [0.0; 4],
            },
            levels: {
                let [a, b] = streamer.level_edges();
                [a, b, self.terrain.fade_clock(std::time::Instant::now()), streamer.crossfade.max(1e-3)]
            },
            moss: self.moss,
            cave: if p.space { [[0.0; 4]; 3] } else { p.cave },
            lantern: if p.space { [[0.0; 4]; 2] } else { p.lantern },
            openings: if p.space { [[0.0; 4]; 2 * OPENINGS] } else { p.openings },
        };
        self.queue.write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&globals));

        // Entities: each picks its level, then they are uploaded sorted by
        // model and level, so the same part of a whole herd is one draw.
        // This is the only sort the list gets: the game hands it over in
        // the order it was made. Instances with one key keep that order
        // (the index breaks the tie), so what is drawn first among them
        // does not hang on how the sort happens to move equal keys.
        let n_inst = p.entities.len().min(MAX_INSTANCES as usize);
        self.decimated = p.decimated;
        self.feathers = p.feathers;
        let px_per_m = p.proj.y_axis.y.abs() * self.height as f32 * 0.5;
        let mut order = std::mem::take(&mut self.ent_order);
        order.clear();
        for (i, (m, inst)) in p.entities[..n_inst].iter().enumerate() {
            let lod = self.lod_of(*m, inst, p.cam_pos, px_per_m);
            let kind = if inst.shift[3] > GLASS - 0.5 {
                Kind::Glass
            } else if inst.fade[0] > 0.0 || inst.fade[2] > 0.0 || self.models.get(*m).is_some_and(|r| r.clear) {
                Kind::Fade
            } else {
                Kind::Solid
            };
            order.push(((*m as u64) << 4 | (lod as u64) << 2 | kind as u64, i as u32, lod));
        }
        order.sort_unstable_by_key(|o| (o.0, o.1));
        if n_inst > 0 {
            self.inst_scratch.clear();
            self.inst_scratch.extend(order.iter().map(|o| p.entities[o.1 as usize].1));
            self.queue.write_buffer(&self.einst_buf, 0, bytemuck::cast_slice(&self.inst_scratch));
        }
        let mut runs = std::mem::take(&mut self.runs);
        runs.clear();
        for (i, o) in order.iter().enumerate() {
            let m = p.entities[o.1 as usize].0;
            let kind = Kind::of(o.0 & 3);
            match runs.last_mut() {
                Some(r) if r.0 == m && r.3 == kind && r.4 == o.2 => r.2 += 1,
                _ => runs.push((m, i as u32, 1, kind, o.2)),
            }
        }
        self.ent_order = order;
        stats.entities = n_inst as u32;
        // Quads drawn, a decimated mesh counting as a square one of the same
        // triangles would (two to a quad).
        stats.entity_quads = runs
            .iter()
            .map(|&(m, _, n, _, lod)| {
                self.models.get(m).map_or(0, |r| {
                    // Six vertices are a quad, or two triangles.
                    let (a, b, _) = Self::lod_range(r, lod);
                    (b - a) as u64 / 6 * n as u64
                })
            })
            .sum();

        // HUD.
        let n_hud = self.hud.upload(hud, self.width, self.height);

        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        let timing = first && self.timer_on;
        if let (Some(t), true) = (&mut self.timer, timing) {
            t.poll(&self.device);
            t.begin(&mut enc);
        }
        let prof = self.prof.as_ref().filter(|_| first);
        if let Some(pr) = prof {
            pr.at_encoder(&mut enc, 0);
        }
        if let Some(at) = cloud_bake {
            let view = self.cloud.tex.create_view(&Default::default());
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cloud map"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.cloud.pipe);
            pass.set_bind_group(0, &self.frame_bg, &[]);
            pass.draw(0..3, 0..1);
            drop(pass);
            self.cloud.at = Some(at);
        }
        if !lur_base::knob::LUR_SKY_LOOKUP.off() {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sky map"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.sky_map.view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.sky_map.pipe);
            pass.set_bind_group(0, &self.frame_bg, &[]);
            pass.set_bind_group(1, &self.shadow.lit_bg, &[]);
            pass.set_bind_group(2, &self.sky_map.bg, &[]);
            pass.draw(0..3, 0..1);
        }

        self.main_list = main;
        self.sprite_list = sprite_list;
        self.cull_boxes = boxes;
        self.cull_owner = owner;
        let land = Land {
            r: self,
            runs: &runs,
            main: main_count,
            fade_from,
            shadow: shadow_ranges,
            sprites: sprite_range,
            glass: glass_range,
            overlay_tested,
            highlight: p.highlight.is_some(),
            swell: globals.swell[2] > 0.0,
            first,
        };
        draw_shadows(&mut enc, &self.shadow, &jobs, &self.frame_bg, &[&land]);
        if let Some(pr) = prof {
            pr.at_encoder(&mut enc, 1);
        }
        if culling {
            self.occlusion.cull(&self.queue, &mut enc, &self.cull_boxes, &self.cull_owner);
        }
        draw_main(&mut enc, &self.targets.scene, &self.shadow, &self.frame_bg, &[&land]);
        self.targets.adapt.draw(&self.queue, &mut enc, &self.tl.grade_buf, p.cam_pos, p.time);
        if self.bloom_on {
            self.targets.bloom.draw(&mut enc);
        }
        if shafts[2] > 0.001 {
            let mut pass = full_screen(&mut enc, "rays", &self.targets.rays);
            pass.set_pipeline(&self.p_rays);
            pass.set_bind_group(0, &self.targets.rays_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        {
            // The first view clears the window; the rest draw beside it.
            let mut pass = if first { full_screen(&mut enc, "post", target) } else { lur_render::pass::over_screen(&mut enc, "post", target) };
            let [x, y, w, h] = rect;
            if (x, y, w, h) != (0, 0, self.surface.0, self.surface.1) {
                pass.set_viewport(x as f32, y as f32, w as f32, h as f32, 0.0, 1.0);
            }
            pass.set_pipeline(&self.p_post);
            pass.set_bind_group(0, &self.targets.post_bg, &[]);
            pass.draw(0..3, 0..1);
            self.hud.draw(&mut pass, n_hud);
        }
        // For the next frame's culling.
        self.occlusion.build(&mut enc, view_proj, cam);
        if let (Some(t), true) = (&mut self.timer, timing) {
            t.end(&mut enc);
        }
        if let Some(pr) = prof {
            pr.at_encoder(&mut enc, 8);
            pr.resolve(&mut enc);
        }
        let counts = self.counts.as_ref().filter(|_| first);
        if let Some(c) = counts {
            c.resolve(&mut enc);
        }
        self.queue.submit(Some(enc.finish()));
        if let (Some(t), true) = (&mut self.timer, timing) {
            t.submitted();
        }
        if let (Some(pr), true) = (&mut self.prof, first) {
            pr.collect(&self.device);
        }
        if let (Some(c), true) = (&mut self.counts, first) {
            c.collect(&self.device);
        }
        self.runs = runs;
        stats.cpu_ms = t0.elapsed().as_secs_f32() * 1000.0;
        stats
    }

    /// GPU milliseconds by part, averaged over every frame drawn
    /// (VOXEL_GPU_PROFILE=1), and what each part made the GPU do
    /// (VOXEL_GPU_STATS=1; `GpuCounts::run_averages`).
    pub fn gpu_run_times(&self) -> Vec<(&'static str, f64)> {
        self.prof.as_ref().map_or(Vec::new(), |p| p.run_averages())
    }
    /// Time the GPU's frames, for the stats panel. Turning it off forgets
    /// the times so far.
    pub fn set_gpu_timer(&mut self, on: bool) {
        if self.timer_on && !on {
            if let Some(t) = &mut self.timer {
                t.clear();
            }
        }
        self.timer_on = on;
    }

    /// The average GPU milliseconds of the last frames timed, if the timer
    /// is on and the adapter has timestamps.
    pub fn gpu_ms(&self) -> Option<f32> {
        self.timer.as_ref().filter(|_| self.timer_on).and_then(|t| t.ms())
    }

    pub fn gpu_run_counts(&self) -> Vec<(&'static str, [f64; 4])> {
        self.counts.as_ref().map_or(Vec::new(), |c| c.run_averages())
    }

    /// Draw `n` quads from quad `first` of a buffer whose vertex shader takes
    /// four corners a quad, as many draws as the shared index list needs.
    fn draw_quads(&self, pass: &mut wgpu::RenderPass<'_>, first: u32, n: u32) {
        pass.set_index_buffer(self.quad_index.slice(..), wgpu::IndexFormat::Uint32);
        let mut at = 0;
        while at < n {
            let k = (n - at).min(QUAD_INDEX);
            pass.draw_indexed(0..6 * k, ((first + at) * 4) as i32, 0..1);
            at += k;
        }
    }

    fn multi_draw(&self, pass: &mut wgpu::RenderPass<'_>, start: u32, count: u32) {
        pass.set_index_buffer(self.quad_index.slice(..), wgpu::IndexFormat::Uint32);
        if self.multi_draw {
            pass.multi_draw_indexed_indirect(&self.indirect_buf, start as u64 * 20, count);
        } else {
            for i in 0..count {
                pass.draw_indexed_indirect(&self.indirect_buf, (start + i) as u64 * 20);
            }
        }
    }
}

/// Lurelia's drawing, worked out earlier in the frame from what can be seen.
/// It is one feature because the order matters within a step too: water, then
/// the smoke over it, then see-through creatures.
struct Land<'a> {
    r: &'a Renderer,
    runs: &'a [(usize, u32, u32, Kind, Lod)],
    /// How many of the indirect draws are the terrain's; they come first,
    /// and those from `fade_from` on are in a cross-fade.
    main: u32,
    fade_from: u32,
    /// Each shadow job's draws, and the sprites' (first, how many).
    shadow: [(u32, u32); 3],
    sprites: (u32, u32),
    /// The window glass's draws (first, how many), far to near.
    glass: (u32, u32),
    /// How many of the overlay's lines the world can hide; they come first.
    overlay_tested: u32,
    highlight: bool,
    /// The open sea is a mesh the swell moves: the same test `vs_water` makes.
    swell: bool,
    /// The first view of the frame: the one the GPU timers follow.
    first: bool,
}

impl Feature for Land<'_> {
    fn shadow(&self, index: usize, job: &ShadowJob, pass: &mut wgpu::RenderPass<'_>) {
        let r = self.r;
        pass.set_bind_group(2, &r.data_bg, &[]);
        let (start, count) = self.shadow[index];
        if count > 0 {
            pass.set_pipeline(&r.p_shadow_terrain);
            r.multi_draw(pass, start, count);
        }
        // Creatures cast shadows in cascades 0 and 1 (on the last slice of 1).
        if !self.runs.is_empty() && job.moving {
            for tris in [false, true] {
                pass.set_pipeline(if tris { &r.p_shadow_entity_tri } else { &r.p_shadow_entity });
                for &(m, first, n, _, lod) in self.runs {
                    let model = &r.models[m];
                    if model.cards {
                        continue;
                    }
                    let (a, b, t) = Renderer::lod_range(model, Renderer::shadow_lod(model, lod));
                    if t == tris && b > a {
                        pass.draw(a..b, first..first + n);
                    }
                }
            }
        }
    }

    fn draw(&self, step: Step, pass: &mut wgpu::RenderPass<'_>) {
        let r = self.r;
        let prof = r.prof.as_ref().filter(|_| self.first);
        let counts = r.counts.as_ref().filter(|_| self.first);
        pass.set_bind_group(2, &r.data_bg, &[]);
        match step {
            Step::Solid => {
                if let Some(c) = counts {
                    c.begin(pass, 0);
                }
                if self.fade_from > 0 {
                    pass.set_pipeline(&r.p_terrain);
                    r.multi_draw(pass, 0, self.fade_from);
                }
                if self.main > self.fade_from {
                    pass.set_pipeline(&r.p_terrain_fade);
                    r.multi_draw(pass, self.fade_from, self.main - self.fade_from);
                }
                if let Some(c) = counts {
                    c.end(pass);
                }
                if let Some(pr) = prof {
                    pr.in_pass(pass, 2);
                }
                for (kind, quads, tris_p) in [(Kind::Solid, &r.p_entity, &r.p_entity_tri), (Kind::Fade, &r.p_entity_fade, &r.p_entity_tri_fade)] {
                    if !self.runs.iter().any(|run| run.3 == kind) {
                        continue;
                    }
                    for tris in [false, true] {
                        pass.set_pipeline(if tris { tris_p } else { quads });
                        for &(m, first, n, _, lod) in self.runs.iter().filter(|run| run.3 == kind && !r.models[run.0].cards) {
                            let (a, b, t) = Renderer::lod_range(&r.models[m], lod);
                            if t == tris && b > a {
                                pass.draw(a..b, first..first + n);
                            }
                        }
                    }
                }
                // Feather cards, solid or fading in, by their own pipeline.
                let mut set = false;
                for &(m, first, n, kind, lod) in self.runs.iter().filter(|run| run.3 != Kind::Glass && r.models[run.0].cards) {
                    let (a, b, _) = Renderer::lod_range(&r.models[m], lod);
                    if b > a && kind != Kind::Glass {
                        if !set {
                            pass.set_pipeline(&r.p_entity_feather);
                            set = true;
                        }
                        pass.draw(a..b, first..first + n);
                    }
                }
                if let Some(pr) = prof {
                    pr.in_pass(pass, 3);
                }
                if let Some(c) = counts {
                    c.begin(pass, 1);
                }
                if self.sprites.1 > 0 {
                    pass.set_pipeline(&r.foliage.pipeline);
                    pass.set_bind_group(3, &r.foliage.bg, &[]);
                    r.multi_draw(pass, self.sprites.0, self.sprites.1);
                }
                if let Some(c) = counts {
                    c.end(pass);
                }
                if let Some(pr) = prof {
                    pr.in_pass(pass, 4);
                }
            }
            Step::Marks => {
                // Prints on the ground, multiplied into the land before anything
                // that stands on it is drawn over them.
                r.signs.draw(pass);
                // Sign boards and their letters: solid things in the world, so
                // they go in before the sky and the water, writing depth (the
                // letters' clear pixels discard, so they write none).
                if r.plate_n > 0 {
                    pass.set_pipeline(&r.p_plate);
                    pass.draw(0..6, 0..r.plate_n);
                }
                // Chips and leaves are solid too, and write depth.
                r.particles.draw_solid(pass);
            }
            Step::Sky => {
                pass.set_pipeline(&r.p_sky);
                pass.draw(0..3, 0..1);
                if let Some(pr) = prof {
                    pr.in_pass(pass, 5);
                }
                if r.foliage.on {
                    pass.set_pipeline(&r.foliage.motes);
                    pass.set_bind_group(3, &r.foliage.bg, &[]);
                    pass.draw(0..6, 0..foliage::MOTES);
                }
                if let Some(pr) = prof {
                    pr.in_pass(pass, 6);
                }
            }
            Step::Transparent => {
                pass.set_pipeline(&r.p_water);
                // The open sea: a mesh round the camera that the swell moves, or
                // one quad where there is none (vs_water). With a tide, a second
                // plane at high water for the hollows the open sea cannot reach.
                if self.swell {
                    pass.set_index_buffer(r.sea_index.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..6 * (SEA_GRID - 1) * (SEA_GRID - 1), 0, 0..1);
                } else {
                    pass.draw(0..6, 0..1);
                }
                if r.tide_on() {
                    pass.set_pipeline(&r.p_water_basin);
                    pass.draw(0..6, 1..2);
                }
                if r.river_n > 0 {
                    pass.set_pipeline(&r.p_river);
                    r.draw_quads(pass, 0, r.river_n);
                }
                if r.fall_n > 0 {
                    pass.set_pipeline(&r.p_fall);
                    r.draw_quads(pass, r.river_n, r.fall_n);
                }
                if r.spray_n > 0 {
                    // Instance i is spray piece i % SPRAY of waterfall i / SPRAY.
                    pass.set_pipeline(&r.p_spray);
                    pass.draw(0..6, 0..r.spray_n * SPRAY);
                }
                // Dust, smoke and splashes: blended over the water, far to near.
                r.particles.draw_soft(pass);
                // Window glass: over the water and the smoke, writing no
                // depth, the furthest panes first.
                if self.glass.1 > 0 {
                    pass.set_pipeline(&r.p_terrain_glass);
                    r.multi_draw(pass, self.glass.0, self.glass.1);
                }
                // See-through entities (a pickup turning over its pad): over
                // everything solid, writing no depth, in no particular order.
                if self.runs.iter().any(|run| run.3 == Kind::Glass) {
                    for tris in [false, true] {
                        pass.set_pipeline(if tris { &r.p_entity_tri_glass } else { &r.p_entity_glass });
                        for &(m, first, n, _, lod) in self.runs.iter().filter(|run| run.3 == Kind::Glass && !r.models[run.0].cards) {
                            let (a, b, t) = Renderer::lod_range(&r.models[m], lod);
                            if t == tris && b > a {
                                pass.draw(a..b, first..first + n);
                            }
                        }
                    }
                }
                if let Some(pr) = prof {
                    pr.in_pass(pass, 7);
                }
            }
            Step::Overlay => {
                if self.highlight {
                    pass.set_pipeline(&r.p_box);
                    pass.draw(0..24, 0..1);
                }
                let n = r.overlay_lines.len() as u32;
                if self.overlay_tested > 0 {
                    pass.set_pipeline(&r.p_overlay);
                    pass.draw(0..6, 0..self.overlay_tested);
                }
                if n > self.overlay_tested {
                    pass.set_pipeline(&r.p_overlay_top);
                    pass.draw(0..6, self.overlay_tested..n);
                }
            }
        }
    }
}

#[cfg(test)]
mod drift_tests {
    use super::*;

    /// What common.wgsl's `unpack_mul` does, so the two stay a pair.
    fn unpack_mul(v: u32) -> [f32; 3] {
        [v & 255, (v >> 8) & 255, (v >> 16) & 255].map(|b| b as f32 * (2.0 / 255.0))
    }

    #[test]
    fn a_colour_multiply_survives_the_trip_to_the_shader() {
        for c in [[1.0, 1.0, 1.0], [0.0, 0.5, 2.0], [1.137, 1.027, 0.948], [0.86, 1.0, 0.84]] {
            let got = unpack_mul(pack_mul(c));
            for i in 0..3 {
                // Three bytes over a range of 2, so a step of 2/255 and
                // half of that at worst (plus a hair, for the rounding).
                assert!((got[i] - c[i]).abs() <= 1.0 / 255.0 + 1e-6, "{c:?} -> {got:?}");
            }
        }
        // Out of range is clamped rather than wrapped, which would be a
        // wildly wrong colour rather than a slightly wrong one.
        assert_eq!(unpack_mul(pack_mul([-1.0, 9.0, 2.0])), [0.0, 2.0, 2.0]);
    }

    /// The buffer the shaders index: the material table, then a drift row
    /// per material per style.
    #[test]
    fn the_material_buffer_carries_a_drift_row_for_every_material() {
        let rows = material_rows();
        assert_eq!(rows.len(), 3 * IDS);
        // Nothing is declared in a bare table, so every drift row is off and
        // the shader keeps the ramp each tint class has always had.
        assert!(rows[IDS..].iter().all(|r| r[2] == 0));
    }
}

/// (top, side, bottom) texture layer and shader flags for every material id,
/// from the installed table.
fn material_rows() -> Vec<[u32; 4]> {
    // Rows 0..IDS are the material table the shaders index by id. The next
    // IDS and the IDS after them hold each material's declared colour field
    // (`drift`) for the calm and classic styles, as the multiply that takes
    // its own texture to each end: x and y the two ends packed as three
    // bytes, z non-zero where one was declared. They ride the same buffer
    // rather than taking a binding of their own. The calm row's w is how
    // long the material holds the wet (`matlib::holds`), 64 to the unit
    // (common.wgsl `mat_holds`); the classic row's w is its moss
    // (`matlib::moss`, common.wgsl `mat_moss`).
    let faces = (0..IDS).map(|m| {
        let m = m as Mat;
        let f = material::faces(m);
        // w: the material's shader flags (matlib::flag, M_* in WGSL).
        [
            f[0],
            f[1],
            f[2],
            crate::world::matlib::flags(m)
                & (0xff
                    | crate::world::matlib::flag::FOLIAGE
                    | crate::world::matlib::flag::GROWS
                    | crate::world::matlib::flag::GLOW_SPECKS
                    | crate::world::matlib::flag::NIGHT_GLOW
                    | crate::world::matlib::flag::FLOODS
                    | 63 << crate::world::matlib::flag::GLOW_SHIFT)
                // The damage bits mean nothing here: when a lamp is lit rides in them.
                | crate::world::matlib::lamp(m) << crate::world::matlib::flag::HURT_SHIFT,
        ]
    });
    let drifts = (0..2usize).flat_map(|style| {
        (0..IDS).map(move |m| {
            // w: the calm row how long it holds the wet and, above its low
            // byte, its big polygons (`matlib::pans`); the classic row its
            // moss (`matlib::moss`, common.wgsl `mat_moss`).
            let holds = if style == 0 { (crate::world::matlib::holds(m as Mat) * 64.0).round() as u32 | crate::world::matlib::pans(m as Mat) << 8 } else { crate::world::matlib::moss(m as Mat) };
            match crate::world::matlib::drift(m as Mat, style) {
                Some([lo, hi]) => [pack_mul(lo), pack_mul(hi), 1, holds],
                None => [0, 0, 0, holds],
            }
        })
    });
    faces.chain(drifts).collect()
}

/// A colour multiply (0 to 2 a channel) as three bytes, for `material_rows`.
/// The shader unpacks it with the same 2/255 step.
fn pack_mul(c: [f32; 3]) -> u32 {
    let b = |v: f32| ((v * 0.5).clamp(0.0, 1.0) * 255.0).round() as u32;
    b(c[0]) | (b(c[1]) << 8) | (b(c[2]) << 16)
}
