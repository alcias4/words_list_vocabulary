



mod  read_json;
mod random_word;
mod sequence_words;

fn main() {
    let path = "data/vocabulary.json";

    loop {
        println!("\x1B[2J\x1B[1;1H");
        println!("Learning English with cli");
        println!("1) Random words \n2) Sequence words \n3) Exit");
        println!("Enter number between 1-3");

        let mut  opt = String::new();
        std::io::stdin().read_line(&mut opt).expect("Error read line into");
        let opt:i32 =  opt.trim().parse::<i32>().unwrap();

        match opt {
            1 => random_word::loop_random_word(path),
            2 => sequence_words::sequence_words(path),
            3 => break,
            _ => println!("Error number"),
        }
    }

  
}


