#![allow(unused)]

use std::fs;
use std::path::PathBuf;

pub(crate)fn get_files(folder_path:&str)->Vec<PathBuf>{
    let mut files:Vec<PathBuf>=Vec::new();

    for raw_path in fs::read_dir(folder_path).unwrap(){
        let path:PathBuf=raw_path.unwrap().path();
        if path.is_file(){
            files.push(path)
        }
    }

    println!("{}",files.len());

    return files
}