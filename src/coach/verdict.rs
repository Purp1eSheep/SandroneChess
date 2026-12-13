use super::types::{MoveTier, VerdictKind};
use crate::engine::Score;
use shakmaty::{Chess, Move, Position};

#[allow(clippy::too_many_arguments)]
pub(super) fn classify_move(
    delivered_mate: bool,
    played_engine_best: bool,
    delivered_stalemate: bool,
    best_score_player: Score,
    after_score_player: Score,
    missed_mate: bool,
    allowed_mate: bool,
    cp_loss: i32,
) -> (VerdictKind, MoveTier) {
    if delivered_mate || played_engine_best {
        (VerdictKind::Encouraged, MoveTier::Best)
    } else if (delivered_stalemate && best_score_player.to_cp_clamped() >= 250)
        || allowed_mate
        || missed_mate
    {
        (VerdictKind::Discouraged, MoveTier::Blunder)
    } else if matches!(best_score_player, Score::Mate(m1) if m1 > 0)
        && matches!(after_score_player, Score::Mate(m2) if m2 > 0)
    {
        (VerdictKind::Encouraged, MoveTier::Good)
    } else if cp_loss <= 15 {
        (VerdictKind::Encouraged, MoveTier::Best)
    } else if cp_loss <= 65 {
        (VerdictKind::Encouraged, MoveTier::Good)
    } else if cp_loss <= 130 {
        (VerdictKind::Discouraged, MoveTier::Inaccuracy)
    } else if cp_loss <= 250 {
        (VerdictKind::Discouraged, MoveTier::Mistake)
    } else {
        (VerdictKind::Discouraged, MoveTier::Blunder)
    }
}

pub(super) fn select_voiceline_id(
    verdict: VerdictKind,
    tier: MoveTier,
    played_move: &Move,
    after_pos: &Chess,
    missed_mate: bool,
    allowed_mate: bool,
) -> &'static str {
    match verdict {
        VerdictKind::Encouraged => {
            if after_pos.is_check() {
                "encouraged_check"
            } else if played_move.is_castle() {
                "encouraged_castle"
            } else if played_move.is_capture() && tier == MoveTier::Best {
                "encouraged_capture"
            } else if tier == MoveTier::Best {
                "encouraged_best"
            } else {
                "encouraged_good"
            }
        }
        VerdictKind::Discouraged => {
            if allowed_mate {
                "discouraged_allowed_mate"
            } else if missed_mate {
                "discouraged_missed_mate"
            } else {
                match tier {
                    MoveTier::Blunder => "discouraged_blunder",
                    MoveTier::Mistake => "discouraged_mistake",
                    _ => "discouraged_inaccuracy",
                }
            }
        }
    }
}
