use crate::game::{GameState, TurnPhase, parse_uci_squares};
use shakmaty::{Piece, Square};
use std::time::{Duration, Instant};

const PIECE_SLIDE_MS: u64 = 180;
const CAPTURE_PULSE_MS: u64 = 220;
const ARROW_REVEAL_MS: u64 = 200;

#[derive(Debug, Clone)]
pub(super) struct ActivePieceAnim {
    pub from: Square,
    pub to: Square,
    pub piece: Piece,
    pub rook_move: Option<(Square, Square, Piece)>,
    pub captured_sq: Option<Square>,
    pub slide_enabled: bool,
    pub started_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ArrowKey {
    red: Option<(Square, Square)>,
    green: Option<(Square, Square)>,
}

/// Frame-synchronized board animation state (piece slide, castling rook slide, capture pulse, arrow reveal).
#[derive(Default)]
pub struct BoardAnimState {
    last_seen_seq: u64,
    pub(super) active_move: Option<ActivePieceAnim>,
    last_arrows: Option<ArrowKey>,
    arrow_started_at: Option<Instant>,
}

impl BoardAnimState {
    pub fn clear(&mut self) {
        self.active_move = None;
        self.arrow_started_at = None;
        self.last_arrows = None;
    }

    pub fn sync(&mut self, game: &GameState) {
        if let Some(ev) = &game.last_move_anim
            && ev.seq != self.last_seen_seq
        {
            self.last_seen_seq = ev.seq;
            self.active_move = Some(ActivePieceAnim {
                from: ev.from,
                to: ev.to,
                piece: ev.piece,
                rook_move: ev.rook_move,
                captured_sq: ev.captured_sq,
                slide_enabled: !ev.was_drag,
                started_at: Instant::now(),
            });
        }

        let current_arrows = current_arrow_key(game);
        if current_arrows != self.last_arrows {
            self.last_arrows = current_arrows;
            self.arrow_started_at = if current_arrows.is_some() {
                Some(Instant::now())
            } else {
                None
            };
        }

        if let Some(anim) = &self.active_move {
            let max_dur = Duration::from_millis(CAPTURE_PULSE_MS.max(PIECE_SLIDE_MS));
            if anim.started_at.elapsed() >= max_dur {
                self.active_move = None;
            }
        }
        if let Some(started) = self.arrow_started_at
            && started.elapsed() >= Duration::from_millis(ARROW_REVEAL_MS)
        {
            self.arrow_started_at = None;
        }
    }

    pub fn is_animating(&self) -> bool {
        self.active_move.is_some() || self.arrow_started_at.is_some()
    }

    pub(super) fn slide_eased(&self) -> Option<f32> {
        let anim = self.active_move.as_ref()?;
        if !anim.slide_enabled {
            return None;
        }
        let t = (anim.started_at.elapsed().as_secs_f32() / (PIECE_SLIDE_MS as f32 / 1000.0))
            .clamp(0.0, 1.0);
        if t >= 1.0 {
            None
        } else {
            Some(ease_out_cubic(t))
        }
    }

    pub(super) fn capture_pulse_progress(&self) -> Option<(Square, f32)> {
        let anim = self.active_move.as_ref()?;
        let sq = anim.captured_sq?;
        let t = (anim.started_at.elapsed().as_secs_f32() / (CAPTURE_PULSE_MS as f32 / 1000.0))
            .clamp(0.0, 1.0);
        if t >= 1.0 { None } else { Some((sq, t)) }
    }

    pub(super) fn arrow_progress(&self) -> f32 {
        let Some(started) = self.arrow_started_at else {
            return 1.0;
        };
        let t = (started.elapsed().as_secs_f32() / (ARROW_REVEAL_MS as f32 / 1000.0))
            .clamp(0.0, 1.0);
        ease_out_cubic(t)
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

fn current_arrow_key(game: &GameState) -> Option<ArrowKey> {
    match &game.phase {
        TurnPhase::AwaitingDiscouragedDecision(fb) => {
            let red = parse_uci_squares(&fb.played_uci);
            let green = fb
                .best_uci
                .as_deref()
                .filter(|b| *b != fb.played_uci.as_str())
                .and_then(parse_uci_squares);
            if red.is_some() || green.is_some() {
                Some(ArrowKey { red, green })
            } else {
                None
            }
        }
        _ => game.persisted_best_arrow.map(|g| ArrowKey {
            red: None,
            green: Some(g),
        }),
    }
}
