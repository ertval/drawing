// Audit verification tests
// These tests verify that ALL requirements from docs/audit.md are met.
//
// Audit requirements (docs/audit.md):
//
// #### Functional
//
// #1  Module `geometrical_shapes` was created
// #2  Program compiles and runs without error or warning
// #3  Program produces a PNG file called `image.png`
// #4  Traits `Displayable` and `Drawable` were created
// #5  image.png contains lines, circles, rectangles and triangles
// #6  Shapes are drawn with different colors
//
// #### Bonus
//
// #B1 Pentagon can be drawn
// #B2 Cube can be drawn

use drawing::geometrical_shapes::{
    Circle, Cube, Displayable, Drawable, Line, Pentagon, Point, Rectangle, Triangle,
};
use raster::Image;

// ---------------------------------------------------------------------------
// #1 Module `geometrical_shapes` was created
// (compile-time check: if the import above compiles, the module exists)
// ---------------------------------------------------------------------------
#[test]
fn audit_01_geometrical_shapes_module_exists() {
    // Verified at compile time by the `use drawing::geometrical_shapes::…` imports above.
    // No runtime assertion needed.
}

// ---------------------------------------------------------------------------
// #2 Traits `Displayable` and `Drawable` were created
// (compile-time check: both are referenced in the imports above)
// ---------------------------------------------------------------------------
#[test]
fn audit_04_traits_displayable_and_drawable_exist() {
    // Displayable: verify we can call the method through the trait object interface.
    let mut img = Image::blank(10, 10);
    <Image as Displayable>::display(&mut img, 5, 5, raster::Color::rgb(128, 128, 128));
    let pixel = img.get_pixel(5, 5).unwrap();
    assert_eq!(pixel.r, 128, "Displayable::display should write the colour to the image");

    // Drawable: verify every required shape implements it (compile-time).
    fn _assert_drawable<T: Drawable>() {}
    _assert_drawable::<Point>();
    _assert_drawable::<Line>();
    _assert_drawable::<Circle>();
    _assert_drawable::<Rectangle>();
    _assert_drawable::<Triangle>();
}

// ---------------------------------------------------------------------------
// #3 Program produces a PNG file called `image.png`
// (requires `cargo run` to have been executed before the test suite runs)
// ---------------------------------------------------------------------------
#[test]
fn audit_03_image_png_file_exists() {
    assert!(
        std::path::Path::new("image.png").exists(),
        "image.png must exist – run `cargo run` first to generate it"
    );
    let meta = std::fs::metadata("image.png").expect("Cannot read image.png metadata");
    assert!(
        meta.len() > 1_000,
        "image.png must contain actual image data (size {} bytes)",
        meta.len()
    );
}

// ---------------------------------------------------------------------------
// #5  image.png contains lines, circles, rectangles and triangles
// Verified indirectly: each shape type draws correctly onto a blank canvas,
// AND the generated image.png must be non-trivially large (all shapes drawn).
// ---------------------------------------------------------------------------
#[test]
fn audit_05a_line_draws_pixels_onto_image() {
    let mut img = Image::blank(100, 100);
    let line = Line::new(&Point::new(0, 0), &Point::new(99, 99));
    line.draw(&mut img);
    // The diagonal must have coloured the start pixel.
    let pixel = img.get_pixel(0, 0).unwrap();
    let expected = line.color();
    assert_eq!(pixel.r, expected.r);
    assert_eq!(pixel.g, expected.g);
    assert_eq!(pixel.b, expected.b);
}

#[test]
fn audit_05b_circle_draws_pixels_onto_image() {
    let mut img = Image::blank(50, 50);
    let circle = Circle::new(&Point::new(25, 25), 10);
    circle.draw(&mut img);
    // Rightmost equatorial point of radius-10 circle centred at (25,25) → (35,25)
    let pixel = img.get_pixel(35, 25).unwrap();
    let expected = circle.color();
    assert_eq!(pixel.r, expected.r);
    assert_eq!(pixel.g, expected.g);
    assert_eq!(pixel.b, expected.b);
}

#[test]
fn audit_05c_rectangle_draws_border_pixels_onto_image() {
    let mut img = Image::blank(100, 100);
    let rect = Rectangle::new(&Point::new(10, 10), &Point::new(40, 30));
    rect.draw(&mut img);
    // Top-left corner must be coloured.
    let pixel = img.get_pixel(10, 10).unwrap();
    let expected = rect.color();
    assert_eq!(pixel.r, expected.r);
    assert_eq!(pixel.g, expected.g);
    assert_eq!(pixel.b, expected.b);
}

#[test]
fn audit_05d_triangle_draws_pixels_onto_image() {
    let mut img = Image::blank(200, 200);
    let tri = Triangle::new(
        &Point::new(10, 10),
        &Point::new(10, 50),
        &Point::new(50, 50),
    );
    tri.draw(&mut img);
    // The left vertical edge from (10,10) to (10,50) must be coloured.
    let pixel = img.get_pixel(10, 10).unwrap();
    let expected = tri.color();
    assert_eq!(pixel.r, expected.r);
    assert_eq!(pixel.g, expected.g);
    assert_eq!(pixel.b, expected.b);
}

