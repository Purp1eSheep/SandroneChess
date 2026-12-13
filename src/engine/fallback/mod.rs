mod eval;
mod search;

pub use eval::piece_value;

use super::{ChessEngine, Difficulty, EngineMove, PositionEval, PvLine, Score};
use search::search_root;
use shakmaty::fen::Fen;
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Move};

pub(super) const MATE_SCORE: i32 = 30_000;

/// Pure-Rust alpha-beta + quiescence fallback engine if Stockfish is absent.
#[derive(Default)]
pub struct FallbackEngine;

impl FallbackEngine {
    pub fn new() -> Self {
        Self
    }
}

impl ChessEngine for FallbackEngine {
    fn name(&self) -> &str {
        "Sandrone Pure-Rust Fallback"
    }

    fn evaluate_position(
        &mut self,
        fen: &str,
        depth: u8,
        multipv: usize,
    ) -> Result<PositionEval, String> {
        let pos = parse_fen(fen)?;
        let search_depth = depth.clamp(1, 4);
        let multipv = multipv.clamp(1, 3);

        let mut scored_moves = search_root(&pos, search_depth);
        if scored_moves.is_empty() {
            return Ok(PositionEval {
                depth: search_depth,
                lines: Vec::new(),
            });
        }
        scored_moves.sort_by_key(|a| std::cmp::Reverse(a.0));

        let lines = scored_moves
            .into_iter()
            .take(multipv)
            .enumerate()
            .map(|(idx, (raw_score, mv))| PvLine {
                multipv: idx + 1,
                depth: search_depth,
                score: raw_to_score(raw_score),
                pv: vec![mv.to_uci(CastlingMode::Standard).to_string()],
            })
            .collect();

        Ok(PositionEval {
            depth: search_depth,
            lines,
        })
    }

    fn best_move(&mut self, fen: &str, difficulty: Difficulty) -> Result<EngineMove, String> {
        let pos = parse_fen(fen)?;
        let depth = match difficulty {
            Difficulty::Beginner => 1,
            Difficulty::Casual => 2,
            Difficulty::Club => 3,
            Difficulty::Master => 4,
        };
        let mut scored = search_root(&pos, depth);
        if scored.is_empty() {
            return Err("Position has no legal moves".to_owned());
        }
        scored.sort_by_key(|a| std::cmp::Reverse(a.0));
        let (raw_score, mv) = scored[0].clone();
        Ok(EngineMove {
            uci: mv.to_uci(CastlingMode::Standard).to_string(),
            score: Some(raw_to_score(raw_score)),
            depth,
        })
    }
}

fn parse_fen(fen: &str) -> Result<Chess, String> {
    let parsed: Fen = fen.parse().map_err(|e| format!("Invalid FEN: {e}"))?;
    parsed
        .into_position(CastlingMode::Standard)
        .map_err(|e| format!("Illegal FEN position: {e}"))
}

fn raw_to_score(raw: i32) -> Score {
    if raw.abs() > MATE_SCORE - 500 {
        let plies = (MATE_SCORE - raw.abs()).max(1);
        let moves = (plies + 1) / 2;
        if raw > 0 {
            Score::Mate(moves)
        } else {
            Score::Mate(-moves)
        }
    } else {
        Score::Cp(raw)
    }
}

/// Helper to convert a UCI string into a legal `Move` in a position.
pub fn parse_uci_move(pos: &Chess, uci_str: &str) -> Option<Move> {
    let uci: UciMove = uci_str.parse().ok()?;
    uci.to_move(pos).ok()
}
