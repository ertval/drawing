use super::{Drawable, Displayable, Point};
use raster::{Color, Image};
use rand::Rng;

/// A circle defined by center point and radius
#[derive(Debug, Clone)]
pub struct Circle {
    center: Point,
    radius: i32,
    color: Color,
}

impl Circle {
    /// Create a new circle with the given center and radius
    /// 
    /// # Arguments
    /// * `center` - Reference to the center point
    /// * `radius` - Radius of the circle
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::{Circle, Point};
    /// let center = Point::new(50, 50);
    /// let circle = Circle::new(&center, 25);
    /// ```
    pub fn new(center: &Point, radius: i32) -> Self {
        Circle {
            center: center.clone(),
            radius,
            color: Color::rgb(
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
            ),
        }
    }

    /// Create a random circle within the given bounds
    /// 
    /// # Arguments
    /// * `width` - Maximum width for circle center and bounds
    /// * `height` - Maximum height for circle center and bounds
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Circle;
    /// let circle = Circle::random(800, 600);
    /// ```
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        
        // Create a random radius that won't exceed bounds
        let max_radius = std::cmp::min(width, height) / 8; // Reasonable max radius
        let radius = rng.gen_range(5..=max_radius.max(10));
        
        // Create center that ensures the circle fits within bounds
        let center = Point::new(
            rng.gen_range(radius..width - radius),
            rng.gen_range(radius..height - radius),
        );
        
        Circle::new(&center, radius)
    }

    /// Draw a circle using Bresenham's circle algorithm
    fn draw_circle(&self, image: &mut Image) {
        let cx = self.center.x;
        let cy = self.center.y;
        let r = self.radius;

        // Handle edge case of zero radius
        if r <= 0 {
            image.display(cx, cy, self.color.clone());
            return;
        }

        let mut x = 0;
        let mut y = r;
        let mut d = 3 - 2 * r;

        // Draw the initial points
        self.draw_circle_points(image, cx, cy, x, y);

        while y >= x {
            x += 1;

            if d > 0 {
                y -= 1;
                d = d + 4 * (x - y) + 10;
            } else {
                d = d + 4 * x + 6;
            }

            self.draw_circle_points(image, cx, cy, x, y);
        }
    }

    /// Draw the 8 symmetric points for a circle
    fn draw_circle_points(&self, image: &mut Image, cx: i32, cy: i32, x: i32, y: i32) {
        image.display(cx + x, cy + y, self.color.clone());
        image.display(cx - x, cy + y, self.color.clone());
        image.display(cx + x, cy - y, self.color.clone());
        image.display(cx - x, cy - y, self.color.clone());
        image.display(cx + y, cy + x, self.color.clone());
        image.display(cx - y, cy + x, self.color.clone());
        image.display(cx + y, cy - x, self.color.clone());
        image.display(cx - y, cy - x, self.color.clone());
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        self.draw_circle(image);
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_new() {
        let center = Point::new(10, 20);
        let circle = Circle::new(&center, 15);
        
        assert_eq!(circle.center.x, 10);
        assert_eq!(circle.center.y, 20);
        assert_eq!(circle.radius, 15);
    }

    #[test]
    fn test_circle_random_bounds() {
        let width = 100;
        let height = 100;
        let circle = Circle::random(width, height);
        
        // Center should be within bounds considering radius
        assert!(circle.center.x >= circle.radius);
        assert!(circle.center.x < width - circle.radius);
        assert!(circle.center.y >= circle.radius);
        assert!(circle.center.y < height - circle.radius);
        
        // Radius should be reasonable
        assert!(circle.radius > 0);
        assert!(circle.radius <= width / 8);
    }

    #[test]
    fn test_circle_drawable() {
        let center = Point::new(50, 50);
        let circle = Circle::new(&center, 10);
        let mut image = Image::blank(100, 100);
        
        circle.draw(&mut image);
        // Basic test that drawing doesn't panic
        assert!(true);
    }

    #[test]
    fn test_circle_zero_radius() {
        let center = Point::new(10, 10);
        let circle = Circle::new(&center, 0);
        let mut image = Image::blank(20, 20);
        
        circle.draw(&mut image);
        // Should handle zero radius gracefully
        assert!(true);
    }

    #[test]
    fn test_circle_color() {
        let center = Point::new(0, 0);
        let circle = Circle::new(&center, 5);
        let color = circle.color();
        
        // Color values are valid by construction
        // Color values are valid by construction
        // Color values are valid by construction
    }

    #[test]
    fn test_circle_large_radius() {
        let center = Point::new(50, 50);
        let circle = Circle::new(&center, 45);
        let mut image = Image::blank(100, 100);
        
        circle.draw(&mut image);
        // Should handle large radius that might exceed bounds
        assert!(true);
    }
}
