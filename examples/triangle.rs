use glam::Vec3;
use renderbender::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::render,
    scene::Scene,
    shapes::{Plane, StandaloneTriangle},
};

// the raytraced hello world triangle, standing on the ground
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const VFOV_DEG: f32 = 45.0;

const RED: Color = Color::rgb(255, 0, 0);
const BLUE: Color = Color::rgb(0, 0, 255);
const GREEN: Color = Color::rgb(0, 255, 0);
const GROUND: Color = Color::rgb(175, 175, 170);
const SKY: Color = Color::rgb(150, 190, 235);

fn main() {
    let mut scene = Scene::new(SKY, 0.2);

    scene.add_shape(Plane::from_point_normal(
        Vec3::ZERO,
        Vec3::Y,
        Material::matte(GROUND),
    ));

    scene.add_shape(StandaloneTriangle::matte(
        [
            Vec3::new(-1.5, 0.3, 0.0), // red, bottom left
            Vec3::new(1.5, 0.3, 0.0),  // blue, bottom right
            Vec3::new(0.0, 2.9, 0.0),  // green, top
        ],
        [RED, BLUE, GREEN],
    ));

    // in front and off to the side so the shadow falls on the ground behind it
    scene.add_light(Light::new(
        Vec3::new(-20.0, 30.0, 40.0),
        Color::rgb(235, 230, 220),
    ));

    let mut film = Film::new(WIDTH, HEIGHT);
    let camera = Camera::new(
        Vec3::new(0.0, 2.0, 7.0),
        Vec3::new(0.0, 1.3, 0.0),
        Vec3::Y,
        VFOV_DEG,
        film.aspect(),
    );

    let path = "pics/examples/triangle/triangle.png";
    std::fs::create_dir_all("pics/examples/triangle").unwrap();
    render(&camera, &mut film, &scene);
    film.save(path);

    println!("wrote {path}");
}
