// RT — Ray tracer in Rust
// Implements steps 1–16: PPM output, Vec3, rays, camera, shapes, lighting, shadows, scenes

mod camera;
mod cube;
mod cylinder;
mod hittable;
mod plane;
mod rays;
mod scene;
mod sphere;
mod vec3;

use std::fs::File;
use std::io::{BufWriter, Write};

use camera::Camera;
use cube::Cube;
use cylinder::Cylinder;
use plane::Plane;
use rays::Ray;
use scene::Scene;
use sphere::Sphere;
use vec3::Vec3;

const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;

// ── Scene definitions ─────────────────────────────────────────────────────────

fn make_camera(pos: Vec3, look_at: Vec3, fov: f32) -> Camera {
    Camera::new(pos, look_at, Vec3::new(0.0, 1.0, 0.0), fov, WIDTH as f32 / HEIGHT as f32)
}

/// Scene 1 — single sphere
fn scene1() -> (Scene, Camera) {
    let light      = Vec3::new(5.0, 10.0, 5.0);
    let cam_pos    = Vec3::new(0.0, 0.0, 0.0);
    let cam_target = Vec3::new(0.0, 0.0, -3.0);
    let fov        = 60.0;

    let sphere_pos    = Vec3::new(0.0, 0.0, -3.0);
    let sphere_radius = 1.0;
    let sphere_color  = Vec3::new(1.0, 0.2, 0.2);

    let mut s = Scene::new(light);
    s.add(Sphere::new(sphere_pos, sphere_radius, sphere_color));
    let cam = make_camera(cam_pos, cam_target, fov);
    (s, cam)
}

/// Scene 2 — plane + cube
fn scene2() -> (Scene, Camera) {
    let light      = Vec3::new(5.0, 10.0, 0.0); // move light further away to reduce brightness
    let cam_pos    = Vec3::new(0.0, 1.0, 2.0);
    let cam_target = Vec3::new(0.0, -0.5, -4.0);
    let fov        = 60.0;

    let plane_pos    = Vec3::new(0.0, -1.5, 0.0);
    let plane_normal = Vec3::new(0.0, 1.0, 0.0);
    let plane_color  = Vec3::new(0.55, 0.55, 0.55);

    let cube_pos   = Vec3::new(0.0, -0.5, -4.0);
    let cube_size  = 2.0;
    let cube_color = Vec3::new(0.2, 0.5, 1.0);

    let mut s = Scene::new(light);
    s.add(Plane::new(plane_pos, plane_normal, plane_color));
    s.add(Cube::new(cube_pos, cube_size, cube_color));
    let cam = make_camera(cam_pos, cam_target, fov);
    (s, cam)
}

/// Scene 3 — all four shapes
fn scene3() -> (Scene, Camera) {
    let light      = Vec3::new(5.0, 10.0, -2.0);
    let cam_pos    = Vec3::new(0.0, 1.5, 2.0);
    let cam_target = Vec3::new(0.0, 0.0, -5.0);
    let fov        = 70.0;

    let plane_pos    = Vec3::new(0.0, -1.5, 0.0);
    let plane_normal = Vec3::new(0.0, 1.0, 0.0);
    let plane_color  = Vec3::new(0.4, 0.6, 0.4);

    let sphere_pos    = Vec3::new(-2.0, 0.0, -5.0);
    let sphere_radius = 1.0;
    let sphere_color  = Vec3::new(1.0, 0.3, 0.3);

    let cube_pos   = Vec3::new(1.5, -0.5, -4.5);
    let cube_size  = 1.5;
    let cube_color = Vec3::new(0.3, 0.5, 1.0);

    let cyl_pos    = Vec3::new(0.0, -1.5, -6.5);
    let cyl_radius = 0.5;
    let cyl_height = 2.5;
    let cyl_color  = Vec3::new(0.9, 0.7, 0.2);

    let mut s = Scene::new(light);
    s.add(Plane::new(plane_pos, plane_normal, plane_color));
    s.add(Sphere::new(sphere_pos, sphere_radius, sphere_color));
    s.add(Cube::new(cube_pos, cube_size, cube_color));
    s.add(Cylinder::new(cyl_pos, cyl_radius, cyl_height, cyl_color));
    let cam = make_camera(cam_pos, cam_target, fov);
    (s, cam)
}

