use super::{game_database::GameDatabase, save_reader};
use crate::{
    analyzer::{item_analyzer::ItemAnalyzer, upgrade_analyzer::UpgradeAnalyzer},
    model::{build::BuildProfile, character::Character, evaluation::ItemEvaluation, item::Item},
};

pub struct CharacterController {
    pub character: Character,
    pub characters: Vec<Character>,
    pub build: BuildProfile,
    pub candidates: Vec<Item>,
    save_paths: Vec<Option<std::path::PathBuf>>,
    database: GameDatabase,
}

impl Default for CharacterController {
    fn default() -> Self {
        let database = GameDatabase::load();
        let saved_characters = save_reader::discover_characters();
        let mut save_paths: Vec<Option<std::path::PathBuf>> = saved_characters
            .iter()
            .map(|saved| Some(saved.path.clone()))
            .collect();
        let mut characters: Vec<Character> = saved_characters
            .into_iter()
            .map(|saved| {
                let mut equipped_items = saved.equipped_items;
                for item in &mut equipped_items {
                    database.resolve_item(item);
                }
                Character {
                    name: saved.name,
                    equipped_items,
                }
            })
            .collect();
        if characters.is_empty() {
            characters.push(Character {
                name: "Burovarni".into(),
                equipped_items: vec![],
            });
            save_paths.push(None);
        }
        let selected = characters
            .iter()
            .position(|character| character.name.eq_ignore_ascii_case("Burovarni"))
            .unwrap_or(0);
        Self {
            character: characters[selected].clone(),
            characters,
            build: BuildProfile::physical_warder(),
            candidates: vec![],
            save_paths,
            database,
        }
    }
}

impl CharacterController {
    pub fn database_available(&self) -> bool {
        self.database.is_available()
    }

    pub fn database_path(&self) -> &std::path::Path {
        self.database.data_root()
    }

    pub fn selected_save_path(&self, index: usize) -> Option<&std::path::Path> {
        self.save_paths.get(index)?.as_deref()
    }

    pub fn reload_character(&mut self, index: usize) -> Result<usize, String> {
        let path = self
            .selected_save_path(index)
            .ok_or("No player.gdc path is available for this character")?
            .to_owned();
        let saved = save_reader::read_character(&path)?;
        let mut equipped_items = saved.equipped_items;
        for item in &mut equipped_items {
            self.database.resolve_item(item);
        }
        let refreshed = Character {
            name: saved.name,
            equipped_items,
        };
        let count = refreshed.equipped_items.len();
        if let Some(character) = self.characters.get_mut(index) {
            *character = refreshed.clone();
        }
        if self.character.name == refreshed.name {
            self.character = refreshed;
        }
        Ok(count)
    }

    pub fn evaluation(&self, index: usize) -> ItemEvaluation {
        let item = &self.candidates[index];
        self.matching_equipment(index)
            .into_iter()
            .map(|equipped| {
                ItemAnalyzer::evaluate(&self.character, &self.build, item, Some(equipped))
            })
            .max_by(|left, right| left.upgrade_chance.total_cmp(&right.upgrade_chance))
            .unwrap_or_else(|| ItemAnalyzer::evaluate(&self.character, &self.build, item, None))
    }

    pub fn comparison_item(&self, index: usize) -> Option<&Item> {
        let candidate = self.candidates.get(index)?;
        self.matching_equipment(index)
            .into_iter()
            .max_by(|left, right| {
                let left_score = UpgradeAnalyzer::analyze(&self.build, candidate, Some(left)).0;
                let right_score = UpgradeAnalyzer::analyze(&self.build, candidate, Some(right)).0;
                left_score.total_cmp(&right_score)
            })
    }

    fn matching_equipment(&self, index: usize) -> Vec<&Item> {
        let Some(candidate) = self.candidates.get(index) else {
            return vec![];
        };
        self.character
            .equipped_items
            .iter()
            .filter(|equipped| equipped.slot == candidate.slot)
            .collect()
    }

    pub fn add_candidate(&mut self, mut item: Item) -> usize {
        self.database.resolve_item(&mut item);
        self.candidates.push(item);
        self.candidates.len() - 1
    }

    pub fn apply_live_equipment(&mut self, mut item: Item) -> String {
        self.database.resolve_item(&mut item);
        let slot = item.slot;
        let name = item.name.clone();
        if slot == crate::model::item::ItemSlot::Unknown {
            return format!("Equipment event received for unresolved item: {name}");
        }
        // Ring identity is not represented by ItemSlot yet. Replace the first ring;
        // the next save synchronization will authoritatively restore both positions.
        if let Some(existing) = self
            .character
            .equipped_items
            .iter_mut()
            .find(|equipped| equipped.slot == slot)
        {
            *existing = item;
        } else {
            self.character.equipped_items.push(item);
        }
        if let Some(selected) = self
            .characters
            .iter_mut()
            .find(|character| character.name == self.character.name)
        {
            selected.equipped_items = self.character.equipped_items.clone();
        }
        format!("Equipment updated live · {name}")
    }

    pub fn select_character(&mut self, index: usize) {
        if let Some(character) = self.characters.get(index) {
            self.character = character.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reload_replaces_selected_equipment_from_save() {
        let mut controller = CharacterController::default();
        let Some(index) = controller
            .characters
            .iter()
            .position(|character| character.name == "Ignus")
        else {
            return;
        };
        controller.select_character(index);
        controller.character.equipped_items.clear();
        controller.characters[index].equipped_items.clear();
        let count = controller.reload_character(index).unwrap();
        assert!(count > 0);
        assert!(!controller.character.equipped_items.is_empty());
        assert_eq!(
            controller.character.equipped_items[0].base_item,
            controller.characters[index].equipped_items[0].base_item
        );
    }
}
