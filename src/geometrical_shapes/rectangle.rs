use raster::{Color, Image};

use crate::geometrical_shapes::helpers::draw_line;
use crate::geometrical_shapes::{Drawable, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self {
            top_left: Point::new(p1.x().min(p2.x()), p1.y().min(p2.y())),
            bottom_right: Point::new(p1.x().max(p2.x()), p1.y().max(p2.y())),
        }
    }

    pub fn top_left(&self) -> &Point {
        &self.top_left
    }

    pub fn bottom_right(&self) -> &Point {
        &self.bottom_right
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        let x1 = self.top_left.x();
        let y1 = self.top_left.y();
        let x2 = self.bottom_right.x();
        let y2 = self.bottom_right.y();
        let color = self.color();

        draw_line(image, x1, y1, x2, y1, color.clone());
        draw_line(image, x2, y1, x2, y2, color.clone());
        draw_line(image, x2, y2, x1, y2, color.clone());
        draw_line(image, x1, y2, x1, y1, color);
    }

    fn color(&self) -> Color {
        Color::rgb(255, 0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_initializes_correctly_with_reversed_points() {
        let rectangle = Rectangle::new(&Point::new(150, 150), &Point::new(50, 50));

        assert_eq!(*rectangle.top_left(), Point::new(50, 50));
        assert_eq!(*rectangle.bottom_right(), Point::new(150, 150));
    }

    #[test]
    fn rectangle_with_same_points_draws_one_pixel() {
        let p = Point::new(3, 3);
        let rectangle = Rectangle::new(&p, &p);
        let mut img = Image::blank(10, 10);

        rectangle.draw(&mut img);

        let pixel = img.get_pixel(3, 3).unwrap();
        let expected = rectangle.color();

        assert_eq!(pixel.r, expected.r);
        assert_eq!(pixel.g, expected.g);
        assert_eq!(pixel.b, expected.b);
    }
}