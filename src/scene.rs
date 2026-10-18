use crate::{
    color::Color,
    light::Light,
    ray::Ray,
    shapes::{Hit, Shape},
};

pub struct Scene {
    shapes: Vec<Box<dyn Shape>>,
    lights: Vec<Light>,
    pub ambient_light: f32, // how much should light bounce around from 0 to 1, keep it small
    pub bg_color: Color,
}

impl Scene {
    pub fn new(bg_color: Color, ambient_light: f32) -> Scene {
        Scene {
            shapes: vec![],
            lights: vec![],
            ambient_light,
            bg_color,
        }
    }

    pub fn add_shape(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light)
    }

    pub fn lights(&self) -> &[Light] {
        &self.lights
    }

    // the closest hit along the ray with t in [t_min, t_max)
    pub fn nearest_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        self.shapes
            .iter()
            .filter_map(|obj| obj.hit(ray, t_min, t_max))
            .min_by(|a, b| a.t.total_cmp(&b.t))
    }

    // true if anything blocks the ray with t in [t_min, t_max)
    pub fn occluded(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        self.shapes
            .iter()
            .any(|obj| obj.hit(ray, t_min, t_max).is_some())
    }
}
