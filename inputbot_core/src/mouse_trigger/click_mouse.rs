use enigo::{Button, Enigo, Mouse, Settings, Direction::Click,};
pub fn click_mouse(button: String) {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    match button.as_str() {
                    "left" =>{
                        enigo.button(Button::Left, Click).unwrap();
                        println!("left button clicked");
                    }
                    "right" =>{
                        enigo.button(Button::Right, Click).unwrap();
                        println!("right button clicked");
                    }
                    "middle" =>{
                        enigo.button(Button::Middle, Click).unwrap();
                    }
                    "forward" =>{
                        enigo.button(Button::Forward, Click).unwrap();
                    }
                    "back" =>{
                        enigo.button(Button::Back, Click).unwrap();
                    }
                    _=>{}
                }
}