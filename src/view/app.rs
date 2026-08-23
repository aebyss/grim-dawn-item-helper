use std::{
    collections::HashMap,
    fs,
    sync::mpsc::Receiver,
    time::{Duration, Instant, SystemTime},
};

use crate::{
    controller::{
        character_controller::CharacterController,
        hook_listener::{self, PickupEvent},
    },
    model::evaluation::Verdict,
    model::item::ItemSlot,
    model::stats::DamageType,
};
use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppTab {
    Assistant,
    Comparison,
    BuildProfile,
}

pub struct ItemAssistantApp {
    controller: CharacterController,
    selected: Option<usize>,
    status: String,
    pickup_events: Receiver<PickupEvent>,
    selected_character: usize,
    tab: AppTab,
    skill_text: String,
    character_profiles: HashMap<String, crate::model::build::BuildProfile>,
    save_signature: Option<SaveSignature>,
    pending_save: Option<(SaveSignature, Instant)>,
    last_save_check: Instant,
    equipment_message: String,
    equipment_refreshed_at: Option<Instant>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SaveSignature {
    modified: Option<SystemTime>,
    length: u64,
}

impl Default for ItemAssistantApp {
    fn default() -> Self {
        Self::new(None)
    }
}

impl ItemAssistantApp {
    pub fn new(storage: Option<&dyn eframe::Storage>) -> Self {
        let controller = CharacterController::default();
        let selected_character = controller
            .characters
            .iter()
            .position(|character| character.name == controller.character.name)
            .unwrap_or(0);
        let mut character_profiles = HashMap::new();
        for character in &controller.characters {
            let profile = storage
                .and_then(|storage| storage.get_string(&profile_key(&character.name)))
                .as_deref()
                .and_then(decode_profile)
                .unwrap_or_else(|| default_profile_for_character(&character.name));
            character_profiles.insert(character.name.clone(), profile);
        }
        let mut controller = controller;
        if let Some(profile) = character_profiles.get(&controller.character.name) {
            controller.build = profile.clone();
        }
        let save_signature = controller
            .selected_save_path(selected_character)
            .and_then(save_signature);
        Self {
            skill_text: controller.build.important_skills.join("\n"),
            controller,
            selected: None,
            status: "Starting pickup listener…".into(),
            pickup_events: hook_listener::start_pickup_listener(),
            selected_character,
            tab: AppTab::Assistant,
            character_profiles,
            save_signature,
            pending_save: None,
            last_save_check: Instant::now(),
            equipment_message: "Equipment loaded from save".into(),
            equipment_refreshed_at: Some(Instant::now()),
        }
    }
}

impl eframe::App for ItemAssistantApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_equipment_save();
        while let Ok(event) = self.pickup_events.try_recv() {
            match event {
                PickupEvent::Status(status) => self.status = status,
                PickupEvent::Item(item) => {
                    self.selected = Some(self.controller.add_candidate(item));
                    if self.selected.is_some_and(|index| {
                        self.controller.candidates[index].slot != ItemSlot::Unknown
                    }) {
                        self.tab = AppTab::Comparison;
                    }
                    self.status = "New inventory item received from the live hook.".into();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                }
                PickupEvent::Equipped(item) => {
                    self.equipment_message = self.controller.apply_live_equipment(item);
                    self.equipment_refreshed_at = Some(Instant::now());
                }
            }
        }
        ctx.request_repaint_after(Duration::from_millis(250));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Grim Dawn Item Assistant");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, AppTab::Assistant, "Item Assistant");
                ui.selectable_value(&mut self.tab, AppTab::Comparison, "Comparison");
                ui.selectable_value(&mut self.tab, AppTab::BuildProfile, "Build Profile");
            });
            ui.separator();
            if !self.controller.database_available() {
                ui.colored_label(
                    egui::Color32::LIGHT_RED,
                    "Game database not prepared — item names and comparisons are unavailable.",
                );
                ui.label(format!(
                    "Expected data at: {}",
                    self.controller.database_path().display()
                ));
                ui.label("Run setup-data.sh from the downloaded release, then restart the assistant.");
                ui.separator();
            }
            ui.horizontal(|ui| {
                let active = self.status == "Pickup observer active";
                let color = if active {
                    egui::Color32::LIGHT_GREEN
                } else {
                    egui::Color32::YELLOW
                };
                ui.colored_label(
                    color,
                    if active {
                        "● Connected"
                    } else {
                        "● Waiting"
                    },
                );
                ui.label(&self.status);
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Character:");
                let current_name = self.controller.character.name.clone();
                egui::ComboBox::from_id_salt("character")
                    .selected_text(current_name)
                    .show_ui(ui, |ui| {
                        for (index, character) in self.controller.characters.iter().enumerate() {
                            ui.selectable_value(
                                &mut self.selected_character,
                                index,
                                &character.name,
                            );
                        }
                    });
                if ui.button("Reload equipment").clicked() {
                    self.reload_equipment("Equipment reloaded manually");
                }
            });
            if self
                .controller
                .characters
                .get(self.selected_character)
                .is_some_and(|character| character.name != self.controller.character.name)
            {
                self.remember_active_profile();
                self.controller.select_character(self.selected_character);
                self.restore_selected_profile();
                self.reset_save_watch();
            }
            ui.small(self.equipment_status_text());
            if let Some(path) = self
                .controller
                .selected_save_path(self.selected_character)
            {
                ui.small(format!("Watching: {}", path.display()));
            }
            ui.label(format!("Build: {}", self.controller.build.name));
            if self.tab == AppTab::BuildProfile {
                self.build_profile_ui(ui);
                self.remember_active_profile();
                return;
            }
            if self.tab == AppTab::Comparison {
                self.comparison_ui(ui);
                return;
            }
            ui.collapsing(
                format!(
                    "Equipped items ({})",
                    self.controller.character.equipped_items.len()
                ),
                |ui| {
                    if self.controller.character.equipped_items.is_empty() {
                        ui.label("No equipped items found in the latest save.");
                    } else {
                        for item in &self.controller.character.equipped_items {
                            ui.label(format!("{:?}: {}", item.slot, item.name));
                        }
                    }
                },
            );
            ui.separator();

            let Some(selected) = self.selected else {
                ui.heading("Waiting for an item pickup");
                ui.label("Start Grim Dawn (x64), enter a character, and pick up an item.");
                return;
            };

            ui.heading("Picked-up Item");
            egui::ComboBox::from_id_salt("candidate")
                .selected_text(&self.controller.candidates[selected].name)
                .show_ui(ui, |ui| {
                    for (index, item) in self.controller.candidates.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, Some(index), &item.name);
                    }
                });
            let selected = self.selected.unwrap_or(selected);
            let item = &self.controller.candidates[selected];
            ui.small(format!("Base record: {}", item.base_item));
            if let Some(prefix) = &item.prefix {
                ui.small(format!("Prefix record: {prefix}"));
            }
            if let Some(suffix) = &item.suffix {
                ui.small(format!("Suffix record: {suffix}"));
            }
            if item.slot == ItemSlot::Unknown {
                ui.add_space(12.0);
                ui.heading("NON-EQUIPMENT");
                ui.label(
                    "Consumables, components, quest items, and materials are not scored as gear.",
                );
                return;
            }
            let result = self.controller.evaluation(selected);
            let color = match result.verdict {
                Verdict::Keep => egui::Color32::LIGHT_GREEN,
                Verdict::Maybe => egui::Color32::YELLOW,
                Verdict::Sell => egui::Color32::LIGHT_RED,
            };
            ui.add_space(12.0);
            ui.colored_label(color, egui::RichText::new(result.verdict.label()).heading());
            egui::Grid::new("scores").show(ui, |ui| {
                ui.label("Build relevance");
                ui.label(format!("{:.0}%", result.build_relevance));
                ui.end_row();
                ui.label("Estimated upgrade");
                if !self
                    .controller
                    .character
                    .equipped_items
                    .iter()
                    .any(|equipped| equipped.slot == item.slot)
                {
                    ui.label("N/A — equipped item unavailable");
                } else {
                    ui.label(format!("{:.0}%", result.upgrade_chance));
                }
                ui.end_row();
                ui.label("Roll quality");
                ui.label(format!("{:.0}%", result.roll_quality));
                ui.end_row();
            });
            if item.seed == 0 {
                ui.small("No item seed was available; equipment differences use nominal database values.");
            } else {
                ui.small(format!("Seed-aware values (item seed {}).", item.seed));
            }
            ui.separator();
            ui.heading("Reasons");
            for reason in &result.reasons {
                ui.label(format!("+ {reason}"));
            }
            ui.separator();
            ui.heading("Downsides");
            if result.downsides.is_empty() {
                ui.label("None identified");
            } else {
                for downside in &result.downsides {
                    ui.label(format!("- {downside}"));
                }
            }
        });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.remember_active_profile();
        for (character, profile) in &self.character_profiles {
            storage.set_string(&profile_key(character), encode_profile(profile));
        }
    }
}

