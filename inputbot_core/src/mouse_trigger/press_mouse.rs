use enigo::{
    Button,
    Direction::{Press, Release},
    Enigo, Mouse, Settings,
};
pub fn press_mouse(button: String, duration: u64) {
    std::thread::spawn(move || {
        let mut enigo = Enigo::new(&Settings::default()).unwrap();
        match button.as_str() {
            "left" => {
                enigo.button(Button::Left, Press).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(duration));
                enigo.button(Button::Left, Release).unwrap();
            }
            "right" => {
                enigo.button(Button::Right, Press).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(duration));
                enigo.button(Button::Right, Release).unwrap();
            }
            _ => {}
        }
    });
}
