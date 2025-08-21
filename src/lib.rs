// Library crate root for `drawing`.
// This exposes the `geometrical_shapes` module for integration tests and
// for external use when the crate is used as a library.

pub mod geometrical_shapes;

use raster::{Color, Image};

// Implement the Displayable trait for raster::Image so shape drawing code
// can call `image.display(x, y, color)` when the crate is used as a library
// (tests compile the library, so the impl must live in the library crate).
impl geometrical_shapes::Displayable for Image {
	fn display(&mut self, x: i32, y: i32, color: Color) {
		if x >= 0 && x < self.width && y >= 0 && y < self.height {
			// set_pixel returns a Result; ignore the error for tests
			let _ = self.set_pixel(x, y, color);
		}
	}
}
