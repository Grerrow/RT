# RT — Ray Tracer

A ray tracer written in Rust that renders scenes to `.ppm` image files.

## Rendering

```bash
cargo run
```

This produces 4 files: `scene1_sphere.ppm`, `scene2_plane_cube.ppm`, `scene3_all_objects.ppm`, `scene4_alt_camera.ppm`.

## Changing Resolution

In `src/main.rs`, edit the two constants at the top:

```rust
const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;
```

Lower values render faster (e.g. `400 x 300` for testing).

## Creating Objects

All scene configuration lives in `src/main.rs`. Find the scene function you want to edit (e.g. `scene1()`, `scene2()`, etc.) — all adjustable values are declared as named variables at the top of that function. Edit those to reposition or recolor objects without touching the constructor calls below.

All positions are `Vec3::new(x, y, z)`. Colors use RGB values in the range `0.0–1.0`.

### Sphere
```rust
let sphere_pos    = Vec3::new(0.0, 0.0, -3.0); // center point in 3D space
let sphere_radius = 1.0;                        // size — larger = bigger sphere
let sphere_color  = Vec3::new(1.0, 0.2, 0.2);  // RGB color (red here)
```

### Flat Plane
```rust
let plane_pos    = Vec3::new(0.0, -1.5, 0.0); // any point on the plane (controls height)
let plane_normal = Vec3::new(0.0, 1.0, 0.0);  // direction the plane faces (Y=1 = horizontal floor)
let plane_color  = Vec3::new(0.5, 0.5, 0.5);  // RGB color (grey here)
```

### Cube
```rust
let cube_pos   = Vec3::new(0.0, 0.0, -4.0); // center point
let cube_size  = 2.0;                        // side length — larger = bigger cube
let cube_color = Vec3::new(0.2, 0.5, 1.0);  // RGB color (blue here)
```

### Cylinder
```rust
let cyl_pos    = Vec3::new(0.0, -1.5, -5.0); // center of the bottom cap
let cyl_radius = 0.5;                         // radius — larger = wider cylinder
let cyl_height = 2.5;                         // height — larger = taller cylinder
let cyl_color  = Vec3::new(0.9, 0.7, 0.2);   // RGB color (gold here)
```

## Changing Brightness

Brightness is controlled by the light position passed to `Scene::new()`. Moving the light closer to objects increases brightness; moving it away dims the scene.

```rust
// Bright scene — light close and above
let scene = Scene::new(Vec3::new(5.0, 10.0, 5.0));

// Dimmer scene — light further away
let scene = Scene::new(Vec3::new(5.0, 30.0, 5.0));
```

The ambient (shadow) factor is set in `src/main.rs` in the `trace()` function:

```rust
let light_factor = if in_shadow { 0.05 } else { 0.1 + 0.9 * brightness };
```

Increase `0.05` to lighten shadows; decrease `0.9` to reduce overall brightness.

## Moving the Camera

Each scene function exposes three camera variables at the top:

```rust
let cam_pos    = Vec3::new(0.0, 1.5, 2.0);  // where the camera sits in the scene
let cam_target = Vec3::new(0.0, 0.0, -5.0); // the point the camera looks at
let fov        = 70.0;                       // vertical field of view in degrees
```

- **`cam_pos`** — move this to reposition the camera. Increasing Y moves it up, increasing Z moves it toward you, increasing X moves it right.
- **`cam_target`** — the point the camera aims at. Set this to the center of your scene to keep all objects in frame.
- **`fov`** — lower values (e.g. `30.0`) zoom in; higher values (e.g. `90.0`) give a wide-angle view.
