use super::seed_roll;
use crate::model::{
    item::{AffixQuality, Item, ItemSlot, SkillBonus},
    stats::DamageType,
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

pub struct GameDatabase {
    data_root: PathBuf,
    database_root: PathBuf,
    tags: HashMap<String, String>,
}

impl GameDatabase {
    pub fn load() -> Self {
        let root = discover_data_root();
        let mut tags = HashMap::new();
        visit_files(&root.join("text"), &mut |path| {
            if path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("txt"))
            {
                if let Ok(text) = fs::read_to_string(path) {
                    for line in text.lines() {
                        if let Some((tag, value)) = line.trim().split_once('=') {
                            tags.insert(tag.trim().to_string(), strip_color_codes(value.trim()));
                        }
                    }
                }
            }
        });
        Self {
            data_root: root.clone(),
            database_root: root.join("database"),
            tags,
        }
    }

    pub fn is_available(&self) -> bool {
        self.database_root.join("records").is_dir() && !self.tags.is_empty()
    }

    pub fn data_root(&self) -> &Path {
        &self.data_root
    }

    pub fn resolve_item(&self, item: &mut Item) {
        let base = self.record_name(&item.base_item);
        let prefix = item
            .prefix
            .as_deref()
            .and_then(|record| self.record_name(record));
        let suffix = item
            .suffix
            .as_deref()
            .and_then(|record| self.record_name(record));
        let mut parts = Vec::new();
        if let Some(prefix) = prefix {
            parts.push(prefix);
        }
        if let Some(base) = base {
            parts.push(base);
        } else {
            parts.push(fallback_name(&item.base_item));
        }
        if let Some(suffix) = suffix {
            parts.push(suffix);
        }
        item.name = parts.join(" ");
        let base_data = self.record_data(&item.base_item);
        item.slot = base_data
            .as_ref()
            .map_or(ItemSlot::Unknown, slot_from_record);
        if let Some(data) = &base_data {
            item.quality.base_quality =
                quality_value(data.get("itemClassification").map(String::as_str));
        }
        let prefix_data = item
            .prefix
            .as_deref()
            .and_then(|record| self.record_data(record));
        let suffix_data = item
            .suffix
            .as_deref()
            .and_then(|record| self.record_data(record));
        if let Some(base_data) = &base_data {
            if let Some(rolled) = seed_roll::roll(
                base_data,
                prefix_data.as_ref(),
                suffix_data.as_ref(),
                item.seed,
            ) {
                add_stats(item, &rolled);
            } else {
                for data in [Some(base_data), prefix_data.as_ref(), suffix_data.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    add_stats(item, data);
                }
            }
            for data in [Some(base_data), prefix_data.as_ref(), suffix_data.as_ref()]
                .into_iter()
                .flatten()
            {
                self.add_skill_bonuses(item, data);
            }
        }
        for record in item.additional_records.clone() {
            if let Some(data) = self.record_data(&record) {
                add_stats(item, &data);
                self.add_skill_bonuses(item, &data);
            }
        }
        item.quality.base_damage_types = damage_types(item, false, false);
        item.quality.prefix = item
            .prefix
            .as_deref()
            .and_then(|record| self.affix_quality(record));
        item.quality.suffix = item
            .suffix
            .as_deref()
            .and_then(|record| self.affix_quality(record));
    }

    fn record_name(&self, record: &str) -> Option<String> {
        if record.is_empty() {
            return None;
        }
        let normalized = record.replace('\\', "/");
        let path = self.database_root.join(&normalized);
        let text = fs::read_to_string(path).ok()?;
        let mut fallback = None;
        for line in text.lines() {
            let Some((key, value)) = line.split_once(',') else {
                continue;
            };
            let value = value.trim_end_matches(',').trim();
            match key {
                "itemNameTag" | "lootRandomizerName" | "description" => {
                    if let Some(name) = self.tags.get(value) {
                        return Some(name.clone());
                    }
                }
                "FileDescription" if !value.is_empty() => fallback = Some(value.to_string()),
                _ => {}
            }
        }
        fallback
    }

    fn record_data(&self, record: &str) -> Option<HashMap<String, String>> {
        let path = self.database_root.join(record.replace('\\', "/"));
        let text = fs::read_to_string(path).ok()?;
        Some(
            text.lines()
                .filter_map(|line| {
                    let (key, value) = line.split_once(',')?;
                    Some((
                        key.to_string(),
                        value.trim_end_matches(',').trim().to_string(),
                    ))
                })
                .collect(),
        )
    }

    fn add_skill_bonuses(&self, item: &mut Item, data: &HashMap<String, String>) {
        for index in 1..=10 {
            let Some(record) = data.get(&format!("augmentSkillName{index}")) else {
                continue;
            };
            let levels = number(data, &format!("augmentSkillLevel{index}")) as i32;
            if levels <= 0 {
                continue;
            }
            let name = self
                .record_data(record)
                .and_then(|skill| {
                    skill
                        .get("skillDisplayName")
                        .and_then(|tag| self.tags.get(tag))
                        .cloned()
                })
                .unwrap_or_else(|| fallback_name(record));
            if let Some(existing) = item
                .skill_bonuses
                .iter_mut()
                .find(|bonus| bonus.skill_name == name)
            {
                existing.levels += levels;
            } else {
                item.skill_bonuses.push(SkillBonus {
                    skill_name: name,
                    levels,
                });
            }
        }
    }

    fn affix_quality(&self, record: &str) -> Option<AffixQuality> {
        let data = self.record_data(record)?;
        let name = self
            .record_name(record)
            .unwrap_or_else(|| fallback_name(record));
        let quality = quality_value(data.get("itemClassification").map(String::as_str));
        let damage_types = damage_types_from_data(&data);
        Some(AffixQuality {
            name,
            quality,
            damage_types,
        })
    }
}

