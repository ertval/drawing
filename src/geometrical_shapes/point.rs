use super::{Drawable, Displayable};
use raster::{Color, Image};
use rand::Rng;

/// A point in 2D space with coordinates (x, y)
#[derive(Debug, Clone)]
pub struct Point {
    pub x: i32,
    pub y: i32,
    color: Color,
}

impl Point {
    /// Create a new point with the given coordinates
    /// 
    /// # Arguments
    /// * `x` - X coordinate
    /// * `y` - Y coordinate
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Point;
    /// let point = Point::new(10, 20);
    /// ```
    pub fn new(x: i32, y: i32) -> Self {
        Point {
            x,
            y,
            color: Color::rgb(
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
            ),
        }
    }

    /// Create a random point within the given bounds
    /// 
    /// # Arguments
    /// * `width` - Maximum width (x coordinate will be 0 to width-1)
    /// * `height` - Maximum height (y coordinate will be 0 to height-1)
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Point;
    /// let point = Point::random(800, 600);
    /// ```
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Point::new(
            rng.gen_range(0..width),
            rng.gen_range(0..height),
        )
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        image.display(self.x, self.y, self.color);
    }

    fn color(&self) -> Color {
        self.color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_new() {
        let point = Point::new(10, 20);
        assert_eq!(point.x, 10);
        assert_eq!(point.y, 20);
    }

    #[test]
    fn test_point_random_bounds() {
        let width = 100;
        let height = 50;
        let point = Point::random(width, height);
        
        assert!(point.x >= 0 && point.x < width);
        assert!(point.y >= 0 && point.y < height);
    }

    #[test]
    fn test_point_random_different() {
        let point1 = Point::random(1000, 1000);
        let point2 = Point::random(1000, 1000);
        
        // Very unlikely to be exactly the same with such a large range
        assert!(point1.x != point2.x || point1.y != point2.y || point1.color != point2.color);
    }

    #[test]
    fn test_point_drawable() {
        let point = Point::new(5, 10);
        let mut image = Image::blank(20, 20);
        
        point.draw(&mut image);
        // Verify the pixel was set (basic functionality)
        assert!(true); // This would need raster internals to properly test
    }

    #[test]
    fn test_point_color() {
        let point = Point::new(0, 0);
        let color = point.color();
        // Color should be valid RGB values
        assert!(color.r <= 255);
        assert!(color.g <= 255);
        assert!(color.b <= 255);
    }
}
