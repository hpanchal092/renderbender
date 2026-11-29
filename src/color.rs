use glam::Vec3;
use std::ops::{Add, AddAssign, Mul, MulAssign};

// an rgb color with each channel from 0 to 1
// channels can go above 1 while shading, render clamps them before writing to the film
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Color(Vec3);

impl Color {
    pub const BLACK: Color = Color(Vec3::ZERO);
    pub const WHITE: Color = Color(Vec3::ONE);

    // from channels in 0 to 1, ex. Color::new(1.0, 0.5, 0.0)
    pub const fn new(r: f32, g: f32, b: f32) -> Color {
        Color(Vec3::new(r, g, b))
    }

    // from 8-bit channels, ex. Color::rgb(255, 136, 0)
    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
    }

    // from a packed 0xRRGGBB value, ex. Color::hex(0xff8800)
    pub const fn hex(value: u32) -> Color {
        assert!(value <= 0xffffff, "hex color must be 0xRRGGBB");
        Color::rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
    }

    // from an 8-bit gray level, ex. Color::gray(128)
    pub const fn gray(level: u8) -> Color {
        Color::rgb(level, level, level)
    }

    pub fn r(self) -> f32 {
        self.0.x
    }

    pub fn g(self) -> f32 {
        self.0.y
    }

    pub fn b(self) -> f32 {
        self.0.z
    }

    // each channel limited to 0 to 1
    pub fn clamped(self) -> Color {
        Color(self.0.clamp(Vec3::ZERO, Vec3::ONE))
    }

    // 8-bit channels for writing images, clamped to 0 to 1 then rounded
    pub fn to_rgb8(self) -> [u8; 3] {
        let c = (self.0.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).round();
        [c.x as u8, c.y as u8, c.z as u8]
    }
}

// --- operators used for shading, all component-wise ---

impl Add for Color {
    type Output = Color;
    fn add(self, rhs: Color) -> Color {
        Color(self.0 + rhs.0)
    }
}

impl AddAssign for Color {
    fn add_assign(&mut self, rhs: Color) {
        self.0 += rhs.0;
    }
}

// filtering one color by another, ex. a surface color lit by a light color
impl Mul for Color {
    type Output = Color;
    fn mul(self, rhs: Color) -> Color {
        Color(self.0 * rhs.0)
    }
}

impl MulAssign for Color {
    fn mul_assign(&mut self, rhs: Color) {
        self.0 *= rhs.0;
    }
}

// scaling brightness
impl Mul<f32> for Color {
    type Output = Color;
    fn mul(self, rhs: f32) -> Color {
        Color(self.0 * rhs)
    }
}

impl Mul<Color> for f32 {
    type Output = Color;
    fn mul(self, rhs: Color) -> Color {
        Color(self * rhs.0)
    }
}

impl MulAssign<f32> for Color {
    fn mul_assign(&mut self, rhs: f32) {
        self.0 *= rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_scales_to_unit_range() {
        assert_eq!(Color::rgb(0, 0, 0), Color::BLACK);
        assert_eq!(Color::rgb(255, 255, 255), Color::WHITE);
        assert_eq!(Color::rgb(255, 0, 51), Color::new(1.0, 0.0, 0.2));
    }

    #[test]
    fn channel_accessors() {
        let c = Color::new(0.1, 0.2, 0.3);
        assert_eq!((c.r(), c.g(), c.b()), (0.1, 0.2, 0.3));
    }

    #[test]
    fn every_byte_round_trips() {
        for v in 0..=255u8 {
            assert_eq!(Color::rgb(v, v, v).to_rgb8(), [v, v, v], "byte {v}");
        }
    }

    #[test]
    fn hex_unpacks_channels() {
        assert_eq!(Color::hex(0xff8800), Color::rgb(255, 136, 0));
        assert_eq!(Color::hex(0x123456), Color::rgb(0x12, 0x34, 0x56));
        assert_eq!(Color::hex(0x000000), Color::BLACK);
        assert_eq!(Color::hex(0xffffff), Color::WHITE);
    }

    #[test]
    #[should_panic]
    fn hex_rejects_more_than_24_bits() {
        Color::hex(0x1_000000);
    }

    #[test]
    fn gray_sets_every_channel() {
        assert_eq!(Color::gray(128), Color::rgb(128, 128, 128));
    }

    #[test]
    fn operators_are_component_wise() {
        let a = Color::new(0.5, 0.25, 1.0);
        let b = Color::new(0.5, 2.0, 0.0);
        assert_eq!(a + b, Color::new(1.0, 2.25, 1.0));
        assert_eq!(a * b, Color::new(0.25, 0.5, 0.0));
        assert_eq!(a * 2.0, Color::new(1.0, 0.5, 2.0));
        assert_eq!(2.0 * a, a * 2.0);

        let mut c = a;
        c += b;
        assert_eq!(c, a + b);
        c = a;
        c *= b;
        assert_eq!(c, a * b);
        c = a;
        c *= 2.0;
        assert_eq!(c, a * 2.0);
    }

    #[test]
    fn clamped_limits_each_channel() {
        assert_eq!(
            Color::new(1.5, -0.2, 0.5).clamped(),
            Color::new(1.0, 0.0, 0.5)
        );
    }

    #[test]
    fn to_rgb8_clamps_and_rounds() {
        assert_eq!(Color::new(1.5, -0.2, 0.5).to_rgb8(), [255, 0, 128]);
        // truncating would give 254 here
        assert_eq!(Color::new(0.999, 0.999, 0.999).to_rgb8(), [255, 255, 255]);
    }
}
