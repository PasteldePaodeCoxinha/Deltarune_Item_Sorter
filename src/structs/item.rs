use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct Item {
    pub name: String,
    pub chapter: u8,
    pub atk: i16,
    pub def: i16,
    pub mag: i16,
    pub weapon: bool,
    pub bonus: String,
    pub char: Vec<String>
}