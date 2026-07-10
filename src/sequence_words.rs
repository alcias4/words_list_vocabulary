

use crate::read_json::read_json;

pub fn sequence_words(path: &str) {


    let data = read_json(path);
    let list_words = data["words"].as_object().unwrap();

        for (key, value) in list_words {
            println!("\x1B[2J\x1B[1;1H");
            println!("------------- Words -------------");
            let mut  opt = String::new();
  
  
            println!(
                " word: {}\n spanish: {}\n pronunciation: {}\n latam: {}\n tags: {:} ", 
                key, value["espanol"].as_str().unwrap(), 
                value["pronunciacion"]["diccionario_ipa"].as_str().unwrap()  ,
                value["pronunciacion"]["latina_aproximada"].as_str().unwrap(),
                value["tags"]
            );

            println!("exit or enter for continue");
            std::io::stdin().read_line(&mut opt).expect("Error line");
            let opt = opt.trim();
            if opt == "exit" {
                break;
            }
        }
}