use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct Item {
    pub name: String,
    pub chapter: u8,
    pub atk: i8,
    pub def: i8,
    pub mag: i8,
    pub weapon: bool,
    pub bonus: String,
    pub char: Vec<String>
}