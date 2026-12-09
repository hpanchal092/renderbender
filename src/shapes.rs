use glam::{Vec2, Vec3};

use crate::{material::MaterialId, ray::Ray};

mod mesh;
mod plane;
mod sphere;
mod standalone_triangle;
mod triangle;

#[cfg(test)]
mod test_util;

pub use mesh::Mesh;
pub use plane::Plane;
pub use sphere::Sphere;
pub use standalone_triangle::StandaloneTriangle;

pub struct Hit {
    pub t: f32,   // ray parameter at the hit, in multiples of the ray's direction
    pub p: Vec3,  // hit point = ray.at(t)
    pub n: Vec3,  // unit surface normal at p
    pub uv: Vec2, // uv coords used for texturing in the material
    pub materialid: MaterialId, // the material
}

pub trait Shape: Send + Sync {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit>;
}