impl ItemAssistantApp {
    fn poll_equipment_save(&mut self) {
        const CHECK_INTERVAL: Duration = Duration::from_millis(500);
        const STABLE_FOR: Duration = Duration::from_millis(750);
        if self.last_save_check.elapsed() < CHECK_INTERVAL {
            return;
        }
        self.last_save_check = Instant::now();
        let Some(path) = self.controller.selected_save_path(self.selected_character) else {
            return;
        };
        let Some(current) = save_signature(path) else {
            self.equipment_message = "Waiting for player.gdc".into();
            return;
        };
        if self.save_signature.is_none() {
            self.save_signature = Some(current);
            return;
        }
        if self.save_signature == Some(current) {
            self.pending_save = None;
            return;
        }
        match self.pending_save {
            Some((pending, since)) if pending == current && since.elapsed() >= STABLE_FOR => {
                self.reload_equipment("Equipment updated automatically");
            }
            Some((pending, _)) if pending == current => {
                self.equipment_message = "Save changed; waiting for write to finish…".into();
            }
            _ => {
                self.pending_save = Some((current, Instant::now()));
                self.equipment_message = "Save changed; waiting for write to finish…".into();
            }
        }
    }

    fn reload_equipment(&mut self, success_message: &str) {
        match self.controller.reload_character(self.selected_character) {
            Ok(count) => {
                let main_items = self
                    .controller
                    .character
                    .equipped_items
                    .iter()
                    .filter(|item| {
                        matches!(
                            item.slot,
                            ItemSlot::Weapon | ItemSlot::OffHand | ItemSlot::Shield
                        )
                    })
                    .map(|item| item.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" + ");
                self.equipment_message = if main_items.is_empty() {
                    format!("{success_message} ({count} equipped items)")
                } else {
                    format!("{success_message} · {main_items}")
                };
                self.equipment_refreshed_at = Some(Instant::now());
                self.save_signature = self
                    .controller
                    .selected_save_path(self.selected_character)
                    .and_then(save_signature);
                self.pending_save = None;
            }
            Err(error) => {
                self.equipment_message = format!("Equipment reload failed: {error}");
            }
        }
    }

