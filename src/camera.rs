// Step 11+12 — Camera struct with FOV, aspect ratio, and get_ray()

use crate::rays::Ray;
use crate::vec3::Vec3;

pub struct Camera {
    pub position: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    half_width: f32,
    half_height: f32,
}

impl Camera {
    /// position: eye position
    /// look_at:  point the camera aims toward
    /// up_hint:  world-up hint (usually (0,1,0))
    /// fov_deg:  vertical field-of-view in degrees
    /// aspect:   width / height
    pub fn new(position: Vec3, look_at: Vec3, up_hint: Vec3, fov_deg: f32, aspect: f32) -> Self {
        let forward = (look_at - position).normalize();
        let right = forward.cross(up_hint).normalize();
        let up = right.cross(forward).normalize();

        let half_height = (fov_deg.to_radians() / 2.0).tan();
        let half_width = aspect * half_height;

        Camera { position, forward, right, up, half_width, half_height }
    }

    /// u, v in [-1, 1]: screen-space coordinates
    pub fn get_ray(&self, u: f32, v: f32) -> Ray {
        let direction = self.forward
            + self.right * (u * self.half_width)
            + self.up * (v * self.half_height);
        Ray::new(self.position, direction.normalize())
    }
}


