use crate::color::Color;

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub k_diffuse: Color,  // the base color
    pub k_specular: Color, // highlight color multiplied by light color, should be white or light grey
    pub phong_power: i32,  // tightness of highlight
}

impl Material {
    // lambert is blinn-phong with a black specular color
    pub const fn matte(color: Color) -> Material {
        Material {
            k_diffuse: color,
            k_specular: Color::BLACK,
            phong_power: 1,
        }
    }

    pub const fn glossy(color: Color, highlight: Color, phong_power: i32) -> Material {
        Material {
            k_diffuse: color,
            k_specular: highlight,
            phong_power,
        }
    }
}
