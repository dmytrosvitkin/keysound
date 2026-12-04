use cpal::traits::{DeviceTrait,HostTrait,StreamTrait};
use rdev::{listen,Event,EventType,Key};
use std::sync::mpsc;

mod held;
    use held::*;

mod utils;
    use utils::*;

mod sound;
    use sound::*;

const MAX_SOUND_SLOTS:usize=8;
const GAIN:f32=0.5;

fn main(){
    let sound_paths:Vec<std::path::PathBuf>=get_files("sounds_wav");
    let sounds:Vec<Vec<f32>>=load_pcm16_wavs(sound_paths);
    let sounds_len:usize=sounds.len();

    let cpal_host:cpal::Host=cpal::default_host();
    let cpal_device:cpal::Device=cpal_host.default_output_device().expect("[!] NO OUTPUT DEVICE");
    let cpal_stream_config:cpal::StreamConfig=cpal_device.default_output_config().expect("[!] NO OUTPUT STREAM CONFIG").into();

    let (mpsc_transmitter,mpsc_reciever)=mpsc::channel::<usize>();

    let mut sound_slots:[SoundSlot;MAX_SOUND_SLOTS]=[SoundSlot::new(false,0,0);MAX_SOUND_SLOTS];
    let mut next_sound_slot:usize=0;

    let sound_stream:cpal::Stream=cpal_device.build_output_stream(
        cpal_stream_config,
        move|sound_data:&mut[f32],_|{
            while let Ok(sound_id)=mpsc_reciever.try_recv(){
                sound_slots[next_sound_slot]=SoundSlot::new(true,sound_id,0);
                next_sound_slot=(next_sound_slot+1)%MAX_SOUND_SLOTS;
            }
            //
            for sound_sample in sound_data.iter_mut(){
                let mut rcl_sum:f32=0.0;
                for sound_slot in sound_slots.iter_mut(){
                    if!sound_slot.is_active(){
                        continue
                    }
                    //
                    let rcl_buffer=&sounds[sound_slot.get_id()];
                    if sound_slot.get_position()>=rcl_buffer.len(){
                        sound_slot.change_is_active(false);
                        continue
                    }
                    //
                    rcl_sum+=rcl_buffer[sound_slot.get_position()]*GAIN;
                    sound_slot.set_position(sound_slot.get_position()+1);
                }
                *sound_sample=rcl_sum.clamp(-0.5,0.5)
            }
        },
        |error|eprintln!("[!] {error}"),
        None
    )
    .expect("[!] SOUND STREAM FAILED");

    sound_stream.play().expect("[!] SOUND START FAILED");

    let mut key_buffer:[Option<Key>;10]=[None;10];

    let callback=move|event:Event|{
        if let EventType::KeyPress(current_key)=event.event_type{
            if add_held(&mut key_buffer,current_key){
                if sounds_len!=0{
                    let sound_id:usize=next_sound_slot%sounds_len;
                    let _=mpsc_transmitter.send(sound_id);
                    next_sound_slot=(next_sound_slot+1)%sounds_len;
                }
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