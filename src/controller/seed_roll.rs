use std::collections::HashMap;

const BASE_JITTER: f32 = 20.0;

const CHAR: &[&str] = &[
    "characterStrength",
    "characterDexterity",
    "characterIntelligence",
    "characterLife",
    "characterMana",
    "characterStrengthModifier",
    "characterDexterityModifier",
    "characterIntelligenceModifier",
    "characterLifeModifier",
    "characterManaModifier",
    "characterLifeMultModifier",
    "characterOffensiveAbility",
    "characterDefensiveAbility",
    "characterOffensiveAbilityModifier",
    "characterDefensiveAbilityModifier",
    "characterLifeRegen",
    "characterLifeRegenModifier",
    "characterManaRegenModifier",
    "characterConstitutionModifier",
    "characterHealIncreasePercent",
    "characterTotalSpeedModifier",
    "characterAttackSpeedModifier",
    "characterAttackSpeedMaxModifier",
    "characterSpellCastSpeedModifier",
    "characterSpellCastSpeedMaxModifier",
    "characterRunSpeedModifier",
    "characterRunSpeedMaxModifier",
    "characterDefensiveBlockRecoveryReduction",
    "characterEnergyAbsorptionPercent",
    "characterDodgePercent",
    "characterDeflectProjectile",
    "characterManaLimitReserve",
    "characterManaLimitReserveModifier",
];
const FLAT: &[&str] = &[
    "offensivePhysical",
    "offensiveBonusPhysical",
    "offensivePierce",
    "offensiveFire",
    "offensiveCold",
    "offensiveLightning",
    "offensivePoison",
    "offensiveLife",
    "offensiveAether",
    "offensiveChaos",
    "offensiveElemental",
];
const SLOW_FLAT: &[&str] = &[
    "offensiveSlowPhysical",
    "offensiveSlowBleeding",
    "offensiveSlowFire",
    "offensiveSlowCold",
    "offensiveSlowLightning",
    "offensiveSlowPoison",
    "offensiveSlowLife",
    "offensiveSlowAether",
    "offensiveSlowChaos",
    "offensiveSlowLifeLeach",
    "offensiveSlowManaLeach",
];
const DMG: &[&str] = &[
    "offensiveTotalDamageModifier",
    "offensiveCritDamageModifier",
    "offensivePhysicalModifier",
    "offensivePierceModifier",
    "offensiveFireModifier",
    "offensiveColdModifier",
    "offensiveLightningModifier",
    "offensivePoisonModifier",
    "offensiveLifeModifier",
    "offensiveAetherModifier",
    "offensiveChaosModifier",
    "offensiveElementalModifier",
    "offensiveSlowPhysicalModifier",
    "offensiveSlowPhysicalDurationModifier",
    "offensiveSlowBleedingModifier",
    "offensiveSlowBleedingDurationModifier",
    "offensiveSlowFireModifier",
    "offensiveSlowFireDurationModifier",
    "offensiveSlowColdModifier",
    "offensiveSlowColdDurationModifier",
    "offensiveSlowLightningModifier",
    "offensiveSlowLightningDurationModifier",
    "offensiveSlowPoisonModifier",
    "offensiveSlowPoisonDurationModifier",
    "offensiveSlowLifeModifier",
    "offensiveSlowLifeDurationModifier",
    "offensiveSlowAetherModifier",
    "offensiveSlowChaosModifier",
];
const RETAL_FLAT: &[&str] = &[
    "retaliationPhysical",
    "retaliationPierce",
    "retaliationFire",
    "retaliationCold",
    "retaliationLightning",
    "retaliationPoison",
    "retaliationLife",
    "retaliationAether",
    "retaliationChaos",
    "retaliationElemental",
];
const RETAL_DUR: &[&str] = &[
    "retaliationSlowPhysical",
    "retaliationSlowPierce",
    "retaliationSlowFire",
    "retaliationSlowCold",
    "retaliationSlowLightning",
    "retaliationSlowPoison",
    "retaliationSlowLife",
    "retaliationSlowAether",
    "retaliationSlowChaos",
    "retaliationSlowBleeding",
];
const RETAL_MOD: &[&str] = &[
    "retaliationTotalDamageModifier",
    "retaliationPhysicalModifier",
    "retaliationPierceModifier",
    "retaliationFireModifier",
    "retaliationColdModifier",
    "retaliationLightningModifier",
    "retaliationPoisonModifier",
    "retaliationLifeModifier",
    "retaliationAetherModifier",
    "retaliationChaosModifier",
    "retaliationElementalModifier",
];
const RETAL_REFLEX: &[&str] = &[
    "retaliationStun",
    "retaliationFreeze",
    "retaliationConfusion",
];
const DEF: &[&str] = &[
    "defensiveBlockModifier",
    "defensiveBlockAmountModifier",
    "defensiveProtectionModifier",
    "defensiveAbsorptionModifier",
    "defensivePhysical",
    "defensivePierce",
    "defensiveFire",
    "defensiveCold",
    "defensiveLightning",
    "defensivePoison",
    "defensiveLife",
    "defensiveAether",
    "defensiveChaos",
    "defensiveElementalResistance",
    "defensiveBleeding",
    "defensiveSlowLifeLeach",
    "defensiveSlowManaLeach",
    "defensiveManaBurn",
    "defensiveAllResistance",
    "defensivePhysicalModifier",
    "defensivePierceModifier",
    "defensiveFireModifier",
    "defensiveColdModifier",
    "defensiveLightningModifier",
    "defensivePoisonModifier",
    "defensiveLifeModifier",
    "defensiveAetherModifier",
    "defensiveChaosModifier",
    "defensiveElementalModifier",
    "defensiveBleedingModifier",
    "defensiveSlowLifeLeachModifier",
    "defensiveSlowManaLeachModifier",
    "defensivePhysicalDuration",
    "defensiveFireDuration",
    "defensiveColdDuration",
    "defensiveLightningDuration",
    "defensivePoisonDuration",
    "defensiveLifeDuration",
    "defensiveAetherDuration",
    "defensiveChaosDuration",
    "defensiveBleedingDuration",
    "defensiveSlowLifeLeachDuration",
    "defensiveSlowManaLeachDuration",
    "defensivePhysicalDurationModifier",
    "defensiveFireDurationModifier",
    "defensiveColdDurationModifier",
    "defensiveLightningDurationModifier",
    "defensivePoisonDurationModifier",
    "defensiveLifeDurationModifier",
    "defensiveAetherDurationModifier",
    "defensiveChaosDurationModifier",
    "defensiveBleedingDurationModifier",
    "defensiveSlowLifeLeachDurationModifier",
    "defensiveSlowManaLeachDurationModifier",
    "defensiveDisruption",
    "defensiveStun",
    "defensiveStunModifier",
    "defensiveFreeze",
    "defensiveTrap",
    "defensivePetrify",
    "defensiveSleep",
    "defensiveSleepModifier",
    "defensiveKnockdown",
    "defensiveKnockdownModifier",
    "defensiveTaunt",
    "defensiveFear",
    "defensiveConfusion",
    "defensiveConvert",
    "defensiveTotalSpeedResistance",
    "defensiveCrowdControl",
    "defensiveReflect",
    "defensiveReflectModifier",
    "defensivePercentCurrentLife",
    "defensivePercentReflectionResistance",
];

