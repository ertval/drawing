use rand::Rng;
use raster::{Color, Image};

use crate::geometrical_shapes::helpers::{draw_circle_outline, random_i32_in_range};
use crate::geometrical_shapes::{Drawable, Point};

#[derive(Debug, Clone)]
pub struct Circle {
    center: Point,
    radius: i32,
    draw_color: Color,
}

impl Circle {
    pub fn new(center: &Point, radius: i32) -> Self {
        Self {
            center: *center,
            radius,
            draw_color: Color::rgb(255, 0, 255),
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();

        let (cx, cy) = random_i32_in_range(&mut rng, width, height);
        let r_hi = width.max(height).max(1);

        Self {
            center: Point::new(cx, cy),
            radius: rng.gen_range(1..=r_hi),
            draw_color: Color::rgb(
                rng.gen_range(0..=255),
                rng.gen_range(0..=255),
                rng.gen_range(0..=255),
            ),
        }
    }

    pub fn center(&self) -> &Point {
        &self.center
    }

    pub fn radius(&self) -> i32 {
        self.radius
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        draw_circle_outline(
            image,
            self.center.x(),
            self.center.y(),
            self.radius,
            self.color(),
        );
    }

    fn color(&self) -> Color {
        self.draw_color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_random_center_in_bounds() {
        let w = 200;
        let h = 300;

        for _ in 0..800 {
            let c = Circle::random(w, h);

            assert!(c.center().x() >= 0 && c.center().x() < w);
            assert!(c.center().y() >= 0 && c.center().y() < h);
            assert!(c.radius() > 0);
        }
    }

    #[test]
    fn circle_radius_zero_draws_center_pixel() {
        let c = Circle::new(&Point::new(2, 2), 0);
        let mut img = Image::blank(5, 5);

        c.draw(&mut img);

        let pixel = img.get_pixel(2, 2).unwrap();
        let expected = c.color();

        assert_eq!(pixel.r, expected.r);
    }
}