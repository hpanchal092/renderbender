use std::f32::consts::PI;

use glam::{Mat4, Vec3};
use renderbender::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::render,
    scene::Scene,
    shapes::{Mesh, Plane},
};

// renders five images into pics/output:
//   pyramids.png - two hardcoded pyramid meshes, hard-shaded and smooth-shaded
//   spot.png     - Spot the cow, loaded from an obj file
//   vase_front.png, vase_three_quarter.png, vase_high_left.png
//                - a vase, table and backdrop modelled in Blender, from
//                  three cameras
//
// each scene is also its own example: examples/pyramid.rs, examples/spot.rs
// and examples/vase.rs
//
// Spot model: "Spot" by Keenan Crane, released into the public domain (CC0)
// https://www.cs.cmu.edu/~kmcrane/Projects/ModelRepository/
const SIZE: (u32, u32) = (1024, 768);
const VASE_SIZE: (u32, u32) = (1280, 720);
const OUTPUT_DIR: &str = "pics/output";

const SANDSTONE: Color = Color::rgb(210, 170, 110);
const CREAM: Color = Color::rgb(235, 215, 190);
const HIGHLIGHT: Color = Color::rgb(230, 230, 230); // light grey, per the specular guidance
const GROUND: Color = Color::rgb(175, 175, 170);
const SKY: Color = Color::rgb(150, 190, 235);

const SPOT_PATH: &str = "assets/spot_low.obj";

const VASE_PATH: &str = "assets/vase.obj";
const TABLE_PATH: &str = "assets/table.obj";
const BACKDROP_PATH: &str = "assets/backdrop.obj";

const PORCELAIN: Color = Color::rgb(235, 238, 245);
const TABLE: Color = Color::rgb(200, 185, 160);
const BACKDROP: Color = Color::rgb(115, 105, 115);
const DIM_HIGHLIGHT: Color = Color::rgb(60, 60, 60);
const STUDIO_BACKGROUND: Color = Color::rgb(40, 38, 42); // only seen past the edges of the backdrop

// --- shared scene setup ---

/// An empty scene with the sky, the ground plane at y = 0, and the two lights
/// both scenes use.
fn base_scene() -> Scene {
    let mut scene = Scene::new(SKY, 0.2);

    scene.add_shape(Plane::from_point_normal(
        Vec3::ZERO,
        Vec3::Y,
        Material::matte(GROUND),
    ));

    // high key light from the left: front faces are lit and right faces fall
    // into shade. it sits well above the camera so the flat front face of the
    // hard pyramid doesn't mirror it straight at the camera, which would wash
    // that whole face out to white
    scene.add_light(Light::new(
        Vec3::new(-30.0, 40.0, 10.0),
        Color::rgb(210, 205, 195),
    ));

    // cool fill from the right
    scene.add_light(Light::new(
        Vec3::new(30.0, 12.0, 10.0),
        Color::rgb(80, 95, 120),
    ));

    scene
}

/// Renders `scene` at `size` (width, height) from a camera at `eye` looking at
/// `target`, and saves it as `name` in the output directory.
fn render_to(scene: &Scene, size: (u32, u32), eye: Vec3, target: Vec3, vfov_deg: f32, name: &str) {
    let mut film = Film::new(size.0, size.1);
    let camera = Camera::new(eye, target, Vec3::Y, vfov_deg, film.aspect());

    let path = format!("{OUTPUT_DIR}/{name}");
    render(&camera, &mut film, scene);
    film.save(&path);

    println!("wrote {path}");
}

// --- pyramids ---

/// The five corners of a square pyramid with its base centered on `center`:
/// front left, front right, back right, back left, apex.
fn corners(center: Vec3, half_width: f32, height: f32) -> [Vec3; 5] {
    [
        center + Vec3::new(-half_width, 0.0, half_width),
        center + Vec3::new(half_width, 0.0, half_width),
        center + Vec3::new(half_width, 0.0, -half_width),
        center + Vec3::new(-half_width, 0.0, -half_width),
        center + Vec3::new(0.0, height, 0.0),
    ]
}

/// A square pyramid with its base centered on `center`, smooth-shaded.
///
/// The four sides share their vertices: the apex is used by all four side
/// faces and each base corner by two. compute_vertex_normals averages the
/// normals of every face touching a vertex, so the shading blends across the
/// side edges instead of breaking sharply there.
///
/// The base gets its own four vertices. If it shared corners with the sides,
/// its straight-down normal would be averaged into them and tilt the bottom
/// of every side toward the ground. Keeping it separate leaves a hard crease
/// along the bottom edge, where the pyramid meets the floor.
fn smooth_pyramid(center: Vec3, half_width: f32, height: f32, material: Material) -> Mesh {
    let [a, b, c, d, apex] = corners(center, half_width, height);

    let vertices = vec![
        a, b, c, d, apex, // 0..=4: shared by the four sides
        a, b, c, d, // 5..=8: the base's own copies of the corners
    ];

    // counter-clockwise when seen from outside, so (b - a) x (c - a) points out
    let faces = vec![
        [0, 1, 4], // front (+z)
        [1, 2, 4], // right (+x)
        [2, 3, 4], // back  (-z)
        [3, 0, 4], // left  (-x)
        [5, 8, 7], // base  (-y), first half
        [5, 7, 6], // base  (-y), second half
    ];

    Mesh::new(vertices, faces, material)
}

