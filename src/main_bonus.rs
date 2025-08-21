mod geometrical_shapes;

use geometrical_shapes as gs;
use gs::{Displayable, Drawable};
use raster::{Color, Image};

fn main() {
    println!("Drawing Module - Bonus Features Demo");
    println!("Creating image with 100 random shapes including bonus ones...");
    
    let mut image = Image::blank(1000, 1000);
    
    // Generate 100 random shapes of all types
    use rand::Rng;
    let mut rng = rand::thread_rng();
    
    println!("Drawing 100 random shapes...");
    for i in 0..100 {
        match rng.gen_range(0..7) {
            0 => gs::Point::random(image.width, image.height).draw(&mut image),
            1 => gs::Line::random(image.width, image.height).draw(&mut image),
            2 => gs::Circle::random(image.width, image.height).draw(&mut image),
            3 => gs::Rectangle::random(image.width, image.height).draw(&mut image),
            4 => gs::Triangle::random(image.width, image.height).draw(&mut image),
            5 => gs::Pentagon::random(image.width, image.height).draw(&mut image),
            6 => gs::Cube::random(image.width, image.height).draw(&mut image),
            _ => unreachable!(),
        }
        
        if (i + 1) % 20 == 0 {
            println!("  Drawn {} shapes...", i + 1);
        }
    }

    // Add text in the middle of the image using simple pixel drawing
    draw_text(&mut image, "BONUS SHAPES", 420, 480, Color::white());
    draw_text(&mut image, "100 RANDOM", 430, 500, Color::white());
    draw_text(&mut image, "GEOMETRIES", 430, 520, Color::white());

    // Save the image with bonus filename
    raster::save(&image, "bonus.png").unwrap();
    println!("Bonus image with 100 random shapes saved as 'bonus.png'");
}

// Simple text rendering function using pixel art
fn draw_text(image: &mut Image, text: &str, start_x: i32, start_y: i32, color: Color) {
    let char_width = 8;
    
    for (i, ch) in text.chars().enumerate() {
        let x_offset = start_x + (i as i32 * char_width);
        draw_char(image, ch, x_offset, start_y, color.clone());
    }
}

// Simple character rendering (basic pixel font)
fn draw_char(image: &mut Image, ch: char, x: i32, y: i32, color: Color) {
    // Simple 8x12 pixel font for basic characters
    let pattern = match ch {
        'A' => [
            0b00111000,
            0b01000100,
            0b10000010,
            0b10000010,
            0b10000010,
            0b11111110,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b00000000,
            0b00000000,
        ],
        'B' => [
            0b11111100,
            0b10000010,
            0b10000010,
            0b10000010,
            0b11111100,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b11111100,
            0b00000000,
            0b00000000,
        ],
        'E' => [
            0b11111110,
            0b10000000,
            0b10000000,
            0b10000000,
            0b11111100,
            0b10000000,
            0b10000000,
            0b10000000,
            0b10000000,
            0b11111110,
            0b00000000,
            0b00000000,
        ],
        'G' => [
            0b01111100,
            0b10000010,
            0b10000000,
            0b10000000,
            0b10001110,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b01111100,
            0b00000000,
            0b00000000,
        ],
        'H' => [
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b11111110,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b00000000,
            0b00000000,
        ],
        'I' => [
            0b01111100,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b01111100,
            0b00000000,
            0b00000000,
        ],
        'M' => [
            0b10000010,
            0b11000110,
            0b10101010,
            0b10010010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b00000000,
            0b00000000,
        ],
        'N' => [
            0b10000010,
            0b11000010,
            0b10100010,
            0b10010010,
            0b10001010,
            0b10000110,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b00000000,
            0b00000000,
        ],
        'O' => [
            0b01111100,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b01111100,
            0b00000000,
            0b00000000,
        ],
        'R' => [
            0b11111100,
            0b10000010,
            0b10000010,
            0b10000010,
            0b11111100,
            0b10100000,
            0b10010000,
            0b10001000,
            0b10000100,
            0b10000010,
            0b00000000,
            0b00000000,
        ],
        'S' => [
            0b01111100,
            0b10000010,
            0b10000000,
            0b10000000,
            0b01111100,
            0b00000010,
            0b00000010,
            0b00000010,
            0b10000010,
            0b01111100,
            0b00000000,
            0b00000000,
        ],
        'T' => [
            0b11111110,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00000000,
            0b00000000,
        ],
        'U' => [
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b01111100,
            0b00000000,
            0b00000000,
        ],
        '0' => [
            0b01111100,
            0b10000010,
            0b10000110,
            0b10001010,
            0b10010010,
            0b10100010,
            0b11000010,
            0b10000010,
            0b10000010,
            0b01111100,
            0b00000000,
            0b00000000,
        ],
        '1' => [
            0b00010000,
            0b00110000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b00010000,
            0b01111100,
            0b00000000,
            0b00000000,
        ],
        ' ' => [0; 12], // Space character
        _ => [
            0b11111110,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b10000010,
            0b11111110,
            0b00000000,
            0b00000000,
        ], // Default rectangle for unknown chars
    };

    for (row, &byte) in pattern.iter().enumerate() {
        for bit in 0..8 {
            if (byte >> (7 - bit)) & 1 == 1 {
                image.display(x + bit, y + row as i32, color.clone());
            }
        }
    }
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}
