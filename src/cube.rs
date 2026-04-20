// Step 14 — Axis-aligned bounding box (cube) using the slab method

use crate::hittable::{HitRecord, Hittable};
use crate::rays::Ray;
use crate::vec3::Vec3;

pub struct Cube {
    pub min: Vec3,
    pub max: Vec3,
    pub color: Vec3,
}

impl Cube {
    pub fn new(center: Vec3, size: f32, color: Vec3) -> Self {
        let half = size * 0.5;
        Cube {
            min: Vec3::new(center.x - half, center.y - half, center.z - half),
            max: Vec3::new(center.x + half, center.y + half, center.z + half),
            color,
        }
    }
}

impl Hittable for Cube {
    // Slab method: intersect ray with 3 axis-aligned slab pairs
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let mut t_near = t_min;
        let mut t_far = t_max;

        let min_arr = [self.min.x, self.min.y, self.min.z];
        let max_arr = [self.max.x, self.max.y, self.max.z];
        let orig_arr = [ray.origin.x, ray.origin.y, ray.origin.z];
        let dir_arr = [ray.direction.x, ray.direction.y, ray.direction.z];

        // Normals for each slab pair (negative then positive face)
        let face_normals = [
            [Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)],
            [Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)],
            [Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0)],
        ];

        let mut hit_normal = Vec3::new(0.0, 0.0, 1.0);

        for i in 0..3 {
            if dir_arr[i].abs() < 1e-8 {
                // Ray parallel to slab — check if origin is inside
                if orig_arr[i] < min_arr[i] || orig_arr[i] > max_arr[i] {
                    return None;
                }
                continue;
            }
            let inv_d = 1.0 / dir_arr[i];
            let (t1, t2, entry_normal) = if inv_d >= 0.0 {
                (
                    (min_arr[i] - orig_arr[i]) * inv_d,
                    (max_arr[i] - orig_arr[i]) * inv_d,
                    face_normals[i][0],
                )
            } else {
                (
                    (max_arr[i] - orig_arr[i]) * inv_d,
                    (min_arr[i] - orig_arr[i]) * inv_d,
                    face_normals[i][1],
                )
            };
            if t1 > t_near {
                t_near = t1;
                hit_normal = entry_normal;
            }
            if t2 < t_far {
                t_far = t2;
            }
            if t_near > t_far {
                return None;
            }
        }

        if t_near < t_min {
            return None;
        }
        let point = ray.at(t_near);
        Some(HitRecord { t: t_near, point, normal: hit_normal, color: self.color })
    }
}
