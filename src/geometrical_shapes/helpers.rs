use rand::Rng;
use raster::{Color, Image};

use crate::geometrical_shapes::Displayable;

pub(crate) fn draw_line(
    image: &mut Image,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
) {
    let mut x0 = x0;
    let mut y0 = y0;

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

pub(crate) fn draw_circle_outline(
    image: &mut Image,
    cx: i32,
    cy: i32,
    r: i32,
    color: Color,
) {
    if r <= 0 {
        Displayable::display(image, cx, cy, color);
        return;
    }

    let mut x = 0;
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

pub(crate) fn random_i32_in_range(
    rng: &mut impl Rng,
    width: i32,
    height: i32,
) -> (i32, i32) {
    let w = width.max(1);
    let h = height.max(1);

    (rng.gen_range(0..w), rng.gen_range(0..h))
}

// Color background of image
pub fn fill_image(image: &mut Image, color: raster::Color) {
    for x in 0..image.width {
        for y in 0..image.height {
            image.set_pixel(x, y, color.clone()).unwrap();
        }
    }
}