use super::actions::move_sfx_kind;
use super::explain::{ExplainEvent, ExplainState, ExplainWorker};
use super::state::GameState;
use super::types::{
    GameOutcome, MoveAnimEvent, MoveHistoryItem, PlayMode, TurnPhase, convert_outcome,
    parse_uci_squares,
};
use super::worker::{EngineCommand, EngineEvent, EngineWorker};
use crate::audio::{SfxKind, VoicePlayer};
use crate::coach::{CoachFeedback, VerdictKind};
use crate::engine::{EngineMove, Score, fallback::parse_uci_move};
use crate::persona::sandrone::{SandroneMood, line_text};
use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::{Color, EnPassantMode, Outcome, Position};

impl GameState {
    pub fn poll_engine(&mut self, worker: &EngineWorker, audio: &mut VoicePlayer) -> bool {
        let mut changed = false;
        while let Some(evt) = worker.try_recv() {
            changed = true;
            match evt {
                EngineEvent::Ready { engine_name } => self.engine_name = engine_name,
                EngineEvent::MoveEvaluated { req_id, feedback } => {
                    self.handle_move_evaluated(req_id, feedback.map(|b| *b), worker, audio);
                }
                EngineEvent::AiMoveReady { req_id, result } => {
                    self.handle_ai_move_ready(req_id, result, audio);
                }
                EngineEvent::HintReady {
                    req_id,
                    best_uci,
                    best_san,
                    pv_san,
                    score_white,
                } => {
                    self.handle_hint_ready(req_id, best_uci, best_san, pv_san, score_white);
                }
            }
        }
        self.flush_sfx(audio);
        changed
    }

    pub fn poll_explain(
        &mut self,
        explain_worker: &ExplainWorker,
        audio: &mut VoicePlayer,
    ) -> bool {
        let mut changed = false;
        while let Some(evt) = explain_worker.try_recv() {
            changed = true;
            match evt {
                ExplainEvent::TextReady { req_id, text } if req_id == self.active_explain_id => {
                    self.explain_state = ExplainState::SynthesizingVoice {
                        req_id,
                        text: text.clone(),
                    };
                    self.sandrone_text = text;
                    if let Some(fb) = &self.latest_feedback {
                        self.sandrone_mood = match fb.verdict {
                            VerdictKind::Encouraged => SandroneMood::Pleased,
                            VerdictKind::Discouraged => SandroneMood::Annoyed,
                        };
                    }
                }
                ExplainEvent::AudioReady {
                    req_id,
                    text,
                    audio_bytes,
                } if req_id == self.active_explain_id => {
                    self.explain_state = ExplainState::Ready {
                        req_id,
                        text: text.clone(),
                    };
                    self.sandrone_text = text;
                    audio.play_bytes(audio_bytes);
                }
                ExplainEvent::Failed { req_id, error } if req_id == self.active_explain_id => {
                    self.explain_state = ExplainState::Error(error);
                }
                _ => {}
            }
        }
        changed
    }

    fn handle_move_evaluated(
        &mut self,
        req_id: u64,
        feedback: Result<CoachFeedback, String>,
        worker: &EngineWorker,
        audio: &mut VoicePlayer,
    ) {
        if req_id != self.active_req_id || !matches!(self.phase, TurnPhase::AnalyzingPlayerMove) {
            return;
        }
        match feedback {
            Ok(mut fb) => {
                if let Some(last) = self.moves.last_mut() {
                    last.verdict = Some(fb.verdict);
                    last.tier = Some(fb.tier);
                }
                let is_tactical_event = matches!(
                    fb.voiceline_id.as_str(),
                    "encouraged_check" | "encouraged_castle" | "encouraged_capture"
                ) || fb.played_uci.len() == 5;
                let (varied_id, should_speak) = self.voice_director.decide_move_speech(
                    &fb.voiceline_id,
                    fb.verdict,
                    is_tactical_event,
                );
                fb.voiceline_id = varied_id.to_owned();
                fb.sandrone_quote = line_text(varied_id).to_owned();

                self.eval_white = fb.eval_after_white;
                self.sandrone_mood = fb.sandrone_mood;
                self.sandrone_text = fb.sandrone_quote.clone();
                self.last_voiceline_id = fb.voiceline_id.clone();
                self.latest_feedback = Some(fb.clone());

                if fb.verdict == VerdictKind::Discouraged && self.pos.outcome().is_none() {
                    if should_speak {
                        audio.play(&fb.voiceline_id);
                    }
                    self.phase = TurnPhase::AwaitingDiscouragedDecision(Box::new(fb));
                } else {
                    if self.pos.outcome().is_none() && should_speak {
                        audio.play(&fb.voiceline_id);
                    }
                    self.advance_after_accepted_player_move(worker, audio, true);
                }
            }
            Err(err) => {
                self.status_error = Some(err);
                self.advance_after_accepted_player_move(worker, audio, true);
            }
        }
    }

