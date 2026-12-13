//! Shadow maps for one sun, in three cascades round the focus.

use crate::frame::Frame;
use crate::gpu::{bgl_entry, uniform, DEPTH};
use glam::{Mat4, Vec3, Vec4};

/// Each map is this many texels across.
pub const SHADOW_SIZE: u32 = 2048;

/// A shadow cascade is a square around the camera position, not its view
/// direction, so turning never invalidates it. With a fixed sun, the outer
/// cascades only need redrawing when the player has moved or terrain changed.
#[derive(Clone, Copy)]
struct CascadeCache {
    mat: Mat4,
    texel: f32,
    centre: Vec3,
    radius: f32,
    changes: u64,
    /// The sun direction the map was drawn for; the sun moves through the day.
    sun: Vec3,
    valid: bool,
    /// The light matrix before snapping, and the grid phase it was snapped to.
    raw: Mat4,
    phase: glam::Vec2,
}

impl Default for CascadeCache {
    fn default() -> Self {
        Self {
            mat: Mat4::IDENTITY,
            texel: 0.0,
            centre: Vec3::ZERO,
            radius: 0.0,
            changes: 0,
            sun: Vec3::ZERO,
            valid: false,
            raw: Mat4::IDENTITY,
            phase: glam::Vec2::ZERO,
        }
    }
}

/// Shadow map layers: cascade 0 has one, cascades 1 and 2 have three each
/// (see `Sliced`).
pub const SHADOW_LAYERS: u32 = 7;

/// Cascades 1 and 2 are drawn a slice of their still things per frame, `SLICES[k]`
/// frames to a map, into the third of their three layers while the shader
/// blends between the other two (the last two maps finished). Shadows then
/// slide smoothly as the sun moves, there is no frame that redraws a whole
/// outer cascade (those were hitches: 1.5 and 3.3 million quads in the
/// forest), and the cost per frame is about a quarter of redrawing them every
/// other frame. The maps lag the sun by up to two cycles (0.13 and 0.4 s),
/// far too little to see.
const SLICES: [u32; 2] = [4, 12];
/// How far the camera may move from where the older map was centred (m)
/// before the cascade is redrawn whole; the maps reach this far past their
/// split so a moving player stays covered.
const SLICE_MARGIN: [f32; 2] = [6.0, 20.0];
/// Each map is shown for three slice cycles after it is placed, so an outer
/// cascade is centred where the camera will be in the middle of that life:
/// one and a half cycles ahead at its present speed. The camera then strays
/// half as far from the centre as it would centred on the spot, which doubles
/// the speed a flight can hold before the margin runs out and the cascade has
/// to be redrawn whole (a hitch of 1.5 to 4.4 million quads). Standing still
/// the lead is nothing, so shadows near a walking player are unchanged.
const LEAD_CYCLES: f32 = 1.5;
/// A step bigger than this is a jump, not movement (a teleport, a new world).
const JUMP: f32 = 5.0;

#[derive(Clone, Copy)]
struct Sliced {
    /// Layers being shown: the older and the newer finished map.
    shown: [usize; 2],
    /// The layer being drawn.
    drawing: usize,
    /// Slices of the drawing map done so far.
    slice: u32,
}

/// One shadow map to draw this frame, or one slice of it.
#[derive(Clone, Copy, Debug)]
pub struct ShadowJob {
    pub layer: usize,
    /// Draw only the still things that fall in this slice (of `n`), by
    /// whatever rule keeps a thing in the same slice; None = all of them.
    pub slice: Option<(u32, u32)>,
    pub clear: bool,
    /// Draw the things that move as well. They go in whole.
    pub moving: bool,
    pub centre: Vec3,
    pub radius: f32,
}

impl ShadowJob {
    /// Whether a ball of radius `r` at `c` can cast a shadow into this map.
    #[inline]
    pub fn reached_by(&self, sun: Vec3, c: Vec3, r: f32) -> bool {
        let v = c - self.centre;
        let along = v.dot(sun);
        let perp = (v - sun * along).length();
        perp <= self.radius * 1.42 + r && along >= -300.0 - r
    }
}

