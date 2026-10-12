use glam::Vec3;
use renderbender::{
    camera::Camera,
    film::Film,
    light::Light,
    material::{Color, Material},
    render::render,
    scene::Scene,
    shapes::{Plane, Sphere},
};

// had claude write all of the scene code for stage 2
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const VFOV_DEG: f32 = 45.0;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b }
}

const BLACK: Color = rgb(0, 0, 0);
const RED: Color = rgb(200, 45, 45);
const GOLD: Color = rgb(220, 160, 40);
const BLUE: Color = rgb(45, 95, 210);
const GREEN: Color = rgb(50, 170, 90);
const PURPLE: Color = rgb(150, 40, 170);
const GROUND: Color = rgb(175, 175, 170);
const DAY_SKY: Color = rgb(150, 190, 235);
const DUSK_SKY: Color = rgb(55, 60, 95);

// lambert is blinn-phong with a black specular color
fn matte(color: Color) -> Material {
    Material {
        k_diffuse: color,
        k_specular: BLACK,
        phong_power: 1,
    }
}

fn glossy(color: Color, highlight: Color, phong_power: i32) -> Material {
    Material {
        k_diffuse: color,
        k_specular: highlight,
        phong_power,
    }
}

// a scene with the ground plane at y = 0 already in it
fn new_scene(sky: Color, ambient: f32) -> Scene {
    let mut scene = Scene::new(sky, ambient);
    scene.add_shape(Plane::from_point_normal(Vec3::ZERO, Vec3::Y, matte(GROUND)));
    scene
}

// a sphere resting on the ground
fn add_sphere(scene: &mut Scene, x: f32, z: f32, radius: f32, material: Material) {
    scene.add_shape((Sphere::new(Vec3::new(x, radius, z), radius, material)));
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
    scene.add_light(Light::new(Vec3::new(-40.0, 60.0, 45.0), rgb(235, 225, 205))); // warm sun
    scene.add_light(Light::new(Vec3::new(45.0, 30.0, 35.0), rgb(70, 85, 115))); // cool fill
}

fn main() {
    let front_eye = Vec3::new(0.0, 2.5, 7.4);
    let front_target = Vec3::new(0.0, 0.65, -0.1);
    let white = rgb(230, 230, 230);

    // 1. lambert: diffuse only
    let mut lambert = new_scene(DAY_SKY, 0.15);
    add_four_spheres(
        &mut lambert,
        [matte(RED), matte(GOLD), matte(BLUE), matte(GREEN)],
    );
    add_day_lights(&mut lambert);

    // 2. blinn-phong: same scene, camera and lights, with highlights
    let mut blinn_phong = new_scene(DAY_SKY, 0.15);
    add_four_spheres(
        &mut blinn_phong,
        [
            glossy(RED, white, 60),
            glossy(GOLD, white, 120),
            glossy(BLUE, white, 80),
            glossy(GREEN, white, 40),
        ],
    );
    add_day_lights(&mut blinn_phong);

    // 3. dusk: low orange sun and blue sky light, two matte and two glossy spheres
    let mut dusk = new_scene(DUSK_SKY, 0.08);
    add_four_spheres(
        &mut dusk,
        [
            matte(RED),
            glossy(GOLD, rgb(255, 255, 255), 90),
            glossy(BLUE, rgb(255, 255, 255), 90),
            matte(GREEN),
        ],
    );
    dusk.add_light(Light::new(Vec3::new(-50.0, 16.0, 40.0), rgb(255, 150, 70)));
    dusk.add_light(Light::new(Vec3::new(30.0, 40.0, 10.0), rgb(70, 95, 170)));

    // 4. shininess: identical spheres, phong_power increases left to right
    let mut shininess = new_scene(DAY_SKY, 0.15);
    for (i, power) in [8, 32, 128, 512].into_iter().enumerate() {
        let x = -3.3 + 2.2 * i as f32;
        add_sphere(
            &mut shininess,
            x,
            0.0,
            0.9,
            glossy(PURPLE, rgb(160, 160, 160), power),
        );
    }
    shininess.add_light(Light::new(Vec3::new(-15.0, 40.0, 45.0), rgb(235, 230, 220)));
    shininess.add_light(Light::new(Vec3::new(30.0, 10.0, 40.0), rgb(45, 50, 70)));

    let shots = [
        (
            "pics/output/1_lambert.png",
            lambert,
            front_eye,
            front_target,
        ),
        (
            "pics/output/2_blinn_phong.png",
            blinn_phong,
            front_eye,
            front_target,
        ),
        (
            "pics/output/3_dusk_mixed.png",
            dusk,
            Vec3::new(2.2, 2.3, 7.6),
            Vec3::new(0.2, 0.6, -0.2),
        ),
        (
            "pics/output/4_shininess.png",
            shininess,
            Vec3::new(0.0, 2.6, 8.4),
            Vec3::new(0.0, 0.7, 0.0),
        ),
    ];

    std::fs::create_dir_all("pics/output").unwrap();

    for (path, scene, eye, target) in shots {
        let mut film = Film::new(WIDTH, HEIGHT);
        let camera = Camera::new(eye, target, Vec3::Y, VFOV_DEG, film.aspect());

        render(&camera, &mut film, &scene);
        film.save(path);

        println!("wrote {path}");
    }
}

