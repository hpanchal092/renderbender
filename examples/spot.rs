use std::{f32::consts::PI, time::Instant};

use glam::{Mat4, Vec3};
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

// Spot the cow, loaded from an obj file, standing on the ground
//
// model: "Spot" by Keenan Crane, released into the public domain (CC0)
// https://www.cs.cmu.edu/~kmcrane/Projects/ModelRepository/
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const VFOV_DEG: f32 = 35.0;

const SPOT_PATH: &str = "assets/spot_low.obj";

const CREAM: Color = Color::rgb(235, 215, 190);
const HIGHLIGHT: Color = Color::rgb(230, 230, 230); // light grey, per the specular guidance
const GROUND: Color = Color::rgb(175, 175, 170);
const SKY: Color = Color::rgb(150, 190, 235);

/// Loads Spot and stands it on the y = 0 ground, turned towards the camera.
///
/// This is Spot's coarse control mesh (372 triangles) rather than the full
/// 5856 triangle version, so it stays fast with `--no-bvh`.
///
/// The file is already y-up and about 1.8 units long along z, with the
/// hooves at y = -0.759, so it only needs lifting and turning. The file has
/// no normals, so the loader computes smooth ones from the faces.
fn spot(material: MaterialId) -> Mesh {
    let mut spot = Mesh::load_obj_from_path(SPOT_PATH, material);

    let m = Mat4::from_translation(Vec3::new(0.0, 0.759_125, 0.0)) // hooves on the ground
        * Mat4::from_rotation_y(PI - 0.6); // the head faces -z in the file, turn it to the camera

    spot.transform(m);
    spot
}

fn main() {
    let use_bvh = !std::env::args().any(|arg| arg == "--no-bvh");
    let heatmap = std::env::args().any(|arg| arg == "--heatmap");
    assert!(use_bvh || !heatmap, "--heatmap needs the bvh on");
    println!("bvh: {}", if use_bvh { "on" } else { "off" });

    let mut scene = Scene::new(SKY, 0.2);

    let ground = scene.add_material(Material::matte(GROUND));
    scene.add_shape(Plane::from_point_normal(Vec3::ZERO, Vec3::Y, ground));

    let cream = scene.add_material(Material::glossy(CREAM, HIGHLIGHT, 30));
    let mut spot = spot(cream);
    spot.set_use_bvh(use_bvh);
    scene.add_shape(spot);

    // key light high and to the left, a cool fill from the right
    scene.add_light(Light::new(
        Vec3::new(-30.0, 40.0, 10.0),
        Color::rgb(210, 205, 195),
    ));

    scene.add_light(Light::new(
        Vec3::new(30.0, 12.0, 10.0),
        Color::rgb(80, 95, 120),
    ));

    let mut film = Film::new(WIDTH, HEIGHT);
    let camera = Camera::new(
        Vec3::new(1.8, 1.8, 5.5),
        Vec3::new(0.0, 0.7, 0.0),
        Vec3::Y,
        VFOV_DEG,
        film.aspect(),
    );

    let path = if heatmap {
        "pics/examples/spot/spot_heatmap.png"
    } else {
        "pics/examples/spot/spot.png"
    };
    std::fs::create_dir_all("pics/examples/spot").unwrap();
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
