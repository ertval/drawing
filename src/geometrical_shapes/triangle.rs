use raster::{Color, Image};

use crate::geometrical_shapes::helpers::draw_line;
use crate::geometrical_shapes::{Drawable, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    a: Point,
    b: Point,
    c: Point,
}

impl Triangle {
    pub fn new(p1: &Point, p2: &Point, p3: &Point) -> Self {
        Self {
            a: *p1,
            b: *p2,
            c: *p3,
        }
    }

    pub fn a(&self) -> &Point {
        &self.a
    }

    pub fn b(&self) -> &Point {
        &self.b
    }

    pub fn c(&self) -> &Point {
        &self.c
    }
}

impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
        let color = self.color();

        draw_line(image, self.a.x(), self.a.y(), self.b.x(), self.b.y(), color.clone());
        draw_line(image, self.b.x(), self.b.y(), self.c.x(), self.c.y(), color.clone());
        draw_line(image, self.c.x(), self.c.y(), self.a.x(), self.a.y(), color);
    }

    fn color(&self) -> Color {
        Color::rgb(0, 255, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_new_stores_points_correctly() {
        let a = Point::new(1, 2);
        let b = Point::new(3, 4);
        let c = Point::new(5, 6);

        let triangle = Triangle::new(&a, &b, &c);

        assert_eq!(*triangle.a(), a);
        assert_eq!(*triangle.b(), b);
        assert_eq!(*triangle.c(), c);
    }

    #[test]
    fn triangle_with_same_points_draws_one_pixel() {
        let p = Point::new(3, 3);
        let triangle = Triangle::new(&p, &p, &p);
        let mut img = Image::blank(10, 10);

        triangle.draw(&mut img);

        let pixel = img.get_pixel(3, 3).unwrap();
        let expected = triangle.color();

        assert_eq!(pixel.r, expected.r);
        assert_eq!(pixel.g, expected.g);
        assert_eq!(pixel.b, expected.b);
    }
}