/// What this frame's shadows depend on.
#[derive(Clone, Copy, Debug)]
pub struct ShadowView {
    /// Where shadows are most detailed. It is the camera for one in the
    /// world, and the point looked at for a map camera.
    pub focus: Vec3,
    /// Toward the sun.
    pub sun: Vec3,
    /// The axis the sun turns about through the day (`SunPath::axis`), which
    /// keeps the map's rows from turning. Straight up will do for a sun that
    /// stays put.
    pub axis: Vec3,
    /// Goes up whenever something still changes, so that the outer maps
    /// are drawn again.
    pub changes: u64,
    /// How many times wider than usual shadow edges are blurred; 1 as built.
    pub soft: f32,
    pub on: bool,
}

/// The shadow maps, and which parts of them are drawn when.
pub struct ShadowMaps {
    queue: wgpu::Queue,
    cascade_buf: wgpu::Buffer,
    pub(crate) layers: Vec<wgpu::TextureView>,
    /// Group 1 of the main pass: the maps, for a lit surface to read.
    pub lit_bgl: wgpu::BindGroupLayout,
    pub lit_bg: wgpu::BindGroup,
    /// Group 1 of the shadow passes: the map's own matrix, at an offset.
    pub cascade_bgl: wgpu::BindGroupLayout,
    pub cascade_bg: wgpu::BindGroup,
    /// How far each cascade reaches from the focus, metres.
    pub splits: [f32; 3],
    /// One per layer.
    cascades: [CascadeCache; SHADOW_LAYERS as usize],
    sliced: [Sliced; 2],
    /// The focus's drift between frames, smoothed, and where it was last
    /// frame: the outer cascades are centred ahead of it (`LEAD_CYCLES`).
    step: Vec3,
    last: Option<Vec3>,
    /// How many times each outer cascade has had to be redrawn whole.
    redraws: [u64; 2],
    blend: [f32; 2],
    soft: f32,
    on: bool,
}

