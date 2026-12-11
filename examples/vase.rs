use std::time::Instant;

use glam::Vec3;
use renderbender::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::{render, render_heatmap},
    scene::Scene,
    shapes::Mesh,
};

// a lidded vase on a pedestal in front of a curved backdrop, modelled in
// Blender and rendered from three cameras
//
// the vase, table and backdrop are separate obj files so each gets its own
// material. obj files can't store lights or cameras, so those are set up here
const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const OUTPUT_DIR: &str = "pics/examples/vase";

const VASE_PATH: &str = "assets/vase.obj";
const TABLE_PATH: &str = "assets/table.obj";
const BACKDROP_PATH: &str = "assets/backdrop.obj";

const PORCELAIN: Color = Color::rgb(235, 238, 245);
const TABLE: Color = Color::rgb(200, 185, 160);
const BACKDROP: Color = Color::rgb(115, 105, 115);
const HIGHLIGHT: Color = Color::rgb(230, 230, 230); // light grey, per the specular guidance
const DIM_HIGHLIGHT: Color = Color::rgb(60, 60, 60);
const BACKGROUND: Color = Color::rgb(40, 38, 42); // only seen past the edges of the backdrop

struct CameraSpec {
    name: &'static str,
    eye: Vec3,
    target: Vec3,
    vfov_deg: f32,
}

const CAMERAS: [CameraSpec; 3] = [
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

fn main() {
    let use_bvh = !std::env::args().any(|arg| arg == "--no-bvh");
    let heatmap = std::env::args().any(|arg| arg == "--heatmap");
    assert!(use_bvh || !heatmap, "--heatmap needs the bvh on");
    println!("bvh: {}", if use_bvh { "on" } else { "off" });

    let mut scene = Scene::new(BACKGROUND, 0.15);

    // glazed porcelain: a bright, fairly tight highlight
    let porcelain = scene.add_material(Material::glossy(PORCELAIN, HIGHLIGHT, 60));
    // painted wood: a faint, broad sheen
    let table = scene.add_material(Material::glossy(TABLE, DIM_HIGHLIGHT, 8));
    let backdrop = scene.add_material(Material::matte(BACKDROP));

    for (path, material) in [
        (VASE_PATH, porcelain),
        (TABLE_PATH, table),
        (BACKDROP_PATH, backdrop),
    ] {
        let mut mesh = Mesh::load_obj_from_path(path, material);
        mesh.set_use_bvh(use_bvh);
        scene.add_shape(mesh);
    }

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

    std::fs::create_dir_all(OUTPUT_DIR).unwrap();

    for spec in &CAMERAS {
        let mut film = Film::new(WIDTH, HEIGHT);
        let camera = Camera::new(spec.eye, spec.target, Vec3::Y, spec.vfov_deg, film.aspect());

        let suffix = if heatmap { "_heatmap" } else { "" };
        let path = format!("{OUTPUT_DIR}/vase_{}{suffix}.png", spec.name);
        let start = Instant::now();
        if heatmap {
            let max = render_heatmap(&camera, &mut film, &scene);
            println!("hottest pixel: {max} bvh nodes");
        } else {
            render(&camera, &mut film, &scene);
        }
        let elapsed = start.elapsed();
        film.save(&path);

        println!("wrote {path} (rendered in {elapsed:.2?})");
    }
}
