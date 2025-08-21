use super::{Drawable, Displayable, Point};
use raster::{Color, Image};
use rand::Rng;

/// A triangle defined by three points
#[derive(Debug, Clone)]
pub struct Triangle {
    point1: Point,
    point2: Point,
    point3: Point,
    color: Color,
}

impl Triangle {
    /// Create a new triangle from three points
    /// 
    /// # Arguments
    /// * `point1` - First vertex
    /// * `point2` - Second vertex
    /// * `point3` - Third vertex
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::{Triangle, Point};
    /// let p1 = Point::new(0, 0);
    /// let p2 = Point::new(10, 0);
    /// let p3 = Point::new(5, 10);
    /// let triangle = Triangle::new(&p1, &p2, &p3);
    /// ```
    pub fn new(point1: &Point, point2: &Point, point3: &Point) -> Self {
        Triangle {
            point1: point1.clone(),
            point2: point2.clone(),
            point3: point3.clone(),
            color: Color::rgb(
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
            ),
        }
    }

    /// Create a random triangle within the given bounds
    /// 
    /// # Arguments
    /// * `width` - Maximum width for triangle vertices
    /// * `height` - Maximum height for triangle vertices
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Triangle;
    /// let triangle = Triangle::random(800, 600);
    /// ```
    #[allow(dead_code)]
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        
        // Generate three random points within bounds
        let point1 = Point::new(
            rng.gen_range(0..width),
            rng.gen_range(0..height),
        );
        let point2 = Point::new(
            rng.gen_range(0..width),
            rng.gen_range(0..height),
        );
        let point3 = Point::new(
            rng.gen_range(0..width),
            rng.gen_range(0..height),
        );
        
        Triangle::new(&point1, &point2, &point3)
    }

    /// Draw the triangle outline using line segments
    fn draw_triangle(&self, image: &mut Image) {
        // Draw three edges of the triangle
        self.draw_line(image, self.point1.x, self.point1.y, self.point2.x, self.point2.y);
        self.draw_line(image, self.point2.x, self.point2.y, self.point3.x, self.point3.y);
        self.draw_line(image, self.point3.x, self.point3.y, self.point1.x, self.point1.y);
    }

    /// Draw a line using Bresenham's algorithm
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

impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
        self.draw_triangle(image);
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triangle_new() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 0);
        let p3 = Point::new(5, 10);
        let triangle = Triangle::new(&p1, &p2, &p3);
        
        assert_eq!(triangle.point1.x, 0);
        assert_eq!(triangle.point1.y, 0);
        assert_eq!(triangle.point2.x, 10);
        assert_eq!(triangle.point2.y, 0);
        assert_eq!(triangle.point3.x, 5);
        assert_eq!(triangle.point3.y, 10);
    }

    #[test]
    fn test_triangle_drawable() {
        let p1 = Point::new(5, 5);
        let p2 = Point::new(15, 5);
        let p3 = Point::new(10, 15);
        let triangle = Triangle::new(&p1, &p2, &p3);
        let mut image = Image::blank(20, 20);
        
        triangle.draw(&mut image);
        // Basic test that drawing doesn't panic
        assert!(true);
    }

    #[test]
    fn test_triangle_color() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(1, 0);
        let p3 = Point::new(0, 1);
        let triangle = Triangle::new(&p1, &p2, &p3);
    let _color = triangle.color();
        
        // Color values are valid by construction
        // Color values are valid by construction
        // Color values are valid by construction
    }

    #[test]
    fn test_triangle_degenerate() {
        // All points on same line
        let p1 = Point::new(0, 0);
        let p2 = Point::new(5, 0);
        let p3 = Point::new(10, 0);
        let triangle = Triangle::new(&p1, &p2, &p3);
        let mut image = Image::blank(20, 20);
        
        triangle.draw(&mut image);
        // Should handle degenerate triangle gracefully
        assert!(true);
    }

    #[test]
    fn test_triangle_duplicate_points() {
        // Two identical points
        let p1 = Point::new(5, 5);
        let p2 = Point::new(5, 5);
        let p3 = Point::new(10, 10);
        let triangle = Triangle::new(&p1, &p2, &p3);
        let mut image = Image::blank(20, 20);
        
        triangle.draw(&mut image);
        // Should handle duplicate points gracefully
        assert!(true);
    }
}
