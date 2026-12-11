mod scan_benchmark;

use glam::Vec3;
use renderbender::color::Color;
use scan_benchmark::{SceneSpec, run};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run(SceneSpec {
        name: "dragon",
        // Center of the attached OBJ's base after converting to Y-up.
        base_center: Vec3::new(-0.005_879, 0.052_729, -0.004_603_5),
        scale: 18.0,
        eye: Vec3::new(1.35, 2.20, 6.20),
        target: Vec3::new(0.0, 1.18, 0.0),
        vfov: 32.0,
        model_color: Color::rgb(103, 162, 123),
        floor_color: Color::rgb(101, 85, 78),
        backdrop_color: Color::rgb(74, 54, 67),
        rim_color: Color::new(0.49, 0.37, 0.24),
    })
}
