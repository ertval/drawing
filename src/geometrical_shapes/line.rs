use super::{Drawable, Displayable, Point};
use raster::{Color, Image};
use rand::Rng;

/// A line segment between two points
#[derive(Debug, Clone)]
pub struct Line {
    start: Point,
    end: Point,
    color: Color,
}

impl Line {
    /// Create a new line between two points
    /// 
    /// # Arguments
    /// * `start` - Reference to the starting point
    /// * `end` - Reference to the ending point
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::{Line, Point};
    /// let start = Point::new(0, 0);
    /// let end = Point::new(10, 10);
    /// let line = Line::new(&start, &end);
    /// ```
    pub fn new(start: &Point, end: &Point) -> Self {
        Line {
            start: start.clone(),
            end: end.clone(),
            color: Color::rgb(
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
            ),
        }
    }

    /// Create a random line within the given bounds
    /// 
    /// # Arguments
    /// * `width` - Maximum width for line endpoints
    /// * `height` - Maximum height for line endpoints
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Line;
    /// let line = Line::random(800, 600);
    /// ```
    pub fn random(width: i32, height: i32) -> Self {
        let start = Point::random(width, height);
        let end = Point::random(width, height);
        Line::new(&start, &end)
    }

    /// Draw a line using Bresenham's line algorithm
    fn draw_line(&self, image: &mut Image) {
        let mut x0 = self.start.x;
        let mut y0 = self.start.y;
        let x1 = self.end.x;
        let y1 = self.end.y;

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

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        self.draw_line(image);
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_new() {
        let start = Point::new(0, 0);
        let end = Point::new(10, 10);
        let line = Line::new(&start, &end);
        
        assert_eq!(line.start.x, 0);
        assert_eq!(line.start.y, 0);
        assert_eq!(line.end.x, 10);
        assert_eq!(line.end.y, 10);
    }

    #[test]
    fn test_line_random_bounds() {
        let width = 100;
        let height = 50;
        let line = Line::random(width, height);
        
        assert!(line.start.x >= 0 && line.start.x < width);
        assert!(line.start.y >= 0 && line.start.y < height);
        assert!(line.end.x >= 0 && line.end.x < width);
        assert!(line.end.y >= 0 && line.end.y < height);
    }

    #[test]
    fn test_line_drawable() {
        let start = Point::new(5, 5);
        let end = Point::new(15, 15);
        let line = Line::new(&start, &end);
        let mut image = Image::blank(20, 20);
        
        line.draw(&mut image);
        // Basic test that drawing doesn't panic
        assert!(true);
    }

    #[test]
    fn test_line_color() {
        let start = Point::new(0, 0);
        let end = Point::new(1, 1);
        let line = Line::new(&start, &end);
        let color = line.color();
        
        assert!(color.r <= 255);
        assert!(color.g <= 255);
        assert!(color.b <= 255);
    }

    #[test]
    fn test_line_horizontal() {
        let start = Point::new(0, 5);
        let end = Point::new(10, 5);
        let line = Line::new(&start, &end);
        let mut image = Image::blank(20, 20);
        
        line.draw(&mut image);
        // Test doesn't panic for horizontal lines
        assert!(true);
    }

    #[test]
    fn test_line_vertical() {
        let start = Point::new(5, 0);
        let end = Point::new(5, 10);
        let line = Line::new(&start, &end);
        let mut image = Image::blank(20, 20);
        
        line.draw(&mut image);
        // Test doesn't panic for vertical lines
        assert!(true);
    }
}
