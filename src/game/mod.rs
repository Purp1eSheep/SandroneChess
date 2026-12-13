//! Turn lifecycle state machine (`GameState`, `TurnPhase`), user actions, undo, explain worker, and engine worker.

mod actions;
mod events;
pub mod explain;
mod explain_runner;
mod state;
mod types;
mod undo;
mod worker;

pub use explain::{ExplainEvent, ExplainRequest, ExplainState, ExplainWorker, build_explain_prompt};
pub use state::GameState;
pub use types::{
    GameOutcome, MoveAnimEvent, MoveHistoryItem, PlayMode, TurnPhase, parse_uci_squares,
};
pub use worker::{EngineEvent, EngineWorker};
