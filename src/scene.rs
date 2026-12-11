use crate::{
    color::Color,
    light::Light,
    material::{Material, MaterialId},
    ray::Ray,
    shapes::{Hit, Shape},
};

pub struct Scene {
    shapes: Vec<Box<dyn Shape>>,
    lights: Vec<Light>,
    materials: Vec<Material>, // indexed by MaterialId
    pub ambient_light: f32,
    pub bg_color: Color,
}

impl Scene {
    pub fn new(bg_color: Color, ambient_light: f32) -> Scene {
        Scene {
            shapes: vec![],
            lights: vec![],
            materials: vec![],
            ambient_light,
            bg_color,
        }
    }

    pub fn add_shape(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    // stores the material and returns the id shapes use to refer to it
    pub fn add_material(&mut self, material: Material) -> MaterialId {
        self.materials.push(material);
        MaterialId(self.materials.len() - 1)
    }

    // panics if the id came from a different scene and is out of range
    pub fn material(&self, id: MaterialId) -> &Material {
        &self.materials[id.0]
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

    // how many bvh nodes nearest_hit visits, over all the shapes
    pub fn bvh_visits(&self, ray: &Ray, t_min: f32, t_max: f32) -> u32 {
        self.shapes
            .iter()
            .map(|obj| obj.bvh_visits(ray, t_min, t_max))
            .sum()
    }

    // true if anything blocks the ray with t in [t_min, t_max)
    pub fn occluded(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        self.shapes
            .iter()
            .any(|obj| obj.occluded(ray, t_min, t_max))
    }
}
