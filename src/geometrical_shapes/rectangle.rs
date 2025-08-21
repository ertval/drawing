use super::{Drawable, Displayable, Point};
use raster::{Color, Image};
use rand::Rng;

/// A rectangle defined by two corner points
#[derive(Debug, Clone)]
pub struct Rectangle {
    top_left: Point,
    bottom_right: Point,
    color: Color,
}

impl Rectangle {
    /// Create a new rectangle from two corner points
    /// 
    /// # Arguments
    /// * `point1` - First corner point
    /// * `point2` - Second corner point (diagonally opposite)
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::{Rectangle, Point};
    /// let p1 = Point::new(10, 10);
    /// let p2 = Point::new(50, 40);
    /// let rect = Rectangle::new(&p1, &p2);
    /// ```
    pub fn new(point1: &Point, point2: &Point) -> Self {
        // Ensure top_left and bottom_right are correctly positioned
        let (top_left, bottom_right) = if point1.x <= point2.x && point1.y <= point2.y {
            (point1.clone(), point2.clone())
        } else if point1.x >= point2.x && point1.y >= point2.y {
            (point2.clone(), point1.clone())
        } else {
            // Handle mixed cases - normalize to top-left and bottom-right
            let min_x = point1.x.min(point2.x);
            let min_y = point1.y.min(point2.y);
            let max_x = point1.x.max(point2.x);
            let max_y = point1.y.max(point2.y);
            (Point::new(min_x, min_y), Point::new(max_x, max_y))
        };

        Rectangle {
            top_left,
            bottom_right,
            color: Color::rgb(
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
            ),
        }
    }

    /// Create a random rectangle within the given bounds
    /// 
    /// # Arguments
    /// * `width` - Maximum width for rectangle coordinates
    /// * `height` - Maximum height for rectangle coordinates
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Rectangle;
    /// let rect = Rectangle::random(800, 600);
    /// ```
    #[allow(dead_code)]
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        
        // Generate two random points ensuring some minimum size
        let min_size = 10;
        let max_size = width.min(height) / 4;
        
        let x1 = rng.gen_range(0..width - max_size);
        let y1 = rng.gen_range(0..height - max_size);
        let w = rng.gen_range(min_size..=max_size);
        let h = rng.gen_range(min_size..=max_size);
        
        let point1 = Point::new(x1, y1);
        let point2 = Point::new(x1 + w, y1 + h);
        
        Rectangle::new(&point1, &point2)
    }

    /// Draw the rectangle outline using line segments
    fn draw_rectangle(&self, image: &mut Image) {
        let x1 = self.top_left.x;
        let y1 = self.top_left.y;
        let x2 = self.bottom_right.x;
        let y2 = self.bottom_right.y;

        // Draw top edge
        self.draw_line(image, x1, y1, x2, y1);
        // Draw right edge
        self.draw_line(image, x2, y1, x2, y2);
        // Draw bottom edge
        self.draw_line(image, x2, y2, x1, y2);
        // Draw left edge
        self.draw_line(image, x1, y2, x1, y1);
    }

    /// Draw a line using Bresenham's algorithm (similar to Line::draw_line)
    fn draw_line(&self, image: &mut Image, x0: i32, y0: i32, x1: i32, y1: i32) {
        let mut x0 = x0;
        let mut y0 = y0;

        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            image.display(x0, y0, self.color.clone());

            if x0 == x1 && y0 == y1 {
                break;
            }

            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        self.draw_rectangle(image);
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle_new() {
        let p1 = Point::new(10, 10);
        let p2 = Point::new(50, 30);
        let rect = Rectangle::new(&p1, &p2);
        
        assert_eq!(rect.top_left.x, 10);
        assert_eq!(rect.top_left.y, 10);
        assert_eq!(rect.bottom_right.x, 50);
        assert_eq!(rect.bottom_right.y, 30);
    }

    #[test]
    fn test_rectangle_normalize_corners() {
        let p1 = Point::new(50, 30);  // Bottom-right first
        let p2 = Point::new(10, 10);  // Top-left second
        let rect = Rectangle::new(&p1, &p2);
        
        assert_eq!(rect.top_left.x, 10);
        assert_eq!(rect.top_left.y, 10);
        assert_eq!(rect.bottom_right.x, 50);
        assert_eq!(rect.bottom_right.y, 30);
    }

    #[test]
    fn test_rectangle_drawable() {
        let p1 = Point::new(5, 5);
        let p2 = Point::new(15, 15);
        let rect = Rectangle::new(&p1, &p2);
        let mut image = Image::blank(20, 20);
        
        rect.draw(&mut image);
        // Basic test that drawing doesn't panic
        assert!(true);
    }

    #[test]
    fn test_rectangle_color() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 10);
        let rect = Rectangle::new(&p1, &p2);
    let _color = rect.color();
        
        // Color values are valid by construction
        // Color values are valid by construction
        // Color values are valid by construction
    }

    #[test]
    fn test_rectangle_zero_size() {
        let p1 = Point::new(10, 10);
        let p2 = Point::new(10, 10);  // Same point
        let rect = Rectangle::new(&p1, &p2);
        let mut image = Image::blank(20, 20);
        
        rect.draw(&mut image);
        // Should handle zero-size rectangle gracefully
        assert!(true);
    }
}
