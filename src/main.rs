mod camera;
mod film;
mod ray;
mod render;
mod sphere;
 
use camera::Camera;
use film::Film;
use glam::Vec3;
use render::{render, Scene};
use sphere::{Color, Sphere};
 
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const VFOV_DEG: f32 = 45.0;
 
// i had claude write the code to make the scene
fn main() {
    let mut scene = Scene::new(Color { r: 25, g: 25, b: 35 });
 
    /*
     * three spheres in a diagonal line from (-1.5, 0, 1.5) to (1.5, 0, -1.5), so from most
     * angles they partially cover each other
     *
     * they're added deliberately out of depth order (middle, back, front), so the image is
     * only correct if the render loop picks the nearest hit, not the first or last one in the list
     */
    let red = Color { r: 220, g: 50, b: 50 };
    let green = Color { r: 60, g: 190, b: 90 };
    let blue = Color { r: 60, g: 110, b: 230 };
 
    scene.add_sphere(Sphere::new(Vec3::new(0.0, 0.0, 0.0), 0.8, green)); // middle
    scene.add_sphere(Sphere::new(Vec3::new(1.5, 0.0, -1.5), 1.0, blue)); // back (from the front view)
    scene.add_sphere(Sphere::new(Vec3::new(-1.5, 0.0, 1.5), 1.3, red)); // front (from the front view)
 
    let target = Vec3::ZERO; // every camera looks at the green sphere
 
    let views = [
        // from the front: red covers green, green covers blue
        ("pics/output/render_front.png", Vec3::new(0.0, 1.0, 8.0)),
        // from behind: the order flips, blue covers green, green covers red
        ("pics/output/render_back.png", Vec3::new(0.0, 1.0, -8.0)),
        // from above, straight down the line of spheres: they stack, red in front at the bottom
        ("pics/output/render_above.png", Vec3::new(-5.0, 5.0, 5.0)),
    ];
 
    for (path, eye) in views {
        let mut film = Film::new(WIDTH, HEIGHT);
        let camera = Camera::new(eye, target, Vec3::Y, VFOV_DEG, film.aspect());
 
        render(&camera, &mut film, &scene);
        film.save(path);
 
        println!("wrote {path}");
    }
}
 