fn discover_data_root() -> PathBuf {
    let mut candidates = Vec::new();
    if let Some(path) = std::env::var_os("GD_ITEM_ASSISTANT_DATA_DIR") {
        candidates.push(PathBuf::from(path));
    }
    if let Ok(executable) = std::env::current_exe()
        && let Some(directory) = executable.parent()
    {
        candidates.push(directory.join("data/gd-data"));
        candidates.push(directory.join("gd-data"));
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        candidates.push(PathBuf::from(path).join("grim-dawn-item-assistant/gd-data"));
    } else if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(home).join(".local/share/grim-dawn-item-assistant/gd-data"));
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("work/gd-data"));
    candidates
        .into_iter()
        .find(|path| path.join("database/records").is_dir() && path.join("text").is_dir())
        .unwrap_or_else(|| {
            std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
                })
                .unwrap_or_else(|| PathBuf::from("."))
                .join("grim-dawn-item-assistant/gd-data")
        })
}

fn number(data: &HashMap<String, String>, key: &str) -> f32 {
    data.get(key)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0.0)
}

fn add_stats(item: &mut Item, data: &HashMap<String, String>) {
    let s = &mut item.stats;
    s.weapon_physical_min += number(data, "offensivePhysicalMin");
    s.weapon_physical_max += number(data, "offensivePhysicalMax");
    s.bonus_physical_min += number(data, "offensiveBonusPhysicalMin");
    s.bonus_physical_max += number(data, "offensiveBonusPhysicalMax");
    if s.bonus_physical_max == 0.0 && s.bonus_physical_min > 0.0 {
        s.bonus_physical_max = s.bonus_physical_min;
    }
    let trauma_min = number(data, "offensiveSlowPhysicalMin");
    let trauma_max = number(data, "offensiveSlowPhysicalMax");
    let trauma_duration = number(data, "offensiveSlowPhysicalDurationMin");
    if trauma_min > 0.0 {
        s.internal_trauma_min += trauma_min * trauma_duration.max(1.0);
        s.internal_trauma_max += trauma_max.max(trauma_min) * trauma_duration.max(1.0);
        s.internal_trauma_duration = s.internal_trauma_duration.max(trauma_duration);
    }
    s.internal_trauma_damage_percent += number(data, "offensiveSlowPhysicalModifier");
    s.internal_trauma_duration_percent += number(data, "offensiveSlowPhysicalDurationModifier");
    s.physical_damage_percent +=
        number(data, "offensivePhysicalModifier") + number(data, "offensiveBonusPhysicalModifier");
    s.fire_damage_percent += number(data, "offensiveFireModifier");
    s.cold_damage_percent += number(data, "offensiveColdModifier");
    s.lightning_damage_percent += number(data, "offensiveLightningModifier");
    s.acid_damage_percent += number(data, "offensivePoisonModifier");
    s.vitality_damage_percent += number(data, "offensiveLifeModifier");
    s.chaos_damage_percent += number(data, "offensiveChaosModifier");
    s.aether_damage_percent += number(data, "offensiveAetherModifier");
    s.bleeding_damage_percent += number(data, "offensiveSlowBleedingModifier");
    s.critical_damage_percent += number(data, "offensiveCritDamageModifier");
    s.physical_retaliation += retaliation_average(data, "Physical");
    s.fire_retaliation += retaliation_average(data, "Fire");
    s.cold_retaliation += retaliation_average(data, "Cold");
    s.lightning_retaliation += retaliation_average(data, "Lightning");
    s.acid_retaliation += retaliation_average(data, "Poison");
    s.vitality_retaliation += retaliation_average(data, "Life");
    s.chaos_retaliation += retaliation_average(data, "Chaos");
    s.aether_retaliation += retaliation_average(data, "Aether");
    s.physical_retaliation_percent += number(data, "retaliationPhysicalModifier");
    s.fire_retaliation_percent += number(data, "retaliationFireModifier");
    s.cold_retaliation_percent += number(data, "retaliationColdModifier");
    s.lightning_retaliation_percent += number(data, "retaliationLightningModifier");
    s.acid_retaliation_percent += number(data, "retaliationPoisonModifier");
    s.vitality_retaliation_percent += number(data, "retaliationLifeModifier");
    s.chaos_retaliation_percent += number(data, "retaliationChaosModifier");
    s.aether_retaliation_percent += number(data, "retaliationAetherModifier");
    s.retaliation_damage_percent += number(data, "retaliationTotalDamageModifier");
    s.offensive_ability += number(data, "characterOffensiveAbility");
    s.physique += number(data, "characterStrength");
    s.health_percent += number(data, "characterLifeModifier");
    s.attack_speed_percent += number(data, "characterAttackSpeedModifier");
    if data
        .get("conversionInType")
        .is_some_and(|kind| kind == "Elemental")
        && data
            .get("conversionOutType")
            .is_some_and(|kind| kind == "Physical")
    {
        s.elemental_to_physical_conversion += number(data, "conversionPercentage");
    }
    s.defensive_ability += number(data, "characterDefensiveAbility");
    s.health += number(data, "characterLife");
    s.energy += number(data, "characterMana");
    s.armor += number(data, "defensiveProtection");
    s.armor_absorption_percent += number(data, "defensiveAbsorptionModifier");
    s.block_chance += number(data, "defensiveBlockChance");
    s.block_amount += number(data, "defensiveBlock");
    s.block_chance_modifier += number(data, "defensiveBlockModifier");
    s.block_amount_modifier += number(data, "defensiveBlockAmountModifier");
    s.physical_resistance += number(data, "defensivePhysical");
    s.fire_resistance += number(data, "defensiveFire");
    s.cold_resistance += number(data, "defensiveCold");
    s.lightning_resistance += number(data, "defensiveLightning");
    s.acid_resistance += number(data, "defensivePoison");
    s.vitality_resistance += number(data, "defensiveLife");
    s.chaos_resistance += number(data, "defensiveChaos");
    s.aether_resistance += number(data, "defensiveAether");
    s.bleeding_resistance += number(data, "defensiveBleeding");
}

