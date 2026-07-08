mod structs;

use std::fs::File;
use std::io::stdin;
use std::io::prelude::*;
use serde_json::{from_str};
use structs::item::Item;

fn read_file(path: &str) -> Vec<Item> {
    let mut file = File::open(path).expect("Error finding the JSON file");
    let mut contents = String::new();
    
    file.read_to_string(&mut contents).expect("Error converting file contents to JSON");

    from_str(&contents).unwrap()
}

fn format_item_string(item: &Item) -> String{
    let name_space = " ".repeat((if item.atk > 9 || item.atk < 0 {25} else {26}) - item.name.len());
    let atk_space = " ".repeat(if item.def > 9 || item.def < 0 {21} else {22});
    let def_space = " ".repeat(if item.mag > 9 || item.mag < 0 {21} else {22});
    let mag_space = " ".repeat(10);

    format!("{}{}{}{}{}{}{}{}{}", &item.name, &name_space, &item.atk, &atk_space, &item.def, &def_space, &item.mag, &mag_space, &item.bonus)
}

fn main() {
    let path: &str = "resources/data.json";
    let mut itens: Vec<Item> =  read_file(&path);

    let mut sorter = String::new();
    loop {
        println!("Type the SORTER between ATK, DEF, MAG");
        stdin().read_line(&mut sorter).unwrap();
        match sorter.to_lowercase().trim().as_ref() {
            "atk" => itens.sort_by(|a, b| b.atk.cmp(&a.atk)),
            "def" => itens.sort_by(|a, b| b.def.cmp(&a.def)),
            "mag" => itens.sort_by(|a, b| b.mag.cmp(&a.mag)),
            _ => {sorter = String::from(""); continue;}
        }

        let title_space_count = 20;
        println!("NAME{}ATK{}DEF{}MAG{}BONUS", " ".repeat(title_space_count), " ".repeat(title_space_count), " ".repeat(title_space_count), " ".repeat(title_space_count));

        itens.iter().for_each(|i| println!("{}", format_item_string(i)));
        sorter = String::from("");
    }
}
