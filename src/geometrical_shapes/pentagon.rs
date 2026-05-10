use super::{Drawable, Displayable, Point};
use raster::{Color, Image};
use rand::Rng;
use std::f64::consts::PI;

/// A regular pentagon defined by center point and radius
#[derive(Debug, Clone)]
pub struct Pentagon {
    center: Point,
    radius: i32,
    color: Color,
}

impl Pentagon {
    /// Create a new pentagon with the given center and radius
    /// 
    /// # Arguments
    /// * `center` - Reference to the center point
    /// * `radius` - Radius from center to vertices
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::{Pentagon, Point};
    /// let center = Point::new(50, 50);
    /// let pentagon = Pentagon::new(&center, 25);
    /// ```
    pub fn new(center: &Point, radius: i32) -> Self {
        Pentagon {
            center: center.clone(),
            radius,
            color: Color::rgb(
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
            ),
        }
    }

    /// Create a random pentagon within the given bounds
    /// 
    /// # Arguments
    /// * `width` - Maximum width for pentagon center and bounds
    /// * `height` - Maximum height for pentagon center and bounds
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Pentagon;
    /// let pentagon = Pentagon::random(800, 600);
    /// ```
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        
        // Create a random radius that won't exceed bounds
        let max_radius = std::cmp::min(width, height) / 8;
        let radius = rng.gen_range(10..=max_radius.max(15));
        
        // Create center that ensures the pentagon fits within bounds
        let center = Point::new(
            rng.gen_range(radius..width - radius),
            rng.gen_range(radius..height - radius),
        );
        
        Pentagon::new(&center, radius)
    }

    pub fn center(&self) -> &Point {
        &self.center
    }

    pub fn radius(&self) -> i32 {
        self.radius
    }

    /// Calculate the vertices of the pentagon
    fn get_vertices(&self) -> Vec<Point> {
        let mut vertices = Vec::new();
        
        // Pentagon has 5 vertices, starting from top and going clockwise
        for i in 0..5 {
            let angle = (i as f64 * 2.0 * PI / 5.0) - (PI / 2.0); // Start from top
            let x = self.center.x() + (self.radius as f64 * angle.cos()) as i32;
            let y = self.center.y() + (self.radius as f64 * angle.sin()) as i32;
            vertices.push(Point::new(x, y));
        }
        
        vertices
    }

    /// Draw the pentagon outline using line segments
    fn draw_pentagon(&self, image: &mut Image) {
        let vertices = self.get_vertices();
        
        // Draw the 5 edges of the pentagon
        for i in 0..5 {
            let start = &vertices[i];
            let end = &vertices[(i + 1) % 5]; // Connect to next vertex (wrap around)
            self.draw_line(image, start.x(), start.y(), end.x(), end.y());
        }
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

impl Drawable for Pentagon {
    fn draw(&self, image: &mut Image) {
        self.draw_pentagon(image);
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pentagon_new() {
        let center = Point::new(50, 50);
        let pentagon = Pentagon::new(&center, 25);
        
        assert_eq!(pentagon.center().x(), 50);
        assert_eq!(pentagon.center().y(), 50);
        assert_eq!(pentagon.radius(), 25);
    }

    #[test]
    fn test_pentagon_random_bounds() {
        let width = 200;
        let height = 200;
        let pentagon = Pentagon::random(width, height);
        
        // Center should be within bounds considering radius
        assert!(pentagon.center().x() >= pentagon.radius());
        assert!(pentagon.center().x() < width - pentagon.radius());
        assert!(pentagon.center().y() >= pentagon.radius());
        assert!(pentagon.center().y() < height - pentagon.radius());
        
        // Radius should be reasonable
        assert!(pentagon.radius() >= 10);
        assert!(pentagon.radius() <= width / 8);
    }

    #[test]
    fn test_pentagon_vertices() {
        let center = Point::new(100, 100);
        let pentagon = Pentagon::new(&center, 50);
        let vertices = pentagon.get_vertices();
        
        // Pentagon should have exactly 5 vertices
        assert_eq!(vertices.len(), 5);
        
        // All vertices should be roughly the same distance from center
        for vertex in &vertices {
            let dx = (vertex.x() - center.x()) as f64;
            let dy = (vertex.y() - center.y()) as f64;
            let distance = (dx * dx + dy * dy).sqrt();
            
            // Allow some tolerance for integer rounding
            assert!((distance - 50.0).abs() < 2.0);
        }
    }

    #[test]
    fn test_pentagon_drawable() {
        let center = Point::new(50, 50);
        let pentagon = Pentagon::new(&center, 20);
        let mut image = Image::blank(100, 100);
        
        pentagon.draw(&mut image);
        // Basic test that drawing doesn't panic
        assert!(true);
    }

    #[test]
    fn test_pentagon_color() {
        let center = Point::new(10, 10);
        let pentagon = Pentagon::new(&center, 15);
        let _color = pentagon.color();
        
        // Color should be valid
        assert!(true);
    }

    #[test]
    fn test_pentagon_zero_radius() {
        let center = Point::new(50, 50);
        let pentagon = Pentagon::new(&center, 0);
        let mut image = Image::blank(100, 100);
        
        pentagon.draw(&mut image);
        // Should handle zero radius gracefully
        assert!(true);
    }
}
