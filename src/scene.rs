// Step 10 — Scene: list of hittable objects, finds the closest hit

use crate::hittable::{HitRecord, Hittable};
use crate::rays::Ray;
use crate::vec3::Vec3;

pub struct Scene {
    objects: Vec<Box<dyn Hittable>>,
    pub light_pos: Vec3,
}

impl Scene {
    pub fn new(light_pos: Vec3) -> Self {
        Scene { objects: Vec::new(), light_pos }
    }

    pub fn add<H: Hittable + 'static>(&mut self, object: H) {
        self.objects.push(Box::new(object));
    }

    /// Returns the closest hit across all objects in [t_min, t_max]
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let mut closest = t_max;
        let mut result = None;
        for obj in &self.objects {
            if let Some(rec) = obj.hit(ray, t_min, closest) {
                closest = rec.t;
                result = Some(rec);
            }
        }
        result
    }
}
