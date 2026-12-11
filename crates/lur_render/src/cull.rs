//! What a camera can see.

use glam::{Mat4, Vec3, Vec4};

/// The planes of a view, facing in. There is no far plane.
pub fn frustum_planes(m: Mat4) -> [Vec4; 5] {
    let r0 = m.row(0);
    let r1 = m.row(1);
    let r2 = m.row(2);
    let r3 = m.row(3);
    let n = |p: Vec4| p / p.truncate().length();
    // Left, right, bottom, top, and near (reversed depth puts near at z = w).
    [n(r3 + r0), n(r3 - r0), n(r3 + r1), n(r3 - r1), n(r3 - r2)]
}

/// Does a ball of radius `r` at `c` reach into the frustum?
pub fn sphere_in_frustum(planes: &[Vec4; 5], c: Vec3, r: f32) -> bool {
    planes.iter().all(|p| p.truncate().dot(c) + p.w >= -r)
}

pub fn aabb_in_frustum(planes: &[Vec4; 5], min: Vec3, max: Vec3) -> bool {
    for p in planes {
        let v = Vec3::new(if p.x >= 0.0 { max.x } else { min.x }, if p.y >= 0.0 { max.y } else { min.y }, if p.z >= 0.0 { max.z } else { min.z });
        if p.truncate().dot(v) + p.w < 0.0 {
            return false;
        }
    }
    true
}
