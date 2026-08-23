use super::stats::{DamageType, ItemStats};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemSlot {
    Head,
    Chest,
    Shoulders,
    Hands,
    Legs,
    Feet,
    Weapon,
    OffHand,
    Shield,
    Amulet,
    Medal,
    Ring,
    Belt,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct SkillBonus {
    pub skill_name: String,
    pub levels: i32,
}

#[derive(Debug, Clone)]
pub struct AffixQuality {
    pub name: String,
    pub quality: f32,
    pub damage_types: Vec<DamageType>,
}

#[derive(Debug, Clone)]
pub struct ItemQualityMetadata {
    pub base_quality: f32,
    pub base_damage_types: Vec<DamageType>,
    pub prefix: Option<AffixQuality>,
    pub suffix: Option<AffixQuality>,
}

impl Default for ItemQualityMetadata {
    fn default() -> Self {
        Self {
            base_quality: 50.0,
            base_damage_types: vec![],
            prefix: None,
            suffix: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub base_item: String,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub additional_records: Vec<String>,
    /// Seed used by Grim Dawn to roll base, prefix, and suffix attributes.
    pub seed: u32,
    pub seed_rerolls: u32,
    pub slot: ItemSlot,
    pub stats: ItemStats,
    pub skill_bonuses: Vec<SkillBonus>,
    pub quality: ItemQualityMetadata,
}
