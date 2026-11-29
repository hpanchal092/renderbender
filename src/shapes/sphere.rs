use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use crate::{
    material::MaterialId,
    ray::Ray,
    shapes::{Hit, Shape},
};

pub struct Sphere {
    center: Vec3,
    radius: f32,
    material: MaterialId,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32, material: MaterialId) -> Self {
        assert!(
            center.is_finite(),
            "sphere center must be finite, got {center}"
        );
        // written as > so a NaN radius fails too
        assert!(
            radius > 0.0 && radius.is_finite(),
            "sphere radius must be positive and finite, got {radius}"
        );
        Sphere {
            center,
            radius,
            material,
        }
    }
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let ray_dir = ray.direction();
        let ray_origin = ray.origin();

        let center_to_origin = ray_origin - self.center;

        let a = ray_dir.dot(ray_dir); // 1 only when the caller passed a unit direction
        let b = 2.0 * ray_dir.dot(center_to_origin);
        let c = center_to_origin.dot(center_to_origin) - self.radius * self.radius;

        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }

        let sq = disc.sqrt();
        // t must be in [t_min, t_max), contains is false for NaN
        let range = t_min..t_max;
        let mut t = (-b - sq) / (2.0 * a); // near root first
        if !range.contains(&t) {
            t = (-b + sq) / (2.0 * a); // ...else the far root
            if !range.contains(&t) {
                return None;
            }
        }

        let p = ray_origin + t * ray_dir;

        // make normal face the ray, flipping it when the hit is on the inside of the sphere
        let outward = (p - self.center) / self.radius;
        let n = if outward.dot(ray_dir) > 0.0 {
            -outward
        } else {
            outward
        };

        let phi = (-outward.z).atan2(outward.x).rem_euclid(TAU);
        let theta = outward.y.clamp(-1.0, 1.0).acos(); // 0 at the north pole
        let uv = Vec2::new(phi / TAU, theta / PI);

        Some(Hit {
            t,
            p,
            n,
            uv,
            materialid: self.material,
        })
    }
}

