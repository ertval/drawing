use raster::{Color, Image};

/// Trait for objects that can be drawn to an image
pub trait Drawable {
    /// Draw the shape onto the provided image
    fn draw(&self, image: &mut Image);
    /// Get the color of the shape
    #[allow(dead_code)]
    fn color(&self) -> Color;
}

/// Trait for objects that can display pixels at specific coordinates
pub trait Displayable {
    /// Display a pixel at the given coordinates with the specified color
    fn display(&mut self, x: i32, y: i32, color: Color);
}

// Shape modules
pub mod point;
pub mod line;
pub mod circle;
pub mod rectangle;
pub mod triangle;

// Bonus shapes
pub mod pentagon;
pub mod cube;

// Re-export all shapes for convenient access
pub use point::Point;
pub use line::Line;
pub use circle::Circle;
pub use rectangle::Rectangle;
pub use triangle::Triangle;
pub use pentagon::Pentagon;
pub use cube::Cube;