fn retaliation_average(data: &HashMap<String, String>, kind: &str) -> f32 {
    let min = number(data, &format!("retaliation{kind}Min"));
    let max = number(data, &format!("retaliation{kind}Max"));
    let flat = if max > 0.0 { (min + max) / 2.0 } else { min };
    flat
}

fn slot_from_record(data: &HashMap<String, String>) -> ItemSlot {
    match data.get("Class").map(String::as_str).unwrap_or("") {
        "ArmorProtective_Head" => ItemSlot::Head,
        "ArmorProtective_Chest" | "ArmorMisc_Clothing" | "ArmorMisc_Vestment" => ItemSlot::Chest,
        "ArmorProtective_Shoulders" => ItemSlot::Shoulders,
        "ArmorProtective_Hands" => ItemSlot::Hands,
        "ArmorProtective_Legs" => ItemSlot::Legs,
        "ArmorProtective_Feet" => ItemSlot::Feet,
        "ArmorJewelry_Amulet" => ItemSlot::Amulet,
        "ArmorJewelry_Medal" => ItemSlot::Medal,
        "ArmorJewelry_Ring" => ItemSlot::Ring,
        "ArmorProtective_Waist" => ItemSlot::Belt,
        "WeaponArmor_Shield" => ItemSlot::Shield,
        "WeaponArmor_Offhand" => ItemSlot::OffHand,
        class if class.starts_with("Weapon") => ItemSlot::Weapon,
        _ => ItemSlot::Unknown,
    }
}

