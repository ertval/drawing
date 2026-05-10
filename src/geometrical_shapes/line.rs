use rand::thread_rng;
use raster::{Color, Image};

use crate::geometrical_shapes::helpers::{draw_line, random_i32_in_range};
use crate::geometrical_shapes::{Drawable, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    a: Point,
    b: Point,
}

impl Line {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self { a: *p1, b: *p2 }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = thread_rng();

        let (x0, y0) = random_i32_in_range(&mut rng, width, height);
        let (x1, y1) = random_i32_in_range(&mut rng, width, height);

        Self {
            a: Point::new(x0, y0),
            b: Point::new(x1, y1),
        }
    }

    pub fn a(&self) -> &Point {
        &self.a
    }

    pub fn b(&self) -> &Point {
        &self.b
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        draw_line(
            image,
            self.a.x(),
            self.a.y(),
            self.b.x(),
            self.b.y(),
            self.color(),
        );
    }

    fn color(&self) -> Color {
        Color::rgb(0, 255, 255)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_random_endpoints_in_bounds() {
        let w = 640;
        let h = 480;

        for _ in 0..800 {
            let line = Line::random(w, h);

            assert!(line.a().x() >= 0 && line.a().x() < w);
            assert!(line.a().y() >= 0 && line.a().y() < h);
            assert!(line.b().x() >= 0 && line.b().x() < w);
            assert!(line.b().y() >= 0 && line.b().y() < h);
        }
    }

    #[test]
    fn line_same_coordinates_draws_one_visible_pixel() {
        let p = Point::new(3, 4);
        let line = Line::new(&p, &p);
        let mut img = Image::blank(10, 10);

        line.draw(&mut img);

        let pixel = img.get_pixel(3, 4).unwrap();
        let expected = line.color();

        assert_eq!(pixel.r, expected.r);
        assert_eq!(pixel.g, expected.g);
        assert_eq!(pixel.b, expected.b);
    }
}