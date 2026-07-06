mod structs;

use std::fs::File;
use std::io::prelude::*;
use serde_json::{from_str};
use structs::item::Item;

fn read_file(path: &str) -> Vec<Item> {
    let mut file = File::open(path).expect("Error finding the JSON file");
    let mut contents = String::new();
    
    file.read_to_string(&mut contents).expect("Error converting file contents to JSON");

    from_str(&contents).unwrap()
}

fn main() {
    let path: &str = "resources/data.json";
    let mut itens: Vec<Item> =  read_file(&path);

    itens.sort_by(|a, b| b.def.cmp(&a.def));

    itens.iter().for_each(|i| println!("Nome: {}, DEF: {}", i.item_name, i.def));
}
