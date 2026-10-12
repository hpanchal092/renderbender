use crate::{camera::Camera, film::Film, material::Color, ray::Ray, scene::Scene, shapes::Hit};
use glam::Vec3;
 
fn shade(scene: &Scene, hit: &Hit, view_vec: Vec3) -> Color {
    let k_diff = hit.material.k_diffuse.to_vec3();
    let k_spec = hit.material.k_specular.to_vec3();
    let p = hit.material.phong_power;
 
    let mut res = k_diff * scene.ambient_light;
 
    for light in scene.lights() {
        let l_vec = (light.pos() - hit.p).normalize();
        let t_light = (light.pos() - hit.p).length();
        let shadow_ray = Ray::new(hit.p, l_vec);
 
        if scene.shadow_test(&shadow_ray, t_light) {
            continue;
        }
        let l_color = light.color().to_vec3();
 
        // diffuse
        res += k_diff * l_color * hit.n.dot(l_vec).max(0.0);
 
        // specular
        let half_vec = (l_vec + view_vec).normalize();
        res += k_spec * l_color * hit.n.dot(half_vec).max(0.0).powi(p);
    }
 
    res = res.clamp(Vec3::ZERO, Vec3::ONE);
 
    Color::from_vec3(res)
}
 
fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    (
        (x as f32 + 0.5) / width as f32,
        1.0 - (y as f32 + 0.5) / height as f32,
    )
}
 
pub fn render(camera: &Camera, film: &mut Film, scene: &Scene) {
    for y in 0..film.height() {
        for x in 0..film.width() {
            let (s, t) = pixel_to_uv(x, y, film.width(), film.height());
            let ray = camera.ray(s, t);
 
            let color = match scene.nearest_hit(&ray) {
                // shade needs a unit view vector, rays no longer guarantee one
                Some(hit) => shade(scene, &hit, -ray.direction().normalize()),
                None => scene.bg_color,
            };
 
            film.set_pixel(x, y, color);
        }
    }
}
