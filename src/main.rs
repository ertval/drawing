mod geometrical_shapes;

use geometrical_shapes as gs;
use gs::{Displayable, Drawable};
use raster::{Color, Image};

fn main() {
    let mut image = Image::blank(1000, 1000);

    gs::Line::random(image.width, image.height).draw(&mut image);

    gs::Point::random(image.width, image.height).draw(&mut image);

    let rectangle = gs::Rectangle::new(&gs::Point::new(150, 150), &gs::Point::new(50, 50));
    rectangle.draw(&mut image);

    let triangle = gs::Triangle::new(
        &gs::Point::new(500, 500),
        &gs::Point::new(250, 700),
        &gs::Point::new(700, 800),
    );
    triangle.draw(&mut image);

    for _ in 1..50 {
        gs::Circle::random(image.width, image.height).draw(&mut image);
    }

    // Bonus features demonstration
    println!("Adding bonus shapes to the image:");
    
    // Add a few pentagons
    println!("- Adding pentagons...");
    for _ in 0..3 {
        gs::Pentagon::random(image.width, image.height).draw(&mut image);
    }
    
    // Add specific pentagon
    let pentagon_center = gs::Point::new(300, 300);
    let pentagon = gs::Pentagon::new(&pentagon_center, 60);
    pentagon.draw(&mut image);
    
    // Add a few 3D cubes
    println!("- Adding 3D cubes...");
    for _ in 0..2 {
        gs::Cube::random(image.width, image.height).draw(&mut image);
    }
    
    // Add specific cube
    let cube_center = gs::Point::new(750, 300);
    let cube = gs::Cube::new(&cube_center, 80);
    cube.draw(&mut image);

    raster::save(&image, "image.png").unwrap();
    println!("Image with bonus shapes saved as 'image.png'");
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}
