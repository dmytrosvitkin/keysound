use rdev::Key;

pub(crate)fn add_held(key_buffer:&mut[Option<Key>;10],current_key:Key)->bool{
    for key in key_buffer.iter(){
        if Some(current_key)==*key{
            return false
        }
    }
    //
    for key in key_buffer.iter_mut(){
        if key.is_none(){
            *key=Some(current_key);
            return true
        }
    }
    //
    true
}

pub(crate)fn remove_held(key_buffer:&mut[Option<Key>;10],current_key:Key){
    for key in key_buffer.iter_mut(){
        if *key==Some(current_key){
            *key=None;
            return
        }
    }
}