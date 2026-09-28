use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub struct Hit {
    pub t: f32,       // ray parameter at the hit
    pub p: Vec3,      // hit point = e + t * d
    pub n: Vec3,      // unit surface normal at p
    pub color: Color, // the color value we hit, this will prob get removed later
}

pub struct Sphere {
    center: Vec3,
    radius: f32,
    color: Color,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32, color: Color) -> Self {
        Sphere {
            center,
            radius,
            color,
        }
    }

    pub fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        // me "borrowing" code from the slides
        let ec = e - self.center;

        let a = d.dot(d);
        let b = 2.0 * d.dot(ec);
        let c = ec.dot(ec) - self.radius * self.radius;

        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }

        let sq = disc.sqrt();
        let mut t = (-b - sq) / (2.0 * a); // near root first
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a); // ...else the far root
            if t < t_min || t > t_max {
                return None;
            }
        }

        let p = e + t * d;
        Some(Hit {
            t,
            p,
            n: (p - self.center) / self.radius,
            color: self.color
        })
    }
}

// claude generated all of these
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ray::Ray;
    const EPSILON: f32 = 1e-5;
    const RED: Color = Color { r: 255, g: 0, b: 0 };
 
    fn unit_sphere() -> Sphere {
        Sphere::new(Vec3::ZERO, 1.0, RED)
    }
 
    // check every field of a hit against expected values
    fn assert_hit(hit: &Hit, t: f32, p: Vec3, n: Vec3) {
        assert!((hit.t - t).abs() < EPSILON, "t: expected {t}, got {}", hit.t);
        assert!(hit.p.abs_diff_eq(p, EPSILON), "p: expected {p}, got {}", hit.p);
        assert!(hit.n.abs_diff_eq(n, EPSILON), "n: expected {n}, got {}", hit.n);
    }
 
    #[test]
    fn head_on_hit_returns_near_surface() {
        // ray from z = -5 towards the origin enters the sphere at z = -1 (t = 4) and exits at z = 1 (t = 6)
        let hit = unit_sphere()
            .hit(Vec3::new(0.0, 0.0, -5.0), Vec3::Z, 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 4.0, Vec3::new(0.0, 0.0, -1.0), Vec3::NEG_Z);
    }
 
    #[test]
    fn hit_carries_sphere_color() {
        let hit = unit_sphere()
            .hit(Vec3::new(0.0, 0.0, -5.0), Vec3::Z, 0.0, 100.0)
            .unwrap();
        assert_eq!(hit.color, RED);
    }
 
    #[test]
    fn ray_passing_beside_sphere_misses() {
        let hit = unit_sphere().hit(Vec3::new(0.0, 2.0, -5.0), Vec3::Z, 0.0, 100.0);
        assert!(hit.is_none());
    }
 
    #[test]
    fn tangent_ray_grazes_top() {
        // discriminant is exactly 0, one hit at the very top of the sphere
        let hit = unit_sphere()
            .hit(Vec3::new(0.0, 1.0, -5.0), Vec3::Z, 0.0, 100.0)
            .expect("tangent ray should hit");
        assert_hit(&hit, 5.0, Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    }
 
    #[test]
    fn ray_from_inside_hits_far_side() {
        // near root is t = -1 (behind the ray), so the far root t = 1 should be returned
        let hit = unit_sphere()
            .hit(Vec3::ZERO, Vec3::Z, 0.001, 100.0)
            .expect("ray from inside should hit");
        assert_hit(&hit, 1.0, Vec3::new(0.0, 0.0, 1.0), Vec3::Z);
    }
 
    #[test]
    fn sphere_behind_ray_is_missed() {
        // both roots (t = -6, t = -4) are negative
        let hit = unit_sphere().hit(Vec3::new(0.0, 0.0, 5.0), Vec3::Z, 0.0, 100.0);
        assert!(hit.is_none());
    }
 
    #[test]
    fn t_min_skips_near_root() {
        // roots are t = 4 and t = 6, t_min = 5 should skip to the exit point
        let hit = unit_sphere()
            .hit(Vec3::new(0.0, 0.0, -5.0), Vec3::Z, 5.0, 100.0)
            .expect("far root should still hit");
        assert_hit(&hit, 6.0, Vec3::new(0.0, 0.0, 1.0), Vec3::Z);
    }
 
    #[test]
    fn t_max_before_sphere_misses() {
        let hit = unit_sphere().hit(Vec3::new(0.0, 0.0, -5.0), Vec3::Z, 0.0, 3.0);
        assert!(hit.is_none());
    }
 
    #[test]
    fn t_range_between_roots_misses() {
        // roots are t = 4 and t = 6, neither is inside [4.5, 5.5]
        let hit = unit_sphere().hit(Vec3::new(0.0, 0.0, -5.0), Vec3::Z, 4.5, 5.5);
        assert!(hit.is_none());
    }
 
    #[test]
    fn offset_sphere_diagonal_ray() {
        // sphere 5 units away along (0.6, 0.8, 0), radius 1 -> hit at distance 4
        let sphere = Sphere::new(Vec3::new(3.0, 4.0, 0.0), 1.0, RED);
        let dir = Vec3::new(0.6, 0.8, 0.0);
        let hit = sphere
            .hit(Vec3::ZERO, dir, 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 4.0, Vec3::new(2.4, 3.2, 0.0), Vec3::new(-0.6, -0.8, 0.0));
    }
 
    #[test]
    fn non_normalized_direction() {
        // direction of length 2 means t is measured in units of 2, so the hit at z = -1 is t = 2
        let hit = unit_sphere()
            .hit(Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 2.0), 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 2.0, Vec3::new(0.0, 0.0, -1.0), Vec3::NEG_Z);
    }
 
    #[test]
    fn larger_translated_sphere() {
        // radius 2 sphere at (1, 2, -10), ray straight down -z from (1, 2, 0) hits at z = -8
        let sphere = Sphere::new(Vec3::new(1.0, 2.0, -10.0), 2.0, RED);
        let hit = sphere
            .hit(Vec3::new(1.0, 2.0, 0.0), Vec3::NEG_Z, 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 8.0, Vec3::new(1.0, 2.0, -8.0), Vec3::Z);
    }
 
    #[test]
    fn hits_lie_on_ray_and_sphere_surface() {
        // for a spread of rays through Ray, any hit must be on both the ray and the sphere
        let sphere = Sphere::new(Vec3::new(0.5, -0.25, -6.0), 1.5, RED);
        let origin = Vec3::new(0.0, 0.0, 2.0);
        let mut hits = 0;
 
        for i in -4..=4 {
            for j in -4..=4 {
                let target = Vec3::new(i as f32 * 0.5, j as f32 * 0.5, -6.0);
                let ray = Ray::new(origin, target - origin);
 
                if let Some(hit) = sphere.hit(ray.origin(), ray.direction(), 0.0, 100.0) {
                    hits += 1;
                    // on the ray
                    assert!(ray.at(hit.t).abs_diff_eq(hit.p, EPSILON));
                    // on the surface
                    assert!(((hit.p - sphere.center).length() - sphere.radius).abs() < EPSILON);
                    // normal is unit length and points outward
                    assert!((hit.n.length() - 1.0).abs() < EPSILON);
                    assert!(hit.n.abs_diff_eq((hit.p - sphere.center).normalize(), EPSILON));
                    // it's the near side, so the normal faces back towards the ray
                    assert!(hit.n.dot(ray.direction()) <= 0.0);
                }
            }
        }
 
        assert!(hits > 0, "expected at least some rays to hit");
        assert!(hits < 81, "expected at least some rays to miss");
    }
}

