use raster::Color;

fn main() {
    let c = Color::rgb(255, 0, 0);
    println!("Color: {:?}", c);
    // Test if we can copy it
    let c2 = c; // This should move c
    // println!("Color again: {:?}", c); // This would fail if Color doesn't implement Copy
}
