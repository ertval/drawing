# 🎨 Drawing with Rust

A lightweight, trait-based geometric drawing engine written in Rust. This project demonstrates clean architectural patterns using traits to decouple shape logic from the rendering backend.

---

## 📸 Overview

The **Drawing** project allows you to generate beautiful images composed of various geometric primitives. By leveraging the `raster` library and a custom trait-driven architecture, it provides a flexible way to draw and manipulate shapes.

### ✨ Key Features
- **Trait-Driven Design**: Uses `Drawable` and `Displayable` traits for maximum extensibility.
- **Geometric Primitives**: Support for Points, Lines, Triangles, Rectangles, and Circles.
- **Randomization**: Built-in support for generating random shapes with varied colors.
- **Clean Architecture**: Decoupled modules for logic and execution.

---

## 📂 Project Structure

```text
drawing/
├── 📄 Cargo.toml            # Project dependencies & metadata
├── 📂 src/
│   ├── 🦀 main.rs           # Binary entry & image composition
│   ├── 🦀 lib.rs            # Library entry point (exports module)
│   └── 📂 geometrical_shapes/ # Core logic & traits
│       ├── 🦀 mod.rs        # Module entry & trait definitions
│       ├── 🦀 point.rs      # Point primitive
│       ├── 🦀 line.rs       # Line primitive
│       ├── 🦀 triangle.rs   # Triangle primitive
│       ├── 🦀 rectangle.rs  # Rectangle primitive
│       ├── 🦀 circle.rs     # Circle primitive
│       ├── 🦀 pentagon.rs   # Pentagon (Bonus)
│       └── 🦀 cube.rs       # Cube (Bonus)
├── 📂 docs/
│   ├── 📄 requirements.md   # Project specifications
│   └── 📄 audit.md          # Quality assurance checklist
└── 📂 tests/
    ├── 🦀 integration_tests.rs # Core functionality tests
    └── 🦀 audit_tests.rs       # Automated audit verification
```

---

## 🛠️ Getting Started

### 🚀 How to Run
To generate the default `image.png`, simply run:
```bash
cargo run
```

### 🔨 How to Build
To compile the project and check for errors:
```bash
cargo build
```

### 🧪 How to Test

The project employs a two-tier testing strategy to ensure both technical correctness and requirement compliance:

1.  **Functional Testing** (`integration_tests.rs`): Verifies the core logic of shapes, trait implementations, and rendering consistency.
2.  **Audit Compliance** (`audit_tests.rs`): Directly maps to the questions in `docs/audit.md`, ensuring that all project deliverables meet the specified quality gates.

```bash
# Run all tests
cargo test

# Run specific audit verification
cargo test --test audit_tests
```

---

## 🏗️ Architecture

The project is structured as a **library-first** application. The core logic resides in `lib.rs`, which exports the `geometrical_shapes` module. This allows for clean integration testing and potential reuse by other binaries.

Each geometric primitive is isolated in its own file within the `geometrical_shapes/` directory, ensuring high maintainability and easy scalability.

### 🧩 Traits
- **`Drawable`**: Defines how a shape interacts with an image buffer.
  - `draw(&self, image: &mut Image)`
  - `color(&self) -> Color`
- **`Displayable`**: An abstraction over the pixel-level rendering.
  - `display(&mut self, x: i32, y: i32, color: Color)`

### 📐 Supported Shapes
| Shape | Initialization | Randomization |
| :--- | :--- | :---: |
| **Point** | `Point::new(x, y)` | ✅ |
| **Line** | `Line::new(&p1, &p2)` | ✅ |
| **Triangle** | `Triangle::new(&p1, &p2, &p3)` | ❌ |
| **Rectangle**| `Rectangle::new(&p1, &p2)` | ❌ |
| **Circle** | `Circle::new(&center, radius)` | ✅ |
| **Pentagon** | `Pentagon::new(&center, radius)`| ❌ |
| **Cube** | `Cube::new(&center, size)` | ❌ |

---

## 🎁 Bonus Features
The project also includes implementations for:
- 🔷 **Pentagon**: 5-sided polygon support.
- 🧊 **Cube**: Isometric 3D projection on a 2D canvas.

---

*Generated with ❤️ by Antigravity*
