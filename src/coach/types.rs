use crate::engine::Score;
use crate::persona::sandrone::SandroneMood;
use serde::{Deserialize, Serialize};

/// Headline coach verdict: Encouraged vs Discouraged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerdictKind {
    Encouraged,
    Discouraged,
}

impl VerdictKind {
    pub fn label_zh(self) -> &'static str {
        match self {
            VerdictKind::Encouraged => "推薦走法",
            VerdictKind::Discouraged => "不建議",
        }
    }
}

/// Granular move quality tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoveTier {
    Best,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

impl MoveTier {
    pub fn label_zh(self) -> &'static str {
        match self {
            MoveTier::Best => "最佳一手",
            MoveTier::Good => "好棋",
            MoveTier::Inaccuracy => "不夠精準",
            MoveTier::Mistake => "失誤",
            MoveTier::Blunder => "大漏著",
        }
    }
}

/// Complete structured evaluation and Traditional Chinese coaching feedback for a player move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoachFeedback {
    pub verdict: VerdictKind,
    pub tier: MoveTier,
    pub before_fen: String,
    pub after_fen: String,
    pub played_uci: String,
    pub played_san: String,
    pub best_uci: Option<String>,
    pub best_san: Option<String>,
    pub best_pv_san: Vec<String>,
    pub refutation_pv_san: Vec<String>,
    pub eval_before_white: Score,
    pub eval_after_white: Score,
    pub cp_loss: i32,
    pub reasons: Vec<String>,
    pub voiceline_id: String,
    pub sandrone_quote: String,
    pub sandrone_mood: SandroneMood,
}
