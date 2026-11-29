use crate::{color::Color, texture::Texture};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialId(pub(crate) usize);

#[derive(Clone)]
pub struct Material {
    pub diffuse: Texture, // base color, looked up per hit
    pub specular: Color,  // highlight color
    pub phong_power: i32, // tightness of highlight
}

impl Material {
    // takes anything that converts into a Texture, so a plain Color still works:
    // Material::matte(GROUND) and Material::matte(Texture::Checker { .. }) both compile
    pub fn matte(diffuse: impl Into<Texture>) -> Material {
        Material::glossy(diffuse, Color::BLACK, 1)
    }

    pub fn glossy(diffuse: impl Into<Texture>, highlight: Color, phong_power: i32) -> Material {
        Material {
            diffuse: diffuse.into(),
            specular: highlight,
            phong_power,
        }
    }
}
