use glam::{Mat4, Vec3};
use std::fmt;

/// A ray `origin + t * direction`.
///
/// The direction is stored exactly as given and is NOT normalized. If the caller passes a unit
/// direction, `t` is a distance; otherwise `t` is measured in multiples of the direction's length.
#[derive(Debug)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
    inv_direction: Vec3, // 1 / direction, infinite on axes the ray doesn't move along
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray {
            origin,
            direction,
            inv_direction: direction.recip(),
        }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn inv_direction(&self) -> Vec3 {
        self.inv_direction
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + (self.direction * t)
    }

    // the direction is transformed as-is, so a hit at t on the transformed ray is the transform
    // of the point at the same t on the original ray
    pub fn transform(&self, m: Mat4) -> Ray {
        Ray::new(
            m.transform_point3(self.origin),
            m.transform_vector3(self.direction),
        )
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
    fn ray_keeps_direction_as_given() {
        let direction = Vec3::new(5.0, 10.0, 10.0);
        let ray = Ray::new(Vec3::ONE, direction);

        assert_eq!(ray.origin(), Vec3::ONE);
        assert_eq!(ray.direction(), direction); // not normalized
    }

    #[test]
    fn ray_at() {
        // t is in multiples of the direction: (1, 1, 1) + 3 * (1, 2, 2)
        let ray1 = Ray::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 2.0, 2.0));

        assert!(ray1.at(3.0).abs_diff_eq(Vec3::new(4.0, 7.0, 7.0), EPSILON));
        assert!(
            ray1.at(1.0)
                .abs_diff_eq(ray1.origin() + ray1.direction(), EPSILON)
        );
    }

    #[test]
    fn ray_at_t_zero() {
        let ray1 = Ray::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 1.0, 1.0));

        assert!(ray1.at(0.0).abs_diff_eq(ray1.origin(), EPSILON));
    }

    #[test]
    fn unit_direction_makes_t_a_distance() {
        // normalizing is the caller's choice, and when they make it t is a distance
        let ray1 = Ray::new(
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(1.0, 2.0, 2.0).normalize(),
        );

        assert!((ray1.at(3.0).distance(ray1.origin()) - 3.0).abs() < EPSILON);
        assert!(ray1.at(3.0).abs_diff_eq(Vec3::new(2.0, 3.0, 3.0), EPSILON));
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
        // scaling stretches the direction too, it is not renormalized
        let transformation_matrix = Mat4::from_scale(Vec3::new(2.0, 3.0, 1.5));

        let ray1 = Ray::new(Vec3::ZERO, Vec3::X).transform(transformation_matrix);

        assert!(ray1.origin().abs_diff_eq(Vec3::ZERO, EPSILON));
        assert!(
            ray1.direction()
                .abs_diff_eq(Vec3::new(2.0, 0.0, 0.0), EPSILON)
        );
    }

    #[test]
    fn ray_transform_preserves_t() {
        // transforming the ray then stepping t is the same as stepping t then transforming the point
        let m = Mat4::from_translation(Vec3::new(1.0, -2.0, 3.0))
            * Mat4::from_rotation_y(0.7)
            * Mat4::from_scale(Vec3::new(2.0, 3.0, 1.5));
        let ray = Ray::new(Vec3::new(0.5, 1.0, -1.0), Vec3::new(1.0, 2.0, -0.5));
        let transformed = ray.transform(m);

        for t in [0.0, 0.5, 1.0, 4.0] {
            let expected = m.transform_point3(ray.at(t));
            assert!(
                transformed.at(t).abs_diff_eq(expected, 1e-4),
                "t = {t}: expected {expected}, got {}",
                transformed.at(t)
            );
        }
    }
}