    fn reset_save_watch(&mut self) {
        self.save_signature = self
            .controller
            .selected_save_path(self.selected_character)
            .and_then(save_signature);
        self.pending_save = None;
        self.last_save_check = Instant::now();
        self.equipment_message = "Equipment loaded for selected character".into();
        self.equipment_refreshed_at = Some(Instant::now());
    }

    fn equipment_status_text(&self) -> String {
        let age = self
            .equipment_refreshed_at
            .map(|instant| instant.elapsed().as_secs());
        match age {
            Some(seconds) if seconds < 5 => format!("{} · just now", self.equipment_message),
            Some(seconds) if seconds < 60 => {
                format!("{} · {seconds}s ago", self.equipment_message)
            }
            Some(seconds) => format!("{} · {}m ago", self.equipment_message, seconds / 60),
            None => self.equipment_message.clone(),
        }
    }

    fn remember_active_profile(&mut self) {
        self.character_profiles.insert(
            self.controller.character.name.clone(),
            self.controller.build.clone(),
        );
    }

    fn restore_selected_profile(&mut self) {
        let name = self.controller.character.name.clone();
        let profile = self
            .character_profiles
            .entry(name.clone())
            .or_insert_with(|| default_profile_for_character(&name))
            .clone();
        self.controller.build = profile;
        self.skill_text = self.controller.build.important_skills.join("\n");
    }

