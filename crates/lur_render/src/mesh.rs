//! Ordinary meshes (`lur_scene::MeshData`), each drawn any number of times.
//! A mesh can be changed or removed at any time. The copies are given afresh
//! each frame, and only those that can be seen or cast a shadow are sent.

use crate::cull::{frustum_planes, sphere_in_frustum};
use crate::gpu::{pipeline, shader, PipeDesc, DEPTH_LESS};
use crate::pass::{Feature, Step};
use crate::shaders;
use crate::shadow::{ShadowJob, ShadowMaps};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use lur_scene::{Instance, MeshData, Vertex};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MeshId(u32);

/// How meshes are lit. `code` gives the shader everything but the prelude:
/// `g` (starting with the frame's fields), a `Surface` made from a colour, a
/// world position, a normal and a glow, and `shade(Surface) -> vec3<f32>`.
/// `data` is the group 2 it reads, if it reads one.
pub struct Lighting {
    pub code: String,
    pub data: Option<(wgpu::BindGroupLayout, wgpu::BindGroup)>,
}

impl Lighting {
    /// The engine's own sun, sky and fog (light.wgsl).
    pub fn plain() -> Self {
        Self { code: shaders::plain_lighting(), data: None }
    }
}

/// `Instance` as the shader reads it (mesh_place.wgsl).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuInstance {
    pos_yaw: [f32; 4],
    scale_alpha: [f32; 4],
    tint_swing: [f32; 4],
    turn: [f32; 4],
}

impl From<&Instance> for GpuInstance {
    fn from(i: &Instance) -> Self {
        Self {
            pos_yaw: i.pos.extend(i.yaw).to_array(),
            scale_alpha: i.scale.extend(i.alpha).to_array(),
            tint_swing: i.tint.extend(i.swing).to_array(),
            turn: i.turn.to_array(),
        }
    }
}

struct Stored {
    verts: wgpu::Buffer,
    indices: wgpu::Buffer,
    n: u32,
    /// How far the mesh reaches from its own origin.
    reach: f32,
}

struct Batch {
    mesh: MeshId,
    /// Its copies, in `Meshes::items`.
    start: usize,
    end: usize,
    moving: bool,
}

/// Copies of one mesh, one after another in the instance buffer.
#[derive(Clone, Copy)]
struct Draw {
    mesh: u32,
    first: u32,
    n: u32,
}

/// What the last `prepare` came to.
#[derive(Clone, Copy, Default, Debug)]
pub struct MeshStats {
    /// Copies in view, and draws and triangles in the main pass.
    pub visible: u32,
    pub draws: u32,
    pub triangles: u64,
    pub shadow_draws: u32,
    pub shadow_triangles: u64,
}

pub struct Meshes {
    device: wgpu::Device,
    queue: wgpu::Queue,
    data: Option<wgpu::BindGroup>,
    stored: Vec<Option<Stored>>,
    items: Vec<Instance>,
    batches: Vec<Batch>,
    packed: Vec<GpuInstance>,
    buf: wgpu::Buffer,
    solid: Vec<Draw>,
    glass: Vec<Draw>,
    casting: Vec<Vec<Draw>>,
    p_solid: wgpu::RenderPipeline,
    p_glass: wgpu::RenderPipeline,
    p_shadow: wgpu::RenderPipeline,
    pub stats: MeshStats,
}

/// Which slice of a shadow map a still thing is drawn in (`ShadowJob::slice`).
fn slice_of(p: Vec3, n: u32) -> u32 {
    let h = (p.x.to_bits() ^ p.z.to_bits().rotate_left(16)).wrapping_mul(0x9e37_79b1);
    (h >> 16) % n
}

