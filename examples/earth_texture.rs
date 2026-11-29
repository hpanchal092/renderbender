use std::f32::consts::TAU;
use std::sync::Arc;

use glam::Vec3;
use renderbender::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::render,
    scene::Scene,
    shapes::Sphere,
    texture::{Image, Texture},
};

// renders pics/examples/earth_texture/earth.png: a textured earth in space against a field of stars.
//
// the earth sits at the origin and never rotates, so which side we see is chosen by
// where the camera goes. the stars are tiny white spheres scattered far behind the
// earth, only inside the camera's view so the scene doesn't fill up with spheres
// that can never be seen (every ray tests every shape, there's no bvh yet)
const SIZE: (u32, u32) = (1280, 720);
const VFOV_DEG: f32 = 35.0;
const OUTPUT_DIR: &str = "pics/examples/earth_texture";

const EARTH_MAP_PATH: &str = "assets/earth-map.jpg";
const EARTH_RADIUS: f32 = 1.0;

// the point on the earth facing the camera, in the texture's uv: north america
const VIEW_U: f32 = 0.24; // longitude, 0 is the left edge of the map (180 degrees west)
const VIEW_LATITUDE_DEG: f32 = 25.0; // above the equator so the north pole tips towards us
const CAMERA_DISTANCE: f32 = 4.2;

const STAR_COUNT: usize = 260;
const STAR_DISTANCE: (f32, f32) = (60.0, 90.0); // from the camera, all well behind the earth
const STAR_SIZE_PX: (f32, f32) = (1.2, 2.6); // diameter on screen, in pixels

const SPACE: Color = Color::BLACK;

// a tiny xorshift rng so the star field is random looking but the same every run,
// without pulling in the rand crate
struct Rng(u64);

impl Rng {
    fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32 // top 24 bits -> [0, 1)
    }

    fn range(&mut self, (lo, hi): (f32, f32)) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }
}

/// The unit direction from the earth's center through the point on its surface
/// with texture coordinate u and the given latitude.
///
/// This inverts the sphere's uv mapping: u = atan2(-z, x) / TAU around the
/// equator, so u maps back to (cos, -sin) of u * TAU in the xz plane.
fn surface_direction(u: f32, latitude_deg: f32) -> Vec3 {
    let phi = u * TAU;
    let lat = latitude_deg.to_radians();
    Vec3::new(lat.cos() * phi.cos(), lat.sin(), -lat.cos() * phi.sin())
}

/// Scatters stars across the camera's view, far behind the earth.
///
/// Each star is placed by picking a random spot on the screen and pushing it
/// out along the camera's view to a random distance, then sized so it covers
/// a pixel or so at that distance. Anything much under a pixel would be
/// missed by most rays, since there's one ray per pixel and no antialiasing.
fn add_stars(scene: &mut Scene, eye: Vec3, target: Vec3, aspect: f32, rng: &mut Rng) {
    let forward = (target - eye).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    let up = right.cross(forward);

    let half_height = (VFOV_DEG.to_radians() / 2.0).tan(); // at distance 1
    let half_width = half_height * aspect;
    let pixel_size = 2.0 * half_height / SIZE.1 as f32; // at distance 1

    for _ in 0..STAR_COUNT {
        // a random spot on the screen, -1 to 1 on both axes
        let sx = rng.range((-1.0, 1.0));
        let sy = rng.range((-1.0, 1.0));
        let dir = (forward + right * sx * half_width + up * sy * half_height).normalize();

        let distance = rng.range(STAR_DISTANCE);
        let radius = 0.5 * rng.range(STAR_SIZE_PX) * pixel_size * distance;

        // over 1 on purpose: a star is a matte sphere, so most of its few pixels see the
        // sun at a grazing angle and would come out grey. the film clamps on save, so
        // this makes most of each star solid white, with the dimmer ones a bit greyer
        let brightness = 1.0 + 2.0 * rng.next_f32();
        let material = scene.add_material(Material::matte(Color::new(
            brightness, brightness, brightness,
        )));

        scene.add_shape(Sphere::new(eye + dir * distance, radius, material));
    }
}

fn main() {
    std::fs::create_dir_all(OUTPUT_DIR).unwrap();

    // a little ambient so the night side is very dark blue instead of pure black
    let mut scene = Scene::new(SPACE, 0.04);

    let earth_map = Arc::new(Image::load(EARTH_MAP_PATH));
    let earth = scene.add_material(Material::glossy(
        Texture::Image(earth_map),
        Color::rgb(40, 45, 55), // faint sheen off the oceans
        20,
    ));
    scene.add_shape(Sphere::new(Vec3::ZERO, EARTH_RADIUS, earth));

    let eye = surface_direction(VIEW_U, VIEW_LATITUDE_DEG) * CAMERA_DISTANCE;

    // look a bit right of the earth so it sits left of center, like the reference
    let forward = (-eye).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    let target = right * 0.35;

    // the sun is off to the upper left and slightly in front, so the upper left of
    // the earth is lit and the terminator runs down its right side
    let up = right.cross(forward);
    let sun = eye + (-right * 0.9 + up * 0.6 - forward * 0.5) * 40.0;
    scene.add_light(Light::new(sun, Color::new(1.0, 0.98, 0.94)));

    let mut film = Film::new(SIZE.0, SIZE.1);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    add_stars(&mut scene, eye, target, film.aspect(), &mut rng);

    let camera = Camera::new(eye, target, Vec3::Y, VFOV_DEG, film.aspect());
    let path = format!("{OUTPUT_DIR}/earth.png");
    render(&camera, &mut film, &scene);
    film.save(&path);

    println!("wrote {path}");
}
