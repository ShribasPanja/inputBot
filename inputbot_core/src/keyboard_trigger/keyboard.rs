use enigo::{Enigo, Keyboard, Settings};
pub fn keyboard(text: String) {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    enigo.text(&text).unwrap();
}