    fn comparison_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.heading("Equipment Comparison");
        let Some(fallback) = self.selected else {
            ui.label("Pick up a gear item to compare it with the selected character's equipment.");
            return;
        };
        egui::ComboBox::from_id_salt("comparison_candidate")
            .selected_text(&self.controller.candidates[fallback].name)
            .show_ui(ui, |ui| {
                for (index, item) in self.controller.candidates.iter().enumerate() {
                    if item.slot != ItemSlot::Unknown {
                        ui.selectable_value(&mut self.selected, Some(index), &item.name);
                    }
                }
            });
        let selected = self.selected.unwrap_or(fallback);
        let candidate = &self.controller.candidates[selected];
        let Some(equipped) = self.controller.comparison_item(selected) else {
            ui.label(format!(
                "No equipped {:?} was found for comparison.",
                candidate.slot
            ));
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label("Equipped:");
            ui.strong(&equipped.name);
            ui.label("vs. Picked up:");
            ui.strong(&candidate.name);
        });
        let result = self.controller.evaluation(selected);
        ui.label(format!(
            "{:?} slot · Estimated upgrade {:.0}% · Build relevance {:.0}%",
            candidate.slot, result.upgrade_chance, result.build_relevance
        ));
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("comparison_stats").striped(true).show(ui, |ui| {
                ui.strong("Stat"); ui.strong("Equipped"); ui.strong("Picked up"); ui.strong("Difference"); ui.end_row();
                let physical_relevant = self.controller.build.preferred_damage_types.contains(&DamageType::Physical);
                comparison_range_row(ui, "Weapon Physical Damage", equipped.stats.weapon_physical_min, equipped.stats.weapon_physical_max, candidate.stats.weapon_physical_min, candidate.stats.weapon_physical_max, true);
                comparison_range_row(ui, "Added Physical Damage", equipped.stats.bonus_physical_min, equipped.stats.bonus_physical_max, candidate.stats.bonus_physical_min, candidate.stats.bonus_physical_max, physical_relevant);
                comparison_range_row(ui, "Internal Trauma", equipped.stats.internal_trauma_min, equipped.stats.internal_trauma_max, candidate.stats.internal_trauma_min, candidate.stats.internal_trauma_max, physical_relevant);
                comparison_row(ui, "Internal Trauma Damage", equipped.stats.internal_trauma_damage_percent, candidate.stats.internal_trauma_damage_percent, "%", physical_relevant);
                comparison_row(ui, "Internal Trauma Duration", equipped.stats.internal_trauma_duration_percent, candidate.stats.internal_trauma_duration_percent, "%", physical_relevant);
                for kind in [DamageType::Physical, DamageType::Fire, DamageType::Cold, DamageType::Lightning, DamageType::Acid, DamageType::Vitality, DamageType::Chaos, DamageType::Aether, DamageType::Bleeding] {
                    comparison_row(ui, &format!("{} Damage", kind.label()), equipped.stats.damage(kind), candidate.stats.damage(kind), "%", self.controller.build.preferred_damage_types.contains(&kind));
                    if self.controller.build.retaliation_focus {
                        comparison_row(ui, &format!("{} Retaliation", kind.label()), equipped.stats.retaliation(kind), candidate.stats.retaliation(kind), "", self.controller.build.preferred_damage_types.contains(&kind));
                        comparison_row(ui, &format!("{} Retaliation Damage", kind.label()), equipped.stats.retaliation_percent(kind), candidate.stats.retaliation_percent(kind), "%", self.controller.build.preferred_damage_types.contains(&kind));
                    }
                }
                comparison_row(ui, "All Retaliation Damage", equipped.stats.retaliation_damage_percent, candidate.stats.retaliation_damage_percent, "%", self.controller.build.retaliation_focus);
                comparison_row(ui, "Offensive Ability", equipped.stats.offensive_ability, candidate.stats.offensive_ability, "", true);
                comparison_row(ui, "Attack Speed", equipped.stats.attack_speed_percent, candidate.stats.attack_speed_percent, "%", true);
                comparison_row(ui, "Physique", equipped.stats.physique, candidate.stats.physique, "", true);
                comparison_row(ui, "Health %", equipped.stats.health_percent, candidate.stats.health_percent, "%", true);
                comparison_row(ui, "Elemental to Physical Conversion", equipped.stats.elemental_to_physical_conversion, candidate.stats.elemental_to_physical_conversion, "%", physical_relevant);
                comparison_row(ui, "Critical Damage", equipped.stats.critical_damage_percent, candidate.stats.critical_damage_percent, "%", self.controller.build.critical_damage_focus);
                comparison_row(ui, "Defensive Ability", equipped.stats.defensive_ability, candidate.stats.defensive_ability, "", true);
                comparison_row(ui, "Health (flat)", equipped.stats.health, candidate.stats.health, "", true);
                comparison_row(ui, "Energy", equipped.stats.energy, candidate.stats.energy, "", true);
                comparison_row(ui, "Armor", equipped.stats.armor, candidate.stats.armor, "", true);
                comparison_row(ui, "Armor Absorption", equipped.stats.armor_absorption_percent, candidate.stats.armor_absorption_percent, "%", true);
                comparison_row(ui, "Physical Resistance", equipped.stats.physical_resistance, candidate.stats.physical_resistance, "%", true);
                comparison_row(ui, "Fire Resistance", equipped.stats.fire_resistance, candidate.stats.fire_resistance, "%", true);
                comparison_row(ui, "Cold Resistance", equipped.stats.cold_resistance, candidate.stats.cold_resistance, "%", true);
                comparison_row(ui, "Lightning Resistance", equipped.stats.lightning_resistance, candidate.stats.lightning_resistance, "%", true);
                comparison_row(ui, "Acid Resistance", equipped.stats.acid_resistance, candidate.stats.acid_resistance, "%", true);
                comparison_row(ui, "Vitality Resistance", equipped.stats.vitality_resistance, candidate.stats.vitality_resistance, "%", true);
                comparison_row(ui, "Chaos Resistance", equipped.stats.chaos_resistance, candidate.stats.chaos_resistance, "%", true);
                comparison_row(ui, "Aether Resistance", equipped.stats.aether_resistance, candidate.stats.aether_resistance, "%", true);
                comparison_row(ui, "Bleeding Resistance", equipped.stats.bleeding_resistance, candidate.stats.bleeding_resistance, "%", true);
                comparison_row(ui, "Block Chance", equipped.stats.block_chance + equipped.stats.block_chance_modifier, candidate.stats.block_chance + candidate.stats.block_chance_modifier, "%", self.controller.build.shield_focus);
                comparison_row(ui, "Blocked Damage", equipped.stats.block_amount + equipped.stats.block_amount_modifier, candidate.stats.block_amount + candidate.stats.block_amount_modifier, "", self.controller.build.shield_focus);
            });
            ui.separator();
            self.skill_comparison_ui(ui, equipped, candidate);
            ui.separator();
            ui.small("Green/red differences affect the active build profile. Grey differences are not currently prioritized.");
            if candidate.seed != 0 && equipped.seed != 0 {
                ui.small("Values include the captured Grim Dawn item seeds. Components and augments are added separately.");
            } else {
                ui.small("One item has no seed; its values fall back to nominal database values.");
            }
        });
    }

    fn skill_comparison_ui(
        &self,
        ui: &mut egui::Ui,
        equipped: &crate::model::item::Item,
        candidate: &crate::model::item::Item,
    ) {
        let levels = |item: &crate::model::item::Item| {
            let mut map = std::collections::BTreeMap::new();
            for bonus in &item.skill_bonuses {
                *map.entry(bonus.skill_name.clone()).or_insert(0) += bonus.levels;
            }
            map
        };
        let old = levels(equipped);
        let new = levels(candidate);
        ui.heading("Skill bonuses");
        let mut any = false;
        for name in old
            .keys()
            .chain(new.keys())
            .collect::<std::collections::BTreeSet<_>>()
        {
            let difference =
                new.get(name).copied().unwrap_or(0) - old.get(name).copied().unwrap_or(0);
            if difference == 0 {
                continue;
            }
            any = true;
            let relevant = self
                .controller
                .build
                .important_skills
                .iter()
                .any(|skill| skill.eq_ignore_ascii_case(name));
            let color = if relevant && difference > 0 {
                egui::Color32::LIGHT_GREEN
            } else if relevant {
                egui::Color32::LIGHT_RED
            } else {
                egui::Color32::GRAY
            };
            ui.colored_label(color, format!("{difference:+} {name}"));
        }
        if !any {
            ui.label("No skill-bonus changes");
        }
    }

    fn build_profile_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.heading("Build Profile");
        ui.label("These settings are the explicit rules used for pickup relevance and upgrade comparisons.");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Preset:");
            if ui.button("Physical damage").clicked() {
                self.controller.build.name = "Physical Warder".into();
                self.controller.build.preferred_damage_types = vec![DamageType::Physical];
                self.controller.build.retaliation_focus = false;
                self.controller.build.shield_focus = false;
                self.controller.build.critical_damage_focus = false;
                self.controller.build.player_scaled_pet_focus = false;
                self.controller.build.important_skills = vec![
                    "Savagery".into(),
                    "Primal Strike".into(),
                    "Mogdrogen's Pact".into(),
                ];
                self.skill_text = self.controller.build.important_skills.join("\n");
            }
            if ui.button("Physical Retaliation Warder").clicked() {
                self.controller.build =
                    crate::model::build::BuildProfile::physical_retaliation_warder();
                self.skill_text = self.controller.build.important_skills.join("\n");
            }
            if ui.button("Bleed4me Reaver").clicked() {
                self.controller.build = crate::model::build::BuildProfile::bleed4me_reaver();
                self.skill_text = self.controller.build.important_skills.join("\n");
            }
        });
        ui.separator();
        ui.label("Profile name");
        ui.text_edit_singleline(&mut self.controller.build.name);
        ui.add_space(6.0);
        ui.label("Preferred damage types");
        ui.horizontal_wrapped(|ui| {
            for kind in [
                DamageType::Physical,
                DamageType::Fire,
                DamageType::Cold,
                DamageType::Lightning,
                DamageType::Acid,
                DamageType::Vitality,
                DamageType::Chaos,
                DamageType::Aether,
                DamageType::Bleeding,
            ] {
                let mut selected = self.controller.build.preferred_damage_types.contains(&kind);
                if ui.checkbox(&mut selected, kind.label()).changed() {
                    if selected {
                        self.controller.build.preferred_damage_types.push(kind);
                    } else {
                        self.controller
                            .build
                            .preferred_damage_types
                            .retain(|existing| *existing != kind);
                    }
                }
            }
        });
        ui.add_space(6.0);
        ui.label("Mechanics");
        ui.checkbox(&mut self.controller.build.retaliation_focus, "Retaliation");
        ui.checkbox(&mut self.controller.build.shield_focus, "Shield and block");
        ui.checkbox(
            &mut self.controller.build.critical_damage_focus,
            "Critical damage",
        );
        ui.checkbox(
            &mut self.controller.build.player_scaled_pet_focus,
            "Player-scaled pets",
        );
        ui.add_space(6.0);
        ui.label("Important skills (one per line)");
        if ui
            .add(egui::TextEdit::multiline(&mut self.skill_text).desired_rows(6))
            .changed()
        {
            self.controller.build.important_skills = self
                .skill_text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect();
        }
        ui.separator();
        ui.heading("Active scoring rules");
        if self.controller.build.retaliation_focus {
            ui.label("• Preferred flat retaliation and % All Retaliation Damage");
        }
        if self.controller.build.shield_focus {
            ui.label("• Shield block chance and blocked damage");
        }
        if self.controller.build.critical_damage_focus {
            ui.label("• Critical damage and Offensive Ability");
        }
        if self.controller.build.player_scaled_pet_focus {
            ui.label("• Player-scaled pets use the player's offensive priorities");
        }
        ui.label("• Important skill bonuses");
        ui.label("• Defensive Ability, health, armor, armor absorption and resistances");
        ui.label("• Preferred ordinary damage and Offensive Ability");
        ui.small("Changes apply immediately to every item already captured and to future pickups.");
    }
}

