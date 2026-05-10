//! Geometrical primitives and raster drawing helpers.

use raster::{Color, Image};

mod helpers;

pub mod circle;
pub mod cube;
pub mod line;
pub mod pentagon;
pub mod point;
pub mod rectangle;
pub mod triangle;

pub use circle::Circle;
pub use cube::Cube;
pub use line::Line;
pub use pentagon::Pentagon;
pub use point::Point;
pub use rectangle::Rectangle;
pub use triangle::Triangle;

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}