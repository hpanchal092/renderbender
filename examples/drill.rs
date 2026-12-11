mod scan_benchmark;

use glam::Vec3;
use renderbender::color::Color;
use scan_benchmark::{SceneSpec, run};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run(SceneSpec {
        name: "drill",
        // Center of the attached OBJ's base after converting to Y-up.
        base_center: Vec3::new(0.000_9, 0.117_127, 0.015_2),
        scale: 75.0,
        eye: Vec3::new(-1.8, 1.9, 5.0),
        target: Vec3::new(0.0, 1.0, 0.0),
        vfov: 26.0,
        model_color: Color::rgb(168, 176, 186),
        floor_color: Color::rgb(112, 92, 74),
        backdrop_color: Color::rgb(60, 66, 84),
        rim_color: Color::new(0.45, 0.36, 0.26),
    })
}
