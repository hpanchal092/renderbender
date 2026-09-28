use core::fmt;
use glam::{Mat4, Vec3};

#[derive(Debug)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray {
            origin: origin,
            direction: direction.normalize(),
        }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + (self.direction * t)
    }

    pub fn transform(&self, m: Mat4) -> Ray {
        Ray {
            origin: m.transform_point3(self.origin),
            direction: m.transform_vector3(self.direction).normalize(),
        }
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "(origin: {}, direction: {})",
            self.origin, self.direction
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;
    const EPSILON: f32 = 1e-6;

    #[test]
    fn ray_creation() {
        let ray1 = Ray::new(Vec3::ZERO, Vec3::new(1.0, 2.0, 2.0));
        let ray2 = Ray::new(Vec3::ZERO, Vec3::new(5.0, 10.0, 10.0));
        let ray3 = Ray::new(Vec3::ZERO, Vec3::new(-1.0, -2.0, -2.0));

        assert!(ray1.origin().abs_diff_eq(ray2.origin(), EPSILON));
        assert!(ray1.direction().abs_diff_eq(ray2.direction(), EPSILON));

        assert!(ray1.origin().abs_diff_eq(ray3.origin(), EPSILON));
        assert!(!ray1.direction().abs_diff_eq(ray3.direction(), EPSILON));
    }

    #[test]
    fn ray_at() {
        let ray1 = Ray::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 2.0, 2.0));

        assert!(ray1.at(3.0).abs_diff_eq(Vec3::new(2.0, 3.0, 3.0), EPSILON))
    }

    #[test]
    fn ray_at_t_zero() {
        let ray1 = Ray::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 1.0, 1.0));

        assert!(ray1.at(0.0).abs_diff_eq(ray1.origin(), EPSILON));
    }

    #[test]
    fn ray_transform_rotate() {
        let transformation_matrix = Mat4::from_rotation_y(PI);
        let ray1 = Ray::new(Vec3::ZERO, Vec3::X).transform(transformation_matrix);

        assert!(ray1.origin().abs_diff_eq(Vec3::ZERO, EPSILON));
        assert!(ray1.direction().abs_diff_eq(Vec3::NEG_X, EPSILON));
    }

    #[test]
    fn ray_transform_translate() {
        let transformation_matrix = Mat4::from_translation(Vec3::ONE);
        let ray1 = Ray::new(Vec3::ZERO, Vec3::X).transform(transformation_matrix);

        assert!(ray1.origin().abs_diff_eq(Vec3::ONE, EPSILON));
        assert!(ray1.direction().abs_diff_eq(Vec3::X, EPSILON));
    }

    #[test]
    fn ray_transform_rotation_and_translation() {
        let rotation_matrix = Mat4::from_rotation_y(PI);
        let translation_matrix = Mat4::from_translation(Vec3::ONE);
        let transformation_matrix = translation_matrix * rotation_matrix;

        let ray1 = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::X).transform(transformation_matrix);

        assert!(ray1.origin().abs_diff_eq(Vec3::new(0.0, 1.0, 1.0), EPSILON));
        assert!(ray1.direction().abs_diff_eq(Vec3::NEG_X, EPSILON));
    }

    #[test]
    fn ray_transform_scale() {
        let transformation_matrix = Mat4::from_scale(Vec3::new(2.0, 3.0, 1.5));

        let ray1 = Ray::new(Vec3::ZERO, Vec3::X).transform(transformation_matrix);

        assert!(ray1.origin().abs_diff_eq(Vec3::ZERO, EPSILON));
        assert!(ray1.direction().abs_diff_eq(Vec3::X, EPSILON));
    }
}
