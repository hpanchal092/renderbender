use glam::{Vec2, Vec3};

use crate::{
    material::MaterialId,
    ray::Ray,
    shapes::{Hit, Shape},
};

pub struct Plane {
    normal: Vec3,
    d: f32,
    material: MaterialId,
}

impl Plane {
    pub fn from_point_normal(point: Vec3, normal: Vec3, material: MaterialId) -> Plane {
        assert!(point.is_finite(), "plane point must be finite, got {point}");
        assert!(
            normal.is_finite() && normal != Vec3::ZERO,
            "plane normal must be non-zero and finite, got {normal}"
        );
        let normal = normal.normalize();
        Plane {
            normal,
            d: normal.dot(point),
            material,
        }
    }

    pub fn new(normal: Vec3, d: f32, material: MaterialId) -> Plane {
        let len = normal.length();
        assert!(
            len > 0.0 && len.is_finite(),
            "plane normal must be non-zero and finite, got {normal}"
        );
        assert!(d.is_finite(), "plane d must be finite, got {d}");
        Plane {
            normal: normal / len,
            d: d / len,
            material,
        }
    }

    pub fn from_points(a: Vec3, b: Vec3, c: Vec3, material: MaterialId) -> Plane {
        // from_point_normal normalizes it
        let normal = (b - a).cross(c - a);
        assert!(normal != Vec3::ZERO, "plane points must not be collinear");
        Self::from_point_normal(a, normal, material)
    }
}

// maps a point to uv by dropping y, so it only suits planes facing up or down.
// size is how many world units one uv unit covers
fn planar_uv(p: Vec3, origin: Vec3, size: f32) -> Vec2 {
    Vec2::new((p.x - origin.x) / size, (p.z - origin.z) / size)
}

impl Shape for Plane {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let ray_dir = ray.direction();
        let ray_origin = ray.origin();

        let denom = ray_dir.dot(self.normal);

        // parallel to the plane
        // scaled by the direction's length so this tests the angle, not how long the direction is
        if denom.abs() < 1e-6 * ray_dir.length() {
            return None;
        }

        // the whole solution
        let t = (self.d - ray_origin.dot(self.normal)) / denom;

        // behind us, or too far: t must be in [t_min, t_max), contains is false for NaN
        if !(t_min..t_max).contains(&t) {
            return None;
        }

        // make normal face the ray
        let n = if denom < 0.0 {
            self.normal
        } else {
            -self.normal
        };

        let p = ray_origin + t * ray_dir;

        Some(Hit {
            t,
            p,
            n,
            uv: planar_uv(p, Vec3::ZERO, 1.0),
            materialid: self.material,
        })
    }
}

