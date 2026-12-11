use crate::{camera::Camera, color::Color, film::Film, ray::Ray, scene::Scene, shapes::Hit};
use glam::Vec3;
#[cfg(feature = "multithreading")]
use rayon::prelude::*;

// rays leaving a surface start this far along so they don't hit that same surface at t = 0
const SURFACE_EPSILON: f32 = 0.005;

fn shade(scene: &Scene, hit: &Hit, view_vec: Vec3) -> Color {
    let material = scene.material(hit.materialid);
    let k_diff = material.diffuse.sample(hit.uv, hit.p);
    let k_spec = material.specular;
    let phong_power = material.phong_power;

    let mut res = k_diff * scene.ambient_light;

    for light in scene.lights() {
        let l_vec = (light.pos() - hit.p).normalize();
        let t_light = (light.pos() - hit.p).length();
        let shadow_ray = Ray::new(hit.p, l_vec);

        if scene.occluded(&shadow_ray, SURFACE_EPSILON, t_light) {
            continue;
        }
        let l_color = light.color();

        // diffuse
        res += k_diff * l_color * hit.n.dot(l_vec).max(0.0);

        // specular
        let half_vec = (l_vec + view_vec).normalize();
        res += k_spec * l_color * hit.n.dot(half_vec).max(0.0).powi(phong_power);
    }

    // left unclamped so later steps can add up raw light, render clamps before writing the pixel
    res
}

fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    (
        (x as f32 + 0.5) / width as f32,
        1.0 - (y as f32 + 0.5) / height as f32,
    )
}

// runs f on the camera ray of every pixel, row by row from the top left
fn trace_pixels<T: Send>(
    camera: &Camera,
    width: u32,
    height: u32,
    f: impl Fn(&Ray) -> T + Sync,
) -> Vec<T> {
    let pixels = 0..width * height;
    #[cfg(feature = "multithreading")]
    let pixels = pixels.into_par_iter();

    pixels
        .map(|i| {
            let (s, t) = pixel_to_uv(i % width, i / width, width, height);
            f(&camera.ray(s, t))
        })
        .collect()
}

fn fill_film(film: &mut Film, colors: impl Iterator<Item = Color>) {
    let width = film.width();
    for (i, color) in (0..).zip(colors) {
        film.set_pixel(i % width, i / width, color);
    }
}

pub fn render(camera: &Camera, film: &mut Film, scene: &Scene) {
    if cfg!(feature = "heatmap") {
        let max = render_heatmap(camera, film, scene);
        println!("hottest pixel: {max} bvh nodes");
        return;
    }

    // for y in 0..film.height() {
    //     for x in 0..film.width() {
    //         let (s, t) = pixel_to_uv(x, y, film.width(), film.height());
    //         let ray = camera.ray(s, t);

    //         let color = match scene.nearest_hit(&ray, 0.0, f32::INFINITY) {
    //             Some(hit) => shade(scene, &hit, -ray.direction().normalize()),
    //             None => scene.bg_color,
    //         };

    //         // shading can go above 1 with several bright lights
    //         film.set_pixel(x, y, color.clamped());
    //     }
    // }
    let colors = trace_pixels(camera, film.width(), film.height(), |ray| {
        let color = match scene.nearest_hit(ray, 0.0, f32::INFINITY) {
            Some(hit) => shade(scene, &hit, -ray.direction().normalize()),
            None => scene.bg_color,
        };

        // shading can go above 1 with several bright lights
        color.clamped()
    });

    fill_film(film, colors.into_iter());
}

// cheap to expensive
const HEAT_RAMP: [Color; 5] = [
    Color::hex(0x00004c),
    Color::hex(0x0080ff),
    Color::hex(0x00d060),
    Color::hex(0xffe000),
    Color::hex(0xe00000),
];

// heat from 0 to 1
fn heat_color(heat: f32) -> Color {
    let x = heat.clamp(0.0, 1.0) * (HEAT_RAMP.len() - 1) as f32;
    let i = (x as usize).min(HEAT_RAMP.len() - 2);
    let f = x - i as f32;
    HEAT_RAMP[i] * (1.0 - f) + HEAT_RAMP[i + 1] * f
}

// colors each pixel by how many bvh nodes its camera ray visits, shadow rays aren't counted
//
// the hottest color is the highest count in the image, which is returned
fn render_heatmap(camera: &Camera, film: &mut Film, scene: &Scene) -> u32 {
    let visits = trace_pixels(camera, film.width(), film.height(), |ray| {
        scene.bvh_visits(ray, 0.0, f32::INFINITY)
    });
    let max = visits.iter().copied().max().unwrap_or(0);

    let scale = max.max(1) as f32;
    fill_film(film, visits.iter().map(|&n| heat_color(n as f32 / scale)));
    max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heat_color_runs_from_first_to_last() {
        assert_eq!(heat_color(0.0), HEAT_RAMP[0]);
        assert_eq!(heat_color(0.5), HEAT_RAMP[2]);
        assert_eq!(heat_color(1.0), HEAT_RAMP[4]);
    }
}
