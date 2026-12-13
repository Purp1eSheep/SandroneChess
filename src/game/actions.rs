use super::explain::{ExplainRequest, ExplainState, ExplainWorker};
use super::state::GameState;
use super::types::{MoveAnimEvent, MoveHistoryItem, PlayMode, TurnPhase, parse_uci_squares};
use super::worker::{EngineCommand, EngineWorker};
use crate::audio::{SfxKind, VoicePlayer};
use crate::persona::sandrone::{SandroneMood, line_text};
use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, Move, Position};

impl GameState {
    pub fn submit_player_move(&mut self, mv: Move, worker: &EngineWorker) -> Result<(), String> {
        self.submit_player_move_with_drag(mv, worker, false)
    }

    pub fn submit_player_move_with_drag(
        &mut self,
        mv: Move,
        worker: &EngineWorker,
        was_drag: bool,
    ) -> Result<(), String> {
        if !self.is_player_turn_interactive() {
            return Err("目前並非玩家行動回合".to_owned());
        }
        if let PlayMode::VsAi(player_color) = self.play_mode
            && self.pos.turn() != player_color
        {
            return Err("現在輪到對手行動".to_owned());
        }
        if !self.pos.legal_moves().contains(&mv) {
            return Err("不合法的棋步".to_owned());
        }

        self.cancel_explain();
        let before_pos = self.pos.clone();
        let before_fen = self.current_fen();
        let uci = mv.to_uci(CastlingMode::Standard).to_string();
        let mut next_pos = self.pos.clone();
        let san = SanPlus::from_move_and_play_unchecked(&mut next_pos, &mv).to_string();
        let fen_after = Fen::from_position(next_pos.clone(), EnPassantMode::Legal).to_string();

        let seq = self.bump_anim_seq();
        self.last_move_anim = MoveAnimEvent::from_move(&before_pos, &mv, seq, was_drag);
        self.pending_sfx.push(move_sfx_kind(&mv, &next_pos));

        self.pos = next_pos;
        self.snapshots.push(self.pos.clone());
        self.moves.push(MoveHistoryItem {
            ply: self.moves.len() + 1,
            san,
            uci: uci.clone(),
            fen_after,
            by_player: true,
            verdict: None,
            tier: None,
        });

        self.active_hint = None;
        self.persisted_best_arrow = None;
        self.pending_before_fen = Some(before_fen.clone());
        self.status_error = None;
        self.phase = TurnPhase::AnalyzingPlayerMove;

        let req_id = self.bump_req_id();
        worker.send(EngineCommand::EvaluateMove {
            req_id,
            before_fen,
            played_uci: uci,
        });
        Ok(())
    }

    pub fn retry_discouraged_move(&mut self, audio: &mut VoicePlayer) {
        let best_uci = match &self.phase {
            TurnPhase::AwaitingDiscouragedDecision(fb) => fb.best_uci.clone(),
            _ => return,
        };

        self.cancel_explain();
        let prev_mv_uci = self.moves.last().map(|m| m.uci.clone());
        if self.snapshots.len() > 1 && !self.moves.is_empty() {
            self.moves.pop();
            self.snapshots.pop();
            if let Some(prev) = self.snapshots.last() {
                self.pos = prev.clone();
            }
        }
        if let Some(uci_str) = prev_mv_uci
            && let Some((from, to)) = parse_uci_squares(&uci_str)
            && let Some(piece) = self.pos.board().piece_at(from)
        {
            let seq = self.bump_anim_seq();
            self.last_move_anim = Some(MoveAnimEvent {
                seq,
                from: to,
                to: from,
                piece,
                rook_move: None,
                captured_sq: None,
                was_drag: false,
            });
        }

        self.persisted_best_arrow = best_uci.as_deref().and_then(parse_uci_squares);
        self.pending_before_fen = None;
        self.phase = TurnPhase::PlayerTurn;
        self.voice_director.reset_streak();
        let vid = self.voice_director.pick_variant("retry_move");
        self.sandrone_mood = SandroneMood::Neutral;
        self.sandrone_text = line_text(vid).to_owned();
        self.last_voiceline_id = vid.to_owned();
        self.pending_sfx.push(SfxKind::Retry);
        self.flush_sfx(audio);
        audio.play(vid);
    }

    pub fn play_anyway(&mut self, worker: &EngineWorker, audio: &mut VoicePlayer) {
        if !matches!(self.phase, TurnPhase::AwaitingDiscouragedDecision(_)) {
            return;
        }
        self.cancel_explain();
        self.persisted_best_arrow = None;
        let vid = self.voice_director.pick_variant("play_anyway");
        self.sandrone_mood = SandroneMood::Annoyed;
        self.sandrone_text = line_text(vid).to_owned();
        self.last_voiceline_id = vid.to_owned();
        audio.play(vid);

        self.advance_after_accepted_player_move(worker, audio, false);
    }

    pub fn request_hint(&mut self, worker: &EngineWorker, audio: &mut VoicePlayer) {
        if !self.is_player_turn_interactive() {
            return;
        }
        let req_id = self.bump_req_id();
        let fen = self.current_fen();
        worker.send(EngineCommand::RequestHint { req_id, fen });
        let vid = self.voice_director.pick_variant("hint");
        self.sandrone_mood = SandroneMood::Neutral;
        self.sandrone_text = line_text(vid).to_owned();
        self.last_voiceline_id = vid.to_owned();
        self.pending_sfx.push(SfxKind::Click);
        self.flush_sfx(audio);
        audio.play(vid);
    }

    pub fn request_explain(&mut self, explain_worker: &ExplainWorker, audio: &mut VoicePlayer) {
        if matches!(
            self.explain_state,
            ExplainState::ThinkingText { .. } | ExplainState::SynthesizingVoice { .. }
        ) {
            return;
        }
        let fb = match &self.phase {
            TurnPhase::AwaitingDiscouragedDecision(fb) => fb.as_ref().clone(),
            _ => match &self.latest_feedback {
                Some(fb) => fb.clone(),
                None => return,
            },
        };

        let req_id = self.next_explain_id;
        self.next_explain_id += 1;
        self.active_explain_id = req_id;
        self.explain_state = ExplainState::ThinkingText { req_id };

        let player_color = fb
            .before_fen
            .parse::<Fen>()
            .ok()
            .and_then(|f| f.into_position::<Chess>(CastlingMode::Standard).ok())
            .map(|p| p.turn())
            .unwrap_or(match self.play_mode {
                PlayMode::VsAi(c) => c,
                PlayMode::Sandbox => Color::White,
            });
        let history_san: Vec<String> = self
            .moves
            .iter()
            .rev()
            .take(16)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|m| m.san.clone())
            .collect();

        let vid = self.voice_director.pick_variant("thinking");
        self.sandrone_mood = SandroneMood::Neutral;
        self.sandrone_text = line_text(vid).to_owned();
        self.last_voiceline_id = vid.to_owned();
        self.pending_sfx.push(SfxKind::Click);
        self.flush_sfx(audio);
        audio.play(vid);

        explain_worker.request(ExplainRequest {
            req_id,
            feedback: fb,
            history_san,
            player_color,
        });
    }
}

pub(super) fn move_sfx_kind(mv: &Move, after_pos: &Chess) -> SfxKind {
    if after_pos.is_check() {
        SfxKind::Check
    } else if mv.promotion().is_some() {
        SfxKind::Promote
    } else if mv.is_castle() {
        SfxKind::Castle
    } else if mv.is_capture() {
        SfxKind::Capture
    } else {
        SfxKind::Move
    }
}
