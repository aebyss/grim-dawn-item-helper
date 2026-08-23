#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageType {
    Physical,
    Fire,
    Cold,
    Lightning,
    Acid,
    Vitality,
    Chaos,
    Aether,
    Bleeding,
}

impl DamageType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Physical => "Physical",
            Self::Fire => "Fire",
            Self::Cold => "Cold",
            Self::Lightning => "Lightning",
            Self::Acid => "Acid",
            Self::Vitality => "Vitality",
            Self::Chaos => "Chaos",
            Self::Aether => "Aether",
            Self::Bleeding => "Bleeding",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ItemStats {
    pub weapon_physical_min: f32,
    pub weapon_physical_max: f32,
    pub bonus_physical_min: f32,
    pub bonus_physical_max: f32,
    pub internal_trauma_min: f32,
    pub internal_trauma_max: f32,
    pub internal_trauma_duration: f32,
    pub internal_trauma_damage_percent: f32,
    pub internal_trauma_duration_percent: f32,
    pub physical_damage_percent: f32,
    pub fire_damage_percent: f32,
    pub cold_damage_percent: f32,
    pub lightning_damage_percent: f32,
    pub acid_damage_percent: f32,
    pub vitality_damage_percent: f32,
    pub chaos_damage_percent: f32,
    pub aether_damage_percent: f32,
    pub bleeding_damage_percent: f32,
    pub physical_retaliation: f32,
    pub fire_retaliation: f32,
    pub cold_retaliation: f32,
    pub lightning_retaliation: f32,
    pub acid_retaliation: f32,
    pub vitality_retaliation: f32,
    pub chaos_retaliation: f32,
    pub aether_retaliation: f32,
    pub physical_retaliation_percent: f32,
    pub fire_retaliation_percent: f32,
    pub cold_retaliation_percent: f32,
    pub lightning_retaliation_percent: f32,
    pub acid_retaliation_percent: f32,
    pub vitality_retaliation_percent: f32,
    pub chaos_retaliation_percent: f32,
    pub aether_retaliation_percent: f32,
    pub retaliation_damage_percent: f32,
    pub offensive_ability: f32,
    pub physique: f32,
    pub health_percent: f32,
    pub attack_speed_percent: f32,
    pub elemental_to_physical_conversion: f32,
    pub critical_damage_percent: f32,
    pub defensive_ability: f32,
    pub health: f32,
    pub energy: f32,
    pub armor: f32,
    pub armor_absorption_percent: f32,
    pub block_chance: f32,
    pub block_amount: f32,
    pub block_chance_modifier: f32,
    pub block_amount_modifier: f32,
    pub physical_resistance: f32,
    pub fire_resistance: f32,
    pub cold_resistance: f32,
    pub lightning_resistance: f32,
    pub acid_resistance: f32,
    pub vitality_resistance: f32,
    pub chaos_resistance: f32,
    pub aether_resistance: f32,
    pub bleeding_resistance: f32,
}

impl ItemStats {
    pub fn damage(&self, kind: DamageType) -> f32 {
        match kind {
            DamageType::Physical => self.physical_damage_percent,
            DamageType::Fire => self.fire_damage_percent,
            DamageType::Cold => self.cold_damage_percent,
            DamageType::Lightning => self.lightning_damage_percent,
            DamageType::Acid => self.acid_damage_percent,
            DamageType::Vitality => self.vitality_damage_percent,
            DamageType::Chaos => self.chaos_damage_percent,
            DamageType::Aether => self.aether_damage_percent,
            DamageType::Bleeding => self.bleeding_damage_percent,
        }
    }
    pub fn total_resistance(&self) -> f32 {
        self.fire_resistance
            + self.cold_resistance
            + self.lightning_resistance
            + self.acid_resistance
            + self.vitality_resistance
            + self.chaos_resistance
            + self.aether_resistance
            + self.bleeding_resistance
    }
    pub fn retaliation(&self, kind: DamageType) -> f32 {
        match kind {
            DamageType::Physical => self.physical_retaliation,
            DamageType::Fire => self.fire_retaliation,
            DamageType::Cold => self.cold_retaliation,
            DamageType::Lightning => self.lightning_retaliation,
            DamageType::Acid => self.acid_retaliation,
            DamageType::Vitality => self.vitality_retaliation,
            DamageType::Chaos => self.chaos_retaliation,
            DamageType::Aether => self.aether_retaliation,
            DamageType::Bleeding => 0.0,
        }
    }
    pub fn retaliation_percent(&self, kind: DamageType) -> f32 {
        match kind {
            DamageType::Physical => self.physical_retaliation_percent,
            DamageType::Fire => self.fire_retaliation_percent,
            DamageType::Cold => self.cold_retaliation_percent,
            DamageType::Lightning => self.lightning_retaliation_percent,
            DamageType::Acid => self.acid_retaliation_percent,
            DamageType::Vitality => self.vitality_retaliation_percent,
            DamageType::Chaos => self.chaos_retaliation_percent,
            DamageType::Aether => self.aether_retaliation_percent,
            DamageType::Bleeding => 0.0,
        }
    }
    pub fn strong_stat_count(&self) -> usize {
        let values = [
            self.physical_damage_percent,
            self.fire_damage_percent,
            self.cold_damage_percent,
            self.lightning_damage_percent,
            self.acid_damage_percent,
            self.vitality_damage_percent,
            self.chaos_damage_percent,
            self.aether_damage_percent,
            self.bleeding_damage_percent,
            self.offensive_ability,
            self.critical_damage_percent,
            self.defensive_ability,
            self.health,
            self.armor,
            self.physical_resistance,
            self.retaliation_damage_percent,
            self.physical_retaliation
                + self.fire_retaliation
                + self.cold_retaliation
                + self.lightning_retaliation
                + self.acid_retaliation
                + self.vitality_retaliation
                + self.chaos_retaliation
                + self.aether_retaliation,
            self.block_chance + self.block_chance_modifier,
            self.total_resistance(),
        ];
        values.into_iter().filter(|value| *value > 0.0).count()
    }
}
