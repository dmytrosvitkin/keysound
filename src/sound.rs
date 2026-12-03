use std::{fs,path::PathBuf};

pub(crate)fn load_pcm16_wavs(paths:Vec<PathBuf>)->Vec<Vec<f32>>{
    let mut sounds:Vec<Vec<f32>>=Vec::new();

    for path in paths{
        let bytes:Vec<u8>=match fs::read(&path){
            Ok(b)=>b,
            Err(_)=>continue
        };
        //
        if bytes.len()<12||&bytes[0..4]!=b"RIFF"||&bytes[8..12]!= b"WAVE"{// `RIFF` and `WAVE` bytes.
            continue;
        }

        let mut rcl_counter:usize=12;
        let mut is_pcm16:bool=false;
        let mut sound_samples:Vec<f32>=Vec::new();

        while rcl_counter+8<=bytes.len(){
            let sound_chunk_id:&[u8]=&bytes[rcl_counter..rcl_counter+4];
            let sound_chunk_size:usize=u32::from_le_bytes(
                [
                    bytes[rcl_counter+4],
                    bytes[rcl_counter+5],
                    bytes[rcl_counter+6],
                    bytes[rcl_counter+7]
                ]
            )as usize;
            //
            let sound_data_start:usize=rcl_counter+8;
            let sound_data_end:usize=sound_data_start.saturating_add(sound_chunk_size).min(bytes.len());
            //
            if sound_chunk_id==b"fmt "&&sound_data_end-sound_data_start>=16{
                let audio_format:u16=u16::from_le_bytes(
                    [
                        bytes[sound_data_start],
                        bytes[sound_data_start+1]
                    ]
                );
                //
                let bits_per_sound_sample:u16=u16::from_le_bytes(
                    [
                        bytes[sound_data_start+14],
                        bytes[sound_data_start+15]
                    ]
                );
                //
                is_pcm16=audio_format==1&&bits_per_sound_sample==16;
            }
            
            else if sound_chunk_id==b"data"&&is_pcm16{
                let mut position_counter:usize=sound_data_start;
                while position_counter+2<=sound_data_end{
                    let sound_sample:i16=i16::from_le_bytes(
                        [
                            bytes[position_counter],
                            bytes[position_counter+1]
                        ]
                    );
                    //
                    sound_samples.push(sound_sample as f32/(i16::MAX as f32+1.0));
                    position_counter+=2;
                }
            }

            let riff_padding:usize=sound_chunk_size+(sound_chunk_size%2);// `RIFF` padding.
            rcl_counter=sound_data_start.saturating_add(riff_padding);
        }

        if!sound_samples.is_empty(){
            sounds.push(sound_samples);
        }
    }

    sounds
}