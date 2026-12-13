use crate::coach::{MoveTier, VerdictKind};
use serde::{Deserialize, Serialize};
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Color, File, Move, Outcome, Piece, Position, Role, Square};

/// Game mode: against Stockfish AI as White/Black, or Sandbox coaching both sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayMode {
    VsAi(Color),
    Sandbox,
}

impl Default for PlayMode {
    fn default() -> Self {
        PlayMode::VsAi(Color::White)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameOutcome {
    WhiteWins,
    BlackWins,
    Draw,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnPhase {
    PlayerTurn,
    AnalyzingPlayerMove,
    AwaitingDiscouragedDecision(Box<crate::coach::CoachFeedback>),
    AiThinking,
    GameOver(GameOutcome),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveHistoryItem {
    pub ply: usize,
    pub san: String,
    pub uci: String,
    pub fen_after: String,
    pub by_player: bool,
    pub verdict: Option<VerdictKind>,
    pub tier: Option<MoveTier>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveAnimEvent {
    pub seq: u64,
    pub from: Square,
    pub to: Square,
    pub piece: Piece,
    pub rook_move: Option<(Square, Square, Piece)>,
    pub captured_sq: Option<Square>,
    pub was_drag: bool,
}

impl MoveAnimEvent {
    pub fn from_move(
        before: &Chess,
        mv: &Move,
        seq: u64,
        was_drag: bool,
    ) -> Option<Self> {
        let uci = mv.to_uci(CastlingMode::Standard);
        let (from, to) = match uci {
            UciMove::Normal { from, to, .. } => (from, to),
            _ => return None,
        };
        let piece_color = before.turn();
        let piece = Piece {
            color: piece_color,
            role: mv.promotion().unwrap_or_else(|| mv.role()),
        };
        let rook_move = match *mv {
            Move::Castle { king, rook } => {
                let rook_to_file = if king.file() < rook.file() {
                    File::F
                } else {
                    File::D
                };
                let rook_to = Square::from_coords(rook_to_file, king.rank());
                Some((
                    rook,
                    rook_to,
                    Piece {
                        color: piece_color,
                        role: Role::Rook,
                    },
                ))
            }
            _ => None,
        };
        let captured_sq = if mv.is_en_passant() {
            Some(Square::from_coords(to.file(), from.rank()))
        } else if mv.is_capture() {
            Some(to)
        } else {
            None
        };
        Some(Self {
            seq,
            from,
            to,
            piece,
            rook_move,
            captured_sq,
            was_drag,
        })
    }
}

pub(super) fn convert_outcome(outcome: Outcome) -> GameOutcome {
    match outcome {
        Outcome::Decisive {
            winner: Color::White,
        } => GameOutcome::WhiteWins,
        Outcome::Decisive {
            winner: Color::Black,
        } => GameOutcome::BlackWins,
        Outcome::Draw => GameOutcome::Draw,
    }
}

pub fn parse_uci_squares(uci_str: &str) -> Option<(Square, Square)> {
    let uci: UciMove = uci_str.parse().ok()?;
    match uci {
        UciMove::Normal { from, to, .. } => Some((from, to)),
        UciMove::Put { to, .. } => Some((to, to)),
        UciMove::Null => None,
    }
}
