use std::fs::File;
use std::io::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{from_str};

#[derive(Deserialize, Serialize)]
struct Item {
    item_name: String,
    chapter: u8,
    atk: i16,
    def: i16,
    mag: i16,
    weapon: bool,
    bonus: String,
    char: Vec<String>
}

fn read_file(path: &str) -> Vec<Item> {
    let mut file = File::open(path).expect("Error finding the JSON file");
    let mut contents = String::new();
    
    file.read_to_string(&mut contents).expect("Error converting file contents to JSON");

    from_str(&contents).unwrap()
}

fn main() {
    let path: &str = "resources/data.json";
    let mut itens: Vec<Item> =  read_file(&path);

    itens.sort_by(|a, b| b.atk.cmp(&a.atk));

    itens.iter().for_each(|i| println!("Nome: {}, ATK: {}", i.item_name, i.atk));
}
