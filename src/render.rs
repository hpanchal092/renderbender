use crate::{camera::Camera, color::Color, film::Film, ray::Ray, scene::Scene, shapes::Hit};
use glam::Vec3;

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

pub fn render(camera: &Camera, film: &mut Film, scene: &Scene) {
    let width = film.width();
    let height = film.height();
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
    let render_pixel = |x,y| {
        let (s, t) = pixel_to_uv(x, y, width, height);
        let ray = camera.ray(s, t);

        let color = match scene.nearest_hit(&ray, 0.0, f32::INFINITY) {
            Some(hit) => shade(scene, &hit, -ray.direction().normalize()),
            None => scene.bg_color,
        };

        // shading can go above 1 with several bright lights
        color.clamped()
    };

    #[cfg(not(feature = "multithreading"))]
    {
        for y in 0..height {
            for x in 0..width {
                film.set_pixel(x, y, render_pixel(x, y));
            }
        }
    }

    #[cfg(feature = "multithreading")]{
        use rayon::prelude::*;
        let rows: Vec<Vec<_>> = (0..height).into_par_iter().map(
            |y| {
                let mut row = Vec::with_capacity(width as usize);

                for x in 0..width {
                    let (s, t) = pixel_to_uv(x, y, film.width(), film.height());
                    let ray = camera.ray(s, t);

                    let color = match scene.nearest_hit(&ray, 0.0, f32::INFINITY) {
                        Some(hit) => shade(scene, &hit, -ray.direction().normalize()),
                        None => scene.bg_color,
                    };

                    row.push(color.clamped());
                }
                row
            }
        ).collect();
    
        for (y, row) in (0..height).zip(rows) {
            for (x, color) in (0..width).zip(row) {
                film.set_pixel(x, y, color);
            }
        }
    }
}
