use crate::color::Color;
use std::fs::File;
use std::io::BufWriter;

pub struct Film {
    width: u32,         // horizontal resolution, in pixels
    height: u32,        // vertical resolution, in pixels
    pixels: Vec<Color>, // row-major; (0, 0) is the top-left pixel
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self {
        assert!(
            width > 0 && height > 0,
            "film must be at least 1x1, got {width}x{height}"
        );
        let pixels = vec![Color::BLACK; width as usize * height as usize];
        Film {
            width,
            height,
            pixels,
        }
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        // without the x check, an x past the end of a row would silently write into the next row
        assert!(
            x < self.width && y < self.height,
            "pixel ({x}, {y}) is outside the {}x{} film",
            self.width,
            self.height
        );
        // index in usize so y * width can't overflow u32 on huge films
        let i = y as usize * self.width as usize + x as usize;
        self.pixels[i] = color;
    }

    pub fn save(&self, path: &str) {
        // lets go claudeee
        let buf: Vec<u8> = self.pixels.iter().flat_map(|c| c.to_rgb8()).collect();

        // i cant be bothered rn so just panic if the path is bad
        let file = File::create(path).unwrap();

        let mut encoder = png::Encoder::new(BufWriter::new(file), self.width, self.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);

        // again can't be bothered
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&buf).unwrap();
    }
}

