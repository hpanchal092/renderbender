use std::time::Instant;

use glam::Vec3;
use renderbender::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::{Material, MaterialId},
    render::{render, render_heatmap},
    scene::Scene,
    shapes::{Mesh, Plane},
};

// two glossy square pyramid meshes side by side: hard-shaded on the left,
// smooth-shaded on the right
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const VFOV_DEG: f32 = 45.0;

const SANDSTONE: Color = Color::rgb(210, 170, 110);
const HIGHLIGHT: Color = Color::rgb(230, 230, 230); // light grey, per the specular guidance
const GROUND: Color = Color::rgb(175, 175, 170);
const SKY: Color = Color::rgb(150, 190, 235);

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
fn smooth_pyramid(center: Vec3, half_width: f32, height: f32, material: MaterialId) -> Mesh {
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
fn hard_pyramid(center: Vec3, half_width: f32, height: f32, material: MaterialId) -> Mesh {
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

fn main() {
    let use_bvh = !std::env::args().any(|arg| arg == "--no-bvh");
    let heatmap = std::env::args().any(|arg| arg == "--heatmap");
    assert!(use_bvh || !heatmap, "--heatmap needs the bvh on");
    println!("bvh: {}", if use_bvh { "on" } else { "off" });

    let mut scene = Scene::new(SKY, 0.2);

    let ground = scene.add_material(Material::matte(GROUND));
    scene.add_shape(Plane::from_point_normal(Vec3::ZERO, Vec3::Y, ground));

    let material = scene.add_material(Material::glossy(SANDSTONE, HIGHLIGHT, 30));
    for mut pyramid in [
        hard_pyramid(Vec3::new(-1.4, 0.0, 0.0), 1.0, 1.6, material),
        smooth_pyramid(Vec3::new(1.4, 0.0, 0.0), 1.0, 1.6, material),
    ] {
        pyramid.set_use_bvh(use_bvh);
        scene.add_shape(pyramid);
    }

    // high light from the left: the front face is lit and the right face falls
    // into shade. it sits well above the camera so the flat front face of the
    // hard pyramid doesn't mirror it straight at the camera, which would wash
    // that whole face out to white
    scene.add_light(Light::new(
        Vec3::new(-30.0, 40.0, 10.0),
        Color::rgb(210, 205, 195),
    ));

    scene.add_light(Light::new(
        Vec3::new(30.0, 12.0, 10.0),
        Color::rgb(80, 95, 120),
    ));

    let mut film = Film::new(WIDTH, HEIGHT);
    // a little off to the right so each pyramid shows its front and right
    // faces, which the lights shade differently
    let camera = Camera::new(
        Vec3::new(2.0, 2.4, 8.0),
        Vec3::new(0.0, 0.7, 0.0),
        Vec3::Y,
        VFOV_DEG,
        film.aspect(),
    );

    let path = if heatmap {
        "pics/examples/pyramid/pyramids_heatmap.png"
    } else {
        "pics/examples/pyramid/pyramids.png"
    };
    std::fs::create_dir_all("pics/examples/pyramid").unwrap();
    let start = Instant::now();
    if heatmap {
        let max = render_heatmap(&camera, &mut film, &scene);
        println!("hottest pixel: {max} bvh nodes");
    } else {
        render(&camera, &mut film, &scene);
    }
    let elapsed = start.elapsed();
    film.save(path);

    println!("wrote {path} (rendered in {elapsed:.2?})");
}
