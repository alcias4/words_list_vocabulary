use rand::prelude::*;

mod  read_json;

fn main() {

    let data = read_json::read_json("data/vocabulary.json");
    let list_words =  &data["words"];

    println!("{:?}", list_words["be"]);

  
}