fn save_signature(path: &std::path::Path) -> Option<SaveSignature> {
    let metadata = fs::metadata(path).ok()?;
    Some(SaveSignature {
        modified: metadata.modified().ok(),
        length: metadata.len(),
    })
}

fn comparison_row(
    ui: &mut egui::Ui,
    label: &str,
    equipped: f32,
    candidate: f32,
    unit: &str,
    relevant: bool,
) {
    if equipped.abs() < 0.005 && candidate.abs() < 0.005 {
        return;
    }
    let difference = candidate - equipped;
    if difference.abs() < 0.05 {
        return;
    }
    let color = if !relevant || difference.abs() < 0.05 {
        egui::Color32::GRAY
    } else if difference > 0.0 {
        egui::Color32::LIGHT_GREEN
    } else {
        egui::Color32::LIGHT_RED
    };
    ui.label(label);
    ui.label(format!("{equipped:.0}{unit}"));
    ui.label(format!("{candidate:.0}{unit}"));
    ui.colored_label(color, format!("{difference:+.0}{unit}"));
    ui.end_row();
}

#[allow(clippy::too_many_arguments)]
fn comparison_range_row(
    ui: &mut egui::Ui,
    label: &str,
    equipped_min: f32,
    equipped_max: f32,
    candidate_min: f32,
    candidate_max: f32,
    relevant: bool,
) {
    let equipped_average = (equipped_min + equipped_max) / 2.0;
    let candidate_average = (candidate_min + candidate_max) / 2.0;
    let difference = candidate_average - equipped_average;
    if difference.abs() < 0.05 {
        return;
    }
    let color = if !relevant {
        egui::Color32::GRAY
    } else if difference > 0.0 {
        egui::Color32::LIGHT_GREEN
    } else {
        egui::Color32::LIGHT_RED
    };
    let range = |min: f32, max: f32| {
        if (max - min).abs() < 0.05 {
            format!("{min:.0}")
        } else {
            format!("{min:.0}–{max:.0}")
        }
    };
    ui.label(label);
    ui.label(range(equipped_min, equipped_max));
    ui.label(range(candidate_min, candidate_max));
    ui.colored_label(color, format!("{difference:+.1} avg"));
    ui.end_row();
}

