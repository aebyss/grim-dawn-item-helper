use super::stats::DamageType;

#[derive(Debug, Clone)]
pub struct StatWeights {
    pub damage_type_match: f32,
    pub offensive_ability: f32,
    pub defensive_ability: f32,
    pub health: f32,
    pub armor: f32,
    pub physical_resistance: f32,
    pub relevant_skill_bonus: f32,
    pub resistance_need: f32,
    pub retaliation: f32,
    pub shield: f32,
    pub critical_damage: f32,
    pub flat_damage: f32,
    pub damage_over_time: f32,
    pub damage_duration: f32,
    pub attack_speed: f32,
    pub attributes: f32,
    pub health_percent: f32,
    pub damage_conversion: f32,
}

impl Default for StatWeights {
    fn default() -> Self {
        Self {
            damage_type_match: 1.0,
            offensive_ability: 0.7,
            defensive_ability: 0.7,
            health: 0.35,
            armor: 0.25,
            physical_resistance: 3.0,
            relevant_skill_bonus: 12.0,
            resistance_need: 0.8,
            retaliation: 1.2,
            shield: 0.8,
            critical_damage: 2.0,
            flat_damage: 1.5,
            damage_over_time: 0.2,
            damage_duration: 0.25,
            attack_speed: 2.0,
            attributes: 0.15,
            health_percent: 5.0,
            damage_conversion: 0.75,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BuildProfile {
    pub name: String,
    pub preferred_damage_types: Vec<DamageType>,
    pub important_skills: Vec<String>,
    pub stat_weights: StatWeights,
    pub retaliation_focus: bool,
    pub shield_focus: bool,
    pub critical_damage_focus: bool,
    pub player_scaled_pet_focus: bool,
}

impl BuildProfile {
    pub fn physical_warder() -> Self {
        Self {
            name: "Physical Warder".into(),
            preferred_damage_types: vec![DamageType::Physical],
            important_skills: vec![
                "Savagery".into(),
                "Primal Strike".into(),
                "Mogdrogen's Pact".into(),
            ],
            stat_weights: StatWeights::default(),
            retaliation_focus: false,
            shield_focus: false,
            critical_damage_focus: false,
            player_scaled_pet_focus: false,
        }
    }

    pub fn physical_retaliation_warder() -> Self {
        Self {
            name: "Physical Retaliation Warder".into(),
            preferred_damage_types: vec![DamageType::Physical],
            important_skills: vec![
                "Counter Strike".into(),
                "Menhir's Bulwark".into(),
                "Overguard".into(),
                "Savagery".into(),
            ],
            stat_weights: StatWeights {
                offensive_ability: 0.25,
                defensive_ability: 1.0,
                health: 0.55,
                armor: 0.4,
                ..Default::default()
            },
            retaliation_focus: true,
            shield_focus: true,
            critical_damage_focus: false,
            player_scaled_pet_focus: false,
        }
    }

    pub fn bleed4me_reaver() -> Self {
        Self {
            name: "Bleed4me Bleeding Reaver".into(),
            preferred_damage_types: vec![DamageType::Bleeding],
            important_skills: vec![
                "Blade Spirit",
                "Anatomy of Murder",
                "Bonechilling Cry",
                "Ring of Steel",
                "Circle of Slaughter",
                "Pneumatic Burst",
                "Shadow Dance",
                "Rallying Cry",
                "Bloodfrenzy",
                "Bloodborne",
                "Battle Surge",
                "Untamed Rage",
                "Impulse",
                "Leap",
                "Werewolf",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            stat_weights: StatWeights {
                offensive_ability: 0.8,
                defensive_ability: 1.0,
                health: 0.55,
                armor: 0.35,
                ..Default::default()
            },
            retaliation_focus: false,
            shield_focus: false,
            critical_damage_focus: true,
            player_scaled_pet_focus: true,
        }
    }
}
