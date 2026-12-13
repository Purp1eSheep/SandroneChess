use serde::{Deserialize, Serialize};
use shakmaty::Color;

/// Selectable AI opponent difficulty levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Difficulty {
    Beginner,
    #[default]
    Casual,
    Club,
    Master,
}

impl Difficulty {
    pub const ALL: [Difficulty; 4] = [
        Difficulty::Beginner,
        Difficulty::Casual,
        Difficulty::Club,
        Difficulty::Master,
    ];

    /// Traditional Chinese UI label for the difficulty selector.
    pub fn label_zh(self) -> &'static str {
        match self {
            Difficulty::Beginner => "新手 (Beginner)",
            Difficulty::Casual => "休閒 (Casual)",
            Difficulty::Club => "俱樂部 (Club)",
            Difficulty::Master => "大師 (Master)",
        }
    }
}

/// Engine evaluation score from the side-to-move's perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Score {
    /// Centipawns (100 = 1 pawn advantage).
    Cp(i32),
    /// Forced mate in `n` moves (positive = side-to-move mates, negative = gets mated).
    Mate(i32),
}

impl Score {
    /// Flip perspective to the opponent.
    pub fn negate(self) -> Self {
        match self {
            Score::Cp(cp) => Score::Cp(-cp),
            Score::Mate(m) => Score::Mate(-m),
        }
    }

    /// Convert to a bounded centipawn value for delta comparison and eval bar mapping.
    pub fn to_cp_clamped(self) -> i32 {
        match self {
            Score::Cp(cp) => cp.clamp(-9500, 9500),
            Score::Mate(m) => {
                if m >= 0 {
                    10_000 - (m.min(99) * 10)
                } else {
                    -10_000 + ((-m).min(99) * 10)
                }
            }
        }
    }

    /// Convert from side-to-move perspective into White's perspective.
    pub fn to_white_pov(self, side_to_move: Color) -> Self {
        match side_to_move {
            Color::White => self,
            Color::Black => self.negate(),
        }
    }

    /// Format a White-POV score cleanly for display (`+1.25`, `-0.40`, `M2`, `-M1`).
    pub fn format_white_pov(self) -> String {
        match self {
            Score::Cp(cp) => {
                if cp.abs() < 5 {
                    "0.00".to_owned()
                } else {
                    format!("{:+.2}", cp as f64 / 100.0)
                }
            }
            Score::Mate(m) => {
                if m >= 0 {
                    format!("M{m}")
                } else {
                    format!("-M{}", -m)
                }
            }
        }
    }

    /// Normalized `[0.0, 1.0]` bar fill ratio for White (`1.0` = White winning).
    pub fn white_bar_fraction(self) -> f32 {
        match self {
            Score::Mate(m) => {
                if m >= 0 {
                    1.0
                } else {
                    0.0
                }
            }
            Score::Cp(cp) => {
                let pawns = (cp as f32) / 100.0;
                let frac = 1.0 / (1.0 + (-0.45 * pawns).exp());
                frac.clamp(0.04, 0.96)
            }
        }
    }
}

/// A single principal variation line returned by the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PvLine {
    pub multipv: usize,
    pub depth: u8,
    pub score: Score,
    pub pv: Vec<String>,
}

/// Position evaluation containing one or more MultiPV lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PositionEval {
    pub depth: u8,
    pub lines: Vec<PvLine>,
}

impl PositionEval {
    pub fn best_line(&self) -> Option<&PvLine> {
        self.lines.first()
    }
}

/// Best move response for AI opponent play or hints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineMove {
    pub uci: String,
    pub score: Option<Score>,
    pub depth: u8,
}
