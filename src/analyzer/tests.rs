// Tests live beside the analyzer so they exercise only parsed model objects.
use super::{
    build_relevance::BuildRelevanceAnalyzer, item_analyzer::ItemAnalyzer,
    roll_quality::RollQualityAnalyzer, upgrade_analyzer::UpgradeAnalyzer,
};
use crate::model::{
    build::{BuildProfile, StatWeights},
    evaluation::Verdict,
    item::{AffixQuality, Item, ItemQualityMetadata, ItemSlot, SkillBonus},
    stats::{DamageType, ItemStats},
};

fn build() -> BuildProfile {
    BuildProfile {
        name: "Physical".into(),
        preferred_damage_types: vec![DamageType::Physical],
        important_skills: vec!["Savagery".into()],
        stat_weights: StatWeights::default(),
        retaliation_focus: false,
        shield_focus: false,
        critical_damage_focus: false,
        player_scaled_pet_focus: false,
    }
}
fn item(stats: ItemStats) -> Item {
    Item {
        name: "test".into(),
        base_item: "test".into(),
        prefix: None,
        suffix: None,
        additional_records: vec![],
        seed: 0,
        seed_rerolls: 0,
        slot: ItemSlot::Weapon,
        stats,
        skill_bonuses: vec![],
        quality: ItemQualityMetadata::default(),
    }
}

#[test]
fn relevant_damage_scores_higher() {
    let physical = item(ItemStats {
        physical_damage_percent: 80.0,
        ..Default::default()
    });
    let cold = item(ItemStats {
        cold_damage_percent: 80.0,
        ..Default::default()
    });
    assert!(
        BuildRelevanceAnalyzer::analyze(&build(), &physical).score
            > BuildRelevanceAnalyzer::analyze(&build(), &cold).score
    );
}

#[test]
fn retaliation_profile_rewards_retaliation_stats() {
    let mut retaliation_build = build();
    retaliation_build.retaliation_focus = true;
    retaliation_build.shield_focus = true;
    let retaliation_item = item(ItemStats {
        physical_retaliation: 500.0,
        retaliation_damage_percent: 80.0,
        block_chance_modifier: 5.0,
        ..Default::default()
    });
    let ordinary_item = item(ItemStats {
        physical_damage_percent: 80.0,
        offensive_ability: 100.0,
        ..Default::default()
    });
    assert!(
        BuildRelevanceAnalyzer::analyze(&retaliation_build, &retaliation_item).score
            > BuildRelevanceAnalyzer::analyze(&retaliation_build, &ordinary_item).score
    );
    assert!(
        BuildRelevanceAnalyzer::analyze(&build(), &retaliation_item).score
            < BuildRelevanceAnalyzer::analyze(&retaliation_build, &retaliation_item).score
    );
}

#[test]
fn bleed4me_profile_rewards_bleeding_and_critical_damage() {
    let build = BuildProfile::bleed4me_reaver();
    let bleeding = item(ItemStats {
        bleeding_damage_percent: 100.0,
        critical_damage_percent: 10.0,
        offensive_ability: 40.0,
        ..Default::default()
    });
    let physical = item(ItemStats {
        physical_damage_percent: 100.0,
        offensive_ability: 40.0,
        ..Default::default()
    });
    let bleeding_result = BuildRelevanceAnalyzer::analyze(&build, &bleeding);
    assert!(bleeding_result.score > BuildRelevanceAnalyzer::analyze(&build, &physical).score);
    assert!(
        bleeding_result
            .reasons
            .iter()
            .any(|reason| reason.contains("Critical Damage"))
    );
    assert!(build.player_scaled_pet_focus);
}
#[test]
fn relevant_skill_scores_higher() {
    let mut relevant = item(ItemStats::default());
    relevant.skill_bonuses.push(SkillBonus {
        skill_name: "Savagery".into(),
        levels: 2,
    });
    let mut other = relevant.clone();
    other.skill_bonuses[0].skill_name = "Fire Strike".into();
    assert!(
        BuildRelevanceAnalyzer::analyze(&build(), &relevant).score
            > BuildRelevanceAnalyzer::analyze(&build(), &other).score
    );
}
#[test]
fn stronger_item_has_higher_upgrade_score() {
    let equipped = item(ItemStats {
        physical_damage_percent: 30.0,
        offensive_ability: 20.0,
        ..Default::default()
    });
    let strong = item(ItemStats {
        physical_damage_percent: 90.0,
        offensive_ability: 100.0,
        ..Default::default()
    });
    let weak = item(ItemStats {
        physical_damage_percent: 10.0,
        ..Default::default()
    });
    assert!(
        UpgradeAnalyzer::analyze(&build(), &strong, Some(&equipped)).0
            > UpgradeAnalyzer::analyze(&build(), &weak, Some(&equipped)).0
    );
}
#[test]
fn synergistic_affixes_score_higher() {
    let affix = |name: &str, kind| AffixQuality {
        name: name.into(),
        quality: 80.0,
        damage_types: vec![kind],
    };
    let mut synergistic = item(ItemStats::default());
    synergistic.quality.prefix = Some(affix("p", DamageType::Physical));
    synergistic.quality.suffix = Some(affix("s", DamageType::Physical));
    let mut mixed = synergistic.clone();
    mixed.quality.suffix = Some(affix("s", DamageType::Cold));
    assert!(RollQualityAnalyzer::analyze(&synergistic).0 > RollQualityAnalyzer::analyze(&mixed).0);
}
#[test]
fn verdict_thresholds_are_exact() {
    assert_eq!(ItemAnalyzer::verdict(75.0, 0.0), Verdict::Keep);
    assert_eq!(ItemAnalyzer::verdict(0.0, 90.0), Verdict::Keep);
    assert_eq!(ItemAnalyzer::verdict(45.0, 0.0), Verdict::Maybe);
    assert_eq!(ItemAnalyzer::verdict(0.0, 65.0), Verdict::Maybe);
    assert_eq!(ItemAnalyzer::verdict(44.9, 64.9), Verdict::Sell);
}
