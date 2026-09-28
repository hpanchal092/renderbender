use crate::{camera::Camera, film::Film, ray::Ray, sphere::*};

pub struct Scene {
    objects: Vec<Sphere>, // change this to a generic later
    bg_color: Color,
}

impl Scene {
    pub fn new(bg_color: Color) -> Scene {
        Scene {
            objects: vec![],
            bg_color,
        }
    }

    pub fn add_sphere(&mut self, sphere: Sphere) {
        self.objects.push(sphere);
    }

    pub fn nearest_hit(&self, ray: &Ray) -> Option<Hit> {
        // loop through every object in the scene and and calculate the hits, take the minimum
        // lets go claudeee
        self.objects
            .iter()
            .filter_map(|obj| obj.hit(ray.origin(), ray.direction(), 0.5, 50.0))
            .min_by(|a, b| a.t.total_cmp(&b.t))
    }
}

pub fn render(camera: &Camera, film: &mut Film, scene: &Scene) {
    fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
        (
            (x as f32 + 0.5) / width as f32,
            1.0 - (y as f32 + 0.5) / height as f32,
        )
    }

    for y in 0..film.height() {
        for x in 0..film.width() {
            let (s, t) = pixel_to_uv(x, y, film.width(), film.height());
            let ray = camera.ray(s, t);

            let color = match scene.nearest_hit(&ray) {
                Some(hit) => hit.color,
                None => scene.bg_color,
            };

            film.set_pixel(x, y, color);
        }
    }
}