// claude generated all of these
#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::test_util::*;

    // the plane y = 0, facing up
    fn ground() -> Plane {
        Plane::from_point_normal(Vec3::ZERO, Vec3::Y, TEST_MAT)
    }

    // check the stored representation: unit normal and signed distance from the origin
    #[track_caller]
    fn assert_plane(plane: &Plane, normal: Vec3, d: f32) {
        assert!(
            plane.normal.abs_diff_eq(normal, EPSILON),
            "normal: expected {normal}, got {}",
            plane.normal
        );
        assert!(
            (plane.d - d).abs() < EPSILON,
            "d: expected {d}, got {}",
            plane.d
        );
    }

    // --- constructors ---

    #[test]
    fn from_point_normal_normalizes_and_computes_d() {
        // normal of length 3 through y = 2 is stored as the unit normal with d = 2
        let plane =
            Plane::from_point_normal(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 3.0, 0.0), TEST_MAT);
        assert_plane(&plane, Vec3::Y, 2.0);
    }

    #[test]
    fn from_point_normal_accepts_any_point_on_the_plane() {
        // (7, 2, -3) is also on y = 2, so it describes the same plane
        let plane = Plane::from_point_normal(Vec3::new(7.0, 2.0, -3.0), Vec3::Y, TEST_MAT);
        assert_plane(&plane, Vec3::Y, 2.0);
    }

    #[test]
    fn new_rescales_d_by_normal_length() {
        // 2y = 4 is the plane y = 2
        let plane = Plane::new(Vec3::new(0.0, 2.0, 0.0), 4.0, TEST_MAT);
        assert_plane(&plane, Vec3::Y, 2.0);
    }

    #[test]
    fn new_with_downward_normal_sits_below_origin() {
        // -y = 2 is the plane y = -2: 2 units from the origin along the (downward) normal
        let plane = Plane::new(Vec3::NEG_Y, 2.0, TEST_MAT);
        assert_plane(&plane, Vec3::NEG_Y, 2.0);

        let ray = Ray::new(Vec3::ZERO, Vec3::NEG_Y);
        let hit = plane.hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 2.0, Vec3::new(0.0, -2.0, 0.0), Vec3::Y);
    }

    #[test]
    fn from_points_builds_normal_from_winding() {
        // three points on y = 1, (b - a) x (c - a) = z cross x = +y
        let plane = Plane::from_points(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            Vec3::new(1.0, 1.0, 0.0),
            TEST_MAT,
        );
        assert_plane(&plane, Vec3::Y, 1.0);
    }

    #[test]
    fn from_points_reversed_winding_flips_normal_and_d() {
        // same three points with b and c swapped: same plane, opposite facing
        let plane = Plane::from_points(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            TEST_MAT,
        );
        assert_plane(&plane, Vec3::NEG_Y, -1.0);
    }

    #[test]
    fn winding_does_not_change_what_a_ray_hits() {
        // the hit normal always faces the ray, so both windings report the same hit
        let (a, b, c) = (
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            Vec3::new(1.0, 1.0, 0.0),
        );
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y);

        for plane in [
            Plane::from_points(a, b, c, TEST_MAT),
            Plane::from_points(a, c, b, TEST_MAT),
        ] {
            let hit = plane.hit(&ray, 0.0, 100.0).expect("ray should hit");
            assert_hit(&hit, 4.0, Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        }
    }

    #[test]
    #[should_panic(expected = "collinear")]
    fn from_points_rejects_collinear_points() {
        // collinear points give a zero cross product, so there is no normal
        Plane::from_points(Vec3::ZERO, Vec3::X, Vec3::X * 2.0, TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "plane normal must be non-zero")]
    fn from_point_normal_rejects_zero_normal() {
        Plane::from_point_normal(Vec3::ZERO, Vec3::ZERO, TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "plane normal must be non-zero")]
    fn from_point_normal_rejects_nan_normal() {
        Plane::from_point_normal(Vec3::ZERO, Vec3::new(0.0, f32::NAN, 0.0), TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "plane point must be finite")]
    fn from_point_normal_rejects_infinite_point() {
        Plane::from_point_normal(Vec3::new(0.0, f32::INFINITY, 0.0), Vec3::Y, TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "plane normal must be non-zero")]
    fn new_rejects_zero_normal() {
        Plane::new(Vec3::ZERO, 1.0, TEST_MAT);
    }

    #[test]
    #[should_panic(expected = "plane d must be finite")]
    fn new_rejects_nan_d() {
        Plane::new(Vec3::Y, f32::NAN, TEST_MAT);
    }

    // --- hits ---

    #[test]
    fn head_on_hit_from_front() {
        // straight down from y = 5 reaches y = 0 at t = 5
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y);
        let hit = ground().hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::ZERO, Vec3::Y);
    }

    #[test]
    fn hit_from_behind_flips_normal_towards_ray() {
        // coming up from below, the reported normal points back down at the ray
        let ray = Ray::new(Vec3::new(0.0, -5.0, 0.0), Vec3::Y);
        let hit = ground().hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::ZERO, Vec3::NEG_Y);
    }

    #[test]
    fn hit_carries_plane_material() {
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y);
        let hit = ground().hit(&ray, 0.0, 100.0).unwrap();
        assert_eq!(hit.materialid, TEST_MAT);
    }

    #[test]
    fn ground_uv_is_x_and_z() {
        for (x, z) in [(0.0, 0.0), (2.5, 0.0), (0.0, -3.0), (-1.5, 4.0)] {
            let ray = Ray::new(Vec3::new(x, 5.0, z), Vec3::NEG_Y);
            let hit = ground().hit(&ray, 0.0, 100.0).unwrap();
            assert!(
                hit.uv.abs_diff_eq(Vec2::new(x, z), EPSILON),
                "uv at ({x}, 0, {z}): got {}",
                hit.uv
            );
        }
    }

    #[test]
    fn planar_uv_shifts_by_origin_and_scales_by_size() {
        let uv = planar_uv(Vec3::new(5.0, 9.0, 3.0), Vec3::new(1.0, 0.0, -1.0), 2.0);
        assert!(uv.abs_diff_eq(Vec2::new(2.0, 2.0), EPSILON), "got {uv}");
    }

    #[test]
    fn oblique_ray_hits_off_centre() {
        // (0.6, -0.8, 0) drops 0.8 per unit t, so 3 units of height take t = 3.75
        let ray = Ray::new(Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.6, -0.8, 0.0));
        let hit = ground().hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 3.75, Vec3::new(2.25, 0.0, 0.0), Vec3::Y);
    }

    #[test]
    fn t_scales_with_direction_length() {
        // direction of length 2 means t is measured in units of 2, so 5 units away is t = 2.5
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -2.0, 0.0));
        let hit = ground().hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 2.5, Vec3::ZERO, Vec3::Y);
    }

    #[test]
    fn short_direction_is_not_mistaken_for_parallel() {
        // straight down but only 1e-7 long: dot with the normal is tiny, yet the ray is perpendicular
        // 5 units away at 1e-7 per unit t is t = 5e7
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1e-7, 0.0));
        let hit = ground()
            .hit(&ray, 0.0, f32::INFINITY)
            .expect("ray should hit");
        assert!(
            (hit.t / 5e7 - 1.0).abs() < 1e-5,
            "t: expected 5e7, got {}",
            hit.t
        );
        assert!(hit.p.abs_diff_eq(Vec3::ZERO, 1e-4), "p: got {}", hit.p);
        assert!(hit.n.abs_diff_eq(Vec3::Y, EPSILON));
    }

    #[test]
    fn tilted_offset_plane() {
        // plane 5 units from the origin along (0.6, 0.8, 0), so it passes through (3, 4, 0)
        let normal = Vec3::new(0.6, 0.8, 0.0);
        let plane = Plane::new(normal, 5.0, TEST_MAT);

        // along the normal: straight to the closest point
        let ray = Ray::new(Vec3::ZERO, normal);
        let hit = plane.hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::new(3.0, 4.0, 0.0), -normal);

        // along +x: closes 0.6 per unit t, so t = 5 / 0.6
        let ray = Ray::new(Vec3::ZERO, Vec3::X);
        let hit = plane.hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert_hit(&hit, 5.0 / 0.6, Vec3::new(5.0 / 0.6, 0.0, 0.0), -normal);
    }

    // --- misses ---

    #[test]
    fn parallel_ray_misses() {
        let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::X);
        assert!(ground().hit(&ray, 0.0, 100.0).is_none());
    }

    #[test]
    fn ray_lying_in_plane_misses() {
        // numerator and denominator are both 0, treated as a miss rather than 0 / 0
        let ray = Ray::new(Vec3::ZERO, Vec3::X);
        assert!(ground().hit(&ray, 0.0, 100.0).is_none());
    }

    #[test]
    fn plane_behind_ray_is_missed() {
        // above the plane and heading up: the line crosses at t = -5
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::Y);
        assert!(ground().hit(&ray, 0.0, 100.0).is_none());
    }

    // --- t range ---

    #[test]
    fn t_max_before_plane_misses() {
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y);
        assert!(ground().hit(&ray, 0.0, 3.0).is_none());
    }

    #[test]
    fn t_min_past_plane_misses() {
        // unlike a sphere there is no second root to fall back on
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y);
        assert!(ground().hit(&ray, 6.0, 100.0).is_none());
    }

    #[test]
    fn t_range_is_half_open() {
        // hit is at exactly t = 5, t_min is included and t_max is excluded
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y);
        assert!(ground().hit(&ray, 5.0, 100.0).is_some());
        assert!(ground().hit(&ray, 0.0, 5.0).is_none());
    }

    #[test]
    fn t_min_rejects_ray_starting_on_plane() {
        // a shadow or bounce ray leaving the surface must not hit that same surface at t = 0
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.6, 0.8, 0.0));
        assert!(ground().hit(&ray, 0.005, 100.0).is_none());
    }

    // --- properties ---

    #[test]
    fn hits_lie_on_ray_and_plane() {
        // for a spread of rays, any hit must be on both the ray and the plane,
        // and the same ray with an unnormalized direction must find the same point at a rescaled t
        // hits can be several units out, where f32 is too coarse for EPSILON
        const TOLERANCE: f32 = 1e-3;
        const MAX_DISTANCE: f32 = 10.0;

        let plane = Plane::from_point_normal(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.2, 1.0, -0.3),
            TEST_MAT,
        );
        let origin = Vec3::new(0.0, 3.0, 2.0);
        let mut hits = 0;

        for i in -4..=4 {
            for j in -4..=4 {
                let target = Vec3::new(i as f32, j as f32, -4.0);
                let dir = target - origin;
                let len = dir.length();

                let unit_ray = Ray::new(origin, dir / len);
                let raw_ray = Ray::new(origin, dir);

                // same distance limit for both, expressed in each ray's own units of t
                let unit_hit = plane.hit(&unit_ray, 0.0, MAX_DISTANCE);
                let raw_hit = plane.hit(&raw_ray, 0.0, MAX_DISTANCE / len);

                let (hit, raw_hit) = match (unit_hit, raw_hit) {
                    (Some(hit), Some(raw_hit)) => (hit, raw_hit),
                    (None, None) => continue,
                    _ => panic!("direction length changed whether ray ({i}, {j}) hits"),
                };
                hits += 1;

                // on the ray, and t is the distance travelled since the direction is unit length
                assert!(unit_ray.at(hit.t).abs_diff_eq(hit.p, TOLERANCE));
                assert!(((hit.p - origin).length() - hit.t).abs() < TOLERANCE);
                // on the plane
                assert!((plane.normal.dot(hit.p) - plane.d).abs() < TOLERANCE);
                // normal is unit length and is the plane's normal up to sign
                assert!((hit.n.length() - 1.0).abs() < EPSILON);
                assert!((hit.n.dot(plane.normal).abs() - 1.0).abs() < EPSILON);
                // the normal faces back towards the ray
                assert!(hit.n.dot(unit_ray.direction()) < 0.0);

                // the unnormalized ray finds the same point and normal, with t divided by its length
                assert!(raw_ray.at(raw_hit.t).abs_diff_eq(raw_hit.p, TOLERANCE));
                assert!(raw_hit.p.abs_diff_eq(hit.p, TOLERANCE));
                assert!(raw_hit.n.abs_diff_eq(hit.n, EPSILON));
                assert!((raw_hit.t * len - hit.t).abs() < TOLERANCE);
            }
        }

        assert!(hits > 0, "expected at least some rays to hit");
        assert!(hits < 81, "expected at least some rays to miss");
    }
}