// ---------------------------------------------------------------------------
// #6  Shapes are drawn with different colors
// Verify that at least two distinct shape types return different colours.
// ---------------------------------------------------------------------------
#[test]
fn audit_06_shapes_have_different_colors() {
    let line_color = Line::new(&Point::new(0, 0), &Point::new(1, 1)).color();
    let rect_color = Rectangle::new(&Point::new(0, 0), &Point::new(10, 10)).color();
    let tri_color = Triangle::new(&Point::new(0, 0), &Point::new(5, 5), &Point::new(10, 0)).color();

    // Line and Rectangle must differ in at least one channel.
    let line_rect_same = line_color.r == rect_color.r
        && line_color.g == rect_color.g
        && line_color.b == rect_color.b;
    assert!(
        !line_rect_same,
        "Line and Rectangle should have different colours"
    );

    // Rectangle and Triangle must differ in at least one channel.
    let rect_tri_same = rect_color.r == tri_color.r
        && rect_color.g == tri_color.g
        && rect_color.b == tri_color.b;
    assert!(
        !rect_tri_same,
        "Rectangle and Triangle should have different colours"
    );

    // Circles are random-coloured; verify .color() is callable.
    let _circle_color = Circle::new(&Point::new(5, 5), 3).color();
}

// ---------------------------------------------------------------------------
// Required constructors: Point::new, Line::new, Triangle::new,
// Rectangle::new, Circle::new — and random() for Point, Line, Circle
// (requirements.md §23-31)
// ---------------------------------------------------------------------------
#[test]
fn audit_shapes_constructors_and_random() {
    // Point
    let p = Point::new(10, 20);
    assert_eq!(p.x(), 10);
    assert_eq!(p.y(), 20);
    let rp = Point::random(500, 500);
    assert!(rp.x() >= 0 && rp.x() < 500);
    assert!(rp.y() >= 0 && rp.y() < 500);

    // Line
    let l = Line::new(&Point::new(1, 2), &Point::new(3, 4));
    assert_eq!(*l.a(), Point::new(1, 2));
    assert_eq!(*l.b(), Point::new(3, 4));
    let rl = Line::random(640, 480);
    assert!(rl.a().x() >= 0 && rl.a().x() < 640);
    assert!(rl.b().y() >= 0 && rl.b().y() < 480);

    // Circle
    let c = Circle::new(&Point::new(50, 50), 20);
    assert_eq!(*c.center(), Point::new(50, 50));
    assert_eq!(c.radius(), 20);
    let rc = Circle::random(300, 300);
    assert!(rc.center().x() >= 0 && rc.center().x() < 300);
    assert!(rc.radius() > 0);

    // Rectangle (normalises reversed corners)
    let r = Rectangle::new(&Point::new(80, 80), &Point::new(20, 20));
    assert_eq!(*r.top_left(), Point::new(20, 20));
    assert_eq!(*r.bottom_right(), Point::new(80, 80));

    // Triangle
    let t = Triangle::new(&Point::new(1, 1), &Point::new(2, 2), &Point::new(3, 3));
    assert_eq!(*t.a(), Point::new(1, 1));
    assert_eq!(*t.b(), Point::new(2, 2));
    assert_eq!(*t.c(), Point::new(3, 3));
}

// ---------------------------------------------------------------------------
// #B1  Pentagon can be drawn  (bonus)
// ---------------------------------------------------------------------------
#[test]
fn audit_b1_pentagon_can_be_drawn() {
    // Construction
    let center = Point::new(100, 100);
    let pentagon = Pentagon::new(&center, 40);
    assert_eq!(pentagon.center().x(), 100);
    assert_eq!(pentagon.center().y(), 100);
    assert_eq!(pentagon.radius(), 40);

    // Drawing must not panic and must mark at least one pixel.
    let mut img = Image::blank(200, 200);
    pentagon.draw(&mut img);

    // The top vertex is at (100, 60) – radius of 40 pointing straight up.
    // With integer rounding the pixel at y≈60 should be coloured.
    let expected = pentagon.color();
    let top_pixel = img.get_pixel(100, 60).unwrap();
    assert_eq!(top_pixel.r, expected.r);
    assert_eq!(top_pixel.g, expected.g);
    assert_eq!(top_pixel.b, expected.b);

    // random() stays within image bounds.
    let rp = Pentagon::random(500, 500);
    assert!(rp.center().x() >= 0 && rp.center().x() < 500);
    assert!(rp.center().y() >= 0 && rp.center().y() < 500);
    assert!(rp.radius() > 0);
}

// ---------------------------------------------------------------------------
// #B2  Cube can be drawn  (bonus)
// ---------------------------------------------------------------------------
#[test]
fn audit_b2_cube_can_be_drawn() {
    // Construction
    let center = Point::new(150, 150);
    let cube = Cube::new(&center, 60);
    assert_eq!(cube.center().x(), 150);
    assert_eq!(cube.center().y(), 150);
    assert_eq!(cube.size(), 60);

    // Drawing must not panic.
    let mut img = Image::blank(300, 300);
    cube.draw(&mut img);

    // At least one pixel must have been written somewhere near the cube.
    // Front-face top-left corner: cx - half = 150 - 30 = 120, cy - half = 120.
    let expected = cube.color();
    let corner_pixel = img.get_pixel(120, 120).unwrap();
    assert_eq!(corner_pixel.r, expected.r);
    assert_eq!(corner_pixel.g, expected.g);
    assert_eq!(corner_pixel.b, expected.b);

    // random() stays within image bounds.
    let rc = Cube::random(600, 400);
    assert!(rc.center().x() >= 0 && rc.center().x() < 600);
    assert!(rc.center().y() >= 0 && rc.center().y() < 400);
    assert!(rc.size() > 0);
}
