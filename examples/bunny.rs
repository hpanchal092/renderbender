mod scan_benchmark;

use glam::Vec3;
use renderbender::color::Color;
use scan_benchmark::{SceneSpec, run};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run(SceneSpec {
        name: "bunny",
        // Center of the attached OBJ's base after converting to Y-up.
        base_center: Vec3::new(-0.016_840_5, 0.032_987, -0.001_537),
        scale: 12.5,
        eye: Vec3::new(-2.15, 1.72, 4.45),
        target: Vec3::new(0.0, 0.98, 0.0),
        vfov: 30.0,
        model_color: Color::rgb(211, 185, 151),
        floor_color: Color::rgb(90, 112, 125),
        backdrop_color: Color::rgb(53, 77, 95),
        rim_color: Color::new(0.31, 0.39, 0.48),
    })
}