impl ShadowMaps {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let cascade_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cascades"),
            size: 256 * SHADOW_LAYERS as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // Shadow map.
        let shadow = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shadow"),
            size: wgpu::Extent3d {
                width: SHADOW_SIZE,
                height: SHADOW_SIZE,
                depth_or_array_layers: SHADOW_LAYERS,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_view = shadow.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let layers = (0..SHADOW_LAYERS)
            .map(|i| {
                shadow.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: i,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let shadow_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let lit_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow in"),
            entries: &[
                bgl_entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                ),
                bgl_entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)),
            ],
        });
        let cascade_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cascade"),
            entries: &[bgl_entry(0, uniform(true))],
        });
        let lit_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow in"),
            layout: &lit_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&shadow_samp),
                },
            ],
        });
        let cascade_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cascade"),
            layout: &cascade_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &cascade_buf,
                    offset: 0,
                    size: wgpu::BufferSize::new(64),
                }),
            }],
        });
        Self {
            queue: queue.clone(),
            cascade_buf,
            layers,
            lit_bgl,
            lit_bg,
            cascade_bgl,
            cascade_bg,
            splits: [16.0, 50.0, 160.0],
            cascades: [CascadeCache::default(); SHADOW_LAYERS as usize],
            sliced: [Sliced { shown: [1, 2], drawing: 3, slice: 0 }, Sliced { shown: [4, 5], drawing: 6, slice: 0 }],
            step: Vec3::ZERO,
            last: None,
            redraws: [0; 2],
            blend: [0.0; 2],
            soft: 1.0,
            on: false,
        }
    }

    /// How many times each outer cascade has had to be redrawn whole since
    /// startup (see `SLICES`).
    pub fn redraws(&self) -> [u64; 2] {
        self.redraws
    }

    /// Decide what to draw this frame.
    pub fn plan(&mut self, v: &ShadowView) -> Vec<ShadowJob> {
        // The focus's drift between frames, smoothed over about five; the
        // outer cascades are centred ahead of it (see LEAD_CYCLES).
        let step = self.last.map_or(Vec3::ZERO, |l| v.focus - l);
        self.last = Some(v.focus);
        self.step = if step.length() > JUMP { Vec3::ZERO } else { self.step * 0.8 + step * 0.2 };
        // Below a centimetre a frame the player is standing still, and the
        // cascades should sit on them exactly as they did before the lead.
        if self.step.length() < 0.01 {
            self.step = Vec3::ZERO;
        }
        (self.soft, self.on) = (v.soft, v.on);
        let mut jobs: Vec<ShadowJob> = Vec::with_capacity(3);
        if v.on {
            let (changes, cam, sun_dir, axis) = (v.changes, v.focus, v.sun, v.axis);
            // Fill layer `l` for cascade radius `r`, continuing the grid phase of
            // layer `from` so the texel grid stays put (see shift_phase).
            let place = |cascades: &mut [CascadeCache], l: usize, from: usize, r: f32, centre: Vec3| {
                let f = cascades[from];
                let phase = if f.valid {
                    let (_, raw, _) = cascade_matrix(sun_dir, axis, centre, r, f.phase);
                    shift_phase(f.phase, f.raw, raw, cam)
                } else {
                    glam::Vec2::ZERO
                };
                let (m, raw, t) = cascade_matrix(sun_dir, axis, centre, r, phase);
                cascades[l] = CascadeCache {
                    mat: m,
                    texel: t,
                    centre,
                    radius: r,
                    sun: sun_dir,
                    changes,
                    valid: true,
                    raw,
                    phase,
                };
                m
            };
            let write = |l: usize, m: Mat4| {
                let mut bytes = [0u8; 256];
                bytes[..64].copy_from_slice(bytemuck::cast_slice(&m.to_cols_array()));
                self.queue.write_buffer(&self.cascade_buf, l as u64 * 256, &bytes);
            };
            // Cascade 0, around the player, follows everything every frame.
            let r0 = (self.splits[0] * 4.0).ceil() / 4.0;
            let m = place(&mut self.cascades, 0, 0, r0, cam);
            write(0, m);
            jobs.push(ShadowJob {
                layer: 0,
                slice: None,
                clear: true,
                moving: true,
                centre: cam,
                radius: r0,
            });
            for k in 0..2 {
                let i = k + 1;
                let n = SLICES[k];
                let mut st = self.sliced[k];
                let r = ((self.splits[i] + SLICE_MARGIN[k]) * 4.0).ceil() / 4.0;
                // Where the camera will be in the middle of the next map's
                // life. Capped at the margin: any further and the map would
                // stop reaching back to its own split (see LEAD_CYCLES).
                let centre = cam + (self.step * (LEAD_CYCLES * n as f32)).clamp_length_max(SLICE_MARGIN[k]);
                let (a, b) = (self.cascades[st.shown[0]], self.cascades[st.shown[1]]);
                let reset = !a.valid || !b.valid || b.radius != r || (cam - a.centre).length() > SLICE_MARGIN[k] || a.sun.dot(sun_dir) < 0.9998;
                if reset {
                    // Draw it whole now and show that map until the next one.
                    self.redraws[k] += 1;
                    let l = st.drawing;
                    let m = place(&mut self.cascades, l, st.shown[1], r, centre);
                    write(l, m);
                    jobs.push(ShadowJob {
                        layer: l,
                        slice: None,
                        clear: true,
                        moving: i == 1,
                        centre,
                        radius: r,
                    });
                    let base = 1 + 3 * k;
                    st = Sliced {
                        shown: [l, l],
                        drawing: if l == base { base + 1 } else { base },
                        slice: 0,
                    };
                } else {
                    // Keep cycling while anything differs from the newest map
                    // (cascade 1 has moving things in it, so it always does), and once more
                    // after it stops so both shown maps agree.
                    let differs = |c: &CascadeCache| c.sun != sun_dir || c.changes != changes || (cam - c.centre).length() > 0.5;
                    let unequal = a.sun != b.sun || a.centre != b.centre || a.changes != b.changes;
                    if st.slice > 0 || i == 1 || differs(&b) || unequal {
                        let l = st.drawing;
                        if st.slice == 0 {
                            let m = place(&mut self.cascades, l, st.shown[1], r, centre);
                            write(l, m);
                        }
                        jobs.push(ShadowJob {
                            layer: l,
                            slice: Some((st.slice, n)),
                            clear: st.slice == 0,
                            moving: i == 1 && st.slice == n - 1,
                            centre: self.cascades[l].centre,
                            radius: self.cascades[l].radius,
                        });
                        st.slice += 1;
                        if st.slice == n {
                            let base = 1 + 3 * k;
                            let shown = [st.shown[1], l];
                            let free = (base..base + 3).find(|x| !shown.contains(x)).unwrap_or(base);
                            st = Sliced { shown, drawing: free, slice: 0 };
                        }
                    }
                }
                // Two shown maps drawn from one place, sun and state of the
                // world hold the same still things, so the shader is told to
                // read the newer alone: four taps, not eight. What moves is
                // then a step of one cycle behind instead of a cross-fade
                // between two. It needs the camera and the sun both still.
                // Off unless LUR_SHADOW_STILL=1: it measured no gain (2.38 against
                // 2.37 ms of terrain in Jadewater).
                let (a, b) = (self.cascades[st.shown[0]], self.cascades[st.shown[1]]);
                let same = st.shown[0] == st.shown[1]
                    || (lur_base::knob::LUR_SHADOW_STILL.on() && a.sun == b.sun && a.centre == b.centre && a.radius == b.radius && a.changes == b.changes);
                self.blend[k] = if same { 1.0 } else { st.slice as f32 / n as f32 };
                self.sliced[k] = st;
            }
        } else {
            for c in &mut self.cascades {
                c.valid = false;
            }
        }
        jobs
    }

    /// Write what the shaders read the maps with.
    pub fn fill(&self, f: &mut Frame) {
        let (s1, s2) = (self.sliced[0], self.sliced[1]);
        let c = &self.cascades;
        f.shadow_mats = [c[0].mat, c[s1.shown[0]].mat, c[s1.shown[1]].mat, c[s2.shown[0]].mat, c[s2.shown[1]].mat].map(|m| m.to_cols_array());
        f.shadow_texel = [c[0].texel, c[s1.shown[1]].texel, c[s2.shown[1]].texel, self.soft];
        f.shadow_layers = [s1.shown[0] as f32, s1.shown[1] as f32, s2.shown[0] as f32, s2.shown[1] as f32];
        f.shadow_blend = [self.blend[0], self.blend[1], 0.0, 0.0];
        f.splits = [self.splits[0], self.splits[1], self.splits[2], 0.0];
        f.sun_dir[3] = if self.on { 1.0 } else { 0.0 };
    }
}

