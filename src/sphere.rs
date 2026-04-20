// Step 5+6 — Sphere with ray intersection and surface normal

use crate::hittable::{HitRecord, Hittable};
use crate::rays::Ray;
use crate::vec3::Vec3;

pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub color: Vec3,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32, color: Vec3) -> Self {
        Sphere { center, radius, color }
    }
}

impl Hittable for Sphere {
    // Solves the quadratic: |ray.at(t) - center|^2 = radius^2
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.direction.dot(ray.direction);
        let half_b = oc.dot(ray.direction);
        let c = oc.dot(oc) - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let sqrt_d = discriminant.sqrt();
        // Pick closest root in [t_min, t_max]
        let mut t = (-half_b - sqrt_d) / a;
        if t < t_min || t > t_max {
            t = (-half_b + sqrt_d) / a;
            if t < t_min || t > t_max {
                return None;
            }
        }
        let point = ray.at(t);
        let normal = (point - self.center).normalize();
        Some(HitRecord { t, point, normal, color: self.color })
    }
}
