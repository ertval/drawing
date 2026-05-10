// Integration tests for the drawing crate
// These tests exercise the full public API end-to-end, ensuring that all
// components (traits, constructors, drawing algorithms) work together
// correctly, mirroring the usage shown in the project requirements.

use drawing::geometrical_shapes::{
    Circle, Cube, Drawable, Line, Pentagon, Point, Rectangle, Triangle,
};
use raster::Image;

// ---------------------------------------------------------------------------
// End-to-end: reproduce the exact usage from requirements.md §usage
// ---------------------------------------------------------------------------
#[test]
fn integration_requirements_usage_example() {
    let mut image = Image::blank(1000, 1000);

    // Random line and point
    Line::random(image.width, image.height).draw(&mut image);
    Point::random(image.width, image.height).draw(&mut image);

    // Fixed rectangle (matches requirements.md snippet)
    let rectangle = Rectangle::new(&Point::new(150, 150), &Point::new(50, 50));
    rectangle.draw(&mut image);

    // Fixed triangle (matches requirements.md snippet)
    let triangle = Triangle::new(
        &Point::new(500, 500),
        &Point::new(250, 700),
        &Point::new(700, 800),
    );
    triangle.draw(&mut image);

    // 49 random circles
    for _ in 1..50 {
        Circle::random(image.width, image.height).draw(&mut image);
    }

    // Bonus shapes
    Pentagon::random(image.width, image.height).draw(&mut image);
    Cube::random(image.width, image.height).draw(&mut image);

    // If we reach here without a panic, the full usage example works correctly.
}

// ---------------------------------------------------------------------------
// Module structure: the `geometrical_shapes` module must be importable
// (verified at compile time by the `use` statements above)
// ---------------------------------------------------------------------------
#[test]
fn integration_geometrical_shapes_module_importable() {
    // Compile-time check only — no runtime assertion needed.
}

// ---------------------------------------------------------------------------
// All required `new` constructors work and store values correctly
// ---------------------------------------------------------------------------
#[test]
fn integration_point_new_stores_coordinates() {
    let p = Point::new(7, 13);
    assert_eq!(p.x(), 7);
    assert_eq!(p.y(), 13);
}

#[test]
fn integration_line_new_stores_endpoints() {
    let a = Point::new(1, 2);
    let b = Point::new(9, 8);
    let line = Line::new(&a, &b);
    assert_eq!(*line.a(), a);
    assert_eq!(*line.b(), b);
}

#[test]
fn integration_triangle_new_stores_vertices() {
    let p1 = Point::new(0, 0);
    let p2 = Point::new(10, 0);
    let p3 = Point::new(5, 10);
    let tri = Triangle::new(&p1, &p2, &p3);
    assert_eq!(*tri.a(), p1);
    assert_eq!(*tri.b(), p2);
    assert_eq!(*tri.c(), p3);
}

#[test]
fn integration_rectangle_new_normalises_corner_order() {
    // The requirements say "from references to two different points" with no
    // constraint on order, so the implementation must handle reversed corners.
    let rect = Rectangle::new(&Point::new(150, 150), &Point::new(50, 50));
    assert_eq!(*rect.top_left(), Point::new(50, 50));
    assert_eq!(*rect.bottom_right(), Point::new(150, 150));
}

#[test]
fn integration_circle_new_stores_center_and_radius() {
    let center = Point::new(40, 60);
    let circle = Circle::new(&center, 15);
    assert_eq!(*circle.center(), center);
    assert_eq!(circle.radius(), 15);
}

// ---------------------------------------------------------------------------
// All required `random` constructors keep values in bounds
// ---------------------------------------------------------------------------
#[test]
fn integration_point_random_in_bounds() {
    for _ in 0..200 {
        let p = Point::random(640, 480);
        assert!(p.x() >= 0 && p.x() < 640);
        assert!(p.y() >= 0 && p.y() < 480);
    }
}

#[test]
fn integration_line_random_endpoints_in_bounds() {
    for _ in 0..200 {
        let l = Line::random(800, 600);
        assert!(l.a().x() >= 0 && l.a().x() < 800);
        assert!(l.a().y() >= 0 && l.a().y() < 600);
        assert!(l.b().x() >= 0 && l.b().x() < 800);
        assert!(l.b().y() >= 0 && l.b().y() < 600);
    }
}

