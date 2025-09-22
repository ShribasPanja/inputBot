use enigo::{
    Direction::{Press, Release},
    Enigo, Key, Keyboard, Settings,
};
pub fn press_key(key: String, duration: u64) {
    std::thread::spawn(move || {
        let mut enigo = Enigo::new(&Settings::default()).unwrap();
        if key.len() == 1 {
            enigo
                .key(Key::Unicode(key.chars().next().unwrap()), Press)
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(duration));
            enigo
                .key(Key::Unicode(key.chars().next().unwrap()), Release)
                .unwrap();
        } else {
            enigo
                .key(super::click_key::string_to_enum(key.clone()), Press)
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(duration));
            enigo
                .key(super::click_key::string_to_enum(key), Release)
                .unwrap();
        }
    });
}