fn quality_value(classification: Option<&str>) -> f32 {
    match classification.unwrap_or("") {
        "Legendary" => 100.0,
        "Epic" => 88.0,
        "Rare" => 75.0,
        "Magical" => 55.0,
        "Common" => 30.0,
        _ => 20.0,
    }
}

fn damage_types_from_data(data: &HashMap<String, String>) -> Vec<DamageType> {
    let mappings = [
        (DamageType::Physical, "offensivePhysicalModifier"),
        (DamageType::Fire, "offensiveFireModifier"),
        (DamageType::Cold, "offensiveColdModifier"),
        (DamageType::Lightning, "offensiveLightningModifier"),
        (DamageType::Acid, "offensivePoisonModifier"),
        (DamageType::Vitality, "offensiveLifeModifier"),
        (DamageType::Chaos, "offensiveChaosModifier"),
        (DamageType::Aether, "offensiveAetherModifier"),
        (DamageType::Bleeding, "offensiveSlowBleedingModifier"),
    ];
    mappings
        .into_iter()
        .filter_map(|(kind, key)| (number(data, key) > 0.0).then_some(kind))
        .collect()
}

fn damage_types(item: &Item, _prefix: bool, _suffix: bool) -> Vec<DamageType> {
    [
        DamageType::Physical,
        DamageType::Fire,
        DamageType::Cold,
        DamageType::Lightning,
        DamageType::Acid,
        DamageType::Vitality,
        DamageType::Chaos,
        DamageType::Aether,
        DamageType::Bleeding,
    ]
    .into_iter()
    .filter(|kind| item.stats.damage(*kind) > 0.0)
    .collect()
}

fn visit_files(directory: &Path, visitor: &mut impl FnMut(&Path)) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit_files(&path, visitor);
        } else {
            visitor(&path);
        }
    }
}

fn fallback_name(record: &str) -> String {
    record
        .replace('\\', "/")
        .rsplit('/')
        .next()
        .unwrap_or(record)
        .trim_end_matches(".dbr")
        .replace('_', " ")
}

