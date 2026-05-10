use rand::thread_rng;
use raster::{Color, Image};

use crate::geometrical_shapes::helpers::random_i32_in_range;
use crate::geometrical_shapes::{Displayable, Drawable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = thread_rng();
        let (x, y) = random_i32_in_range(&mut rng, width, height);

        Self { x, y }
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        Displayable::display(image, self.x, self.y, self.color());
    }

    fn color(&self) -> Color {
        Color::rgb(255, 255, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_random_never_outside_dimensions() {
        let w = 1000;
        let h = 777;

        for _ in 0..800 {
            let p = Point::random(w, h);

            assert!(p.x() >= 0 && p.x() < w);
            assert!(p.y() >= 0 && p.y() < h);
        }
    }
}