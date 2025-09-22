use crate::{keyboard_trigger, mouse_trigger};
use enigo::{Enigo, Mouse, Settings};
use std::{fs, path::Path, time::Duration};

#[derive(serde::Deserialize, Debug)]
struct Instructions {
    instructions: Vec<Instruction>,
}

#[derive(serde::Deserialize, Debug)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Instruction {
    MoveMouse { x: i32, y: i32 },
    ClickMouse { button: String },
    TypeText { text: String },
    ClickKey { key: String },
    PressKey { key: String, duration: u64 },
    ScrollMouse { amount: i32, direction: String },
    PressMouse { button: String, duration: u64 },
    Wait {duration: u64}
}

pub fn trigger() {
    #[cfg(target_os = "windows")]
    let enigo = Enigo::new(&Settings::default()).unwrap();
    println!("screen dimensions: {:?}", enigo.main_display().unwrap());
    println!("mouse location: {:?}", enigo.location().unwrap());
    let path = Path::new("d:/project/inputBot/inputBot/public/assets/auto.json");
    let instruction: Instructions =
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    println!("{:?}", instruction.instructions);
    for i in instruction.instructions {
        match i {
            Instruction::MoveMouse { x, y } => {
                mouse_trigger::move_mouse::move_mouse(x, y);
            }
            Instruction::ClickMouse { button } => {
                mouse_trigger::click_mouse::click_mouse(button);
            }
            Instruction::ScrollMouse { amount, direction } => {
                mouse_trigger::scroll_mouse::scroll_mouse(amount, direction);
            }
            Instruction::PressMouse { button, duration } => {
                mouse_trigger::press_mouse::press_mouse(button, duration);
            }
            Instruction::TypeText { text } => {
                keyboard_trigger::keyboard::keyboard(text);
            }
            Instruction::ClickKey { key } => {
                keyboard_trigger::click_key::click_key(key);
            }
            Instruction::PressKey { key, duration } =>{
                keyboard_trigger::press_key::press_key(key, duration);
            }
            Instruction::Wait { duration } => {
                std::thread::sleep(Duration::from_secs(duration));
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