pub fn roll(
    base: &HashMap<String, String>,
    prefix: Option<&HashMap<String, String>>,
    suffix: Option<&HashMap<String, String>>,
    seed: u32,
) -> Option<HashMap<String, String>> {
    if seed == 0 {
        return None;
    }
    let empty = HashMap::new();
    let p = prefix.unwrap_or(&empty);
    let s = suffix.unwrap_or(&empty);
    let pp = value(p, "lootRandomizerJitter");
    let sp = value(s, "lootRandomizerJitter");
    let scale = value(base, "attributeScalePercent")
        + value(p, "lootRandomizerScale")
        + value(s, "lootRandomizerScale");
    let mut rng = Minstd::new(seed);
    let mut out = merge(base, p, s);

    scalar_group(
        &mut out,
        CHAR,
        [p, s, base],
        [pp, sp, BASE_JITTER],
        false,
        &mut rng,
    );
    let weapon = base.get("Class").is_some_and(|v| v.starts_with("Weapon"));
    pair_group(&mut out, FLAT, base, p, s, pp, sp, scale, weapon, &mut rng);
    pair_group(
        &mut out, SLOW_FLAT, base, p, s, pp, sp, scale, false, &mut rng,
    );
    scalar_group_scaled(
        &mut out,
        DMG,
        [base, p, s],
        [BASE_JITTER, pp, sp],
        scale,
        &mut rng,
    );
    // Life leech, offensive CC/slow/reduction fields are rare but consume the shared stream.
    single_min(
        &mut out,
        &["offensiveLifeLeech"],
        base,
        p,
        s,
        pp,
        sp,
        &mut rng,
    );
    single_min(
        &mut out,
        &[
            "offensiveStun",
            "offensiveKnockdown",
            "offensiveSleep",
            "offensiveFreeze",
            "offensivePetrify",
        ],
        base,
        p,
        s,
        pp,
        sp,
        &mut rng,
    );
    single_min(
        &mut out,
        &[
            "offensiveSlowTotalSpeed",
            "offensiveSlowAttackSpeed",
            "offensiveSlowSpellCastSpeed",
            "offensiveSlowRunSpeed",
            "offensiveSlowOffensiveAbility",
            "offensiveSlowDefensiveAbility",
        ],
        base,
        p,
        s,
        pp,
        sp,
        &mut rng,
    );
    single_min(
        &mut out,
        &[
            "offensivePhysicalReductionPercent",
            "offensiveElementalReductionPercent",
            "offensiveTotalDamageReductionPercent",
            "offensiveTotalDamageReductionAbsolute",
            "offensiveTotalResistanceReductionPercent",
            "offensiveTotalResistanceReductionAbsolute",
            "offensivePhysicalResistanceReductionPercent",
            "offensivePhysicalResistanceReductionAbsolute",
            "offensiveElementalResistanceReductionPercent",
            "offensiveElementalResistanceReductionAbsolute",
        ],
        base,
        p,
        s,
        pp,
        sp,
        &mut rng,
    );
    pair_group(
        &mut out, RETAL_FLAT, base, p, s, pp, sp, 0.0, false, &mut rng,
    );
    single_min(&mut out, RETAL_DUR, base, p, s, pp, sp, &mut rng);
    scalar_group(
        &mut out,
        RETAL_MOD,
        [base, p, s],
        [BASE_JITTER, pp, sp],
        false,
        &mut rng,
    );
    single_min(
        &mut out,
        &["retaliationSlowAttackSpeed", "retaliationSlowRunSpeed"],
        base,
        p,
        s,
        pp,
        sp,
        &mut rng,
    );
    single_min(&mut out, RETAL_REFLEX, base, p, s, pp, sp, &mut rng);
    scalar_group(
        &mut out,
        DEF,
        [base, p, s],
        [BASE_JITTER, pp, sp],
        false,
        &mut rng,
    );
    scalar_group(
        &mut out,
        &["retaliationDamageMultModifier"],
        [base, p, s],
        [BASE_JITTER, pp, sp],
        false,
        &mut rng,
    );
    roll_conversions(&mut out, base, p, s, pp, sp, &mut rng);
    Some(out)
}

