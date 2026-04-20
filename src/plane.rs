// Step 9 — Plane: infinite flat surface defined by a point and normal

use crate::hittable::{HitRecord, Hittable};
use crate::rays::Ray;
use crate::vec3::Vec3;

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3, color: Vec3) -> Self {
        Plane { point, normal: normal.normalize(), color }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);
        if denom.abs() < 1e-6 {
            return None; // Ray is parallel to plane
        }
        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max {
            return None;
        }
        let point = ray.at(t);
        // Always face the normal toward the incoming ray
        let normal = if denom < 0.0 { self.normal } else { -self.normal };
        Some(HitRecord { t, point, normal, color: self.color })
    }
}
