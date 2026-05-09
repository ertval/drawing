//! Geometrical primitives and raster drawing helpers.

use rand::Rng;
use raster::{Color, Image};

/// Target surface for pixel writes (the `Image` impl should clip to the bitmap).
pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

/// Shape that can be rendered into a [`raster::Image`].
pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}

// --- shared drawing ---

pub(crate) fn draw_line(image: &mut Image, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
    let mut x0 = x0;
    let mut y0 = y0;
    let x1 = x1;
    let y1 = y1;

    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        Displayable::display(image, x0, y0, color.clone());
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

/// Integer midpoint circle outline (Bresenham-style), eight-way symmetry.
pub(crate) fn draw_circle_outline(image: &mut Image, cx: i32, cy: i32, r: i32, color: Color) {
    if r <= 0 {
        Displayable::display(image, cx, cy, color.clone());
        return;
    }

    let mut x = 0i32;
    let mut y = r;
    let mut d = 1 - r;

    while x <= y {
        plot_octants(image, cx, cy, x, y, color.clone());

        x += 1;

        if d < 0 {
            d += 2 * x + 1;
        } else {
            y -= 1;
            d += 2 * (x - y) + 1;
        }
    }
}

fn plot_octants(image: &mut Image, cx: i32, cy: i32, x: i32, y: i32, color: Color) {
    for (ox, oy) in [
        (x, y),
        (-x, y),
        (x, -y),
        (-x, -y),
        (y, x),
        (-y, x),
        (y, -x),
        (-y, -x),
    ] {
        Displayable::display(image, cx + ox, cy + oy, color.clone());
    }
}

fn random_i32_in_range(rng: &mut impl Rng, width: i32, height: i32) -> (i32, i32) {
    let w = width.max(1);
    let h = height.max(1);
    let x = rng.gen_range(0..w);
    let y = rng.gen_range(0..h);

    (x, y)
}

// --- Point ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        let (x, y) = random_i32_in_range(&mut rng, width, height);

        Self { x, y }
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        Displayable::display(image, self.x, self.y, self.color());
    }

    fn color(&self) -> Color {
        Color::rgb(255, 255, 0)
    }
}

// --- Line ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub(crate) a: Point,
    pub(crate) b: Point,
}

impl Line {
    #[allow(dead_code)]
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self { a: *p1, b: *p2 }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        let (x0, y0) = random_i32_in_range(&mut rng, width, height);
        let (x1, y1) = random_i32_in_range(&mut rng, width, height);

        Self {
            a: Point::new(x0, y0),
            b: Point::new(x1, y1),
        }
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        draw_line(image, self.a.x, self.a.y, self.b.x, self.b.y, self.color());
    }

    fn color(&self) -> Color {
        Color::rgb(0, 255, 255)
    }
}

// --- Rectangle ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rectangle {
    pub(crate) top_left: Point,
    pub(crate) bottom_right: Point,
}

impl Rectangle {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self {
            top_left: Point::new(p1.x.min(p2.x), p1.y.min(p2.y)),
            bottom_right: Point::new(p1.x.max(p2.x), p1.y.max(p2.y)),
        }
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        let x1 = self.top_left.x;
        let y1 = self.top_left.y;
        let x2 = self.bottom_right.x;
        let y2 = self.bottom_right.y;
        let color = self.color();

        draw_line(image, x1, y1, x2, y1, color.clone());
        draw_line(image, x2, y1, x2, y2, color.clone());
        draw_line(image, x2, y2, x1, y2, color.clone());
        draw_line(image, x1, y2, x1, y1, color);
    }

    fn color(&self) -> Color {
        Color::rgb(255, 0, 0)
    }
}

// --- Triangle ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    pub(crate) a: Point,
    pub(crate) b: Point,
    pub(crate) c: Point,
}

impl Triangle {
    pub fn new(p1: &Point, p2: &Point, p3: &Point) -> Self {
        Self {
            a: *p1,
            b: *p2,
            c: *p3,
        }
    }
}

impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
        let color = self.color();

        draw_line(image, self.a.x, self.a.y, self.b.x, self.b.y, color.clone());
        draw_line(image, self.b.x, self.b.y, self.c.x, self.c.y, color.clone());
        draw_line(image, self.c.x, self.c.y, self.a.x, self.a.y, color);
    }

    fn color(&self) -> Color {
        Color::rgb(0, 255, 0)
    }
}

// --- Circle ---

#[derive(Debug, Clone)]
pub struct Circle {
    center: Point,
    radius: i32,
    draw_color: Color,
}

