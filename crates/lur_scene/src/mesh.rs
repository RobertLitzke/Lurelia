//! Ordinary meshes: 32-bit positions, normals, UVs and a colour, built by
//! code and drawn many times over.

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Quat, Vec2, Vec3};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Linear rgb. The fourth number is how much the surface glows.
    pub color: [f32; 4],
}

/// One copy of a mesh. The renderer turns this into its own GPU layout.
#[derive(Clone, Copy, Debug)]
pub struct Instance {
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: Vec3,
    /// Multiplies the mesh's colour.
    pub tint: Vec3,
    /// Below 1 the copy is see-through. Those are drawn after everything
    /// solid, and cast no shadow.
    pub alpha: f32,
    /// How far the limbs swing, for meshes that mark limbs with `uv.x`.
    pub swing: f32,
    /// Any turn besides the yaw, applied before it: a part of a body that
    /// leans, tips or lies on the ground.
    pub turn: Quat,
}

impl Instance {
    pub fn new(pos: Vec3) -> Self {
        Self { pos, yaw: 0.0, scale: Vec3::ONE, tint: Vec3::ONE, alpha: 1.0, swing: 0.0, turn: Quat::IDENTITY }
    }
}

/// A list of triangles. Their front faces wind anticlockwise.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub verts: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    /// A flat polygon with its corners anticlockwise as seen from the front.
    /// It is drawn as a fan, so it must be convex.
    pub fn face(&mut self, pts: &[Vec3], color: [f32; 4]) {
        if pts.len() < 3 {
            return;
        }
        let normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        let base = self.verts.len() as u32;
        self.verts.extend(pts.iter().map(|p| Vertex { pos: p.to_array(), normal: normal.to_array(), uv: [0.0; 2], color }));
        for i in 1..pts.len() as u32 - 1 {
            self.indices.extend([base, base + i, base + i + 1]);
        }
    }

    /// A box from its middle and full size, turned by `rot`.
    pub fn block(&mut self, mid: Vec3, size: Vec3, rot: Quat, color: [f32; 4]) {
        let m = Mat3::from_quat(rot);
        for axis in 0..3 {
            for side in [-0.5f32, 0.5] {
                let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
                let corner = |s: f32, t: f32| {
                    let mut p = Vec3::ZERO;
                    (p[axis], p[a], p[b]) = (side, s, t);
                    mid + m * (p * size)
                };
                let q = [corner(-0.5, -0.5), corner(0.5, -0.5), corner(0.5, 0.5), corner(-0.5, 0.5)];
                if side > 0.0 {
                    self.face(&q, color);
                } else {
                    self.face(&[q[3], q[2], q[1], q[0]], color);
                }
            }
        }
    }

    /// A tapering upright prism with `sides` sides. A radius of 0 at the top
    /// makes a cone. It has a top but no underside.
    pub fn prism(&mut self, base: Vec3, sides: u32, r0: f32, r1: f32, height: f32, color: [f32; 4]) {
        let at = |i: u32, r: f32, y: f32| {
            let a = (i % sides) as f32 / sides as f32 * std::f32::consts::TAU;
            base + Vec3::new(a.cos() * r, y, a.sin() * r)
        };
        for i in 0..sides {
            let (a, b) = (at(i, r0, 0.0), at(i + 1, r0, 0.0));
            if r1 > 1e-4 {
                self.face(&[a, at(i, r1, height), at(i + 1, r1, height), b], color);
            } else {
                self.face(&[a, base + Vec3::Y * height, b], color);
            }
        }
        if r1 > 1e-4 {
            let top: Vec<Vec3> = (0..sides).rev().map(|i| at(i, r1, height)).collect();
            self.face(&top, color);
        }
    }

    /// A level ribbon along `line`, `width` metres across, with mitred corners.
    pub fn ribbon(&mut self, line: &[Vec3], width: f32, color: [f32; 4]) {
        if line.len() < 2 {
            return;
        }
        let side = |i: usize| {
            let dir = |a: usize, b: usize| {
                let d = line[b] - line[a];
                Vec2::new(d.x, d.z).normalize_or_zero()
            };
            let before = if i > 0 { dir(i - 1, i) } else { dir(0, 1) };
            let after = if i + 1 < line.len() { dir(i, i + 1) } else { before };
            let t = (before + after).normalize_or(after);
            // A sharp corner's mitre would run off a long way, so it stops
            // at twice the half width.
            let reach = (1.0 / t.dot(after).max(0.5)) * width * 0.5;
            Vec3::new(-t.y, 0.0, t.x) * reach
        };
        for i in 0..line.len() - 1 {
            let (a, b, sa, sb) = (line[i], line[i + 1], side(i), side(i + 1));
            self.face(&[a - sa, a + sa, b + sb, b - sb], color);
        }
    }

    /// Give everything added since vertex `from` a grain of light and dark
    /// and warm and cool patches, laid on where it is in the world: 1 for a
    /// meadow, less for something that should look smoother. Not for limbs.
    pub fn grain(&mut self, from: usize, amount: f32) {
        for v in &mut self.verts[from..] {
            v.uv = [0.0, amount];
        }
    }

    /// Mark everything added since vertex `from` as a limb. `uv.x` says which
    /// way it swings and `uv.y` is the height it swings about.
    pub fn limb(&mut self, from: usize, side: f32, pivot: f32) {
        for v in &mut self.verts[from..] {
            v.uv = [side, pivot];
        }
    }

    /// The box round every vertex, for culling and picking.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for v in &self.verts {
            let p = Vec3::from(v.pos);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        if self.verts.is_empty() {
            (Vec3::ZERO, Vec3::ZERO)
        } else {
            (lo, hi)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every triangle's winding agrees with its normal, and the solid shapes'
    /// faces point out of them.
    #[test]
    fn faces_point_outward() {
        let c = [1.0; 4];
        let mut block = MeshData::default();
        block.block(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0), Quat::from_rotation_y(0.4), c);
        let mut cone = MeshData::default();
        cone.prism(Vec3::ZERO, 6, 1.0, 0.0, 2.0, c);
        let mut post = MeshData::default();
        post.prism(Vec3::ZERO, 8, 1.0, 0.5, 2.0, c);
        for (m, mid) in [(&block, Vec3::ZERO), (&cone, Vec3::Y * 0.5), (&post, Vec3::Y)] {
            for t in m.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos));
                let n = (b - a).cross(c - a);
                assert!(n.dot(Vec3::from(m.verts[t[0] as usize].normal)) > 0.0);
                assert!(n.dot((a + b + c) / 3.0 - mid) > 0.0, "inward face at {a} {b} {c}");
            }
        }
    }

    #[test]
    fn a_ribbon_faces_up_and_keeps_its_width() {
        let mut m = MeshData::default();
        m.ribbon(&[Vec3::ZERO, Vec3::X * 10.0, Vec3::new(20.0, 0.0, 10.0)], 4.0, [1.0; 4]);
        assert!(m.verts.iter().all(|v| v.normal[1] > 0.99));
        let (lo, _) = m.bounds();
        assert!((lo.z + 2.0).abs() < 1e-3, "{lo}");
    }
}