/// Light-space matrix for one shadow cascade: a square of half-size `r`
/// around `centre`, looking along `-sun`. The texel grid is placed so that the
/// world origin falls at `phase` texels; see `shift_phase`.
fn cascade_matrix(sun: Vec3, axis: Vec3, centre: Vec3, r: f32, phase: glam::Vec2) -> (Mat4, Mat4, f32) {
    // Up is the axis of the sun's daily circle (`ShadowView::axis`), so the sun
    // turns the light's view about its own up axis and the grid's rows never move.
    let up = if sun.dot(axis).abs() < 0.95 {
        axis
    } else if sun.y.abs() > 0.99 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    // look_to, not look_at: the view's rotation must not pick up rounding from
    // the camera position, or the grid phase below wanders as the player walks.
    let view = Mat4::look_to_rh(centre + sun * 300.0, -sun, up);
    let proj = Mat4::orthographic_rh(-r, r, -r, r, 0.0, 600.0);
    let raw = proj * view;
    // Snap so the grid lands on whole texels plus the phase: moving the camera
    // then slides the map by whole texels and its shadows hold still.
    let half = SHADOW_SIZE as f32 * 0.5;
    let o = (raw * Vec4::W).truncate().truncate() * half - phase;
    let d = (o.round() - o) / half;
    let snap = Mat4::from_translation(Vec3::new(d.x, d.y, 0.0));
    (snap * raw, raw, 2.0 * r / SHADOW_SIZE as f32)
}