// claude generated all of these
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::BufReader;
    use std::path::{Path, PathBuf};

    const RED: Color = Color::hex(0xff0000);
    const GREEN: Color = Color::hex(0x00ff00);
    const BLUE: Color = Color::hex(0x0000ff);

    // test images go in target/test-output so you can open them and look at them
    fn output_path(name: &str) -> PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-output");
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    // decode a png back into (width, height, rgb bytes)
    fn read_png(path: &Path) -> (u32, u32, Vec<u8>) {
        let file = BufReader::new(File::open(path).expect("png should have been written"));
        let mut reader = png::Decoder::new(file)
            .read_info()
            .expect("valid png header");
        let (width, height) = (reader.info().width, reader.info().height);

        let mut buf = vec![0u8; width as usize * height as usize * 3];
        let frame = reader.next_frame(&mut buf).expect("valid png data");
        assert_eq!(frame.color_type, png::ColorType::Rgb);
        assert_eq!(frame.bit_depth, png::BitDepth::Eight);

        (width, height, buf)
    }

    // pull one pixel out of the decoded bytes
    fn pixel_at(buf: &[u8], width: u32, x: u32, y: u32) -> Color {
        let i = (y * width + x) as usize * 3;
        Color::rgb(buf[i], buf[i + 1], buf[i + 2])
    }

    #[test]
    fn new_film_has_size_and_is_black() {
        let film = Film::new(1024, 768);
        assert_eq!(film.width(), 1024);
        assert_eq!(film.height(), 768);
        assert_eq!(film.pixels.len(), 1024 * 768);
        assert!(film.pixels.iter().all(|&c| c == Color::BLACK));
    }

    #[test]
    fn aspect_ratio() {
        assert!((Film::new(1024, 768).aspect() - 4.0 / 3.0).abs() < 1e-6);
        assert!((Film::new(1920, 1080).aspect() - 16.0 / 9.0).abs() < 1e-6);
    }

    #[test]
    fn set_pixel_is_row_major() {
        let mut film = Film::new(4, 3);
        film.set_pixel(3, 0, RED); // end of first row
        film.set_pixel(0, 1, GREEN); // start of second row
        film.set_pixel(2, 2, BLUE); // near the end

        assert_eq!(film.pixels[3], RED);
        assert_eq!(film.pixels[4], GREEN);
        assert_eq!(film.pixels[2 * 4 + 2], BLUE);
        assert_eq!(film.pixels[0], Color::BLACK); // untouched
    }

    #[test]
    fn set_pixel_overwrites() {
        let mut film = Film::new(2, 2);
        film.set_pixel(1, 1, RED);
        film.set_pixel(1, 1, BLUE);
        assert_eq!(film.pixels[3], BLUE);
    }

    #[test]
    #[should_panic(expected = "film must be at least 1x1")]
    fn new_rejects_zero_width() {
        Film::new(0, 768);
    }

    #[test]
    #[should_panic(expected = "film must be at least 1x1")]
    fn new_rejects_zero_height() {
        Film::new(1024, 0);
    }

    #[test]
    #[should_panic(expected = "pixel (0, 3) is outside the 4x3 film")]
    fn set_pixel_y_out_of_bounds_panics() {
        let mut film = Film::new(4, 3);
        film.set_pixel(0, 3, RED);
    }

    #[test]
    #[should_panic(expected = "pixel (4, 0) is outside the 4x3 film")]
    fn set_pixel_x_out_of_bounds_panics() {
        // (4, 0) used to land on (0, 1) instead of panicking
        let mut film = Film::new(4, 3);
        film.set_pixel(4, 0, RED);
    }

    #[test]
    fn saved_png_matches_film() {
        // a small film with a few scattered pixels, every byte should round trip
        let mut film = Film::new(5, 4);
        film.set_pixel(0, 0, RED);
        film.set_pixel(4, 0, GREEN);
        film.set_pixel(0, 3, BLUE);
        film.set_pixel(4, 3, Color::WHITE);
        film.set_pixel(2, 1, Color::rgb(12, 34, 56));

        let path = output_path("film_roundtrip.png");
        film.save(path.to_str().unwrap());
        let (width, height, buf) = read_png(&path);

        assert_eq!((width, height), (5, 4));
        for y in 0..height {
            for x in 0..width {
                let expected = film.pixels[(y * width + x) as usize];
                assert_eq!(pixel_at(&buf, width, x, y), expected, "pixel ({x}, {y})");
            }
        }
    }

    #[test]
    fn saved_png_orientation() {
        /*
         * four colored quadrants, (0, 0) is top-left:
         *   red   | green
         *   ------+------
         *   blue  | white
         * open target/test-output/film_quadrants.png to check it visually too
         */
        let (w, h) = (64, 48);
        let mut film = Film::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let color = match (x < w / 2, y < h / 2) {
                    (true, true) => RED,
                    (false, true) => GREEN,
                    (true, false) => BLUE,
                    (false, false) => Color::WHITE,
                };
                film.set_pixel(x, y, color);
            }
        }

        let path = output_path("film_quadrants.png");
        film.save(path.to_str().unwrap());
        let (width, height, buf) = read_png(&path);

        assert_eq!((width, height), (w, h));
        assert_eq!(pixel_at(&buf, width, 0, 0), RED);
        assert_eq!(pixel_at(&buf, width, w - 1, 0), GREEN);
        assert_eq!(pixel_at(&buf, width, 0, h - 1), BLUE);
        assert_eq!(pixel_at(&buf, width, w - 1, h - 1), Color::WHITE);
        // right on the boundaries
        assert_eq!(pixel_at(&buf, width, w / 2 - 1, h / 2 - 1), RED);
        assert_eq!(pixel_at(&buf, width, w / 2, h / 2 - 1), GREEN);
        assert_eq!(pixel_at(&buf, width, w / 2 - 1, h / 2), BLUE);
        assert_eq!(pixel_at(&buf, width, w / 2, h / 2), Color::WHITE);
    }

    #[test]
    fn saved_png_gradient() {
        // red increases left to right, green increases top to bottom, every pixel is unique
        let (w, h) = (256, 256);
        let mut film = Film::new(w, h);
        for y in 0..h {
            for x in 0..w {
                film.set_pixel(x, y, Color::rgb(x as u8, y as u8, 128));
            }
        }

        let path = output_path("film_gradient.png");
        film.save(path.to_str().unwrap());
        let (width, height, buf) = read_png(&path);

        assert_eq!((width, height), (w, h));
        for y in 0..h {
            for x in 0..w {
                assert_eq!(
                    pixel_at(&buf, width, x, y),
                    Color::rgb(x as u8, y as u8, 128)
                );
            }
        }
    }

    #[test]
    #[should_panic]
    fn save_to_missing_directory_panics() {
        let film = Film::new(2, 2);
        let path = output_path("does_not_exist").join("out.png");
        film.save(path.to_str().unwrap());
    }
}
