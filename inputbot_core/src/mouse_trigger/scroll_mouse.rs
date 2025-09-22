use enigo::{
    Enigo, Mouse, Settings,
    {Axis::Horizontal, Axis::Vertical},
};
pub fn scroll_mouse(amount:i32, direction: String){
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    match direction.as_str() {
                    "vertical" =>{
                        enigo.scroll(amount, Vertical).unwrap();
                        println!("vert")
                    }
                    "horizontal" =>{
                        enigo.scroll(amount, Horizontal).unwrap();
                    }
                    _=>{}
                }
}