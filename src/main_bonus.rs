mod geometrical_shapes;

use geometrical_shapes as gs;
use gs::{Displayable, Drawable};
use raster::{Color, Image};

fn main() {
    println!("Drawing Module - Bonus Features Demo");
    println!("Creating image with Pentagon and Cube shapes...");
    
    let mut image = Image::blank(1000, 1000);

    // Original required shapes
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

    // Bonus features: Pentagon and Cube
    println!("Adding bonus shapes:");
    
    // Draw several pentagons
    println!("- Drawing pentagons...");
    for _ in 0..5 {
        gs::Pentagon::random(image.width, image.height).draw(&mut image);
    }
    
    // Draw specific pentagon
    let center_pentagon = gs::Point::new(200, 200);
    let pentagon = gs::Pentagon::new(&center_pentagon, 80);
    pentagon.draw(&mut image);
    
    // Draw several cubes
    println!("- Drawing 3D cubes...");
    for _ in 0..3 {
        gs::Cube::random(image.width, image.height).draw(&mut image);
    }
    
    // Draw specific cube
    let center_cube = gs::Point::new(800, 200);
    let cube = gs::Cube::new(&center_cube, 100);
    cube.draw(&mut image);

    // Save the image
    raster::save(&image, "image_bonus.png").unwrap();
    println!("Bonus features image saved as 'image_bonus.png'");
    
    // Also save the original required image
    let mut original_image = Image::blank(1000, 1000);
    
    gs::Line::random(original_image.width, original_image.height).draw(&mut original_image);
    gs::Point::random(original_image.width, original_image.height).draw(&mut original_image);

    let rectangle2 = gs::Rectangle::new(&gs::Point::new(150, 150), &gs::Point::new(50, 50));
    rectangle2.draw(&mut original_image);

    let triangle2 = gs::Triangle::new(
        &gs::Point::new(500, 500),
        &gs::Point::new(250, 700),
        &gs::Point::new(700, 800),
    );
    triangle2.draw(&mut original_image);

    for _ in 1..50 {
        gs::Circle::random(original_image.width, original_image.height).draw(&mut original_image);
    }
    
    raster::save(&original_image, "image.png").unwrap();
    println!("Original requirements image saved as 'image.png'");
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}
