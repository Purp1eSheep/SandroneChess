use super::explain::ExplainState;
use super::types::{
    MoveAnimEvent, MoveHistoryItem, PlayMode, TurnPhase, convert_outcome, parse_uci_squares,
};
use super::worker::EngineWorker;
use crate::audio::{SfxKind, VoicePlayer};
use crate::coach::CoachFeedback;
use crate::engine::{Difficulty, Score};
use crate::persona::director::VoiceDirector;
use crate::persona::sandrone::{SandroneMood, line_text};
use shakmaty::fen::Fen;
use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, Position, Square};

/// Complete chess game + Sandrone coaching session state.
pub struct GameState {
    pub pos: Chess,
    /// Board snapshots aligned with `moves` (`snapshots.len() == moves.len() + 1`).
    pub snapshots: Vec<Chess>,
    pub moves: Vec<MoveHistoryItem>,
    pub play_mode: PlayMode,
    pub difficulty: Difficulty,
    pub board_flipped: bool,
    pub phase: TurnPhase,
    pub eval_white: Score,
    pub engine_name: String,
    pub latest_feedback: Option<CoachFeedback>,
    pub active_hint: Option<(String, String, Vec<String>)>,
    pub persisted_best_arrow: Option<(Square, Square)>,
    pub sandrone_mood: SandroneMood,
    pub sandrone_text: String,
    pub last_voiceline_id: String,
    pub status_error: Option<String>,
    pub voice_director: VoiceDirector,
    pub explain_state: ExplainState,
    pub last_move_anim: Option<MoveAnimEvent>,
    pub(super) next_req_id: u64,
    pub(super) active_req_id: u64,
    pub(super) next_explain_id: u64,
    pub(super) active_explain_id: u64,
    pub(super) next_anim_seq: u64,
    pub(super) pending_before_fen: Option<String>,
    pub(super) pending_sfx: Vec<SfxKind>,
}

impl GameState {
    pub fn new(mode: PlayMode, difficulty: Difficulty) -> Self {
        let pos = Chess::default();
        let board_flipped = matches!(mode, PlayMode::VsAi(Color::Black));
        Self {
            pos: pos.clone(),
            snapshots: vec![pos],
            moves: Vec::new(),
            play_mode: mode,
            difficulty,
            board_flipped,
            phase: TurnPhase::PlayerTurn,
            eval_white: Score::Cp(20),
            engine_name: "正在連線 Stockfish 19...".to_owned(),
            latest_feedback: None,
            active_hint: None,
            persisted_best_arrow: None,
            sandrone_mood: SandroneMood::Neutral,
            sandrone_text: line_text("greeting").to_owned(),
            last_voiceline_id: "greeting".to_owned(),
            status_error: None,
            voice_director: VoiceDirector::default(),
            explain_state: ExplainState::Idle,
            last_move_anim: None,
            next_req_id: 1,
            active_req_id: 0,
            next_explain_id: 1,
            active_explain_id: 0,
            next_anim_seq: 1,
            pending_before_fen: None,
            pending_sfx: Vec::new(),
        }
    }

    pub fn current_fen(&self) -> String {
        Fen::from_position(self.pos.clone(), EnPassantMode::Legal).to_string()
    }

    pub fn is_player_turn_interactive(&self) -> bool {
        matches!(self.phase, TurnPhase::PlayerTurn)
    }

    pub fn last_move_squares(&self) -> Option<(Square, Square)> {
        let last = self.moves.last()?;
        parse_uci_squares(&last.uci)
    }

    pub fn flush_sfx(&mut self, audio: &VoicePlayer) {
        for sfx in self.pending_sfx.drain(..) {
            audio.play_sfx(sfx);
        }
    }

    pub(super) fn bump_req_id(&mut self) -> u64 {
        let id = self.next_req_id;
        self.next_req_id += 1;
        self.active_req_id = id;
        id
    }

    pub(super) fn cancel_explain(&mut self) {
        self.active_explain_id = self.next_explain_id;
        self.next_explain_id += 1;
        self.explain_state = ExplainState::Idle;
    }

    pub(super) fn bump_anim_seq(&mut self) -> u64 {
        let seq = self.next_anim_seq;
        self.next_anim_seq += 1;
        seq
    }

    pub fn new_game(
        &mut self,
        mode: PlayMode,
        difficulty: Difficulty,
        worker: &EngineWorker,
        audio: &mut VoicePlayer,
    ) {
        let engine_name = self.engine_name.clone();
        *self = Self::new(mode, difficulty);
        self.engine_name = engine_name;
        self.next_req_id += 10;
        self.pending_sfx.push(SfxKind::GameStart);
        self.flush_sfx(audio);

        if matches!(mode, PlayMode::VsAi(Color::Black)) {
            self.dispatch_ai_move(worker);
        }
    }

    pub fn load_fen(&mut self, fen_str: &str, worker: &EngineWorker) -> Result<(), String> {
        let pos: Chess = fen_str
            .trim()
            .parse::<Fen>()
            .map_err(|e| format!("無效的 FEN：{e}"))?
            .into_position(CastlingMode::Standard)
            .map_err(|e| format!("不合法的棋局 FEN：{e}"))?;

        self.pos = pos.clone();
        self.snapshots = vec![pos];
        self.moves.clear();
        self.latest_feedback = None;
        self.active_hint = None;
        self.persisted_best_arrow = None;
        self.pending_before_fen = None;
        self.last_move_anim = None;
        self.status_error = None;
        self.voice_director.reset_streak();
        self.cancel_explain();
        self.sandrone_mood = SandroneMood::Neutral;
        self.sandrone_text = "哼，換了一個新局面嗎？讓本小姐和法潔歐來檢視看看。".to_owned();

        if let Some(outcome) = self.pos.outcome() {
            self.phase = TurnPhase::GameOver(convert_outcome(outcome));
        } else if let PlayMode::VsAi(player_color) = self.play_mode
            && self.pos.turn() != player_color
        {
            self.dispatch_ai_move(worker);
        } else {
            self.bump_req_id();
            self.phase = TurnPhase::PlayerTurn;
        }
        Ok(())
    }
}