fn instance_buffer(device: &wgpu::Device, n: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("mesh instances"),
        size: (n * std::mem::size_of::<GpuInstance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Meshes {
    /// `frame` is the layout of group 0, whose buffer starts with a `Frame`.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, frame: &wgpu::BindGroupLayout, maps: &ShadowMaps, lighting: Lighting, samples: u32) -> Self {
        let (data_bgl, data) = lighting.data.unzip();
        let layout = |groups: &[&wgpu::BindGroupLayout]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("mesh"),
                bind_group_layouts: groups,
                push_constant_ranges: &[],
            })
        };
        let groups: Vec<&wgpu::BindGroupLayout> = [frame, &maps.lit_bgl].into_iter().chain(&data_bgl).collect();
        let lit = layout(&groups);
        let cast = layout(&[frame, &maps.cascade_bgl]);
        let lit_mod = shader(device, "mesh", shaders::mesh(&lighting.code));
        let cast_mod = shader(device, "mesh shadow", shaders::mesh_shadow());
        let vertex = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4];
        let instance = wgpu::vertex_attr_array![4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4];
        let buffers = [
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &vertex,
            },
            wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuInstance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &instance,
            },
        ];
        let make = |label, blend: Option<wgpu::BlendState>| {
            pipeline(
                device,
                PipeDesc {
                    label,
                    layout: &lit,
                    module: &lit_mod,
                    buffers: &buffers,
                    vs: "vs_mesh",
                    fs: Some("fs_mesh"),
                    color: Some((crate::gpu::scene_format(), blend)),
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull: Some(wgpu::Face::Back),
                    depth: Some((blend.is_none(), wgpu::CompareFunction::GreaterEqual, Default::default())),
                    samples,
                },
            )
        };
        let p_solid = make("mesh", None);
        let p_glass = make("mesh glass", Some(wgpu::BlendState::ALPHA_BLENDING));
        // Cast from the faces turned from the sun, so a lit face is compared
        // with the far side of its own mesh and needs almost no bias
        // (shadow_map.wgsl SHADOW_TIGHT). A flat mesh that faces the sun
        // casts nothing.
        let p_shadow = pipeline(
            device,
            PipeDesc {
                label: "mesh shadow",
                layout: &cast,
                module: &cast_mod,
                buffers: &buffers,
                vs: "vs_mesh_shadow",
                fs: None,
                color: None,
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull: Some(wgpu::Face::Front),
                depth: Some((true, DEPTH_LESS, wgpu::DepthBiasState { constant: 2, slope_scale: 1.5, clamp: 0.0 })),
                samples: 1,
            },
        );
        Self {
            device: device.clone(),
            queue: queue.clone(),
            data,
            stored: Vec::new(),
            items: Vec::new(),
            batches: Vec::new(),
            packed: Vec::new(),
            buf: instance_buffer(device, 1024),
            solid: Vec::new(),
            glass: Vec::new(),
            casting: Vec::new(),
            p_solid,
            p_glass,
            p_shadow,
            stats: MeshStats::default(),
        }
    }

    pub fn add(&mut self, mesh: &MeshData) -> MeshId {
        let slot = self.stored.iter().position(Option::is_none).unwrap_or_else(|| {
            self.stored.push(None);
            self.stored.len() - 1
        });
        let id = MeshId(slot as u32);
        self.replace(id, mesh);
        id
    }

    /// Change a mesh. Its buffers are used again when the new one fits.
    pub fn replace(&mut self, id: MeshId, mesh: &MeshData) {
        let (verts, indices): (&[u8], &[u8]) = (bytemuck::cast_slice(&mesh.verts), bytemuck::cast_slice(&mesh.indices));
        let old = self.stored[id.0 as usize].take().map(|s| (s.verts, s.indices));
        let (old_v, old_i) = old.unzip();
        let fill = |old: Option<wgpu::Buffer>, bytes: &[u8], usage| {
            let buf = old.filter(|b| b.size() >= bytes.len() as u64).unwrap_or_else(|| {
                self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("mesh"),
                    size: (bytes.len() as u64).max(16),
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            });
            if !bytes.is_empty() {
                self.queue.write_buffer(&buf, 0, bytes);
            }
            buf
        };
        self.stored[id.0 as usize] = Some(Stored {
            verts: fill(old_v, verts, wgpu::BufferUsages::VERTEX),
            indices: fill(old_i, indices, wgpu::BufferUsages::INDEX),
            n: mesh.indices.len() as u32,
            reach: mesh.verts.iter().map(|v| Vec3::from(v.pos).length()).fold(0.0, f32::max),
        });
    }

    /// Remove a mesh. Its id may be used again for another.
    pub fn remove(&mut self, id: MeshId) {
        self.stored[id.0 as usize] = None;
        self.batches.retain(|b| b.mesh != id);
    }

    /// Draw copies this frame that don't move. When one is added, moved or
    /// taken away, raise `SceneView::changes` (or `ShadowView::changes`), or
    /// its shadow further off won't follow it.
    pub fn still(&mut self, mesh: MeshId, copies: impl IntoIterator<Item = Instance>) {
        self.queue_up(mesh, copies, false);
    }

    /// Draw copies this frame that move. They cast shadows in the two nearest
    /// cascades.
    pub fn moving(&mut self, mesh: MeshId, copies: impl IntoIterator<Item = Instance>) {
        self.queue_up(mesh, copies, true);
    }

    fn queue_up(&mut self, mesh: MeshId, copies: impl IntoIterator<Item = Instance>, moving: bool) {
        let start = self.items.len();
        self.items.extend(copies);
        if self.items.len() > start {
            self.batches.push(Batch { mesh, start, end: self.items.len(), moving });
        }
    }

    /// Work out what to draw from this frame's copies, and send it. Call it
    /// once, after the copies are given and before the passes.
    pub fn prepare(&mut self, view_proj: Mat4, sun: Vec3, jobs: &[ShadowJob]) {
        let planes = frustum_planes(view_proj);
        self.packed.clear();
        self.solid.clear();
        self.glass.clear();
        self.casting.iter_mut().for_each(Vec::clear);
        self.casting.resize_with(jobs.len().max(self.casting.len()), Vec::new);
        self.stats = MeshStats::default();
        let packed = &mut self.packed;
        // Adds the copies that `keep` picks, and the draw for them.
        let mut add = |list: &mut Vec<Draw>, batch: &Batch, reach: f32, keep: &dyn Fn(&Instance, f32) -> bool| {
            let first = packed.len() as u32;
            for i in &self.items[batch.start..batch.end] {
                if keep(i, reach * i.scale.abs().max_element()) {
                    packed.push(i.into());
                }
            }
            let n = packed.len() as u32 - first;
            if n > 0 {
                list.push(Draw { mesh: batch.mesh.0, first, n });
            }
            n
        };
        for b in &self.batches {
            let Some(Some(s)) = self.stored.get(b.mesh.0 as usize) else { continue };
            let seen = |i: &Instance, r: f32| sphere_in_frustum(&planes, i.pos, r);
            for (list, glass) in [(&mut self.solid, false), (&mut self.glass, true)] {
                let n = add(list, b, s.reach, &|i, r| (i.alpha < 1.0) == glass && seen(i, r));
                self.stats.visible += n;
                self.stats.draws += (n > 0) as u32;
                self.stats.triangles += (n * (s.n / 3)) as u64;
            }
            for (job, list) in jobs.iter().zip(&mut self.casting) {
                if b.moving && !job.moving {
                    continue;
                }
                let slice = job.slice.filter(|_| !b.moving);
                let n = add(list, b, s.reach, &|i, r| {
                    i.alpha >= 1.0 && slice.is_none_or(|(k, n)| slice_of(i.pos, n) == k) && job.reached_by(sun, i.pos, r)
                });
                self.stats.shadow_draws += (n > 0) as u32;
                self.stats.shadow_triangles += (n * (s.n / 3)) as u64;
            }
        }
        self.items.clear();
        self.batches.clear();
        if self.packed.len() as u64 * std::mem::size_of::<GpuInstance>() as u64 > self.buf.size() {
            self.buf = instance_buffer(&self.device, self.packed.len().next_power_of_two());
        }
        if !self.packed.is_empty() {
            self.queue.write_buffer(&self.buf, 0, bytemuck::cast_slice(&self.packed));
        }
    }

    fn run(&self, pass: &mut wgpu::RenderPass<'_>, pipeline: &wgpu::RenderPipeline, draws: &[Draw]) {
        if draws.is_empty() {
            return;
        }
        pass.set_pipeline(pipeline);
        pass.set_vertex_buffer(1, self.buf.slice(..));
        for d in draws {
            let Some(s) = &self.stored[d.mesh as usize] else { continue };
            pass.set_vertex_buffer(0, s.verts.slice(..));
            pass.set_index_buffer(s.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..s.n, 0, d.first..d.first + d.n);
        }
    }
}

impl Feature for Meshes {
    fn shadow(&self, index: usize, _job: &ShadowJob, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(draws) = self.casting.get(index) {
            self.run(pass, &self.p_shadow, draws);
        }
    }

    fn draw(&self, step: Step, pass: &mut wgpu::RenderPass<'_>) {
        let (pipeline, draws) = match step {
            Step::Solid => (&self.p_solid, &self.solid),
            Step::Transparent => (&self.p_glass, &self.glass),
            _ => return,
        };
        if let Some(data) = &self.data {
            pass.set_bind_group(2, data, &[]);
        }
        self.run(pass, pipeline, draws);
    }
}
