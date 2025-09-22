use automation::listen::Instructions;
use automation::trigger;
use automation::listen;
use std::sync::{Arc,Mutex};
use std::thread;
use std::time::Duration;
fn main(){
    //trigger::trigger();
    let instructions = Arc::new(Mutex::new(Vec::<listen::Instruction>::new()));
    listen::start(instructions.clone());
    thread::sleep(Duration::from_secs(10));
    println!("{:#?}", instructions);
    let json_to_save = Instructions {instructions: &instructions.lock().unwrap()};
    let json = serde_json::to_string(&json_to_save).unwrap();
    std::fs::write("assets/auto.json", json)
    .expect("Failed to write to file");
    thread::sleep(Duration::from_secs(5));
    trigger::trigger();
    //println!("{}",json);

}