/// Where the camera falls on a cascade's texel grid, relative to the world
/// origin (texels); only the matrix's rotation and scale matter.
fn grid_pos(raw: Mat4, p: Vec3) -> glam::Vec2 {
    raw.transform_vector3(p).truncate() * (SHADOW_SIZE as f32 * 0.5)
}

/// The grid phase for a new light matrix, chosen so the texel grid stays put
/// at the camera while the sun turns. Snapping to the world origin alone kept
/// the grid fixed to the world under movement, but every small step of the sun
/// swung it round the origin, hundreds of metres away: near the player the grid
/// slid most of a texel each frame and leaf shadows flickered. Pinning it at
/// the camera instead leaves only a slide of a few hundredths of a texel, at
/// the cascade's edge, while camera movement still adds nothing.
fn shift_phase(phase: glam::Vec2, old_raw: Mat4, new_raw: Mat4, cam: Vec3) -> glam::Vec2 {
    let p = phase + grid_pos(old_raw, cam) - grid_pos(new_raw, cam);
    p - p.floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use lur_base::sunpath::SunPath;

    /// Texel coordinate of `p` in a cascade's map.
    fn texel(m: Mat4, p: Vec3) -> Vec2 {
        ((m * p.extend(1.0)).truncate().truncate() + Vec2::ONE) * (SHADOW_SIZE as f32 * 0.5)
    }

    /// The texel grid near the player should barely slide as the sun moves
    /// (that slide was the leaf-shadow flicker), and not at all as they walk.
    #[test]
    fn the_shadow_grid_holds_still_near_the_camera() {
        let r = 16.0;
        let cam = Vec3::new(812.0, 41.0, 641.0);
        let leaf = cam + Vec3::new(9.0, 6.0, -7.0);
        // One frame of sun movement at 60 fps, at an hour a minute, at golden hour.
        let h0 = 17.1;
        let dh = 1.0 / 60.0 / 60.0;
        let (s0, s1) = (SunPath::DEFAULT.dir(h0), SunPath::DEFAULT.dir(h0 + dh));
        let axis = SunPath::DEFAULT.axis();
        let (m0, raw0, _) = cascade_matrix(s0, axis, cam, r, Vec2::ZERO);
        let phase = shift_phase(Vec2::ZERO, raw0, cascade_matrix(s1, axis, cam, r, Vec2::ZERO).1, cam);
        let (m1, _, _) = cascade_matrix(s1, axis, cam, r, phase);
        // Where the leaf sits within its texel; the true shadow moves a little
        // too, so allow a few hundredths.
        let slide = texel(m1, leaf) - texel(m0, leaf);
        let frac = slide - slide.round();
        assert!(frac.abs().max_element() < 0.05, "grid slid {frac:?} texels in one frame");
        // Snapping to the world origin alone, as before, slid it much further.
        let old0 = cascade_matrix(s0, axis, cam, r, Vec2::ZERO).0;
        let old1 = cascade_matrix(s1, axis, cam, r, Vec2::ZERO).0;
        let old = texel(old1, leaf) - texel(old0, leaf);

        assert!((old - old.round()).abs().max_element() > frac.abs().max_element() * 4.0, "old {old:?} new {frac:?}");

        // Walking with the sun still: every point keeps its place in its texel.
        let walked = cam + Vec3::new(3.3, 0.4, -1.7);
        let p2 = shift_phase(phase, cascade_matrix(s1, axis, cam, r, phase).1, cascade_matrix(s1, axis, walked, r, phase).1, walked);
        let (m2, _, _) = cascade_matrix(s1, axis, walked, r, p2);
        let d = texel(m2, leaf) - texel(m1, leaf);
        assert!((d - d.round()).abs().max_element() < 0.01, "walking moved the grid {d:?}");
    }
}
