use std::{fs::File, io::BufReader};
use serde_json::Value;

pub fn read_json(path: &str) -> Value {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let data:Value = serde_json::from_reader(reader).unwrap();

    return data; 
}