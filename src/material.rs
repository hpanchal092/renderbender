use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Material {
    pub k_diffuse: Color,  // the base color
    pub k_specular: Color, // highlight color multiplied by light color, should be white or light grey
    pub phong_power: i32,  // tightness of highlight
}

// NOTE i wanna refactor this color struct later, hopefully i see this note and remember to do that
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b }
    }

    // expects a Vec3 of rgb values from range 0 to 1
    pub fn from_vec3(vec3: Vec3) -> Color {
        Color {
            r: (vec3.x * 255.0) as u8,
            g: (vec3.y * 255.0) as u8,
            b: (vec3.z * 255.0) as u8,
        }
    }

    // returns a Vec3 of rgb normalied to 0 to 1
    pub fn to_vec3(&self) -> Vec3 {
        Vec3::new(
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
        )
    }
}
