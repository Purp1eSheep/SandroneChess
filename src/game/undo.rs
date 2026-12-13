use super::state::GameState;
use super::types::{PlayMode, TurnPhase};
use super::worker::EngineWorker;
use crate::audio::SfxKind;
use crate::persona::sandrone::SandroneMood;
use shakmaty::Position;

impl GameState {
    /// Revert the last player (and optional AI) ply and return control to the player.
    pub fn undo_last_turn(&mut self, worker: &EngineWorker) {
        if self.snapshots.len() <= 1 {
            return;
        }
        self.bump_req_id();
        self.cancel_explain();
        self.active_hint = None;
        self.persisted_best_arrow = None;
        self.pending_before_fen = None;
        self.last_move_anim = None;
        self.voice_director.reset_streak();
        self.pending_sfx.push(SfxKind::Retry);

        match self.play_mode {
            PlayMode::Sandbox => {
                self.moves.pop();
                self.snapshots.pop();
            }
            PlayMode::VsAi(player_color) => {
                if !self.moves.is_empty() && self.pos.turn() == player_color {
                    self.moves.pop();
                    self.snapshots.pop();
                }
                if !self.moves.is_empty() && self.snapshots.len() > 1 {
                    self.moves.pop();
                    self.snapshots.pop();
                }
            }
        }

        if let Some(prev) = self.snapshots.last() {
            self.pos = prev.clone();
        }
        self.phase = TurnPhase::PlayerTurn;
        self.latest_feedback = None;
        self.sandrone_mood = SandroneMood::Neutral;
        self.sandrone_text = "嘖，又想重來一步了嗎？這次給我看仔細再走！".to_owned();

        if let PlayMode::VsAi(player_color) = self.play_mode
            && self.pos.turn() != player_color
            && self.pos.outcome().is_none()
        {
            self.dispatch_ai_move(worker);
        }
    }
}
