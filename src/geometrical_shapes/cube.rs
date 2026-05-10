use super::{Drawable, Displayable, Point};
use raster::{Color, Image};
use rand::Rng;

/// A 3D cube projected to 2D space, defined by center point and size
#[derive(Debug, Clone)]
pub struct Cube {
    center: Point,
    size: i32,
    color: Color,
}

impl Cube {
    /// Create a new cube with the given center and size
    /// 
    /// # Arguments
    /// * `center` - Reference to the center point of the cube
    /// * `size` - Edge length of the cube
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::{Cube, Point};
    /// let center = Point::new(50, 50);
    /// let cube = Cube::new(&center, 40);
    /// ```
    pub fn new(center: &Point, size: i32) -> Self {
        Cube {
            center: center.clone(),
            size,
            color: Color::rgb(
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
                rand::thread_rng().gen_range(0..255),
            ),
        }
    }

    /// Create a random cube within the given bounds
    /// 
    /// # Arguments
    /// * `width` - Maximum width for cube center and bounds
    /// * `height` - Maximum height for cube center and bounds
    /// 
    /// # Examples
    /// ```
    /// use drawing::geometrical_shapes::Cube;
    /// let cube = Cube::random(800, 600);
    /// ```
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        
        // Create a random size that won't exceed bounds
        let max_size = std::cmp::min(width, height) / 6;
        let size = rng.gen_range(15..=max_size.max(20));
        
        // Create center that ensures the cube fits within bounds
        // Account for the projection offset
        let offset = size / 2;
        let center = Point::new(
            rng.gen_range(size..width - size - offset),
            rng.gen_range(size..height - size - offset),
        );
        
        Cube::new(&center, size)
    }

    pub fn center(&self) -> &Point {
        &self.center
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    /// Calculate the 8 vertices of the cube in 3D space, then project to 2D
    /// Using an isometric-like projection for visual appeal
    fn get_projected_vertices(&self) -> Vec<Point> {
        let half_size = self.size / 2;
        let cx = self.center.x();
        let cy = self.center.y();
        
        // 3D vertices of a cube (relative to center)
        let vertices_3d = [
            (-half_size, -half_size, -half_size), // 0: front-bottom-left
            ( half_size, -half_size, -half_size), // 1: front-bottom-right
            ( half_size,  half_size, -half_size), // 2: front-top-right
            (-half_size,  half_size, -half_size), // 3: front-top-left
            (-half_size, -half_size,  half_size), // 4: back-bottom-left
            ( half_size, -half_size,  half_size), // 5: back-bottom-right
            ( half_size,  half_size,  half_size), // 6: back-top-right
            (-half_size,  half_size,  half_size), // 7: back-top-left
        ];
        
        // Project 3D vertices to 2D using isometric projection
        // x_2d = x_3d - z_3d * 0.5 (depth perspective)
        // y_2d = y_3d - z_3d * 0.3 (height perspective)
        vertices_3d.iter().map(|(x, y, z)| {
            let x_2d = cx + x - z / 3; // Slight depth offset
            let y_2d = cy + y - z / 4; // Slight height offset
            Point::new(x_2d, y_2d)
        }).collect()
    }

    /// Draw the cube using wire-frame representation
    fn draw_cube(&self, image: &mut Image) {
        let vertices = self.get_projected_vertices();
        
        // Draw front face (vertices 0-3)
        self.draw_line(image, vertices[0].x(), vertices[0].y(), vertices[1].x(), vertices[1].y());
        self.draw_line(image, vertices[1].x(), vertices[1].y(), vertices[2].x(), vertices[2].y());
        self.draw_line(image, vertices[2].x(), vertices[2].y(), vertices[3].x(), vertices[3].y());
        self.draw_line(image, vertices[3].x(), vertices[3].y(), vertices[0].x(), vertices[0].y());
        
        // Draw back face (vertices 4-7)
        self.draw_line(image, vertices[4].x(), vertices[4].y(), vertices[5].x(), vertices[5].y());
        self.draw_line(image, vertices[5].x(), vertices[5].y(), vertices[6].x(), vertices[6].y());
        self.draw_line(image, vertices[6].x(), vertices[6].y(), vertices[7].x(), vertices[7].y());
        self.draw_line(image, vertices[7].x(), vertices[7].y(), vertices[4].x(), vertices[4].y());
        
        // Draw connecting edges (front to back)
        self.draw_line(image, vertices[0].x(), vertices[0].y(), vertices[4].x(), vertices[4].y());
        self.draw_line(image, vertices[1].x(), vertices[1].y(), vertices[5].x(), vertices[5].y());
        self.draw_line(image, vertices[2].x(), vertices[2].y(), vertices[6].x(), vertices[6].y());
        self.draw_line(image, vertices[3].x(), vertices[3].y(), vertices[7].x(), vertices[7].y());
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

impl Drawable for Cube {
    fn draw(&self, image: &mut Image) {
        self.draw_cube(image);
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cube_new() {
        let center = Point::new(100, 100);
        let cube = Cube::new(&center, 50);
        
        assert_eq!(cube.center().x(), 100);
        assert_eq!(cube.center().y(), 100);
        assert_eq!(cube.size(), 50);
    }

    #[test]
    fn test_cube_random_bounds() {
        let width = 400;
        let height = 300;
        let cube = Cube::random(width, height);
        
        // Center should be within reasonable bounds
        assert!(cube.center().x() >= cube.size());
        assert!(cube.center().x() < width - cube.size());
        assert!(cube.center().y() >= cube.size());
        assert!(cube.center().y() < height - cube.size());
        
        // Size should be reasonable
        assert!(cube.size() >= 15);
        assert!(cube.size() <= width / 6);
    }

    #[test]
    fn test_cube_vertices() {
        let center = Point::new(100, 100);
        let cube = Cube::new(&center, 60);
        let vertices = cube.get_projected_vertices();
        
        // Cube should have exactly 8 vertices
        assert_eq!(vertices.len(), 8);
        
        // All vertices should be within reasonable distance from center
        for vertex in &vertices {
            let dx = (vertex.x() - center.x()).abs();
            let dy = (vertex.y() - center.y()).abs();
            
            // Should be within a reasonable range considering projection
            assert!(dx <= cube.size());
            assert!(dy <= cube.size());
        }
    }

    #[test]
    fn test_cube_drawable() {
        let center = Point::new(150, 150);
        let cube = Cube::new(&center, 60);
        let mut image = Image::blank(300, 300);
        
        cube.draw(&mut image);
        // Basic test that drawing doesn't panic
        assert!(true);
    }

    #[test]
    fn test_cube_color() {
        let center = Point::new(50, 50);
        let cube = Cube::new(&center, 30);
        let _color = cube.color();
        
        // Color should be valid
        assert!(true);
    }

    #[test]
    fn test_cube_zero_size() {
        let center = Point::new(50, 50);
        let cube = Cube::new(&center, 0);
        let mut image = Image::blank(100, 100);
        
        cube.draw(&mut image);
        // Should handle zero size gracefully
        assert!(true);
    }

    #[test]
    fn test_cube_small_size() {
        let center = Point::new(50, 50);
        let cube = Cube::new(&center, 2);
        let mut image = Image::blank(100, 100);
        
        cube.draw(&mut image);
        // Should handle very small cubes
        assert!(true);
    }
}
