use enigo::{Direction::Click, Enigo, Key, Keyboard, Settings};
pub fn string_to_enum(key: String) -> Key {
    match key.as_str() {
        "space" => Key::Space,
        "enter" | "return" => Key::Return,
        "tab" => Key::Tab,
        "escape" | "esc" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" | "del" => Key::Delete,
        "shift" => Key::Shift,
        "ctrl" | "control" => Key::Control,
        "alt" => Key::Alt,
        "meta" | "cmd" | "super" => Key::Meta,

        "up" | "uparrow" => Key::UpArrow,
        "down" | "downarrow" => Key::DownArrow,
        "left" | "leftarrow" => Key::LeftArrow,
        "right" | "rightarrow" => Key::RightArrow,

        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,

        "home" => Key::Home,
        "end" => Key::End,
        "pageup" | "pgup" => Key::PageUp,
        "pagedown" | "pgdn" => Key::PageDown,
        "volumeup" | "volup" => Key::VolumeUp,
        "volumedown" | "voldown" => Key::VolumeDown,
        "mute" | "volumemute" => Key::VolumeMute,
        _ => Key::Unicode(key.chars().next().unwrap()),
    }
}
pub fn click_key(key: String) {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    if key.len() == 1 {
        enigo
            .key(Key::Unicode(key.chars().next().unwrap()), Click)
            .unwrap();
    } else {
        enigo.key(string_to_enum(key), Click).unwrap();
    }
}
