// Step 14 — Finite Y-axis cylinder with caps

use crate::hittable::{HitRecord, Hittable};
use crate::rays::Ray;
use crate::vec3::Vec3;

pub struct Cylinder {
    /// Center of the bottom cap
    pub center: Vec3,
    pub radius: f32,
    pub height: f32,
    pub color: Vec3,
}

impl Cylinder {
    pub fn new(center: Vec3, radius: f32, height: f32, color: Vec3) -> Self {
        Cylinder { center, radius, height, color }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let y_min = self.center.y;
        let y_max = self.center.y + self.height;

        // Project onto XZ plane for the infinite-cylinder quadratic
        let ox = ray.origin.x - self.center.x;
        let oz = ray.origin.z - self.center.z;
        let dx = ray.direction.x;
        let dz = ray.direction.z;

        let a = dx * dx + dz * dz;
        let half_b = ox * dx + oz * dz;
        let c = ox * ox + oz * oz - self.radius * self.radius;

        let mut best_t = t_max;
        let mut best_rec: Option<HitRecord> = None;

        // Side surface
        if a > 1e-8 {
            let disc = half_b * half_b - a * c;
            if disc >= 0.0 {
                let sqrt_d = disc.sqrt();
                for &t in &[(-half_b - sqrt_d) / a, (-half_b + sqrt_d) / a] {
                    if t > t_min && t < best_t {
                        let point = ray.at(t);
                        if point.y >= y_min && point.y <= y_max {
                            let normal = Vec3::new(
                                (point.x - self.center.x) / self.radius,
                                0.0,
                                (point.z - self.center.z) / self.radius,
                            );
                            best_t = t;
                            best_rec = Some(HitRecord { t, point, normal, color: self.color });
                        }
                    }
                }
            }
        }

        // Caps (bottom at y_min, top at y_max)
        let caps = [(y_min, Vec3::new(0.0, -1.0, 0.0)), (y_max, Vec3::new(0.0, 1.0, 0.0))];
        for (cap_y, cap_normal) in caps {
            if ray.direction.y.abs() > 1e-8 {
                let t = (cap_y - ray.origin.y) / ray.direction.y;
                if t > t_min && t < best_t {
                    let point = ray.at(t);
                    let dx2 = point.x - self.center.x;
                    let dz2 = point.z - self.center.z;
                    if dx2 * dx2 + dz2 * dz2 <= self.radius * self.radius {
                        best_t = t;
                        best_rec = Some(HitRecord { t, point, normal: cap_normal, color: self.color });
                    }
                }
            }
        }

        best_rec
    }
}
