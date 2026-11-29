use std::sync::Arc;

use glam::{Vec2, Vec3};
use image::RgbImage;

use crate::color::Color;

// texture gives a color for a point on a surface.
#[derive(Clone)]
pub enum Texture {
    Solid(Color), // solid color

    Checker { even: Color, odd: Color, scale: f32 }, // uv space checkerboard

    SolidChecker { even: Color, odd: Color, scale: f32 }, // world space checkerboard

    Barycentric([Color; 3]), // one color per vertex, meant to be used exclusively with standalone triangle

    Image(Arc<Image>), // get color from an image texture
}

impl Texture {
    pub fn sample(&self, uv: Vec2, p: Vec3) -> Color {
        match *self {
            Texture::Solid(c) => c,

            Texture::Checker { even, odd, scale } => {
                let cell = (uv * scale).floor();
                // abs first: % keeps the sign, so an odd negative sum would give -1, not 1
                if (cell.x + cell.y).abs() % 2.0 == 0.0 {
                    even
                } else {
                    odd
                }
            }

            Texture::SolidChecker { even, odd, scale } => {
                let cell = (p * scale).floor();
                if (cell.x + cell.y + cell.z).abs() % 2.0 == 0.0 {
                    even
                } else {
                    odd
                }
            }

            Texture::Barycentric([a, b, c]) => (1.0 - uv.x - uv.y) * a + uv.x * b + uv.y * c,

            // ref: an Arc isn't Copy, so borrow it instead of moving it out of self
            Texture::Image(ref img) => img.sample(uv),
        }
    }
}

impl From<Color> for Texture {
    fn from(c: Color) -> Texture {
        Texture::Solid(c)
    }
}

pub struct Image {
    pixels: RgbImage, // 8-bit rgb, row 0 at the top
}

impl Image {
    pub fn load(path: &str) -> Image {
        let pixels = image::open(path)
            .unwrap_or_else(|e| panic!("failed to load texture {path}: {e}"))
            .to_rgb8(); // converts gray/palette/16-bit/rgba to plain rgb, drops alpha
        Image { pixels }
    }

    // nearest-pixel lookup, repeating the image outside uv in [0, 1]
    pub fn sample(&self, uv: Vec2) -> Color {
        let (w, h) = self.pixels.dimensions();
        let u = wrap(uv.x);
        let v = wrap(uv.y);

        // min: a tiny negative value can wrap to exactly 1.0, one past the last pixel
        let x = ((u * w as f32) as u32).min(w - 1);
        // v = 0 is the top row, same as the image's own rows
        let y = ((v * h as f32) as u32).min(h - 1);

        let [r, g, b] = self.pixels.get_pixel(x, y).0;
        Color::rgb(r, g, b)
    }
}

// wraps x into [0, 1] so the image repeats: -0.25 -> 0.75.
// abs() would be wrong here, it mirrors instead: -0.25 -> 0.25
fn wrap(x: f32) -> f32 {
    let r = x % 1.0; // in (-1, 1), with the sign of x
    if r < 0.0 { r + 1.0 } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Color = Color::WHITE;
    const B: Color = Color::BLACK;

    #[test]
    fn solid_ignores_where_it_is_sampled() {
        let red = Color::hex(0xff0000);
        let tex = Texture::Solid(red);
        assert_eq!(tex.sample(Vec2::ZERO, Vec3::ZERO), red);
        assert_eq!(tex.sample(Vec2::new(0.7, 0.2), Vec3::splat(9.0)), red);
    }

    #[test]
    fn checker_alternates_between_neighboring_cells() {
        let tex = Texture::Checker {
            even: A,
            odd: B,
            scale: 2.0,
        };
        assert_eq!(tex.sample(Vec2::new(0.1, 0.1), Vec3::ZERO), A);
        assert_eq!(tex.sample(Vec2::new(0.6, 0.1), Vec3::ZERO), B);
        assert_eq!(tex.sample(Vec2::new(0.6, 0.6), Vec3::ZERO), A);
    }

    #[test]
    fn checker_keeps_alternating_for_negative_uv() {
        // planes give unbounded uv, so the pattern can't break at 0
        let tex = Texture::Checker {
            even: A,
            odd: B,
            scale: 1.0,
        };
        assert_eq!(tex.sample(Vec2::new(-0.5, 0.5), Vec3::ZERO), B);
        assert_eq!(tex.sample(Vec2::new(-1.5, 0.5), Vec3::ZERO), A);
        assert_eq!(tex.sample(Vec2::new(-2.5, 0.5), Vec3::ZERO), B);
    }

    #[test]
    fn solid_checker_uses_the_point_not_uv() {
        let tex = Texture::SolidChecker {
            even: A,
            odd: B,
            scale: 1.0,
        };
        assert_eq!(tex.sample(Vec2::ZERO, Vec3::splat(0.5)), A);
        assert_eq!(tex.sample(Vec2::ZERO, Vec3::new(1.5, 0.5, 0.5)), B);
        assert_eq!(tex.sample(Vec2::ZERO, Vec3::new(-0.5, 0.5, 0.5)), B);
    }

    #[test]
    fn wrap_repeats_instead_of_mirroring() {
        assert_eq!(wrap(0.25), 0.25);
        assert_eq!(wrap(1.25), 0.25);
        assert_eq!(wrap(-0.25), 0.75);
        assert_eq!(wrap(-1.75), 0.25);
    }

    #[test]
    fn image_tiles_across_negative_uv() {
        // a 2x1 image: red on the left half of u, blue on the right
        let mut pixels = RgbImage::new(2, 1);
        pixels.put_pixel(0, 0, image::Rgb([255, 0, 0]));
        pixels.put_pixel(1, 0, image::Rgb([0, 0, 255]));
        let img = Image { pixels };

        assert_eq!(img.sample(Vec2::new(0.25, 0.5)), Color::rgb(255, 0, 0));
        assert_eq!(img.sample(Vec2::new(0.75, 0.5)), Color::rgb(0, 0, 255));
        // one tile to the left looks the same, not mirrored
        assert_eq!(img.sample(Vec2::new(-0.75, 0.5)), Color::rgb(255, 0, 0));
        assert_eq!(img.sample(Vec2::new(-0.25, 0.5)), Color::rgb(0, 0, 255));
    }

    #[test]
    fn image_v_zero_is_the_top_row() {
        // a 1x2 image: red on top, blue on the bottom
        let mut pixels = RgbImage::new(1, 2);
        pixels.put_pixel(0, 0, image::Rgb([255, 0, 0]));
        pixels.put_pixel(0, 1, image::Rgb([0, 0, 255]));
        let img = Image { pixels };

        assert_eq!(img.sample(Vec2::new(0.5, 0.25)), Color::rgb(255, 0, 0));
        assert_eq!(img.sample(Vec2::new(0.5, 0.75)), Color::rgb(0, 0, 255));
    }
}
