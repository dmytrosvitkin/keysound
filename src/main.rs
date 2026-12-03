use rdev::{listen,Event,EventType,Key};

mod held;
    use held::*;

mod utils;
    use utils::*;

mod sound;

fn main(){
    /*
    let mut key_buffer:[Option<Key>;10]=[None;10];
    let mut press_counter:u8=0;
    let callback=move|event:Event|{
        if let EventType::KeyPress(current_key)=event.event_type{
            if add_held(&mut key_buffer,current_key){
                println!("press {}",press_counter);
                press_counter=press_counter.wrapping_add(1);
            }
        }
        else if let EventType::KeyRelease(current_key)=event.event_type{
            remove_held(&mut key_buffer,current_key);
        }
    };

    if let Err(error)=listen(callback){
        println!("[!] {error:?}");
    }
    */

    println!("{:?}",get_files("sounds_wav"))
}