fn roll_conversions(
    out: &mut HashMap<String, String>,
    base: &HashMap<String, String>,
    prefix: &HashMap<String, String>,
    suffix: &HashMap<String, String>,
    prefix_percent: f32,
    suffix_percent: f32,
    rng: &mut Minstd,
) {
    for field in ["conversionPercentage", "conversionPercentage2"] {
        let mut total = 0.0;
        let mut present = false;
        for (source, percent) in [
            (base, BASE_JITTER),
            (prefix, prefix_percent),
            (suffix, suffix_percent),
        ] {
            let value = value(source, field);
            if value == 0.0 {
                continue;
            }
            present = true;
            total += conversion_jitter(value, percent, rng);
        }
        if present {
            out.insert(field.into(), total.to_string());
        }
    }
}

fn conversion_jitter(value: f32, percent: f32, rng: &mut Minstd) -> f32 {
    if percent <= 0.0 {
        return value;
    }
    let jitter = percent / 100.0;
    let factor =
        (rng.next() as f64 * 2f64.powi(-31) * (2.0 * jitter as f64) + (1.0 - jitter) as f64) as f32;
    (value * factor).clamp(0.0, 100.0)
}

fn merge(
    base: &HashMap<String, String>,
    p: &HashMap<String, String>,
    s: &HashMap<String, String>,
) -> HashMap<String, String> {
    let mut out = base.clone();
    for src in [p, s] {
        for (key, text) in src {
            if let Ok(v) = text.parse::<f32>() {
                let sum = out
                    .get(key)
                    .and_then(|x| x.parse::<f32>().ok())
                    .unwrap_or(0.0)
                    + v;
                out.insert(key.clone(), sum.to_string());
            }
        }
    }
    out
}

