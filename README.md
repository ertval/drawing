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

# Run the program to generate image.png
cargo run

# Run tests
cargo test
```

## Project Structure

```
src/
├── main.rs                 # Main application entry point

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

## Generated Output

The program generates `image.png` containing:
- Random lines and points
- A rectangle at coordinates (150,150) to (50,50)
- A triangle with vertices at (500,500), (250,700), (700,800)  
- 49 random circles with varying sizes and positions
- **Bonus features**: 3 random pentagons + 1 fixed pentagon, 2 random 3D cubes + 1 fixed cube
