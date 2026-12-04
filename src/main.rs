use cpal::traits::{DeviceTrait,HostTrait,StreamTrait};
use rdev::{listen,Event,EventType,Key};
use std::sync::mpsc;

mod held;
    use held::*;

mod utils;
    use utils::*;

mod sound;
    use sound::*;

const MAX_SLOTS:usize=8;
const GAIN:f32=0.5;

fn main(){
    let sound_paths:Vec<std::path::PathBuf>=get_files("sounds_wav");
    let sounds:Vec<Vec<f32>>=load_pcm16_wavs(sound_paths);

    let cpal_host:cpal::Host=cpal::default_host();
    let cpal_device=host.default_output_device().expect("[!] NO OUTPUT DEVICE");
    let cpal_stream_config:cpal::StreamConfig=cpal_device.default_output_config().expect("[!] NO OUTPUT STREAM CONFIG").into();

    let (mpsc_transmitter,mpsc_reciever)=mpsc::channel::<usize>();

    let sound_slots:[SoundSlot;MAX_SLOTS]=[SoundSlot::new(false,0,0);MAX_SLOTS];
    let mut next_sound_slot:usize=0;

    let sound_stream=cpal_device.build_output_stream(
        &config,
        move|sound_data:&mut[f32],_|{
            
        }
    );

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
        eprintln!("[!] {error:?}");
    }
}