# Drawing Module - Rust

A Rust graphics library for creating geometrical shape drawings. This project implements various shapes (points, lines, circles, rectangles, triangles) that can be drawn to PNG images with randomized colors and positions.

## Features

- **Interface-driven architecture**: All shapes implement `Drawable` and `Displayable` traits
- **Geometric shapes**: Point, Line, Circle, Rectangle, Triangle
- **Bonus shapes**: Pentagon (regular 5-sided polygon), Cube (3D wireframe projection)
- **Random generation**: Create random shapes within canvas bounds
- **PNG output**: Generate 1000x1000 pixel images
- **Colorful rendering**: Random colors for visual variety
- **Mathematical accuracy**: Bresenham algorithms for lines/circles, proper geometric calculations

## Usage

```bash
# Build the project
cargo build

# Run the default binary to generate image.png
cargo run

# Run the bonus binary to generate bonus.png
cargo run --bin bonus

# Run tests
cargo test
```

### Run modes

- Default binary (`drawing`, runs `src/main.rs`):
    - Canvas: 1000×1000
    - Draws a random line and point, a specific rectangle and triangle, and 49 random circles
    - Also adds a few pentagons and cubes
    - Output: `image.png` in the repo root

- Bonus binary (`bonus`, runs `src/main_bonus.rs`):
    - Canvas: 1000×1000
    - Draws 100 random shapes across all types (Point, Line, Circle, Rectangle, Triangle, Pentagon, Cube)
    - Renders center text: "BONUS SHAPES", "100 RANDOM", "GEOMETRIES"
    - Output: `bonus.png` in the repo root

### Library API Usage

You can also use this crate as a library in your own projects:

```rust
use drawing::geometrical_shapes::*;
use raster::{Color, Image};

fn main() {
    // Create a 500x500 canvas
    let mut image = Image::blank(500, 500);
    
    // Create some shapes
    let center = Point::new(250, 250);
    let circle = Circle::new(&center, 50);
    
    let line = Line::new(
        &Point::new(50, 50), 
        &Point::new(450, 450)
    );
    
    let rectangle = Rectangle::new(
        &Point::new(100, 100),
        &Point::new(200, 200)
    );
    
    // Draw them to the image
    circle.draw(&mut image);
    line.draw(&mut image);
    rectangle.draw(&mut image);
    
    // Generate random shapes
    for _ in 0..10 {
        Circle::random(500, 500).draw(&mut image);
        Line::random(500, 500).draw(&mut image);
    }
    
    // Save the result
    raster::save(&image, "my_drawing.png").unwrap();
}
```

To use this library in your project, add it to your `Cargo.toml`:

```toml
[dependencies]
drawing = { path = "path/to/drawing" }
raster = "0.2.0"  # For Image type
```

## Project Structure

```
src/
├── main.rs                 # Main application entry point
├── main_bonus.rs           # Bonus application entry point

Note: this crate provides both a binary (the `main.rs` executable) and a library API
via `lib.rs` so the shapes and traits are available to integration tests and to other
crates that may depend on `drawing`.

├── geometrical_shapes/     # Shape implementations module
│   ├── mod.rs             # Module definition and traits
│   ├── point.rs           # Point implementation
│   ├── line.rs            # Line implementation
│   ├── circle.rs          # Circle implementation
│   ├── rectangle.rs       # Rectangle implementation
│   ├── triangle.rs        # Triangle implementation
│   ├── pentagon.rs        # Pentagon implementation (bonus)
│   └── cube.rs            # 3D Cube implementation (bonus)
├── tests/
│   └── integration_tests.rs # Integration tests for audit requirements
└── Cargo.toml             # Project configuration and dependencies
```

Notes:
- `Cargo.toml` defines two binaries: `drawing` (default-run) and `bonus`. Use `cargo run` for the default and `cargo run --bin bonus` for the bonus.

## Architecture

### Core Traits

- **`Drawable`**: Provides `draw()` and `color()` methods for shape rendering
- **`Displayable`**: Provides `display(x, y, color)` method for pixel manipulation

### Shape Implementations

Each shape provides:
- `new()` constructor with shape-specific parameters
- `random()` method (for Point, Line, Circle)
- Proper drawing algorithms using mathematical approaches

## Requirements

This project fulfills the Zone01 drawing module requirements:
- Creates geometrical shapes with proper trait implementations
- Generates PNG images with diverse shape collections
- Uses test-driven development practices
- Maintains clean, modular code architecture

### Known Issues

- A future-compatibility warning may appear from `bitflags v0.7.0` (transitive dependency). This doesn't affect functionality and will be resolved when the `raster` crate updates its PNG dependency.

## Generated Output

Default binary generates `image.png` containing:
- Random lines and points
- A rectangle at coordinates (150,150) to (50,50)
- A triangle with vertices at (500,500), (250,700), (700,800)  
- 49 random circles with varying sizes and positions
- **Bonus features**: 3 random pentagons + 1 fixed pentagon, 2 random 3D cubes + 1 fixed cube

Bonus binary generates `bonus.png` containing:
- 100 random shapes across all available types
- White pixel-art text in the middle: "BONUS SHAPES", "100 RANDOM", "GEOMETRIES"