const PROFILE_STORAGE_PREFIX: &str = "build_profile_v1_";

fn profile_key(character: &str) -> String {
    format!("{PROFILE_STORAGE_PREFIX}{}", hex_encode(character))
}

fn default_profile_for_character(character: &str) -> crate::model::build::BuildProfile {
    if character.eq_ignore_ascii_case("Ignus") {
        crate::model::build::BuildProfile::bleed4me_reaver()
    } else if character.eq_ignore_ascii_case("Burovarni") {
        crate::model::build::BuildProfile::physical_retaliation_warder()
    } else {
        crate::model::build::BuildProfile::physical_warder()
    }
}

fn encode_profile(profile: &crate::model::build::BuildProfile) -> String {
    let damage = profile
        .preferred_damage_types
        .iter()
        .map(|kind| kind.label())
        .collect::<Vec<_>>()
        .join(",");
    let flags = format!(
        "{},{},{},{}",
        profile.retaliation_focus as u8,
        profile.shield_focus as u8,
        profile.critical_damage_focus as u8,
        profile.player_scaled_pet_focus as u8
    );
    let weights = &profile.stat_weights;
    let weights = format!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        weights.damage_type_match,
        weights.offensive_ability,
        weights.defensive_ability,
        weights.health,
        weights.armor,
        weights.physical_resistance,
        weights.relevant_skill_bonus,
        weights.resistance_need,
        weights.retaliation,
        weights.shield,
        weights.critical_damage,
        weights.flat_damage,
        weights.damage_over_time,
        weights.damage_duration,
        weights.attack_speed,
        weights.attributes,
        weights.health_percent,
        weights.damage_conversion
    );
    format!(
        "{}|{}|{}|{}|{}",
        hex_encode(&profile.name),
        damage,
        hex_encode(&profile.important_skills.join("\n")),
        flags,
        weights
    )
}

