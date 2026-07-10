mod structs;

use serde_json::from_str;
use std::io::prelude::*;
use std::{env, fs::File};
use structs::item::Item;

fn read_file(path: &str) -> Vec<Item> {
    let mut file = File::open(path).expect("Error finding the JSON file");
    let mut contents = String::new();

    file.read_to_string(&mut contents)
        .expect("Error converting file contents to JSON");

    from_str(&contents).unwrap()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        let path: &str = "resources/data.json";
        let mut itens: Vec<Item> = read_file(&path);

        if args.len() > 2 && args[2] != "na" {
            itens = itens
                .into_iter()
                .filter(|i| i.char.contains(&args[2]))
                .collect::<Vec<Item>>();
        }
        if args.len() > 3 {
            itens = itens
                .into_iter()
                .filter(|i| i.chapter <= args[3].parse::<u8>().unwrap()) 
                .collect::<Vec<Item>>();
        }

        match args[1].to_lowercase().trim().as_ref() {
            "atk" => itens.sort_by(|a, b| b.atk.cmp(&a.atk)),
            "def" => itens.sort_by(|a, b| b.def.cmp(&a.def)),
            "mag" => itens.sort_by(|a, b| b.mag.cmp(&a.mag)),
            _ => println!("Undefined value!"),
        }

        dbg!(&itens);
    } else {
        println!("Insufficient ARGs!");
    }
}
