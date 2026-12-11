//! A camera in either projection, and the rays that mouse picking needs.
//! Depth is reversed in both: 1 at the near plane, falling toward 0.

use glam::{Mat4, Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lens {
    /// Infinite far plane. `fov_y` is in radians.
    Perspective { fov_y: f32, near: f32 },
    /// `half_height` is half the height of the view, in metres.
    Orthographic { half_height: f32, near: f32, far: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Ray {
    /// Where the ray meets the level plane at height `y`, if it does.
    pub fn at_height(&self, y: f32) -> Option<Vec3> {
        if self.dir.y.abs() < 1e-6 {
            return None;
        }
        let t = (y - self.origin.y) / self.dir.y;
        (t >= 0.0).then(|| self.origin + self.dir * t)
    }

    /// Where the ray first goes under a heightfield, if it does within
    /// `reach` metres. It steps `step` metres at a time and closes in on the
    /// crossing, so a ridge thinner than a step can be missed.
    pub fn at_heightfield(&self, height: impl Fn(f32, f32) -> f32, step: f32, reach: f32) -> Option<Vec3> {
        let over = |t: f32| {
            let p = self.origin + self.dir * t;
            p.y - height(p.x, p.z)
        };
        let (mut a, mut t) = (0.0, 0.0);
        if over(0.0) < 0.0 {
            return None;
        }
        while t < reach {
            t += step;
            if over(t) < 0.0 {
                let mut b = t;
                for _ in 0..24 {
                    let m = (a + b) * 0.5;
                    if over(m) < 0.0 {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                return Some(self.origin + self.dir * b);
            }
            a = t;
        }
        None
    }

    /// How far along the ray it enters a box, if it does.
    pub fn at_box(&self, min: Vec3, max: Vec3) -> Option<f32> {
        let inv = self.dir.recip();
        let (a, b) = ((min - self.origin) * inv, (max - self.origin) * inv);
        let near = a.min(b).max_element();
        let far = a.max(b).min_element();
        (far >= near.max(0.0)).then(|| near.max(0.0))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub fwd: Vec3,
    pub lens: Lens,
    /// The point that shadow detail and fog are measured from. It is the eye
    /// for a camera in the world. For one looking down on a map, whose eye
    /// can be anywhere along the view, it is the point being looked at.
    pub focus: Vec3,
}

impl Camera {
    /// A camera in the world, which looks from its own place.
    pub fn at(eye: Vec3, fwd: Vec3, fov_y: f32) -> Self {
        Self { eye, fwd: fwd.normalize(), lens: Lens::Perspective { fov_y, near: 0.1 }, focus: eye }
    }

    /// A map camera that looks at `target` along `fwd` with no perspective.
    pub fn over(target: Vec3, fwd: Vec3, half_height: f32) -> Self {
        let fwd = fwd.normalize();
        let back = 400.0 + half_height * 2.0;
        Self {
            eye: target - fwd * back,
            fwd,
            lens: Lens::Orthographic { half_height, near: 0.0, far: back * 2.0 },
            focus: target,
        }
    }

    pub fn orthographic(&self) -> bool {
        matches!(self.lens, Lens::Orthographic { .. })
    }

    pub fn view(&self) -> Mat4 {
        let up = if self.fwd.y.abs() > 0.999 { Vec3::X } else { Vec3::Y };
        Mat4::look_to_rh(self.eye, self.fwd, up)
    }

    pub fn proj(&self, aspect: f32) -> Mat4 {
        match self.lens {
            Lens::Perspective { fov_y, near } => Mat4::perspective_infinite_reverse_rh(fov_y, aspect, near),
            // Near and far are swapped, which is what reverses the depth.
            Lens::Orthographic { half_height: h, near, far } => Mat4::orthographic_rh(-h * aspect, h * aspect, -h, h, far, near),
        }
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        self.proj(aspect) * self.view()
    }

    /// The ray through a point on the screen. `uv` runs from 0 to 1, right
    /// and down.
    pub fn ray(&self, uv: Vec2, aspect: f32) -> Ray {
        let view = self.view();
        let (right, up) = (view.row(0).truncate(), view.row(1).truncate());
        let (x, y) = (uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
        match self.lens {
            Lens::Perspective { fov_y, .. } => {
                let t = (fov_y * 0.5).tan();
                let dir = self.fwd + right * (x * t * aspect) + up * (y * t);
                Ray { origin: self.eye, dir: dir.normalize() }
            }
            Lens::Orthographic { half_height: h, .. } => Ray { origin: self.eye + right * (x * h * aspect) + up * (y * h), dir: self.fwd },
        }
    }

    /// Where a world point falls on the screen (0 to 1, right and down), or
    /// nothing if it is behind the camera.
    pub fn project(&self, p: Vec3, aspect: f32) -> Option<Vec2> {
        let c = self.view_proj(aspect) * p.extend(1.0);
        (c.w > 1e-4).then(|| Vec2::new(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cameras() -> [Camera; 2] {
        let fwd = Vec3::new(-1.0, -1.1, -0.7);
        [Camera::at(Vec3::new(30.0, 40.0, 20.0), fwd, 0.9), Camera::over(Vec3::new(5.0, 0.0, -3.0), fwd, 40.0)]
    }

    #[test]
    fn a_ray_goes_back_to_the_point_it_was_projected_from() {
        for cam in cameras() {
            let p = cam.ray(Vec2::new(0.3, 0.6), 1.6).at_height(0.0).unwrap();
            let uv = cam.project(p, 1.6).unwrap();
            assert!((uv - Vec2::new(0.3, 0.6)).length() < 1e-3, "{cam:?} {uv}");
        }
    }

    #[test]
    fn nearer_points_have_greater_depth() {
        for cam in cameras() {
            let depth = |d: f32| {
                let c = cam.view_proj(1.6) * (cam.eye + cam.fwd * d).extend(1.0);
                c.z / c.w
            };
            assert!(depth(10.0) > depth(20.0) && depth(20.0) > 0.0 && depth(10.0) <= 1.0);
        }
    }

    #[test]
    fn a_heightfield_is_hit_where_it_is() {
        let hill = |x: f32, z: f32| 4.0 * (x * 0.1).sin() + 3.0 * (z * 0.07).cos();
        let ray = Ray { origin: Vec3::new(0.0, 60.0, 0.0), dir: Vec3::new(0.5, -1.0, 0.3).normalize() };
        let p = ray.at_heightfield(hill, 0.5, 200.0).unwrap();
        assert!((p.y - hill(p.x, p.z)).abs() < 1e-2);
        assert!(Ray { dir: Vec3::Y, ..ray }.at_heightfield(hill, 0.5, 200.0).is_none());
    }

    #[test]
    fn a_box_is_hit_only_in_front() {
        let ray = Ray { origin: Vec3::ZERO, dir: Vec3::X };
        assert_eq!(ray.at_box(Vec3::new(2.0, -1.0, -1.0), Vec3::new(3.0, 1.0, 1.0)), Some(2.0));
        assert_eq!(ray.at_box(Vec3::new(-3.0, -1.0, -1.0), Vec3::new(-2.0, 1.0, 1.0)), None);
        assert_eq!(ray.at_box(Vec3::new(2.0, 1.5, -1.0), Vec3::new(3.0, 2.0, 1.0)), None);
    }
}
