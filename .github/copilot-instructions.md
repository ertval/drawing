# Copilot Instructions — drawing (Rust)

Quick: this file shows the repo-specific patterns and examples an AI agent needs to be productive.

Architecture highlights
- Shapes are implemented under `src/geometrical_shapes/` and re-exported from that module (`mod.rs`). See `src/geometrical_shapes/mod.rs`.
- Two small traits are the contract: `Drawable` (shapes implement `draw(&self, &mut Image)` and `color()`) and `Displayable` (pixel-level API `display(x,y,color)`). See `src/geometrical_shapes/mod.rs` and `src/lib.rs`.
- `src/lib.rs` implements `Displayable` for `raster::Image` so unit/integration tests can draw using the same API; keep that impl in the library crate (tests compile the library).

Build / test / run (concrete)
- Build: `cargo build` (or `cargo build --release` for optimized binary).
- Run the default demo: `cargo run` — this runs `src/main.rs` and writes `image.png` in the repository root (canvas: 1000×1000 as used in `main.rs`).
- Run the bonus demo: `cargo run --bin drawing --features bonus` or inspect `src/main_bonus.rs` and run it directly via `cargo run --bin <name>` if multiple bins are defined in Cargo.toml.
- Tests: `cargo test -- --nocapture` to see printed debug output from tests. Unit tests live inside shape files (e.g. `circle.rs`, `point.rs`) and integration tests are in `tests/`.

Key conventions and patterns (concrete)
- Module & export pattern: add a new shape file `src/geometrical_shapes/foo.rs`, declare `pub mod foo;` in `mod.rs`, and `pub use foo::Foo;` so callers import via `geometrical_shapes::Foo`.
- Constructor signatures: follow existing shapes' signatures — e.g. `Point::new(x:i32,y:i32)`, `Circle::new(&Point, radius:i32)`. If the shape should be random-placeable, add `fn random(width: i32, height: i32) -> Self`.
- Drawing API: use `image.display(x, y, color)` (not `image.set_pixel` directly) — `display` is implemented in `src/lib.rs` and performs bounds checks; rely on it for safety.
- Algorithms: reuse existing algorithms for correctness expectations: `circle.rs` uses Bresenham (see `draw_circle`/`draw_circle_points`); `line.rs` follows a Bresenham-like approach — match that style for new shapes that rasterize pixels.
- Randomness: shapes use `rand::thread_rng()` to pick color and positions. Tests only assert bounds/behavior, not specific RNG outputs.

Examples (copy-paste-ready references)
- Safe pixel write: `image.display(cx + x, cy + y, self.color.clone());` (see `src/geometrical_shapes/circle.rs`)
- Random circle creation: `Circle::random(image.width, image.height)` (used in `src/main.rs` loop that adds 50 circles).
- Library-display implementation: `src/lib.rs` contains `impl geometrical_shapes::Displayable for raster::Image { fn display(&mut self, x: i32, y: i32, color: Color) { ... } }` — do not duplicate elsewhere.

Adding a new shape — checklist
1. Create `src/geometrical_shapes/<shape>.rs` implementing `Drawable` + required constructors.
2. If randomness makes sense, add `fn random(width:i32,height:i32) -> Self` and ensure center/radius/vertices respect bounds (see `circle.rs` pattern).
3. Export in `src/geometrical_shapes/mod.rs` and re-export in lib if needed.
4. Add unit tests inside the new module (happy path + bounds + a simple draw smoke test). Follow existing tests' style.
5. Run `cargo test` and `cargo run` to visually verify `image.png`.

Debugging notes
- When editing drawing logic, run `cargo test -- --nocapture` to see printed diagnostics from tests and `cargo run` to re-generate `image.png` for visual inspection.
- Keep `Displayable` impl in `src/lib.rs`. If you move it, tests may fail because they expect the library to provide the impl.
- For heavy iteration, use `cargo run --release` to produce images faster but keep tests in debug mode.

Files to inspect first
- `src/geometrical_shapes/mod.rs` — trait contracts and re-exports.
- `src/lib.rs` — `Displayable` impl for `raster::Image` and library exports.
- `src/main.rs` & `src/main_bonus.rs` — how shapes are composed and image size / count conventions (50 random circles in main loop).
- `src/geometrical_shapes/{circle.rs,point.rs,line.rs}` — canonical examples for algorithms, random(), and tests.

If something is missing
- If you can't find `cargo` or test failures mention missing traits, first check `Cargo.toml` for dependencies (`raster`, `rand`) and ensure the `Displayable` impl is present in `src/lib.rs`.

Questions for the maintainer
- Should new shapes always expose `random(width,height)`? (current code implements it for Point, Line, Circle and many bonus shapes.)
- Are there any CI lint rules or exact test counts we must preserve? (tests currently live locally under `tests/` and inside modules.)

Please review this file and tell me any unclear or missing project-specific rules to iterate.
- **Integration tests** - validate complete workflow from shape creation to image output