#[test]
fn integration_circle_random_center_and_radius_in_bounds() {
    for _ in 0..200 {
        let c = Circle::random(400, 300);
        assert!(c.center().x() >= 0 && c.center().x() < 400);
        assert!(c.center().y() >= 0 && c.center().y() < 300);
        assert!(c.radius() > 0);
    }
}

// ---------------------------------------------------------------------------
// Draw methods actually paint the correct colour to the image
// ---------------------------------------------------------------------------
#[test]
fn integration_line_paints_start_pixel() {
    let mut img = Image::blank(50, 50);
    let line = Line::new(&Point::new(5, 5), &Point::new(45, 45));
    line.draw(&mut img);
    let pixel = img.get_pixel(5, 5).unwrap();
    let c = line.color();
    assert_eq!((pixel.r, pixel.g, pixel.b), (c.r, c.g, c.b));
}

#[test]
fn integration_circle_paints_equatorial_pixel() {
    let mut img = Image::blank(60, 60);
    let circle = Circle::new(&Point::new(30, 30), 10);
    circle.draw(&mut img);
    // Rightmost equatorial pixel
    let pixel = img.get_pixel(40, 30).unwrap();
    let c = circle.color();
    assert_eq!((pixel.r, pixel.g, pixel.b), (c.r, c.g, c.b));
}

#[test]
fn integration_rectangle_paints_corner_pixel() {
    let mut img = Image::blank(80, 80);
    let rect = Rectangle::new(&Point::new(10, 10), &Point::new(50, 40));
    rect.draw(&mut img);
    let pixel = img.get_pixel(10, 10).unwrap();
    let c = rect.color();
    assert_eq!((pixel.r, pixel.g, pixel.b), (c.r, c.g, c.b));
}

#[test]
fn integration_triangle_paints_vertex_pixel() {
    let mut img = Image::blank(100, 100);
    let tri = Triangle::new(
        &Point::new(10, 10),
        &Point::new(10, 60),
        &Point::new(60, 60),
    );
    tri.draw(&mut img);
    let pixel = img.get_pixel(10, 10).unwrap();
    let c = tri.color();
    assert_eq!((pixel.r, pixel.g, pixel.b), (c.r, c.g, c.b));
}

// ---------------------------------------------------------------------------
// Bonus: Pentagon and Cube draw without panic and paint pixels
// ---------------------------------------------------------------------------
#[test]
fn integration_pentagon_paints_top_vertex_pixel() {
    let center = Point::new(100, 100);
    let pentagon = Pentagon::new(&center, 40);
    let mut img = Image::blank(200, 200);
    pentagon.draw(&mut img);
    // Top vertex is at approximately (100, 60).
    let pixel = img.get_pixel(100, 60).unwrap();
    let c = pentagon.color();
    assert_eq!((pixel.r, pixel.g, pixel.b), (c.r, c.g, c.b));
}

#[test]
fn integration_cube_paints_front_face_corner_pixel() {
    let center = Point::new(150, 150);
    let cube = Cube::new(&center, 60);
    let mut img = Image::blank(300, 300);
    cube.draw(&mut img);
    // Front-face top-left: (150 - 30, 150 - 30) = (120, 120)
    let pixel = img.get_pixel(120, 120).unwrap();
    let c = cube.color();
    assert_eq!((pixel.r, pixel.g, pixel.b), (c.r, c.g, c.b));
}

// ---------------------------------------------------------------------------
// image.png: generated by `cargo run`, verified here
// ---------------------------------------------------------------------------
#[test]
fn integration_image_png_exists_and_has_content() {
    assert!(
        std::path::Path::new("image.png").exists(),
        "image.png must exist – run `cargo run` to generate it"
    );
    let meta = std::fs::metadata("image.png").expect("Cannot read image.png metadata");
    assert!(
        meta.len() > 50_000,
        "image.png is suspiciously small ({} bytes); expected all required shapes to be drawn",
        meta.len()
    );
}
