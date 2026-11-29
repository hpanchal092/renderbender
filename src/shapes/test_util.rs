// Fixtures and assertions shared by the shape tests.
use glam::Vec3;

use super::Hit;
use crate::color::Color;
use crate::material::MaterialId;

pub const EPSILON: f32 = 1e-5;

pub const RED: Color = Color::hex(0xff0000);
// shapes only carry the id, any value works as long as the tests can see it come back out
pub const TEST_MAT: MaterialId = MaterialId(7);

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