impl Circle {
    #[allow(dead_code)]
    pub fn new(center: &Point, radius: i32) -> Self {
        Self {
            center: *center,
            radius,
            draw_color: Color::rgb(255, 0, 255),
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        let (cx, cy) = random_i32_in_range(&mut rng, width, height);
        let r_hi = width.max(height).max(1);
        let radius = rng.gen_range(1..=r_hi);
        let draw_color = Color::rgb(
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
        );

        Self {
            center: Point::new(cx, cy),
            radius,
            draw_color,
        }
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        draw_circle_outline(
            image,
            self.center.x,
            self.center.y,
            self.radius,
            self.color(),
        );
    }

    fn color(&self) -> Color {
        self.draw_color.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_point_in_image(p: Point, w: i32, h: i32) {
        assert!(
            p.x >= 0 && p.x < w && p.y >= 0 && p.y < h,
            "point {:?} outside {}x{}",
            p,
            w,
            h
        );
    }

    #[test]
    fn point_random_never_outside_dimensions() {
        let w = 1000;
        let h = 777;

        for _ in 0..800 {
            let p = Point::random(w, h);
            assert_point_in_image(p, w, h);
        }
    }

    #[test]
    fn line_random_endpoints_in_bounds() {
        let w = 640;
        let h = 480;

        for _ in 0..800 {
            let line = Line::random(w, h);
            assert_point_in_image(line.a, w, h);
            assert_point_in_image(line.b, w, h);
        }
    }

    #[test]
    fn circle_random_center_in_bounds() {
        let w = 200;
        let h = 300;

        for _ in 0..800 {
            let c = Circle::random(w, h);
            assert_point_in_image(c.center, w, h);
            assert!(c.radius > 0);
        }
    }

    #[test]
    fn line_same_coordinates_draws_one_visible_pixel() {
        let p = Point::new(3, 4);
        let line = Line::new(&p, &p);
        let mut img = Image::blank(10, 10);

        line.draw(&mut img);

        let pixel = img.get_pixel(3, 4).unwrap();
        let expected = line.color();

        assert_eq!(pixel.r, expected.r);
        assert_eq!(pixel.g, expected.g);
        assert_eq!(pixel.b, expected.b);
    }

    #[test]
    fn circle_radius_zero_draws_center_pixel() {
        let c = Circle::new(&Point::new(2, 2), 0);
        let mut img = Image::blank(5, 5);

        c.draw(&mut img);

        let pixel = img.get_pixel(2, 2).unwrap();
        let expected = c.color();

        assert_eq!(pixel.r, expected.r);
    }

    #[test]
    fn rectangle_initializes_correctly_with_reversed_points() {
        let rectangle = Rectangle::new(&Point::new(150, 150), &Point::new(50, 50));

        assert_eq!(rectangle.top_left, Point::new(50, 50));
        assert_eq!(rectangle.bottom_right, Point::new(150, 150));
    }

    #[test]
    fn rectangle_draws_corner_pixels() {
        let rectangle = Rectangle::new(&Point::new(1, 1), &Point::new(4, 4));
        let mut img = Image::blank(10, 10);

        rectangle.draw(&mut img);

        let expected = rectangle.color();

        for (x, y) in [(1, 1), (4, 1), (4, 4), (1, 4)] {
            let pixel = img.get_pixel(x, y).unwrap();

            assert_eq!(pixel.r, expected.r);
            assert_eq!(pixel.g, expected.g);
            assert_eq!(pixel.b, expected.b);
        }
    }

    #[test]
    fn rectangle_with_same_points_draws_one_pixel() {
        let p = Point::new(3, 3);
        let rectangle = Rectangle::new(&p, &p);
        let mut img = Image::blank(10, 10);

        rectangle.draw(&mut img);

        let pixel = img.get_pixel(3, 3).unwrap();
        let expected = rectangle.color();

        assert_eq!(pixel.r, expected.r);
        assert_eq!(pixel.g, expected.g);
        assert_eq!(pixel.b, expected.b);
    }

    #[test]
    fn triangle_new_stores_points_correctly() {
        let a = Point::new(1, 2);
        let b = Point::new(3, 4);
        let c = Point::new(5, 6);

        let triangle = Triangle::new(&a, &b, &c);

        assert_eq!(triangle.a, a);
        assert_eq!(triangle.b, b);
        assert_eq!(triangle.c, c);
    }

    #[test]
    fn triangle_draws_vertices() {
        let triangle = Triangle::new(&Point::new(1, 1), &Point::new(5, 1), &Point::new(3, 4));
        let mut img = Image::blank(10, 10);

        triangle.draw(&mut img);

        let expected = triangle.color();

        for (x, y) in [(1, 1), (5, 1), (3, 4)] {
            let pixel = img.get_pixel(x, y).unwrap();

            assert_eq!(pixel.r, expected.r);
            assert_eq!(pixel.g, expected.g);
            assert_eq!(pixel.b, expected.b);
        }
    }

    #[test]
    fn triangle_with_same_points_draws_one_pixel() {
        let p = Point::new(3, 3);
        let triangle = Triangle::new(&p, &p, &p);
        let mut img = Image::blank(10, 10);

        triangle.draw(&mut img);

        let pixel = img.get_pixel(3, 3).unwrap();
        let expected = triangle.color();

        assert_eq!(pixel.r, expected.r);
        assert_eq!(pixel.g, expected.g);
        assert_eq!(pixel.b, expected.b);
    }
}