    fn handle_ai_move_ready(
        &mut self,
        req_id: u64,
        result: Result<EngineMove, String>,
        audio: &mut VoicePlayer,
    ) {
        if req_id != self.active_req_id || !matches!(self.phase, TurnPhase::AiThinking) {
            return;
        }
        match result {
            Ok(em) => {
                let Some(mv) = parse_uci_move(&self.pos, &em.uci) else {
                    self.status_error = Some(format!("AI 回傳了無效棋步：{}", em.uci));
                    self.phase = TurnPhase::PlayerTurn;
                    return;
                };
                let before_pos = self.pos.clone();
                let turn_before = self.pos.turn();
                let mut next_pos = self.pos.clone();
                let san = SanPlus::from_move_and_play_unchecked(&mut next_pos, &mv).to_string();
                let fen_after =
                    Fen::from_position(next_pos.clone(), EnPassantMode::Legal).to_string();

                let seq = self.bump_anim_seq();
                self.last_move_anim = MoveAnimEvent::from_move(&before_pos, &mv, seq, false);
                self.pending_sfx.push(move_sfx_kind(&mv, &next_pos));

                self.pos = next_pos;
                self.snapshots.push(self.pos.clone());
                self.moves.push(MoveHistoryItem {
                    ply: self.moves.len() + 1,
                    san,
                    uci: em.uci,
                    fen_after,
                    by_player: false,
                    verdict: None,
                    tier: None,
                });
                if let Some(sc) = em.score {
                    self.eval_white = sc.to_white_pov(turn_before);
                }
                if let Some(outcome) = self.pos.outcome() {
                    self.finish_game(outcome, audio);
                } else {
                    self.phase = TurnPhase::PlayerTurn;
                }
            }
            Err(err) => {
                self.status_error = Some(err);
                self.phase = TurnPhase::PlayerTurn;
            }
        }
    }

    fn handle_hint_ready(
        &mut self,
        req_id: u64,
        best_uci: Option<String>,
        best_san: Option<String>,
        pv_san: Vec<String>,
        score_white: Option<Score>,
    ) {
        if req_id != self.active_req_id {
            return;
        }
        if let (Some(uci), Some(san)) = (best_uci, best_san) {
            self.persisted_best_arrow = parse_uci_squares(&uci);
            self.active_hint = Some((uci, san, pv_san));
        }
        if let Some(sw) = score_white {
            self.eval_white = sw;
        }
    }

    pub(super) fn advance_after_accepted_player_move(
        &mut self,
        worker: &EngineWorker,
        audio: &mut VoicePlayer,
        play_outcome_audio: bool,
    ) {
        if let Some(outcome) = self.pos.outcome() {
            if play_outcome_audio {
                self.finish_game(outcome, audio);
            } else {
                self.phase = TurnPhase::GameOver(convert_outcome(outcome));
            }
            return;
        }

        match self.play_mode {
            PlayMode::Sandbox => self.phase = TurnPhase::PlayerTurn,
            PlayMode::VsAi(player_color) => {
                if self.pos.turn() != player_color {
                    self.dispatch_ai_move(worker);
                } else {
                    self.phase = TurnPhase::PlayerTurn;
                }
            }
        }
    }

    pub(super) fn dispatch_ai_move(&mut self, worker: &EngineWorker) {
        self.phase = TurnPhase::AiThinking;
        let req_id = self.bump_req_id();
        let fen = self.current_fen();
        worker.send(EngineCommand::RequestAiMove {
            req_id,
            fen,
            difficulty: self.difficulty,
        });
    }

    fn finish_game(&mut self, outcome: Outcome, audio: &mut VoicePlayer) {
        let converted = convert_outcome(outcome);
        self.phase = TurnPhase::GameOver(converted);
        let (vid, sfx) = match (self.play_mode, converted) {
            (_, GameOutcome::Draw) => ("draw", SfxKind::GameDraw),
            (PlayMode::VsAi(Color::White), GameOutcome::WhiteWins)
            | (PlayMode::VsAi(Color::Black), GameOutcome::BlackWins) => ("win", SfxKind::GameWin),
            (PlayMode::VsAi(_), _) => ("loss", SfxKind::GameLoss),
            (PlayMode::Sandbox, _) => ("win", SfxKind::GameWin),
        };
        self.sandrone_mood = match vid {
            "win" => SandroneMood::Pleased,
            "loss" => SandroneMood::Annoyed,
            _ => SandroneMood::Neutral,
        };
        self.sandrone_text = line_text(vid).to_owned();
        self.last_voiceline_id = vid.to_owned();
        self.pending_sfx.push(sfx);
        self.flush_sfx(audio);
        audio.play(vid);
    }
}
