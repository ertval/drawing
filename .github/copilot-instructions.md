# Copilot Instructions for Drawing Project

## Project Overview
This is a **Zone01** academic module for creating geometrical shape drawings. The project implements a graphics library that generates PNG images containing various shapes (lines, circles, rectangles, triangles) with randomized colors and positions.

## Architecture & Key Components

### Core Design Pattern
- **Interface-driven architecture**: All shapes implement `Drawable` and `Displayable` traits/interfaces
- **Package structure**: Use `geometrical_shapes.*` package namespace
- **Trait/Interface requirements**:
  - `Drawable`: `draw()` and `color()` methods
  - `Displayable`: `display(x, y, color)` method

### Shape Implementation Requirements
Each shape must provide:
- `new()` constructor with specific signatures:
  - `Point(i32, i32)` - coordinates
  - `Line(&Point, &Point)` - two point references  
  - `Triangle(&Point, &Point, &Point)` - three point references
  - `Rectangle(&Point, &Point)` - two point references
  - `Circle(&Point, i32)` - center point and radius
- `random()` method for `Point`, `Line`, and `Circle` shapes
- Proper drawing algorithms (Bresenham's for lines/circles, trigonometry for complex shapes)

## Development Workflow

### Build & Test Commands
```bash
# Build the project
./build.sh

# Run comprehensive test suite (40 tests expected)
# Tests validate interfaces, random methods, and integration workflows
```

### Key Files to Understand
- `requirements.md` - Original Rust specification (project adapted to Java)
- `audit.md` - Acceptance criteria and functional requirements
- `IMPLEMENTATION_CHECKLIST.md` - Implementation tracking with detailed status
- `image.png` - Generated output for visual verification

## Project-Specific Conventions

### Image Generation Pattern
- Use 1000x1000 canvas size
- Generate exactly 50 random circles in main loop
- Output filename must be `image.png`
- Validate pixel bounds before drawing (`x >= 0 && x < width && y >= 0 && y < height`)

### Testing Approach
- **Test-driven development (TDD)** - implement tests before functionality
- **40/40 test coverage** - comprehensive suite covering all interfaces and edge cases
- **Integration tests** - validate complete workflow from shape creation to image output
- Test random methods for proper behavior within canvas bounds

### Code Quality Standards
- Follow Java naming conventions (PascalCase classes, camelCase methods)
- Implement proper error handling and input validation
- Keep `main()` function clean with minimal logic - delegate to shape classes
- Use appropriate mathematical algorithms for shape rendering
- Maintain clean separation between shape logic and drawing implementation

## Common Pitfalls to Avoid
- Don't implement shapes as simple structs - use proper OOP with interfaces
- Ensure random methods respect canvas boundaries
- Validate all coordinate inputs before drawing operations
- Don't hardcode colors - implement proper color randomization
- Remember to handle edge cases in drawing algorithms (e.g., zero-radius circles)

## Academic Context
This is a **Zone01** module focusing on:
- Interface design and implementation
- Geometric algorithms and computer graphics basics
- Test-driven development practices
- Clean code architecture and documentation
