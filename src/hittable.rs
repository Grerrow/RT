// Shared HitRecord and Hittable trait used by all shapes

use crate::vec3::Vec3;
use crate::rays::Ray;

pub struct HitRecord {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
}

pub trait Hittable {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord>;
}
