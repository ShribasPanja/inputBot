use once_cell::sync::Lazy;
use rdev::{Button, Event, EventType, Key, listen, simulate};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap, path::Path, sync::{
        atomic::{AtomicBool, Ordering}, Arc, Mutex
    }, thread, time::SystemTime
};

pub static RUN: Lazy<Arc<AtomicBool>> = Lazy::new(|| Arc::new(AtomicBool::new(true)));
pub static INSTRUCTIONS: Lazy<Arc<std::sync::Mutex<Vec<Instruction>>>> = Lazy::new(|| Arc::new(Mutex::new(Vec::<Instruction>::new())));


#[derive(Serialize)]
pub struct Instructions<'a> {
    pub instructions: &'a [Instruction],
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Instruction {
    MoveMouse { x: i32, y: i32 },
    PressKey { key: String, duration: u64 },
    ScrollMouse { amount: i32, direction: String },
    PressMouse { button: String, duration: u64 },
    Wait { duration: u64 },
}

pub fn start(instructions: Arc<Mutex<Vec<Instruction>>>) {
    let mut pressed_keys: HashMap<Key, SystemTime> = HashMap::new();
    let mut pressed_buttons: HashMap<Button, SystemTime> = HashMap::new();
    let mut mouse_buffer: Vec<Instruction> = Vec::new();

    fn format_key(key: Key) -> String {
        if format!("{:?}", key).len() > 3 && format!("{:?}", key).starts_with("Key") {
            format!("{:?}", key)[3..].to_lowercase()
        } else {
            format!("{:?}", key).to_lowercase()
        }
    }

    thread::spawn(move || {
        if let Err(error) = listen(move |event: Event| {
            if !RUN.load(Ordering::SeqCst) {
                return;
            }
            let mut instruction_vec = instructions.lock().unwrap();
            match event.event_type {
                rdev::EventType::MouseMove { x, y } => {
                    mouse_buffer.push(Instruction::MoveMouse {
                        x: x as i32,
                        y: y as i32,
                    });
                    println!("{:#?}", mouse_buffer.last().unwrap().clone())
                }
                rdev::EventType::ButtonPress(button) => {
                    pressed_buttons.insert(button, event.time);
                    if let Some(last_mouse_move) = mouse_buffer.last() {
                        instruction_vec.push(last_mouse_move.clone());
                    }
                    mouse_buffer.clear();
                    instruction_vec.push(Instruction::PressMouse {
                        button: format!("{:?}", button).to_lowercase(),
                        duration: 0,
                    });
                }
                rdev::EventType::ButtonRelease(button) => {
                    if let Some(press_time) = pressed_buttons.remove(&button) {
                        let duration =
                            event.time.duration_since(press_time).unwrap().as_millis() as u64;
                        if let Some(index) = instruction_vec.iter().rposition(|x| {
                            *x == Instruction::PressMouse {
                                button: format!("{:?}", button).to_lowercase(),
                                duration: 0,
                            }
                        }) {
                            instruction_vec[index] = Instruction::PressMouse {
                                button: format!("{:?}", button).to_lowercase(),
                                duration: duration,
                            }
                        }
                    }
                }
                rdev::EventType::KeyPress(key) => {
                    pressed_keys.insert(key, event.time);
                    if let Some(last_mouse_move) = mouse_buffer.last() {
                        instruction_vec.push(last_mouse_move.clone());
                    }
                    mouse_buffer.clear();
                    instruction_vec.push(Instruction::PressKey {
                        key: format_key(key),
                        duration: 0,
                    });
                }
                rdev::EventType::KeyRelease(key) => {
                    if let Some(press_time) = pressed_keys.remove(&key) {
                        let duration =
                            event.time.duration_since(press_time).unwrap().as_millis() as u64;
                        if let Some(index) = instruction_vec.iter().rposition(|x| {
                            *x == Instruction::PressKey {
                                key: format_key(key),
                                duration: 0,
                            }
                        }) {
                            instruction_vec[index] = Instruction::PressKey {
                                key: format_key(key),
                                duration: duration,
                            }
                        }
                    }
                }
                rdev::EventType::Wheel { delta_x, delta_y } => {
                    if let Some(last_mouse_move) = mouse_buffer.last() {
                        instruction_vec.push(last_mouse_move.clone());
                    }
                    mouse_buffer.clear();
                    if delta_y != 0 {
                        instruction_vec.push(Instruction::ScrollMouse {
                            amount: delta_y as i32,
                            direction: String::from("vertical"),
                        });
                    } else if delta_x != 0 {
                        instruction_vec.push(Instruction::ScrollMouse {
                            amount: delta_x as i32,
                            direction: String::from("vertical"),
                        });
                    } else {
                        eprintln!("diagonal scroll not available");
                    }
                }
            }
        }) {
            eprintln!("Error listening: {:?}", error);
        }
    });
}

pub fn stop(instructions: Arc<Mutex<Vec<Instruction>>>) {
    let mut instructions = instructions.lock().unwrap();
            let clean_actions: Vec<(usize, &Instruction)> = instructions
                .iter()
                .enumerate()
                .filter(|(_, inst)| !matches!(inst, Instruction::MoveMouse { .. }))
                .collect();
            
            if clean_actions.len() >= 3 {
                let last_three_actions = &clean_actions[clean_actions.len() - 3..];
                
                let is_stop_sequence = 
                    matches!(last_three_actions[0].1, Instruction::PressMouse { .. }) &&
                    matches!(last_three_actions[1].1, Instruction::PressMouse { .. }) &&
                    matches!(last_three_actions[2].1, Instruction::PressMouse { .. });

                if is_stop_sequence {
                    let stop_sequence_start_index = last_three_actions[0].0;

                    let last_real_action_index = instructions[..stop_sequence_start_index]
                        .iter()
                        .rposition(|inst| !matches!(inst, Instruction::MoveMouse { .. }));

                    let final_cut_off_index = if let Some(index) = last_real_action_index {
                        index + 1
                    } else {
                        0
                    };

                    println!(
                        "Detected stop sequence. Trimming to final length of {}.",
                        final_cut_off_index
                    );

                    instructions.truncate(final_cut_off_index);
                }
            }
    RUN.store(false, Ordering::SeqCst);
    if let Err(e) = simulate(&EventType::KeyPress(Key::Unknown(0))) {
        eprintln!("Failed to send stop event: {:?}", e);
    }
    let json_to_save = Instructions {instructions: &instructions};
    let json = serde_json::to_string(&json_to_save).unwrap();
    let path = Path::new("d:/project/inputBot/inputBot/public/assets/auto.json");
    std::fs::write(path, json).expect("Failed to write to file");
}
