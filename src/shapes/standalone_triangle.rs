use glam::{Vec2, Vec3};

use crate::{
    material::MaterialId,
    ray::Ray,
    shapes::{Hit, Shape, triangle::Triangle},
};

// tbh this only exists cuz i wanna do the graphics hello world triangle
//
// the hit uv is the barycentric (beta, gamma), so pairing it with a
// Texture::Barycentric material lerps one color per vertex across the face
pub struct StandaloneTriangle {
    triangle: Triangle,
    material: MaterialId,
}

impl StandaloneTriangle {
    pub fn new(vertices: [Vec3; 3], material: MaterialId) -> StandaloneTriangle {
        let [a, b, c] = vertices;
        StandaloneTriangle {
            triangle: Triangle::new(a, b, c),
            material,
        }
    }
}

impl Shape for StandaloneTriangle {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let (t, beta, gamma) = self.triangle.hit(ray, t_min, t_max)?;

        // make normal face the ray, so both sides are lit the same
        let n = self.triangle.normal();
        let n = if ray.direction().dot(n) < 0.0 { n } else { -n };

        Some(Hit {
            t,
            p: ray.at(t),
            n,
            uv: Vec2::new(beta, gamma),
            materialid: self.material,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::Color, shapes::test_util::*, texture::Texture};

    const GREEN: Color = Color::hex(0x00ff00);
    const BLUE: Color = Color::hex(0x0000ff);

    // the unit right triangle in the z = 0 plane: vertex a at the origin, b at +x, c at +y
    fn unit_triangle() -> StandaloneTriangle {
        StandaloneTriangle::new([Vec3::ZERO, Vec3::X, Vec3::Y], TEST_MAT)
    }

    // red at a, green at b, blue at c
    const RGB: Texture = Texture::Barycentric([RED, GREEN, BLUE]);

    // a ray straight down -z from above the point (x, y) on the z = 0 plane
    fn ray_down_at(x: f32, y: f32) -> Ray {
        Ray::new(Vec3::new(x, y, 5.0), Vec3::NEG_Z)
    }

    // the color a Barycentric texture gives at the hit
    fn color_at(x: f32, y: f32) -> Color {
        let hit = unit_triangle().hit(&ray_down_at(x, y), 0.0, 100.0).unwrap();
        RGB.sample(hit.uv, hit.p)
    }

    #[track_caller]
    fn assert_color(got: Color, expected: Color) {
        let close = (got.r() - expected.r()).abs() < EPSILON
            && (got.g() - expected.g()).abs() < EPSILON
            && (got.b() - expected.b()).abs() < EPSILON;
        assert!(close, "color: expected {expected:?}, got {got:?}");
    }

    // --- hits ---

    #[test]
    fn head_on_hit_from_front() {
        // the winding gives a +z normal, which already faces a ray coming down -z
        let hit = unit_triangle()
            .hit(&ray_down_at(0.25, 0.5), 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::new(0.25, 0.5, 0.0), Vec3::Z);
    }

    #[test]
    fn hit_from_behind_flips_normal_towards_ray() {
        // coming up from below, the reported normal points back down at the ray
        let ray = Ray::new(Vec3::new(0.25, 0.5, -5.0), Vec3::Z);
        let hit = unit_triangle()
            .hit(&ray, 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::new(0.25, 0.5, 0.0), Vec3::NEG_Z);
    }

    #[test]
    fn hit_carries_triangle_material() {
        let hit = unit_triangle()
            .hit(&ray_down_at(0.25, 0.25), 0.0, 100.0)
            .unwrap();
        assert_eq!(hit.materialid, TEST_MAT);
    }

    #[test]
    fn uv_is_beta_gamma() {
        // on this triangle beta follows x and gamma follows y
        let hit = unit_triangle()
            .hit(&ray_down_at(0.25, 0.5), 0.0, 100.0)
            .unwrap();
        assert!(
            hit.uv.abs_diff_eq(Vec2::new(0.25, 0.5), EPSILON),
            "uv: got {}",
            hit.uv
        );
    }

    // --- colors through a Barycentric texture ---

    #[test]
    fn color_at_each_vertex_is_that_vertex_color() {
        for (x, y, color) in [(0.0, 0.0, RED), (1.0, 0.0, GREEN), (0.0, 1.0, BLUE)] {
            assert_color(color_at(x, y), color);
        }
    }

    #[test]
    fn color_is_blended_by_barycentric_weights() {
        // at (0.25, 0.5) the weights are 0.25 red, 0.25 green, 0.5 blue
        assert_color(color_at(0.25, 0.5), Color::new(0.25, 0.25, 0.5));
    }

    #[test]
    fn color_on_edge_ignores_opposite_vertex() {
        // halfway along the hypotenuse is an even green and blue mix with no red
        assert_color(color_at(0.5, 0.5), Color::new(0.0, 0.5, 0.5));
    }

    // --- misses ---

    #[test]
    fn ray_outside_triangle_misses() {
        assert!(
            unit_triangle()
                .hit(&ray_down_at(0.6, 0.6), 0.0, 100.0)
                .is_none()
        );
    }

    #[test]
    fn t_max_before_triangle_misses() {
        assert!(
            unit_triangle()
                .hit(&ray_down_at(0.25, 0.25), 0.0, 3.0)
                .is_none()
        );
    }
}
