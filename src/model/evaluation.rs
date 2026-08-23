#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Keep,
    Maybe,
    Sell,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Self::Keep => "KEEP",
            Self::Maybe => "MAYBE",
            Self::Sell => "SELL",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ItemEvaluation {
    pub verdict: Verdict,
    pub build_relevance: f32,
    pub upgrade_chance: f32,
    pub roll_quality: f32,
    pub reasons: Vec<String>,
    pub downsides: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMode {
    CurrentBuild,
    AllCharacters,
    GeneralRollQuality,
}

#[derive(Debug, Clone)]
pub struct CharacterItemMatch {
    pub character_name: String,
    pub build_relevance: f32,
}
