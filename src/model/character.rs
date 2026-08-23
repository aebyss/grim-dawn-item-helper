use super::item::Item;

#[derive(Debug, Clone)]
pub struct Character {
    pub name: String,
    pub equipped_items: Vec<Item>,
}
