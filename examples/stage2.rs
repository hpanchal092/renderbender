use glam::Vec3;
use renderbender::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::render,
    scene::Scene,
    shapes::{Plane, Sphere},
};

// had claude write all of the scene code for stage 2
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const VFOV_DEG: f32 = 45.0;

const RED: Color = Color::rgb(200, 45, 45);
const GOLD: Color = Color::rgb(220, 160, 40);
const BLUE: Color = Color::rgb(45, 95, 210);
const GREEN: Color = Color::rgb(50, 170, 90);
const PURPLE: Color = Color::rgb(150, 40, 170);
const GROUND: Color = Color::rgb(175, 175, 170);
const DAY_SKY: Color = Color::rgb(150, 190, 235);
const DUSK_SKY: Color = Color::rgb(55, 60, 95);

// a scene with the ground plane at y = 0 already in it
fn new_scene(sky: Color, ambient: f32) -> Scene {
    let mut scene = Scene::new(sky, ambient);
    let ground = scene.add_material(Material::matte(GROUND));
    scene.add_shape(Plane::from_point_normal(Vec3::ZERO, Vec3::Y, ground));
    scene
}

// a sphere resting on the ground, with its own copy of material in the scene
fn add_sphere(scene: &mut Scene, x: f32, z: f32, radius: f32, material: Material) {
    let material = scene.add_material(material);
    scene.add_shape(Sphere::new(Vec3::new(x, radius, z), radius, material));
}

// same layout for images 1 to 3: red (left), gold (back), blue (right), green (front)
fn add_four_spheres(scene: &mut Scene, [red, gold, blue, green]: [Material; 4]) {
    add_sphere(scene, -2.2, 0.0, 1.0, red);
    add_sphere(scene, 0.1, -1.6, 0.85, gold);
    add_sphere(scene, 2.2, 0.2, 0.9, blue);
    add_sphere(scene, 0.2, 1.5, 0.55, green);
}

// no distance falloff in the shader, so far away lights act like the sun
fn add_day_lights(scene: &mut Scene) {
    scene.add_light(Light::new(
        Vec3::new(-40.0, 60.0, 45.0),
        Color::rgb(235, 225, 205),
    )); // warm sun
    scene.add_light(Light::new(
        Vec3::new(45.0, 30.0, 35.0),
        Color::rgb(70, 85, 115),
    )); // cool fill
}

fn main() {
    let front_eye = Vec3::new(0.0, 2.5, 7.4);
    let front_target = Vec3::new(0.0, 0.65, -0.1);
    let white = Color::rgb(230, 230, 230);

    // 1. lambert: diffuse only
    let mut lambert = new_scene(DAY_SKY, 0.15);
    add_four_spheres(
        &mut lambert,
        [
            Material::matte(RED),
            Material::matte(GOLD),
            Material::matte(BLUE),
            Material::matte(GREEN),
        ],
    );
    add_day_lights(&mut lambert);

    // 2. blinn-phong: same scene, camera and lights, with highlights
    let mut blinn_phong = new_scene(DAY_SKY, 0.15);
    add_four_spheres(
        &mut blinn_phong,
        [
            Material::glossy(RED, white, 60),
            Material::glossy(GOLD, white, 120),
            Material::glossy(BLUE, white, 80),
            Material::glossy(GREEN, white, 40),
        ],
    );
    add_day_lights(&mut blinn_phong);

    // 3. dusk: low orange sun and blue sky light, two matte and two glossy spheres
    let mut dusk = new_scene(DUSK_SKY, 0.08);
    add_four_spheres(
        &mut dusk,
        [
            Material::matte(RED),
            Material::glossy(GOLD, Color::WHITE, 90),
            Material::glossy(BLUE, Color::WHITE, 90),
            Material::matte(GREEN),
        ],
    );
    dusk.add_light(Light::new(
        Vec3::new(-50.0, 16.0, 40.0),
        Color::rgb(255, 150, 70),
    ));
    dusk.add_light(Light::new(
        Vec3::new(30.0, 40.0, 10.0),
        Color::rgb(70, 95, 170),
    ));

    // 4. shininess: identical spheres, phong_power increases left to right
    let mut shininess = new_scene(DAY_SKY, 0.15);
    for (i, power) in [8, 32, 128, 512].into_iter().enumerate() {
        let x = -3.3 + 2.2 * i as f32;
        add_sphere(
            &mut shininess,
            x,
            0.0,
            0.9,
            Material::glossy(PURPLE, Color::rgb(160, 160, 160), power),
        );
    }
    shininess.add_light(Light::new(
        Vec3::new(-15.0, 40.0, 45.0),
        Color::rgb(235, 230, 220),
    ));
    shininess.add_light(Light::new(
        Vec3::new(30.0, 10.0, 40.0),
        Color::rgb(45, 50, 70),
    ));

    let shots = [
        (
            "pics/examples/stage2/1_lambert.png",
            lambert,
            front_eye,
            front_target,
        ),
        (
            "pics/examples/stage2/2_blinn_phong.png",
            blinn_phong,
            front_eye,
            front_target,
        ),
        (
            "pics/examples/stage2/3_dusk_mixed.png",
            dusk,
            Vec3::new(2.2, 2.3, 7.6),
            Vec3::new(0.2, 0.6, -0.2),
        ),
        (
            "pics/examples/stage2/4_shininess.png",
            shininess,
            Vec3::new(0.0, 2.6, 8.4),
            Vec3::new(0.0, 0.7, 0.0),
        ),
    ];

    std::fs::create_dir_all("pics/examples/stage2").unwrap();

    for (path, scene, eye, target) in shots {
        let mut film = Film::new(WIDTH, HEIGHT);
        let camera = Camera::new(eye, target, Vec3::Y, VFOV_DEG, film.aspect());

        render(&camera, &mut film, &scene);
        film.save(path);

        println!("wrote {path}");
    }
}
