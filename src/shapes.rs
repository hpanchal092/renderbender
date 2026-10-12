use glam::Vec3;

use crate::{material::Material, ray::Ray};

mod plane;
mod sphere;

#[cfg(test)]
mod test_util;

pub use plane::Plane;
pub use sphere::Sphere;

pub struct Hit {
    pub t: f32,             // ray parameter at the hit, in multiples of the ray's direction
    pub p: Vec3,            // hit point = ray.at(t)
    pub n: Vec3,            // unit surface normal at p
    pub material: Material, // the material
}

pub trait Shape {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit>;
}