/// A square pyramid with its base centered on `center`, hard-shaded.
///
/// Every face gets its own three vertices, so no vertex is shared between
/// faces. compute_vertex_normals then gives each vertex exactly its one
/// face's normal, the interpolated normal is constant across each face, and
/// the shading breaks sharply at every edge.
fn hard_pyramid(center: Vec3, half_width: f32, height: f32, material: Material) -> Mesh {
    let [a, b, c, d, apex] = corners(center, half_width, height);

    // same triangles and winding as the smooth pyramid, but as positions
    let triangles = [
        [a, b, apex], // front (+z)
        [b, c, apex], // right (+x)
        [c, d, apex], // back  (-z)
        [d, a, apex], // left  (-x)
        [a, d, c],    // base  (-y), first half
        [a, c, b],    // base  (-y), second half
    ];

    let vertices: Vec<Vec3> = triangles.iter().flatten().copied().collect();
    let faces = (0..triangles.len() as u32)
        .map(|f| [3 * f, 3 * f + 1, 3 * f + 2])
        .collect();

    Mesh::new(vertices, faces, material)
}

/// Two glossy pyramids side by side: hard-shaded on the left, smooth-shaded
/// on the right.
fn render_pyramids() {
    let mut scene = base_scene();

    let material = Material::glossy(SANDSTONE, HIGHLIGHT, 30);
    scene.add_shape(hard_pyramid(Vec3::new(-1.4, 0.0, 0.0), 1.0, 1.6, material));
    scene.add_shape(smooth_pyramid(Vec3::new(1.4, 0.0, 0.0), 1.0, 1.6, material));

    // a little off to the right so each pyramid shows its front and right
    // faces, which the lights shade differently
    render_to(
        &scene,
        SIZE,
        Vec3::new(2.0, 2.4, 8.0),
        Vec3::new(0.0, 0.7, 0.0),
        45.0,
        "pyramids.png",
    );
}

// --- spot ---

/// Loads Spot and stands it on the y = 0 ground, turned towards the camera.
///
/// This is Spot's coarse control mesh (372 triangles) rather than the full
/// 5856 triangle version, so the linear search per ray stays fast.
///
/// The file is already y-up and about 1.8 units long along z, with the
/// hooves at y = -0.759, so it only needs lifting and turning. The file has
/// no normals, so the loader computes smooth ones from the faces.
fn spot(material: Material) -> Mesh {
    let mut spot = Mesh::load_obj_from_path(SPOT_PATH, material);

    let m = Mat4::from_translation(Vec3::new(0.0, 0.759_125, 0.0)) // hooves on the ground
        * Mat4::from_rotation_y(PI - 0.6); // the head faces -z in the file, turn it to the camera

    spot.transform(m);
    spot
}

/// Spot the cow standing on the ground, loaded from an obj file.
fn render_spot() {
    let mut scene = base_scene();

    scene.add_shape(spot(Material::glossy(CREAM, HIGHLIGHT, 30)));

    render_to(
        &scene,
        SIZE,
        Vec3::new(1.8, 1.8, 5.5),
        Vec3::new(0.0, 0.7, 0.0),
        35.0,
        "spot.png",
    );
}

// --- vase ---

struct CameraSpec {
    name: &'static str,
    eye: Vec3,
    target: Vec3,
    vfov_deg: f32,
}

const VASE_CAMERAS: [CameraSpec; 3] = [
    CameraSpec {
        name: "front",
        eye: Vec3::new(0.0, 2.4, 6.5),
        target: Vec3::new(0.0, 2.1, 0.0),
        vfov_deg: 35.0,
    },
    CameraSpec {
        name: "three_quarter",
        eye: Vec3::new(3.6, 3.0, 5.0),
        target: Vec3::new(0.0, 2.1, 0.0),
        vfov_deg: 35.0,
    },
    CameraSpec {
        name: "high_left",
        eye: Vec3::new(-3.5, 5.0, 3.2),
        target: Vec3::new(0.0, 1.8, 0.0),
        vfov_deg: 40.0,
    },
];

/// The Blender vase scene from each of its three cameras.
///
/// The vase, table and backdrop are separate obj files so each gets its own
/// material. The scene has its own backdrop and lights, so it doesn't use
/// base_scene.
fn render_vase() {
    let mut scene = Scene::new(STUDIO_BACKGROUND, 0.15);

    // glazed porcelain: a bright, fairly tight highlight
    scene.add_shape(Mesh::load_obj_from_path(
        VASE_PATH,
        Material::glossy(PORCELAIN, HIGHLIGHT, 60),
    ));
    // painted wood: a faint, broad sheen
    scene.add_shape(Mesh::load_obj_from_path(
        TABLE_PATH,
        Material::glossy(TABLE, DIM_HIGHLIGHT, 8),
    ));
    scene.add_shape(Mesh::load_obj_from_path(
        BACKDROP_PATH,
        Material::matte(BACKDROP),
    ));

    // warm key light high on the left
    scene.add_light(Light::new(
        Vec3::new(-4.0, 9.0, 6.0),
        Color::new(0.85, 0.82, 0.78),
    ));
    // cool fill from the front right
    scene.add_light(Light::new(
        Vec3::new(2.5, 4.0, 9.0),
        Color::new(0.22, 0.24, 0.30),
    ));
    // rim light behind the vase
    scene.add_light(Light::new(
        Vec3::new(2.0, 6.0, -3.0),
        Color::new(0.30, 0.28, 0.26),
    ));

    for spec in &VASE_CAMERAS {
        render_to(
            &scene,
            VASE_SIZE,
            spec.eye,
            spec.target,
            spec.vfov_deg,
            &format!("vase_{}.png", spec.name),
        );
    }
}

fn main() {
    std::fs::create_dir_all(OUTPUT_DIR).unwrap();

    render_pyramids();
    render_spot();
    render_vase();
}
