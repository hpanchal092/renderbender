use glam::Vec3;

use crate::{
    color::Color,
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape, triangle::Triangle},
};

// tbh this only exists cuz i wanna do the graphics hello world triangle
pub struct StandaloneTriangle {
    triangle: Triangle,

    // one color per vertex, lerped across the face with the barycentric coords
    colors: [Color; 3],

    // material stuff
    k_specular: Color,
    phong_power: i32,
}

impl StandaloneTriangle {
    pub fn matte(vertices: [Vec3; 3], colors: [Color; 3]) -> StandaloneTriangle {
        let [a, b, c] = vertices;
        StandaloneTriangle {
            triangle: Triangle::new(a, b, c),
            colors,
            k_specular: Color::BLACK,
            phong_power: 1,
        }
    }

    pub fn glossy(
        vertices: [Vec3; 3],
        colors: [Color; 3],
        highlight: Color,
        phong_power: i32,
    ) -> StandaloneTriangle {
        let [a, b, c] = vertices;
        StandaloneTriangle {
            triangle: Triangle::new(a, b, c),
            colors,
            k_specular: highlight,
            phong_power,
        }
    }
}

impl Shape for StandaloneTriangle {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let res = self.triangle.hit(ray, t_min, t_max);
        match res {
            Some((t, beta, gamma)) => {
                let alpha = 1.0 - (beta + gamma);
                let [a_col, b_col, c_col] = self.colors;
                let k_diffuse = alpha * a_col + beta * b_col + gamma * c_col;

                let mat = Material {
                    k_diffuse: k_diffuse,
                    k_specular: self.k_specular,
                    phong_power: self.phong_power,
                };

                // make normal face the ray, so both sides are lit the same
                let n = self.triangle.normal();
                let n = if ray.direction().dot(n) < 0.0 { n } else { -n };

                Some(Hit {
                    t,
                    p: ray.at(t),
                    n,
                    material: mat,
                })
            }
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::test_util::*;

    const GREEN: Color = Color::hex(0x00ff00);
    const BLUE: Color = Color::hex(0x0000ff);

    // the unit right triangle in the z = 0 plane: red at the origin, green at +x, blue at +y
    fn rgb_triangle() -> StandaloneTriangle {
        StandaloneTriangle::matte([Vec3::ZERO, Vec3::X, Vec3::Y], [RED, GREEN, BLUE])
    }

    // a ray straight down -z from above the point (x, y) on the z = 0 plane
    fn ray_down_at(x: f32, y: f32) -> Ray {
        Ray::new(Vec3::new(x, y, 5.0), Vec3::NEG_Z)
    }

    #[track_caller]
    fn assert_color(got: Color, expected: Color) {
        let close = (got.r() - expected.r()).abs() < EPSILON
            && (got.g() - expected.g()).abs() < EPSILON
            && (got.b() - expected.b()).abs() < EPSILON;
        assert!(close, "color: expected {expected:?}, got {got:?}");
    }

    // --- constructors ---

    #[test]
    fn matte_has_no_highlight() {
        let hit = rgb_triangle()
            .hit(&ray_down_at(0.25, 0.25), 0.0, 100.0)
            .unwrap();
        assert_eq!(hit.material.k_specular, Color::BLACK);
        assert_eq!(hit.material.phong_power, 1);
    }

    #[test]
    fn glossy_carries_highlight_and_power() {
        let tri = StandaloneTriangle::glossy(
            [Vec3::ZERO, Vec3::X, Vec3::Y],
            [RED, GREEN, BLUE],
            WHITE,
            42,
        );
        let hit = tri.hit(&ray_down_at(0.25, 0.25), 0.0, 100.0).unwrap();
        assert_eq!(hit.material.k_specular, WHITE);
        assert_eq!(hit.material.phong_power, 42);
    }

    // --- hits ---

    #[test]
    fn head_on_hit_from_front() {
        // the winding gives a +z normal, which already faces a ray coming down -z
        let hit = rgb_triangle()
            .hit(&ray_down_at(0.25, 0.5), 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::new(0.25, 0.5, 0.0), Vec3::Z);
    }

    #[test]
    fn hit_from_behind_flips_normal_towards_ray() {
        // coming up from below, the reported normal points back down at the ray
        let ray = Ray::new(Vec3::new(0.25, 0.5, -5.0), Vec3::Z);
        let hit = rgb_triangle()
            .hit(&ray, 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::new(0.25, 0.5, 0.0), Vec3::NEG_Z);
    }

    #[test]
    fn color_at_each_vertex_is_that_vertex_color() {
        let tri = rgb_triangle();
        for (x, y, color) in [(0.0, 0.0, RED), (1.0, 0.0, GREEN), (0.0, 1.0, BLUE)] {
            let hit = tri.hit(&ray_down_at(x, y), 0.0, 100.0).unwrap();
            assert_color(hit.material.k_diffuse, color);
        }
    }

    #[test]
    fn color_is_blended_by_barycentric_weights() {
        // at (0.25, 0.5) the weights are 0.25 red, 0.25 green, 0.5 blue
        let hit = rgb_triangle()
            .hit(&ray_down_at(0.25, 0.5), 0.0, 100.0)
            .unwrap();
        assert_color(hit.material.k_diffuse, Color::new(0.25, 0.25, 0.5));
    }

    #[test]
    fn color_on_edge_ignores_opposite_vertex() {
        // halfway along the hypotenuse is an even green and blue mix with no red
        let hit = rgb_triangle()
            .hit(&ray_down_at(0.5, 0.5), 0.0, 100.0)
            .unwrap();
        assert_color(hit.material.k_diffuse, Color::new(0.0, 0.5, 0.5));
    }

    // --- misses ---

    #[test]
    fn ray_outside_triangle_misses() {
        assert!(
            rgb_triangle()
                .hit(&ray_down_at(0.6, 0.6), 0.0, 100.0)
                .is_none()
        );
    }

    #[test]
    fn t_max_before_triangle_misses() {
        assert!(
            rgb_triangle()
                .hit(&ray_down_at(0.25, 0.25), 0.0, 3.0)
                .is_none()
        );
    }
}
