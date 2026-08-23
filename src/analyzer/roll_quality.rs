use crate::model::item::Item;

const BASE_SHARE: f32 = 0.30;
const PREFIX_SHARE: f32 = 0.20;
const SUFFIX_SHARE: f32 = 0.20;
const SYNERGY_POINTS: f32 = 10.0;
const STRONG_STATS_POINTS: f32 = 10.0;
const SKILL_POINTS: f32 = 10.0;
const STRONG_STATS_FOR_FULL_SCORE: f32 = 5.0;

pub struct RollQualityAnalyzer;
impl RollQualityAnalyzer {
    pub fn analyze(item: &Item) -> (f32, Vec<String>) {
        let mut score = item.quality.base_quality.clamp(0.0, 100.0) * BASE_SHARE;
        if item.quality.base_quality >= 80.0 { /* explained below */ }
        score += item
            .quality
            .prefix
            .as_ref()
            .map_or(0.0, |a| a.quality.clamp(0.0, 100.0) * PREFIX_SHARE);
        score += item
            .quality
            .suffix
            .as_ref()
            .map_or(0.0, |a| a.quality.clamp(0.0, 100.0) * SUFFIX_SHARE);
        let mut reasons = vec![];
        if item.quality.base_quality >= 80.0 {
            reasons.push("High-quality Epic or Legendary base item".into());
        }
        let synergy = match (&item.quality.prefix, &item.quality.suffix) {
            (Some(p), Some(s)) => p.damage_types.iter().any(|d| s.damage_types.contains(d)),
            _ => false,
        };
        if synergy {
            score += SYNERGY_POINTS;
            reasons.push("Prefix and suffix have good synergy".into());
        }
        let count = item.stats.strong_stat_count() as f32;
        score += STRONG_STATS_POINTS * (count / STRONG_STATS_FOR_FULL_SCORE).min(1.0);
        if count >= 4.0 {
            reasons.push("Many broadly useful stats".into());
        }
        score += SKILL_POINTS * (item.skill_bonuses.len() as f32 / 2.0).min(1.0);
        if !item.skill_bonuses.is_empty() {
            reasons.push("Includes skill bonuses".into());
        }
        (score.clamp(0.0, 100.0), reasons)
    }
}
