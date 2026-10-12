use crate::{
    light::Light,
    material::Color,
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

    pub fn nearest_hit(&self, ray: &Ray) -> Option<Hit> {
        // loop through every object in the scene and and calculate the hits, take the minimum
        // lets go claudeee
        self.shapes
            .iter()
            .filter_map(|obj| obj.hit(ray, 0.005, 100.0))
            .min_by(|a, b| a.t.total_cmp(&b.t))
    }

    pub fn shadow_test(&self, ray: &Ray, t_light: f32) -> bool {
        self.shapes
            .iter()
            .any(|obj| obj.hit(ray, 0.005, t_light).is_some())
    }
}
