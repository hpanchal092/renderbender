use glam::Vec3;

use crate::material::Color;

pub struct Light {
    pos: Vec3,
    color: Color,
}

impl Light {
    pub fn new(pos: Vec3, color: Color) -> Light {
        Light { pos, color }
    }

    pub fn pos(&self) -> Vec3 {
        self.pos
    }

    pub fn color(&self) -> Color {
        self.color
    }
}
