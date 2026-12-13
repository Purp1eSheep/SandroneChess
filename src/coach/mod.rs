//! Move coaching engine: Stockfish pre/post analysis, Encouraged/Discouraged verdicts, and Traditional Chinese reasons.

mod analyzer;
mod reasons;
mod tactics;
mod types;
mod verdict;

pub use analyzer::analyze_player_move;
pub use tactics::pv_uci_to_san;
pub use types::{CoachFeedback, MoveTier, VerdictKind};
