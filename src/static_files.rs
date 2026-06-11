use std::{fs::File, io::Read};

pub fn read_static(file_path: &str) -> String {
    let mut index = File::open(file_path).unwrap();
    let mut contents = String::new();
    index.read_to_string(&mut contents).unwrap();
    contents
}
