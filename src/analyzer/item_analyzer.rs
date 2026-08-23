use super::{
    build_relevance::BuildRelevanceAnalyzer, roll_quality::RollQualityAnalyzer,
    upgrade_analyzer::UpgradeAnalyzer,
};
use crate::model::{
    build::BuildProfile,
    character::Character,
    evaluation::{ItemEvaluation, Verdict},
    item::Item,
};

pub const KEEP_RELEVANCE: f32 = 75.0;
pub const KEEP_ROLL_QUALITY: f32 = 90.0;
pub const MAYBE_RELEVANCE: f32 = 45.0;
pub const MAYBE_ROLL_QUALITY: f32 = 65.0;

pub struct ItemAnalyzer;
impl ItemAnalyzer {
    pub fn evaluate(
        _character: &Character,
        build: &BuildProfile,
        item: &Item,
        equipped_item: Option<&Item>,
    ) -> ItemEvaluation {
        let relevance = BuildRelevanceAnalyzer::analyze(build, item);
        let (upgrade_chance, upgrade_reasons, upgrade_downsides) =
            UpgradeAnalyzer::analyze(build, item, equipped_item);
        let (roll_quality, roll_reasons) = RollQualityAnalyzer::analyze(item);
        let verdict = Self::verdict(relevance.score, roll_quality);
        let mut reasons = relevance.reasons;
        reasons.extend(upgrade_reasons);
        reasons.extend(roll_reasons);
        reasons.dedup();
        let mut downsides = relevance.downsides;
        downsides.extend(upgrade_downsides);
        downsides.dedup();
        ItemEvaluation {
            verdict,
            build_relevance: relevance.score,
            upgrade_chance,
            roll_quality,
            reasons,
            downsides,
        }
    }
    pub fn verdict(relevance: f32, roll: f32) -> Verdict {
        if relevance >= KEEP_RELEVANCE || roll >= KEEP_ROLL_QUALITY {
            Verdict::Keep
        } else if relevance >= MAYBE_RELEVANCE || roll >= MAYBE_ROLL_QUALITY {
            Verdict::Maybe
        } else {
            Verdict::Sell
        }
    }
}
