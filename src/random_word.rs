use rand::seq::IteratorRandom;

use crate::read_json;




pub fn loop_random_word(path:&str) {
    loop {
        let mut  opt = String::new();
        println!("\x1B[2J\x1B[1;1H");
        println!("------------- Words -------------");

        // Information word
        rand_word(path);
        println!("Enter input");

        std::io::stdin().read_line(&mut opt).expect("Error en loop random number");
        let opt = opt.trim();
        
        if opt == "exit" {
            break;
        }
    }
}



fn rand_word(path: &str) {
    let mut rng = rand::rng();

    let data = read_json::read_json(path);
    let list_words = data["words"].as_object().unwrap();
    let word = match list_words.iter().choose(&mut rng) {
        Some(value) => value.clone(),
        None => {
            println!("El objeto está vacío");
            return;
        }    
    };


    println!(" word: {}\n spanish: {}\n pronuntation: {}\n latam: {}\n", word.0, word.1["espanol"], word.1["pronunciacion"]["diccionario_ipa"]  , word.1["pronunciacion"]["latina_aproximada"] );
}

