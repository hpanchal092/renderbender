// Fixtures and assertions shared by the shape tests.
use glam::Vec3;

use super::Hit;
use crate::material::{Color, Material};

pub const EPSILON: f32 = 1e-5;

pub const RED: Color = Color { r: 255, g: 0, b: 0 };
pub const WHITE: Color = Color {
    r: 255,
    g: 255,
    b: 255,
};
pub const TEST_MAT: Material = Material {
    k_diffuse: RED,
    k_specular: WHITE,
    phong_power: 100,
};

// check every geometric field of a hit against expected values
#[track_caller]
pub fn assert_hit(hit: &Hit, t: f32, p: Vec3, n: Vec3) {
    assert!(
        (hit.t - t).abs() < EPSILON,
        "t: expected {t}, got {}",
        hit.t
    );
    assert!(
        hit.p.abs_diff_eq(p, EPSILON),
        "p: expected {p}, got {}",
        hit.p
    );
    assert!(
        hit.n.abs_diff_eq(n, EPSILON),
        "n: expected {n}, got {}",
        hit.n
    );
}
