use crate::model::{
    build::{BuildProfile, StatWeights},
    item::Item,
    stats::DamageType,
};

const NEUTRAL_SCORE: f32 = 50.0;
const MAX_SWING: f32 = 50.0;
const COMPARISON_BASELINE: f32 = 50.0;
const DISPLAY_EPSILON: f32 = 0.05;

pub struct UpgradeAnalyzer;
impl UpgradeAnalyzer {
    pub fn analyze(
        build: &BuildProfile,
        candidate: &Item,
        equipped: Option<&Item>,
    ) -> (f32, Vec<String>, Vec<String>) {
        let Some(current) = equipped else {
            return (
                NEUTRAL_SCORE,
                vec!["No equipped item available; comparison is neutral".into()],
                vec![],
            );
        };
        let candidate_value = utility(build, candidate);
        let current_value = utility(build, current);
        let score = (NEUTRAL_SCORE
            + (candidate_value - current_value) / (current_value.abs() + COMPARISON_BASELINE)
                * MAX_SWING)
            .clamp(0.0, 100.0);
        let mut gains = vec![];
        let mut losses = vec![];
        for damage in &build.preferred_damage_types {
            add_difference(
                &mut gains,
                &mut losses,
                candidate.stats.damage(*damage) - current.stats.damage(*damage),
                &format!("{} Damage", damage.label()),
                "%",
            );
        }
        add_difference(
            &mut gains,
            &mut losses,
            candidate.stats.offensive_ability - current.stats.offensive_ability,
            "Offensive Ability",
            "",
        );
        add_difference(
            &mut gains,
            &mut losses,
            candidate.stats.attack_speed_percent - current.stats.attack_speed_percent,
            "Attack Speed",
            "%",
        );
        add_difference(
            &mut gains,
            &mut losses,
            candidate.stats.health_percent - current.stats.health_percent,
            "Health",
            "%",
        );
        add_difference(
            &mut gains,
            &mut losses,
            candidate.stats.physique - current.stats.physique,
            "Physique",
            "",
        );
        if build.preferred_damage_types.contains(&DamageType::Physical) {
            add_difference(
                &mut gains,
                &mut losses,
                candidate.stats.internal_trauma_damage_percent
                    - current.stats.internal_trauma_damage_percent,
                "Internal Trauma Damage",
                "%",
            );
            add_difference(
                &mut gains,
                &mut losses,
                candidate.stats.elemental_to_physical_conversion
                    - current.stats.elemental_to_physical_conversion,
                "Elemental to Physical Conversion",
                "%",
            );
        }
        if build.critical_damage_focus {
            add_difference(
                &mut gains,
                &mut losses,
                candidate.stats.critical_damage_percent - current.stats.critical_damage_percent,
                "Critical Damage",
                "%",
            );
        }
        if build.retaliation_focus {
            for damage in &build.preferred_damage_types {
                add_difference(
                    &mut gains,
                    &mut losses,
                    candidate.stats.retaliation(*damage) - current.stats.retaliation(*damage),
                    &format!("{} Retaliation", damage.label()),
                    "",
                );
                add_difference(
                    &mut gains,
                    &mut losses,
                    candidate.stats.retaliation_percent(*damage)
                        - current.stats.retaliation_percent(*damage),
                    &format!("{} Retaliation Damage", damage.label()),
                    "%",
                );
            }
            add_difference(
                &mut gains,
                &mut losses,
                candidate.stats.retaliation_damage_percent
                    - current.stats.retaliation_damage_percent,
                "All Retaliation Damage",
                "%",
            );
        }
        if build.shield_focus {
            add_difference(
                &mut gains,
                &mut losses,
                candidate.stats.block_chance + candidate.stats.block_chance_modifier
                    - current.stats.block_chance
                    - current.stats.block_chance_modifier,
                "Block Chance",
                "%",
            );
            add_difference(
                &mut gains,
                &mut losses,
                candidate.stats.block_amount + candidate.stats.block_amount_modifier
                    - current.stats.block_amount
                    - current.stats.block_amount_modifier,
                "Blocked Damage",
                "",
            );
        }
        add_difference(
            &mut gains,
            &mut losses,
            candidate.stats.defensive_ability - current.stats.defensive_ability,
            "Defensive Ability",
            "",
        );
        add_difference(
            &mut gains,
            &mut losses,
            candidate.stats.physical_resistance - current.stats.physical_resistance,
            "Physical Resistance",
            "%",
        );
        add_difference(
            &mut gains,
            &mut losses,
            candidate.stats.armor_absorption_percent - current.stats.armor_absorption_percent,
            "Armor Absorption",
            "%",
        );
        (score, gains, losses)
    }
}

fn utility(build: &BuildProfile, item: &Item) -> f32 {
    let w: &StatWeights = &build.stat_weights;
    let damage: f32 = build
        .preferred_damage_types
        .iter()
        .map(|d: &DamageType| item.stats.damage(*d))
        .sum();
    let relevant_levels: i32 = item
        .skill_bonuses
        .iter()
        .filter(|b| {
            build
                .important_skills
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&b.skill_name))
        })
        .map(|b| b.levels)
        .sum();
    let retaliation: f32 = build
        .preferred_damage_types
        .iter()
        .map(|kind| item.stats.retaliation(*kind) + item.stats.retaliation_percent(*kind) * 4.0)
        .sum();
    let physical_focus = build.preferred_damage_types.contains(&DamageType::Physical);
    let physical_extras = if physical_focus {
        (item.stats.bonus_physical_min + item.stats.bonus_physical_max) / 2.0 * w.flat_damage
            + (item.stats.internal_trauma_min + item.stats.internal_trauma_max) / 2.0
                * w.damage_over_time
            + item.stats.internal_trauma_damage_percent * w.damage_type_match
            + item.stats.internal_trauma_duration_percent * w.damage_duration
            + item.stats.elemental_to_physical_conversion * w.damage_conversion
    } else {
        0.0
    };
    damage * w.damage_type_match
        + physical_extras
        + item.stats.offensive_ability * w.offensive_ability
        + item.stats.attack_speed_percent * w.attack_speed
        + item.stats.physique * w.attributes
        + item.stats.health_percent * w.health_percent
        + if build.critical_damage_focus {
            item.stats.critical_damage_percent * w.critical_damage
        } else {
            0.0
        }
        + item.stats.defensive_ability * w.defensive_ability
        + item.stats.health * w.health
        + item.stats.armor * w.armor
        + item.stats.physical_resistance * w.physical_resistance
        + item.stats.total_resistance() * w.resistance_need
        + relevant_levels as f32 * w.relevant_skill_bonus
        + if build.retaliation_focus {
            (retaliation + item.stats.retaliation_damage_percent * 4.0) * w.retaliation
        } else {
            0.0
        }
        + if build.shield_focus {
            (item.stats.block_chance * 8.0
                + item.stats.block_chance_modifier * 8.0
                + item.stats.block_amount * 0.1
                + item.stats.block_amount_modifier * 2.0)
                * w.shield
        } else {
            0.0
        }
}

fn add_difference(
    gains: &mut Vec<String>,
    losses: &mut Vec<String>,
    difference: f32,
    label: &str,
    unit: &str,
) {
    if difference > DISPLAY_EPSILON {
        gains.push(format!("+{difference:.0}{unit} {label}"));
    } else if difference < -DISPLAY_EPSILON {
        losses.push(format!("{difference:.0}{unit} {label}"));
    }
}
