use glam::{Vec2, Vec3};

use crate::{material::MaterialId, ray::Ray};

mod bvh;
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

    // true if the ray hits anywhere in the range, for when the closest hit doesn't matter
    fn occluded(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        self.hit(ray, t_min, t_max).is_some()
    }

    // how many bvh nodes a call to hit would visit, 0 for shapes without a bvh
    fn bvh_visits(&self, _ray: &Ray, _t_min: f32, _t_max: f32) -> u32 {
        0
    }
}