fn scalar_group(
    out: &mut HashMap<String, String>,
    fields: &[&str],
    sources: [&HashMap<String, String>; 3],
    pcts: [f32; 3],
    _scaled: bool,
    rng: &mut Minstd,
) {
    for field in fields {
        if !sources.iter().any(|src| src.contains_key(*field)) {
            continue;
        }
        let total: f32 = sources
            .iter()
            .zip(pcts)
            .map(|(src, pct)| jitter(value(src, field), pct, rng))
            .sum();
        out.insert((*field).into(), total.to_string());
    }
}

fn scalar_group_scaled(
    out: &mut HashMap<String, String>,
    fields: &[&str],
    sources: [&HashMap<String, String>; 3],
    pcts: [f32; 3],
    scale: f32,
    rng: &mut Minstd,
) {
    for field in fields {
        if !sources.iter().any(|src| src.contains_key(*field)) {
            continue;
        }
        let total: f32 = sources
            .iter()
            .zip(pcts)
            .map(|(src, pct)| jitter(value(src, field), pct, rng))
            .sum();
        let rolled = if matches!(
            *field,
            "offensiveCritDamageModifier" | "offensiveTotalDamageModifier"
        ) {
            total
        } else {
            apply_scale(total, scale)
        };
        out.insert((*field).into(), rolled.to_string());
    }
}

#[allow(clippy::too_many_arguments)]
fn pair_group(
    out: &mut HashMap<String, String>,
    fields: &[&str],
    base: &HashMap<String, String>,
    p: &HashMap<String, String>,
    s: &HashMap<String, String>,
    pp: f32,
    sp: f32,
    scale: f32,
    skip_weapon_physical: bool,
    rng: &mut Minstd,
) {
    for field in fields {
        if skip_weapon_physical && *field == "offensivePhysical" {
            continue;
        }
        let min = format!("{field}Min");
        let max = format!("{field}Max");
        if ![base, p, s]
            .iter()
            .any(|src| src.contains_key(&min) || src.contains_key(&max))
        {
            continue;
        }
        let mut rolled_min = 0.0;
        let mut spread = 0.0;
        for (src, pct) in [(base, BASE_JITTER), (p, pp), (s, sp)] {
            let mn = value(src, &min);
            let mx = value(src, &max);
            rolled_min += jitter(mn, pct, rng);
            spread += jitter((mx - mn).max(0.0), pct, rng);
        }
        rolled_min = apply_scale(rolled_min, scale);
        out.insert(min.clone(), rolled_min.trunc().to_string());
        out.insert(max, (rolled_min + spread).trunc().to_string());
    }
}

#[allow(clippy::too_many_arguments)]
fn single_min(
    out: &mut HashMap<String, String>,
    fields: &[&str],
    base: &HashMap<String, String>,
    p: &HashMap<String, String>,
    s: &HashMap<String, String>,
    pp: f32,
    sp: f32,
    rng: &mut Minstd,
) {
    for field in fields {
        let key = format!("{field}Min");
        if ![base, p, s].iter().any(|src| src.contains_key(&key)) {
            continue;
        }
        let total = jitter(value(base, &key), BASE_JITTER, rng)
            + jitter(value(p, &key), pp, rng)
            + jitter(value(s, &key), sp, rng);
        out.insert(key, total.to_string());
    }
}

fn value(data: &HashMap<String, String>, key: &str) -> f32 {
    data.get(key).and_then(|v| v.parse().ok()).unwrap_or(0.0)
}
fn apply_scale(value: f32, percent: f32) -> f32 {
    (value * (100.0 + percent) / 100.0).trunc()
}
fn jitter(value: f32, percent: f32, rng: &mut Minstd) -> f32 {
    if value == 0.0 || percent == 0.0 {
        return value;
    }
    let mut spread = (value * percent * 0.01) as i32;
    if spread == 0 {
        spread = 1;
    }
    let modulus = (2 * spread + 1) as u32;
    let rolled = (rng.next() as u32 % modulus) as i32 - spread;
    let result = value + rolled as f32;
    if result.abs() < 1.0 { value } else { result }
}

struct Minstd {
    state: i32,
}
impl Minstd {
    fn new(seed: u32) -> Self {
        let mut rng = Self { state: seed as i32 };
        rng.next();
        rng
    }
    fn next(&mut self) -> i32 {
        let hi = self.state / 127_773;
        let lo = self.state % 127_773;
        let mut next = 16_807 * lo - 2_836 * hi;
        if next < 0 {
            next += 2_147_483_647;
        }
        self.state = next;
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minstd_matches_reference_stream() {
        let mut rng = Minstd::new(1);
        assert_eq!(rng.next(), 282_475_249);
        assert_eq!(rng.next(), 1_622_650_073);
    }
}