/// Scene 4 — same objects as scene 3, different camera angle
fn scene4() -> (Scene, Camera) {
    let light      = Vec3::new(5.0, 10.0, -2.0);
    let cam_pos    = Vec3::new(6.0, 3.0, -2.0);  // right side, elevated
    let cam_target = Vec3::new(-1.0, -0.5, -5.5);
    let fov        = 70.0;

    let plane_pos    = Vec3::new(0.0, -1.5, 0.0);
    let plane_normal = Vec3::new(0.0, 1.0, 0.0);
    let plane_color  = Vec3::new(0.4, 0.6, 0.4);

    let sphere_pos    = Vec3::new(-2.0, 0.0, -5.0);
    let sphere_radius = 1.0;
    let sphere_color  = Vec3::new(1.0, 0.3, 0.3);

    let cube_pos   = Vec3::new(1.5, -0.5, -4.5);
    let cube_size  = 1.5;
    let cube_color = Vec3::new(0.3, 0.5, 1.0);

    let cyl_pos    = Vec3::new(0.0, -1.5, -6.5);
    let cyl_radius = 0.5;
    let cyl_height = 2.5;
    let cyl_color  = Vec3::new(0.9, 0.7, 0.2);

    let mut s = Scene::new(light);
    s.add(Plane::new(plane_pos, plane_normal, plane_color));
    s.add(Sphere::new(sphere_pos, sphere_radius, sphere_color));
    s.add(Cube::new(cube_pos, cube_size, cube_color));
    s.add(Cylinder::new(cyl_pos, cyl_radius, cyl_height, cyl_color));
    let cam = make_camera(cam_pos, cam_target, fov);
    (s, cam)
}

// ── PPM output ────────────────────────────────────────────────────────────────

fn write_ppm(filename: &str, pixels: &[Vec3]) {
    let file = File::create(filename).unwrap_or_else(|e| panic!("Cannot create {filename}: {e}"));
    let mut w = BufWriter::new(file);
    writeln!(w, "P3\n{WIDTH} {HEIGHT}\n255").unwrap();
    for p in pixels {
        let r = (p.x.clamp(0.0, 1.0) * 255.999) as u8;
        let g = (p.y.clamp(0.0, 1.0) * 255.999) as u8;
        let b = (p.z.clamp(0.0, 1.0) * 255.999) as u8;
        writeln!(w, "{r} {g} {b}").unwrap();
    }
}

// ── Rendering ─────────────────────────────────────────────────────────────────

/// Sky gradient used for rays that hit nothing
fn background(ray: &Ray) -> Vec3 {
    let dir = ray.direction; // already normalised by Camera::get_ray
    let t = 0.5 * (dir.y + 1.0);
    Vec3::new(1.0, 1.0, 1.0) * (1.0 - t) + Vec3::new(0.3, 0.5, 1.0) * t
}

/// Step 7+8+13 — surface normal colour + Lambert shading + shadows
fn trace(ray: &Ray, scene: &Scene) -> Vec3 {
    if let Some(rec) = scene.hit(ray, 1e-4, f32::INFINITY) {
        // Step 8 — Lambert diffuse
        let light_vec = scene.light_pos - rec.point;
        let light_dist = light_vec.length();
        let light_dir = light_vec * (1.0 / light_dist);
        let brightness = rec.normal.dot(light_dir).max(0.0);

        // Step 13 — shadow ray (offset by normal to avoid self-intersection)
        let shadow_origin = rec.point + rec.normal * 1e-4;
        let shadow_ray = Ray::new(shadow_origin, light_dir);
        let in_shadow = scene.hit(&shadow_ray, 1e-4, light_dist - 1e-4).is_some();

        let light_factor = if in_shadow { 0.05 } else { 0.1 + 0.9 * brightness };
        rec.color * light_factor
    } else {
        background(ray)
    }
}

fn render(scene: &Scene, camera: &Camera) -> Vec<Vec3> {
    let mut pixels = Vec::with_capacity((WIDTH * HEIGHT) as usize);
    // Iterate top-to-bottom (v goes from +1 to -1)
    for j in (0..HEIGHT).rev() {
        for i in 0..WIDTH {
            let u = (i as f32 / (WIDTH - 1) as f32) * 2.0 - 1.0;
            let v = (j as f32 / (HEIGHT - 1) as f32) * 2.0 - 1.0;
            let ray = camera.get_ray(u, v);
            pixels.push(trace(&ray, scene));
        }
    }
    pixels
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() {
    let scenes: [(&str, fn() -> (Scene, Camera)); 4] = [
        ("scene1_sphere.ppm",          scene1),
        ("scene2_plane_cube.ppm",       scene2),
        ("scene3_all_objects.ppm",      scene3),
        ("scene4_alt_camera.ppm",       scene4),
    ];

    for (filename, build) in scenes {
        println!("Rendering {filename}...");
        let (scene, camera) = build();
        let pixels = render(&scene, &camera);
        write_ppm(filename, &pixels);
        println!("  Saved {filename}");
    }

    println!("Done — 4 PPM images written.");
}

