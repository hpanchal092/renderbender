use glam::Vec3;

use crate::ray::Ray;

pub struct Triangle {
    a: Vec3,
    b: Vec3,
    c: Vec3,
    normal: Vec3, // unit normal, (b - a) x (c - a) so it follows CCW winding
}

impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Triangle {
        let normal = (b - a).cross(c - a);
        Triangle {
            a,
            b,
            c,
            normal: normal.normalize(),
        }
    }

    pub fn normal(&self) -> Vec3 {
        self.normal
    }

    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, f32, f32)> {
        let ray_origin = ray.origin();
        let ray_dir = ray.direction();

        // the two edge vectors
        let e1 = self.b - self.a;
        let e2 = self.c - self.a;

        let p = ray_dir.cross(e2);
        let det = e1.dot(p); // = the determinant of the 3x3 system

        // ray parallel to the plane
        if det.abs() < 1e-6 {
            return None;
        }

        let inv = 1.0 / det;
        let s = ray_origin - self.a;

        // Cramer's rule, one unknown at a time bailing out as soon as one fails
        let beta = s.dot(p) * inv;
        if beta < 0.0 || beta > 1.0 {
            return None;
        }

        let q = s.cross(e1);
        let gamma = ray_dir.dot(q) * inv;
        if gamma < 0.0 || beta + gamma > 1.0 {
            return None;
        }

        let t = e2.dot(q) * inv;
        if t < t_min || t > t_max {
            return None;
        }

        Some((t, beta, gamma))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::test_util::*;

    // the right triangle in the z = 0 plane with its corners at the origin, +x and +y
    // b - a is x and c - a is y, so beta is the hit's x and gamma is its y
    fn unit_triangle() -> Triangle {
        Triangle::new(Vec3::ZERO, Vec3::X, Vec3::Y)
    }

    // a ray straight down -z from above the point (x, y) on the z = 0 plane
    fn ray_down_at(x: f32, y: f32) -> Ray {
        Ray::new(Vec3::new(x, y, 5.0), Vec3::NEG_Z)
    }

    // check a raw triangle hit: t and the barycentric weights of b and c
    #[track_caller]
    fn assert_tri_hit(hit: (f32, f32, f32), t: f32, beta: f32, gamma: f32) {
        let (got_t, got_beta, got_gamma) = hit;
        assert!((got_t - t).abs() < EPSILON, "t: expected {t}, got {got_t}");
        assert!(
            (got_beta - beta).abs() < EPSILON,
            "beta: expected {beta}, got {got_beta}"
        );
        assert!(
            (got_gamma - gamma).abs() < EPSILON,
            "gamma: expected {gamma}, got {got_gamma}"
        );
    }

    // --- constructor ---

    #[test]
    fn normal_follows_ccw_winding() {
        // (b - a) x (c - a) = x cross y = +z
        assert!(unit_triangle().normal().abs_diff_eq(Vec3::Z, EPSILON));
    }

    #[test]
    fn reversed_winding_flips_normal() {
        let tri = Triangle::new(Vec3::ZERO, Vec3::Y, Vec3::X);
        assert!(tri.normal().abs_diff_eq(Vec3::NEG_Z, EPSILON));
    }

    #[test]
    fn normal_is_unit_length_for_large_triangle() {
        // the raw cross product here has length 200, it should still be stored normalized
        let tri = Triangle::new(
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::new(5.0, 20.0, 0.0),
            Vec3::new(5.0, 0.0, 20.0),
        );
        assert!(tri.normal().abs_diff_eq(Vec3::X, EPSILON));
    }

    // --- hits ---

    #[test]
    fn head_on_hit_inside() {
        // straight down from z = 5 over (0.25, 0.5) reaches the plane at t = 5
        let hit = unit_triangle()
            .hit(&ray_down_at(0.25, 0.5), 0.0, 100.0)
            .expect("ray should hit");
        assert_tri_hit(hit, 5.0, 0.25, 0.5);
    }

    #[test]
    fn hit_at_each_vertex_gives_that_vertex_full_weight() {
        // at a its weight alpha = 1 - beta - gamma is 1, at b beta is 1, at c gamma is 1
        let tri = unit_triangle();
        assert_tri_hit(
            tri.hit(&ray_down_at(0.0, 0.0), 0.0, 100.0).unwrap(),
            5.0,
            0.0,
            0.0,
        );
        assert_tri_hit(
            tri.hit(&ray_down_at(1.0, 0.0), 0.0, 100.0).unwrap(),
            5.0,
            1.0,
            0.0,
        );
        assert_tri_hit(
            tri.hit(&ray_down_at(0.0, 1.0), 0.0, 100.0).unwrap(),
            5.0,
            0.0,
            1.0,
        );
    }

    #[test]
    fn hit_on_edge_counts() {
        // halfway along the hypotenuse beta + gamma is exactly 1, which is still inside
        let hit = unit_triangle()
            .hit(&ray_down_at(0.5, 0.5), 0.0, 100.0)
            .expect("ray on the edge should hit");
        assert_tri_hit(hit, 5.0, 0.5, 0.5);
    }

    #[test]
    fn hit_from_behind_counts() {
        // no backface culling: coming up from below finds the same point
        let ray = Ray::new(Vec3::new(0.25, 0.25, -5.0), Vec3::Z);
        let hit = unit_triangle()
            .hit(&ray, 0.0, 100.0)
            .expect("ray from behind should hit");
        assert_tri_hit(hit, 5.0, 0.25, 0.25);
    }

    #[test]
    fn t_scales_with_direction_length() {
        // direction of length 2 means t is measured in units of 2, so 5 units away is t = 2.5
        let ray = Ray::new(Vec3::new(0.25, 0.25, 5.0), Vec3::new(0.0, 0.0, -2.0));
        let hit = unit_triangle()
            .hit(&ray, 0.0, 100.0)
            .expect("ray should hit");
        assert_tri_hit(hit, 2.5, 0.25, 0.25);
    }

    #[test]
    fn oblique_ray_on_tilted_triangle() {
        // the triangle sits on the plane x + y + z = 1, the ray goes from the origin along
        // (1, 1, 1) and crosses it at the centroid (1/3, 1/3, 1/3), where all weights are 1/3
        let tri = Triangle::new(Vec3::X, Vec3::Y, Vec3::Z);
        let ray = Ray::new(Vec3::ZERO, Vec3::ONE);
        let hit = tri.hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_tri_hit(hit, 1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0);
    }

    // --- misses ---

    #[test]
    fn ray_past_hypotenuse_misses() {
        // beta and gamma are both in range, but beta + gamma = 1.2 is past the far edge
        assert!(
            unit_triangle()
                .hit(&ray_down_at(0.6, 0.6), 0.0, 100.0)
                .is_none()
        );
    }

    #[test]
    fn ray_past_each_short_edge_misses() {
        // negative beta (left of the y axis) and negative gamma (below the x axis)
        let tri = unit_triangle();
        assert!(tri.hit(&ray_down_at(-0.1, 0.5), 0.0, 100.0).is_none());
        assert!(tri.hit(&ray_down_at(0.5, -0.1), 0.0, 100.0).is_none());
    }

    #[test]
    fn parallel_ray_misses() {
        // the determinant is 0, so there is no single crossing point
        let ray = Ray::new(Vec3::new(-1.0, 0.25, 1.0), Vec3::X);
        assert!(unit_triangle().hit(&ray, 0.0, 100.0).is_none());
    }

    #[test]
    fn ray_lying_in_triangle_plane_misses() {
        // also determinant 0, treated as a miss rather than a hit along a whole segment
        let ray = Ray::new(Vec3::new(-1.0, 0.25, 0.0), Vec3::X);
        assert!(unit_triangle().hit(&ray, 0.0, 100.0).is_none());
    }

    #[test]
    fn triangle_behind_ray_is_missed() {
        // above the triangle and heading up: the line crosses at t = -5
        let ray = Ray::new(Vec3::new(0.25, 0.25, 5.0), Vec3::Z);
        assert!(unit_triangle().hit(&ray, 0.0, 100.0).is_none());
    }

    // --- t range ---

    #[test]
    fn t_max_before_triangle_misses() {
        assert!(
            unit_triangle()
                .hit(&ray_down_at(0.25, 0.25), 0.0, 3.0)
                .is_none()
        );
    }

    #[test]
    fn t_min_past_triangle_misses() {
        assert!(
            unit_triangle()
                .hit(&ray_down_at(0.25, 0.25), 6.0, 100.0)
                .is_none()
        );
    }

    #[test]
    fn t_min_is_included() {
        let hit = unit_triangle()
            .hit(&ray_down_at(0.25, 0.25), 5.0, 100.0)
            .expect("hit at t_min should count");
        assert_tri_hit(hit, 5.0, 0.25, 0.25);
    }

    #[test]
    fn t_min_rejects_ray_starting_on_triangle() {
        // a shadow ray leaving the surface must not hit that same triangle at t = 0
        let ray = Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.6, 0.8));
        assert!(unit_triangle().hit(&ray, 0.005, 100.0).is_none());
    }

    // --- properties ---

    #[test]
    fn barycentric_weights_rebuild_the_hit_point() {
        // for a spread of rays at a skewed triangle, any hit's weights must be in range,
        // sum to 1, and alpha * a + beta * b + gamma * c must land on the ray at t
        const TOLERANCE: f32 = 1e-4;

        let (a, b, c) = (
            Vec3::new(-1.0, -0.5, -4.0),
            Vec3::new(1.5, -1.0, -5.0),
            Vec3::new(0.2, 1.5, -4.5),
        );
        let tri = Triangle::new(a, b, c);
        let origin = Vec3::new(0.0, 0.0, 2.0);
        let mut hits = 0;

        for i in -4..=4 {
            for j in -4..=4 {
                let target = Vec3::new(i as f32 * 0.4, j as f32 * 0.4, -4.5);
                let ray = Ray::new(origin, target - origin);

                let Some((t, beta, gamma)) = tri.hit(&ray, 0.0, 100.0) else {
                    continue;
                };
                hits += 1;

                let alpha = 1.0 - beta - gamma;
                for w in [alpha, beta, gamma] {
                    assert!(
                        (-EPSILON..=1.0 + EPSILON).contains(&w),
                        "weight {w} out of range"
                    );
                }
                let p = alpha * a + beta * b + gamma * c;
                assert!(
                    ray.at(t).abs_diff_eq(p, TOLERANCE),
                    "ray ({i}, {j}): weights give {p}, ray gives {}",
                    ray.at(t)
                );
                // the point is on the triangle's plane
                assert!((p - a).dot(tri.normal()).abs() < TOLERANCE);
            }
        }

        assert!(hits > 0, "expected at least some rays to hit");
        assert!(hits < 81, "expected at least some rays to miss");
    }
}