// OLD SCENE FOR LAST ASSIGNMENT, saving the code for later when i make proper examples
//
// const WIDTH: u32 = 1024;
// const HEIGHT: u32 = 768;
// const VFOV_DEG: f32 = 45.0;
//
// fn main() {
//     let sky = Color {
//         r: 150,
//         g: 200,
//         b: 255,
//     };
//     let ambient_light = 0.225;
//     let mut scene = Scene::new(sky, ambient_light);
//
//     let orange_light_color = Color {
//         r: 194,
//         g: 153,
//         b: 76,
//     };
//
//     let blue_light_color = Color {
//         r: 54,
//         g: 110,
//         b: 198,
//     };
//
//     let red = Color {
//         r: 220,
//         g: 50,
//         b: 50,
//     };
//     let green = Color {
//         r: 60,
//         g: 190,
//         b: 90,
//     };
//     let blue = Color {
//         r: 60,
//         g: 110,
//         b: 230,
//     };
//     let white = Color {
//         r: 255,
//         g: 255,
//         b: 255,
//     };
//     let gray = Color {
//         r: 123,
//         g: 123,
//         b: 123,
//     };
//     let black = Color { r: 0, g: 0, b: 0 };
//
//     // add the balls
//     // middle
//     scene.add_shape(Sphere::new(
//         Vec3::new(0.0, -0.5, 0.0),
//         0.8,
//         Material {
//             k_diffuse: green,
//             k_specular: gray,
//             phong_power: 100,
//         },
//     ));
//
//     // back (from the front view)
//     scene.add_shape(Sphere::new(
//         Vec3::new(1.5, -0.3, -1.5),
//         1.0,
//         Material {
//             k_diffuse: blue,
//             k_specular: gray,
//             phong_power: 70,
//         },
//     ));
//
//     // front (from the front view)
//     scene.add_shape(Sphere::new(
//         Vec3::new(-1.5, 0.0, 1.5),
//         1.3,
//         Material {
//             k_diffuse: red,
//             k_specular: gray,
//             phong_power: 70,
//         },
//     ));
//
//     // the ground
//     scene.add_shape(Plane::from_point_normal(
//         Vec3::new(0.0, -1.3, 0.0),
//         Vec3::Y,
//         Material {
//             k_diffuse: gray,
//             k_specular: gray,
//             phong_power: 70,
//         },
//     ));
//
//     // light
//     // scene.add_light(Light::new(Vec3::new(-3.0, 10.0, 10.0), white));
//     scene.add_light(Light::new(Vec3::new(-7.0, 7.0, 3.0), orange_light_color));
//     scene.add_light(Light::new(Vec3::new(4.0, 7.0, 0.0), blue_light_color));
//
//     let target = Vec3::ZERO; // every camera looks at the green sphere
//
//     let views = [
//         // from the front: red covers green, green covers blue
//         ("pics/output/render_front.png", Vec3::new(0.0, 1.0, 8.0)),
//         // from behind: the order flips, blue covers green, green covers red
//         ("pics/output/render_back.png", Vec3::new(0.0, 1.0, -8.0)),
//         // from above, straight down the line of spheres: they stack, red in front at the bottom
//         ("pics/output/render_above.png", Vec3::new(-5.0, 5.0, 5.0)),
//     ];
//
//     for (path, eye) in views {
//         let mut film = Film::new(WIDTH, HEIGHT);
//         let camera = Camera::new(eye, target, Vec3::Y, VFOV_DEG, film.aspect());
//
//         render(&camera, &mut film, &scene);
//         film.save(path);
//
//         println!("wrote {path}");
//     }
// }