fn strip_color_codes(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut output = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '^' && index + 1 < chars.len() {
            index += 2;
        } else {
            output.push(chars[index]);
            index += 1;
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{item::ItemQualityMetadata, stats::ItemStats};
    #[test]
    fn resolves_installed_item_tag() {
        let database = GameDatabase::load();
        if !database.is_available() {
            return;
        }
        assert_eq!(
            database
                .record_name("records/items/gearshoulders/c010_shoulder.dbr")
                .as_deref(),
            Some("Shoulderguards of Perdition")
        );
        assert_eq!(
            database
                .record_name("records/items/crafting/consumables/crystal_aethercluster01.dbr")
                .as_deref(),
            Some("Aether Cluster")
        );
    }

    #[test]
    fn enriches_live_item_stats_and_slot() {
        let database = GameDatabase::load();
        if !database.is_available() {
            return;
        }
        let mut item = Item {
            name: String::new(),
            base_item: "records/items/gearweapons/axe1h/b008f_axe.dbr".into(),
            prefix: None,
            suffix: Some("records/items/lootaffixes/suffix/a028c_off_dmg%phys_07_we.dbr".into()),
            additional_records: vec![],
            seed: 0,
            seed_rerolls: 0,
            slot: ItemSlot::Unknown,
            stats: ItemStats::default(),
            skill_bonuses: vec![],
            quality: ItemQualityMetadata::default(),
        };
        database.resolve_item(&mut item);
        assert_eq!(item.slot, ItemSlot::Weapon);
        assert!(item.stats.physical_damage_percent > 0.0);
        assert!(item.name.contains("Aetherscorched Cleaver"));
    }

    #[test]
    fn reads_retaliation_and_block_fields() {
        let database = GameDatabase::load();
        if !database.is_available() {
            return;
        }
        let mut item = Item {
            name: String::new(),
            base_item: "records/items/gearweapons/blunt1h/d104_blunt.dbr".into(),
            prefix: None,
            suffix: None,
            additional_records: vec![],
            seed: 0,
            seed_rerolls: 0,
            slot: ItemSlot::Unknown,
            stats: ItemStats::default(),
            skill_bonuses: vec![],
            quality: ItemQualityMetadata::default(),
        };
        database.resolve_item(&mut item);
        assert!(item.stats.physical_retaliation > 0.0);
        assert!(item.stats.block_amount_modifier > 0.0);
    }

    #[test]
    fn seed_roll_matches_in_game_tooltip() {
        let database = GameDatabase::load();
        if !database.is_available() {
            return;
        }
        let mut item = Item {
            name: String::new(),
            base_item: "records/items/gearweapons/guns1h/b201a_gun1h.dbr".into(),
            prefix: Some("records/items/lootaffixes/prefix/b_wpn005_melee1h_b.dbr".into()),
            suffix: Some("records/items/lootaffixes/suffix/a038c_off_dmg%aether_01b_we.dbr".into()),
            additional_records: vec![],
            seed: 228_224_149,
            seed_rerolls: 0,
            slot: ItemSlot::Unknown,
            stats: ItemStats::default(),
            skill_bonuses: vec![],
            quality: ItemQualityMetadata::default(),
        };
        database.resolve_item(&mut item);
        assert_eq!(item.stats.physical_damage_percent, 48.0);
        assert_eq!(item.stats.aether_damage_percent, 21.0);
        assert_eq!(item.stats.offensive_ability, 27.0);
        assert_eq!(item.stats.bonus_physical_min, 10.0);
        assert_eq!(item.stats.internal_trauma_min, 50.0);
        assert_eq!(item.stats.internal_trauma_damage_percent, 27.0);
        assert_eq!(item.stats.internal_trauma_duration_percent, 48.0);
        assert_eq!(item.stats.elemental_to_physical_conversion.round(), 59.0);
        assert_eq!(item.stats.physique, 9.0);
        assert_eq!(item.stats.health_percent, 4.0);
        assert_eq!(item.stats.attack_speed_percent, 4.0);
    }
}
