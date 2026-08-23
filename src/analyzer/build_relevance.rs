use crate::model::{build::BuildProfile, item::Item};

const DAMAGE_POINTS: f32 = 25.0;
const SKILL_POINTS: f32 = 20.0;
const OFFENSE_POINTS: f32 = 15.0;
const DEFENSE_POINTS: f32 = 15.0;
const RESISTANCE_POINTS: f32 = 15.0;
const SYNERGY_POINTS: f32 = 10.0;
const RETALIATION_POINTS: f32 = 25.0;
const SHIELD_POINTS: f32 = 5.0;
const RETALIATION_FOR_FULL_SCORE: f32 = 500.0;
const RETALIATION_PERCENT_FOR_FULL_SCORE: f32 = 100.0;
const DAMAGE_FOR_FULL_SCORE: f32 = 80.0;
const OA_FOR_FULL_SCORE: f32 = 100.0;
const DEFENSE_FOR_FULL_SCORE: f32 = 150.0;
const RESIST_FOR_FULL_SCORE: f32 = 60.0;

pub struct ScoreExplanation {
    pub score: f32,
    pub reasons: Vec<String>,
    pub downsides: Vec<String>,
}
pub struct BuildRelevanceAnalyzer;

impl BuildRelevanceAnalyzer {
    pub fn analyze(build: &BuildProfile, item: &Item) -> ScoreExplanation {
        let mut score = 0.0;
        let mut reasons = vec![];
        let mut downsides = vec![];
        let preferred_damage: f32 = build
            .preferred_damage_types
            .iter()
            .map(|d| item.stats.damage(*d))
            .sum();
        let damage_points = if build.retaliation_focus {
            10.0
        } else {
            DAMAGE_POINTS
        };
        score += damage_points * (preferred_damage / DAMAGE_FOR_FULL_SCORE).min(1.0);
        if preferred_damage > 0.0 {
            let names = build
                .preferred_damage_types
                .iter()
                .filter(|d| item.stats.damage(**d) > 0.0)
                .map(|d| d.label())
                .collect::<Vec<_>>()
                .join("/");
            reasons.push(format!("{names} damage matches the build"));
        } else {
            downsides.push("No preferred damage bonus".into());
        }

        let matching: Vec<_> = item
            .skill_bonuses
            .iter()
            .filter(|bonus| {
                build
                    .important_skills
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(&bonus.skill_name))
            })
            .collect();
        let skill_levels: i32 = matching.iter().map(|b| b.levels.max(0)).sum();
        score += SKILL_POINTS * (skill_levels as f32 / 2.0).min(1.0);
        for bonus in matching {
            reasons.push(format!(
                "+{} {} matches an important skill",
                bonus.levels, bonus.skill_name
            ));
        }
        if item.skill_bonuses.is_empty() {
            downsides.push("No useful skill bonuses".into());
        }

        let offense_points = if build.retaliation_focus {
            5.0
        } else {
            OFFENSE_POINTS
        };
        let critical_contribution = if build.critical_damage_focus {
            item.stats.critical_damage_percent * 5.0
        } else {
            0.0
        };
        score += offense_points
            * ((item.stats.offensive_ability + critical_contribution) / OA_FOR_FULL_SCORE).min(1.0);
        if item.stats.offensive_ability >= 40.0 {
            reasons.push("Strong Offensive Ability".into());
        }
        if build.critical_damage_focus && item.stats.critical_damage_percent > 0.0 {
            reasons.push(format!(
                "+{:.0}% Critical Damage supports the build",
                item.stats.critical_damage_percent
            ));
        }
        let defense_value = item.stats.defensive_ability
            + item.stats.health * build.stat_weights.health
            + item.stats.armor * build.stat_weights.armor
            + item.stats.armor_absorption_percent * 3.0;
        score += DEFENSE_POINTS * (defense_value / DEFENSE_FOR_FULL_SCORE).min(1.0);
        if defense_value > 0.0 {
            reasons.push("Useful defensive stats".into());
        }
        score += RESISTANCE_POINTS
            * ((item.stats.total_resistance() + item.stats.physical_resistance * 10.0)
                / RESIST_FOR_FULL_SCORE)
                .min(1.0);
        if item.stats.total_resistance() + item.stats.physical_resistance > 0.0 {
            reasons.push("Adds useful resistances".into());
        }

        if build.retaliation_focus {
            let preferred_retaliation: f32 = build
                .preferred_damage_types
                .iter()
                .map(|kind| item.stats.retaliation(*kind))
                .sum();
            let preferred_retaliation_percent: f32 = build
                .preferred_damage_types
                .iter()
                .map(|kind| item.stats.retaliation_percent(*kind))
                .sum();
            let retaliation_ratio = (preferred_retaliation / RETALIATION_FOR_FULL_SCORE
                + (preferred_retaliation_percent + item.stats.retaliation_damage_percent)
                    / RETALIATION_PERCENT_FOR_FULL_SCORE)
                .min(1.0);
            score += RETALIATION_POINTS * retaliation_ratio;
            if preferred_retaliation > 0.0 {
                reasons.push(format!(
                    "Adds {:.0} preferred retaliation damage",
                    preferred_retaliation
                ));
            }
            if item.stats.retaliation_damage_percent > 0.0 {
                reasons.push(format!(
                    "+{:.0}% to all Retaliation Damage",
                    item.stats.retaliation_damage_percent
                ));
            }
            if preferred_retaliation_percent > 0.0 {
                reasons.push(format!(
                    "+{preferred_retaliation_percent:.0}% preferred Retaliation Damage"
                ));
            }
            if retaliation_ratio == 0.0 {
                downsides.push("No relevant retaliation bonuses".into());
            }
        }
        if build.shield_focus {
            let shield_value = item.stats.block_chance
                + item.stats.block_chance_modifier * 5.0
                + item.stats.block_amount / 100.0
                + item.stats.block_amount_modifier;
            score += SHIELD_POINTS * (shield_value / 50.0).min(1.0);
            if shield_value > 0.0 {
                reasons.push("Supports shield blocking".into());
            }
        }
        if Self::affixes_match_build(build, item) {
            score += if build.retaliation_focus {
                5.0
            } else {
                SYNERGY_POINTS
            };
            reasons.push("Prefix and suffix support a preferred damage type".into());
        }
        ScoreExplanation {
            score: score.clamp(0.0, 100.0),
            reasons,
            downsides,
        }
    }

    fn affixes_match_build(build: &BuildProfile, item: &Item) -> bool {
        match (&item.quality.prefix, &item.quality.suffix) {
            (Some(p), Some(s)) => build
                .preferred_damage_types
                .iter()
                .any(|d| p.damage_types.contains(d) && s.damage_types.contains(d)),
            _ => false,
        }
    }
}
