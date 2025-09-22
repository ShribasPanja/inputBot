use enigo::{Coordinate::Abs, Enigo, Mouse, Settings};
pub fn move_mouse(x: i32, y: i32) {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    enigo.move_mouse(x, y, Abs).unwrap();
    println!("{x}{y}")
}
