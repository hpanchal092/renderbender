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

// had claude write all of the scene code for stage 1
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const VFOV_DEG: f32 = 45.0;

fn main() {
    let sky = Color::rgb(150, 200, 255);
    let ambient_light = 0.225;
    let mut scene = Scene::new(sky, ambient_light);

    let orange_light_color = Color::rgb(194, 153, 76);
    let blue_light_color = Color::rgb(54, 110, 198);

    let red = Color::rgb(220, 50, 50);
    let green = Color::rgb(60, 190, 90);
    let blue = Color::rgb(60, 110, 230);
    let gray = Color::rgb(123, 123, 123);

    let green_mat = scene.add_material(Material::glossy(green, gray, 100));
    let blue_mat = scene.add_material(Material::glossy(blue, gray, 70));
    let red_mat = scene.add_material(Material::glossy(red, gray, 70));
    let ground_mat = scene.add_material(Material::glossy(gray, gray, 70));

    // add the balls
    // middle
    scene.add_shape(Sphere::new(Vec3::new(0.0, -0.5, 0.0), 0.8, green_mat));

    // back (from the front view)
    scene.add_shape(Sphere::new(Vec3::new(1.5, -0.3, -1.5), 1.0, blue_mat));

    // front (from the front view)
    scene.add_shape(Sphere::new(Vec3::new(-1.5, 0.0, 1.5), 1.3, red_mat));

    // the ground
    scene.add_shape(Plane::from_point_normal(
        Vec3::new(0.0, -1.3, 0.0),
        Vec3::Y,
        ground_mat,
    ));

    // light
    // scene.add_light(Light::new(Vec3::new(-3.0, 10.0, 10.0), Color::WHITE));
    scene.add_light(Light::new(Vec3::new(-7.0, 7.0, 3.0), orange_light_color));
    scene.add_light(Light::new(Vec3::new(4.0, 7.0, 0.0), blue_light_color));

    let target = Vec3::ZERO; // every camera looks at the green sphere

    let views = [
        // from the front: red covers green, green covers blue
        (
            "pics/examples/stage1/render_front.png",
            Vec3::new(0.0, 1.0, 8.0),
        ),
        // from behind: the order flips, blue covers green, green covers red
        (
            "pics/examples/stage1/render_back.png",
            Vec3::new(0.0, 1.0, -8.0),
        ),
        // from above, straight down the line of spheres: they stack, red in front at the bottom
        (
            "pics/examples/stage1/render_above.png",
            Vec3::new(-5.0, 5.0, 5.0),
        ),
    ];

    std::fs::create_dir_all("pics/examples/stage1").unwrap();

    for (path, eye) in views {
        let mut film = Film::new(WIDTH, HEIGHT);
        let camera = Camera::new(eye, target, Vec3::Y, VFOV_DEG, film.aspect());

        render(&camera, &mut film, &scene);
        film.save(path);

        println!("wrote {path}");
    }
}
