//! Chess engine abstraction (`ChessEngine`), Stockfish 19 UCI driver, binary discovery, and pure-Rust fallback.

mod discovery;
pub mod fallback;
mod types;
pub mod uci;
mod uci_parser;

pub use discovery::{create_default_engine, find_stockfish_binary};
pub use types::{Difficulty, EngineMove, PositionEval, PvLine, Score};

/// Abstraction over Stockfish UCI and the pure-Rust fallback engine.
pub trait ChessEngine: Send {
    fn name(&self) -> &str;
    fn evaluate_position(
        &mut self,
        fen: &str,
        depth: u8,
        multipv: usize,
    ) -> Result<PositionEval, String>;
    fn best_move(&mut self, fen: &str, difficulty: Difficulty) -> Result<EngineMove, String>;
}