// claude generated all of these
#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::test_util::*;

    fn unit_sphere() -> Sphere {
        Sphere::new(Vec3::ZERO, 1.0, TEST_MAT)
    }

    // --- constructor ---

    #[test]
    #[should_panic(expected = "radius must be positive")]
    fn rejects_zero_radius() {
        Sphere::new(Vec3::ZERO, 0.0, TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "radius must be positive")]
    fn rejects_negative_radius() {
        Sphere::new(Vec3::ZERO, -1.0, TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "radius must be positive")]
    fn rejects_nan_radius() {
        Sphere::new(Vec3::ZERO, f32::NAN, TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "center must be finite")]
    fn rejects_nan_center() {
        Sphere::new(Vec3::NAN, 1.0, TEST_MAT);
    }

    // --- hits ---

    #[test]
    fn head_on_hit_returns_near_surface() {
        // ray from z = -5 towards the origin enters the sphere at z = -1 (t = 4) and exits at z = 1 (t = 6)
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        let hit = unit_sphere().hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 4.0, Vec3::new(0.0, 0.0, -1.0), Vec3::NEG_Z);
    }

    #[test]
    fn hit_carries_sphere_material() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        let hit = unit_sphere().hit(&ray, 0.0, 100.0).unwrap();
        assert_eq!(hit.materialid, TEST_MAT);
    }

    #[test]
    fn tangent_ray_grazes_top() {
        // discriminant is exactly 0, one hit at the very top of the sphere
        let ray = Ray::new(Vec3::new(0.0, 1.0, -5.0), Vec3::Z);
        let hit = unit_sphere()
            .hit(&ray, 0.0, 100.0)
            .expect("tangent ray should hit");
        assert_hit(&hit, 5.0, Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    }

    #[test]
    fn ray_from_inside_hits_far_side() {
        // near root is t = -1 (behind the ray), so the far root t = 1 should be returned
        // the hit is on the inside, so the normal is flipped to point inward, back at the ray
        let ray = Ray::new(Vec3::ZERO, Vec3::Z);
        let hit = unit_sphere()
            .hit(&ray, 0.001, 100.0)
            .expect("ray from inside should hit");
        assert_hit(&hit, 1.0, Vec3::new(0.0, 0.0, 1.0), Vec3::NEG_Z);
    }

    #[test]
    fn normal_faces_ray_from_inside_off_centre() {
        // from inside an offset sphere, the normal at the exit point points back towards the centre
        let sphere = Sphere::new(Vec3::new(1.0, 2.0, 3.0), 2.0, TEST_MAT);
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::X);
        let hit = sphere
            .hit(&ray, 0.001, 100.0)
            .expect("ray from inside should hit");
        assert_hit(&hit, 2.0, Vec3::new(3.0, 2.0, 3.0), Vec3::NEG_X);
        assert!(hit.n.dot(ray.direction()) < 0.0);
    }

    #[test]
    fn offset_sphere_diagonal_ray() {
        // sphere 5 units away along (0.6, 0.8, 0), radius 1 -> hit at distance 4
        let sphere = Sphere::new(Vec3::new(3.0, 4.0, 0.0), 1.0, TEST_MAT);
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.6, 0.8, 0.0));
        let hit = sphere.hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(
            &hit,
            4.0,
            Vec3::new(2.4, 3.2, 0.0),
            Vec3::new(-0.6, -0.8, 0.0),
        );
    }

    #[test]
    fn t_scales_with_direction_length() {
        // direction of length 2 means t is measured in units of 2, so the hit at z = -1 is t = 2
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 2.0));
        let hit = unit_sphere().hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 2.0, Vec3::new(0.0, 0.0, -1.0), Vec3::NEG_Z);
    }

    #[test]
    fn t_range_is_in_units_of_direction_length() {
        // with a length 2 direction the roots are t = 2 and t = 3
        // t_max = 2.5 keeps the entry point; the same limit on a unit ray (roots 4 and 6) misses
        let origin = Vec3::new(0.0, 0.0, -5.0);
        let long = Ray::new(origin, Vec3::new(0.0, 0.0, 2.0));
        let unit = Ray::new(origin, Vec3::Z);
        assert!(unit_sphere().hit(&long, 0.0, 2.5).is_some());
        assert!(unit_sphere().hit(&unit, 0.0, 2.5).is_none());
    }

    #[test]
    fn larger_translated_sphere() {
        // radius 2 sphere at (1, 2, -10), ray straight down -z from (1, 2, 0) hits at z = -8
        let sphere = Sphere::new(Vec3::new(1.0, 2.0, -10.0), 2.0, TEST_MAT);
        let ray = Ray::new(Vec3::new(1.0, 2.0, 0.0), Vec3::NEG_Z);
        let hit = sphere.hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 8.0, Vec3::new(1.0, 2.0, -8.0), Vec3::Z);
    }

    // --- misses ---

    #[test]
    fn ray_passing_beside_sphere_misses() {
        let ray = Ray::new(Vec3::new(0.0, 2.0, -5.0), Vec3::Z);
        assert!(unit_sphere().hit(&ray, 0.0, 100.0).is_none());
    }

    #[test]
    fn sphere_behind_ray_is_missed() {
        // both roots (t = -6, t = -4) are negative
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::Z);
        assert!(unit_sphere().hit(&ray, 0.0, 100.0).is_none());
    }

    // --- t range ---

    #[test]
    fn t_min_skips_near_root() {
        // roots are t = 4 and t = 6, t_min = 5 should skip to the exit point
        // the exit point is hit from the inside, so the normal faces back at the ray
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        let hit = unit_sphere()
            .hit(&ray, 5.0, 100.0)
            .expect("far root should still hit");
        assert_hit(&hit, 6.0, Vec3::new(0.0, 0.0, 1.0), Vec3::NEG_Z);
    }

    #[test]
    fn t_max_before_sphere_misses() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        assert!(unit_sphere().hit(&ray, 0.0, 3.0).is_none());
    }

    #[test]
    fn t_range_between_roots_misses() {
        // roots are t = 4 and t = 6, neither is inside [4.5, 5.5]
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        assert!(unit_sphere().hit(&ray, 4.5, 5.5).is_none());
    }

    #[test]
    fn t_range_is_half_open() {
        // roots are t = 4 and t = 6, t_min is included and t_max is excluded
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        let hit = unit_sphere()
            .hit(&ray, 4.0, 100.0)
            .expect("hit at t_min should count");
        assert_hit(&hit, 4.0, Vec3::new(0.0, 0.0, -1.0), Vec3::NEG_Z);
        assert!(unit_sphere().hit(&ray, 0.0, 4.0).is_none());
        assert!(unit_sphere().hit(&ray, 4.5, 6.0).is_none());
    }

    #[test]
    fn t_min_rejects_ray_leaving_surface() {
        // a shadow ray starting on the surface and heading outward must not hit at t = 0
        let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        assert!(unit_sphere().hit(&ray, 0.005, 100.0).is_none());
    }

    // --- properties ---

    #[test]
    fn hits_lie_on_ray_and_sphere_surface() {
        // for a spread of rays, any hit must be on both the ray and the sphere,
        // and the same ray with an unnormalized direction must find the same point at a rescaled t
        // comparing the two rays' hits needs a little more room than EPSILON
        const TOLERANCE: f32 = 1e-4;
        const MAX_DISTANCE: f32 = 100.0;

        let sphere = Sphere::new(Vec3::new(0.5, -0.25, -6.0), 1.5, TEST_MAT);
        let origin = Vec3::new(0.0, 0.0, 2.0);
        let mut hits = 0;

        for i in -4..=4 {
            for j in -4..=4 {
                let target = Vec3::new(i as f32 * 0.5, j as f32 * 0.5, -6.0);
                let dir = target - origin;
                let len = dir.length();

                let unit_ray = Ray::new(origin, dir / len);
                let raw_ray = Ray::new(origin, dir);

                // same distance limit for both, expressed in each ray's own units of t
                let unit_hit = sphere.hit(&unit_ray, 0.0, MAX_DISTANCE);
                let raw_hit = sphere.hit(&raw_ray, 0.0, MAX_DISTANCE / len);

                let (hit, raw_hit) = match (unit_hit, raw_hit) {
                    (Some(hit), Some(raw_hit)) => (hit, raw_hit),
                    (None, None) => continue,
                    _ => panic!("direction length changed whether ray ({i}, {j}) hits"),
                };
                hits += 1;

                // on the ray, and t is the distance travelled since the direction is unit length
                assert!(unit_ray.at(hit.t).abs_diff_eq(hit.p, EPSILON));
                assert!(((hit.p - origin).length() - hit.t).abs() < EPSILON);
                // on the surface
                assert!(((hit.p - sphere.center).length() - sphere.radius).abs() < EPSILON);
                // normal is unit length and points outward
                assert!((hit.n.length() - 1.0).abs() < EPSILON);
                assert!(
                    hit.n
                        .abs_diff_eq((hit.p - sphere.center).normalize(), EPSILON)
                );
                // it's the near side, so the normal faces back towards the ray
                assert!(hit.n.dot(unit_ray.direction()) <= 0.0);

                // the unnormalized ray finds the same point and normal, with t divided by its length
                assert!(raw_ray.at(raw_hit.t).abs_diff_eq(raw_hit.p, EPSILON));
                assert!(raw_hit.p.abs_diff_eq(hit.p, TOLERANCE));
                assert!(raw_hit.n.abs_diff_eq(hit.n, TOLERANCE));
                assert!((raw_hit.t * len - hit.t).abs() < TOLERANCE);
            }
        }

        assert!(hits > 0, "expected at least some rays to hit");
        assert!(hits < 81, "expected at least some rays to miss");
    }
}