fn decode_profile(value: &str) -> Option<crate::model::build::BuildProfile> {
    let mut fields = value.split('|');
    let name = hex_decode(fields.next()?)?;
    let preferred_damage_types = fields
        .next()?
        .split(',')
        .filter_map(damage_type_from_label)
        .collect();
    let important_skills = hex_decode(fields.next()?)?
        .lines()
        .map(str::to_owned)
        .collect();
    let flags = fields
        .next()?
        .split(',')
        .map(|value| value == "1")
        .collect::<Vec<_>>();
    let numbers = fields
        .next()?
        .split(',')
        .map(str::parse::<f32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if flags.len() != 4 || (numbers.len() != 11 && numbers.len() != 18) {
        return None;
    }
    let defaults = crate::model::build::StatWeights::default();
    Some(crate::model::build::BuildProfile {
        name,
        preferred_damage_types,
        important_skills,
        stat_weights: crate::model::build::StatWeights {
            damage_type_match: numbers[0],
            offensive_ability: numbers[1],
            defensive_ability: numbers[2],
            health: numbers[3],
            armor: numbers[4],
            physical_resistance: numbers[5],
            relevant_skill_bonus: numbers[6],
            resistance_need: numbers[7],
            retaliation: numbers[8],
            shield: numbers[9],
            critical_damage: numbers[10],
            flat_damage: numbers.get(11).copied().unwrap_or(defaults.flat_damage),
            damage_over_time: numbers
                .get(12)
                .copied()
                .unwrap_or(defaults.damage_over_time),
            damage_duration: numbers.get(13).copied().unwrap_or(defaults.damage_duration),
            attack_speed: numbers.get(14).copied().unwrap_or(defaults.attack_speed),
            attributes: numbers.get(15).copied().unwrap_or(defaults.attributes),
            health_percent: numbers.get(16).copied().unwrap_or(defaults.health_percent),
            damage_conversion: numbers
                .get(17)
                .copied()
                .unwrap_or(defaults.damage_conversion),
        },
        retaliation_focus: flags[0],
        shield_focus: flags[1],
        critical_damage_focus: flags[2],
        player_scaled_pet_focus: flags[3],
    })
}

fn damage_type_from_label(value: &str) -> Option<DamageType> {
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
    .find(|kind| kind.label() == value)
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex_decode(value: &str) -> Option<String> {
    if !value.len().is_multiple_of(2) {
        return None;
    }
    let bytes = (0..value.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&value[index..index + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    String::from_utf8(bytes).ok()
}
