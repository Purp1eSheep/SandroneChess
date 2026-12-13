use super::reasons::{ReasonInput, build_reasons};
use super::tactics::pv_uci_to_san;
use super::types::{CoachFeedback, VerdictKind};
use super::verdict::{classify_move, select_voiceline_id};
use crate::engine::{ChessEngine, Score};
use crate::persona::sandrone::{SandroneMood, line_text};
use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Outcome, Position};

const ANALYSIS_DEPTH: u8 = 12;

/// Analyze a player move using Stockfish (or fallback) and produce Sandrone's coaching verdict.
pub fn analyze_player_move(
    engine: &mut dyn ChessEngine,
    before_fen: &str,
    played_uci: &str,
) -> Result<CoachFeedback, String> {
    let before_pos: Chess = before_fen
        .parse::<Fen>()
        .map_err(|e| format!("Invalid before_fen: {e}"))?
        .into_position(CastlingMode::Standard)
        .map_err(|e| format!("Illegal position: {e}"))?;
    let player_color = before_pos.turn();

    let played_move = played_uci
        .parse::<UciMove>()
        .map_err(|e| format!("Invalid UCI move '{played_uci}': {e}"))?
        .to_move(&before_pos)
        .map_err(|e| format!("Illegal move '{played_uci}': {e}"))?;

    let mut after_pos = before_pos.clone();
    let played_san = SanPlus::from_move_and_play_unchecked(&mut after_pos, &played_move).to_string();
    let after_fen = Fen::from_position(after_pos.clone(), shakmaty::EnPassantMode::Legal).to_string();

    let pre_eval = engine.evaluate_position(before_fen, ANALYSIS_DEPTH, 2)?;
    let best_line = pre_eval.best_line();
    let best_uci = best_line.and_then(|l| l.pv.first().cloned());
    let best_score_player = best_line.map(|l| l.score).unwrap_or(Score::Cp(0));
    let best_pv_uci = best_line.map(|l| l.pv.clone()).unwrap_or_default();

    let best_move_obj = best_uci
        .as_deref()
        .and_then(|u| u.parse::<UciMove>().ok())
        .and_then(|u| u.to_move(&before_pos).ok());
    let best_san = best_move_obj
        .as_ref()
        .map(|m| SanPlus::from_move(before_pos.clone(), m).to_string());
    let best_pv_san = pv_uci_to_san(&before_pos, &best_pv_uci, 5);

    let mut delivered_mate = false;
    let mut delivered_stalemate = false;
    let mut refutation_pv_uci = Vec::new();
    let after_score_player = match after_pos.outcome() {
        Some(Outcome::Decisive { winner }) if winner == player_color => {
            delivered_mate = true;
            Score::Mate(0)
        }
        Some(Outcome::Draw) => {
            delivered_stalemate = true;
            Score::Cp(0)
        }
        _ => {
            let post_eval = engine.evaluate_position(&after_fen, ANALYSIS_DEPTH, 1)?;
            if let Some(reply_line) = post_eval.best_line() {
                refutation_pv_uci = reply_line.pv.clone();
                reply_line.score.negate()
            } else {
                Score::Cp(0)
            }
        }
    };
    let refutation_pv_san = pv_uci_to_san(&after_pos, &refutation_pv_uci, 5);

    let played_engine_best = best_uci.as_deref() == Some(played_uci);
    let missed_mate = !delivered_mate
        && matches!(best_score_player, Score::Mate(m) if m > 0)
        && !matches!(after_score_player, Score::Mate(m) if m > 0);
    let allowed_mate = !delivered_mate
        && !matches!(best_score_player, Score::Mate(m) if m < 0)
        && matches!(after_score_player, Score::Mate(m) if m < 0);

    let raw_cp_loss =
        (best_score_player.to_cp_clamped() - after_score_player.to_cp_clamped()).max(0);
    let cp_loss = if played_engine_best || delivered_mate { 0 } else { raw_cp_loss };

    let (verdict, tier) = classify_move(
        delivered_mate,
        played_engine_best,
        delivered_stalemate,
        best_score_player,
        after_score_player,
        missed_mate,
        allowed_mate,
        cp_loss,
    );

    let reasons = build_reasons(ReasonInput {
        before_pos: &before_pos,
        after_pos: &after_pos,
        player_color,
        played_move: &played_move,
        played_san: &played_san,
        best_move: best_move_obj.as_ref(),
        best_san: best_san.as_deref(),
        refutation_pv_uci: &refutation_pv_uci,
        refutation_pv_san: &refutation_pv_san,
        verdict,
        cp_loss,
        delivered_mate,
        delivered_stalemate,
        missed_mate,
        allowed_mate,
    });

    let voiceline_id = select_voiceline_id(verdict, tier, &played_move, &after_pos, missed_mate, allowed_mate);
    let sandrone_mood = match verdict {
        VerdictKind::Encouraged => SandroneMood::Pleased,
        VerdictKind::Discouraged => SandroneMood::Annoyed,
    };
    let eval_before_white = best_score_player.to_white_pov(player_color);
    let eval_after_white = if delivered_mate {
        Score::Mate(0)
    } else {
        after_score_player.to_white_pov(player_color)
    };

    Ok(CoachFeedback {
        verdict,
        tier,
        before_fen: before_fen.to_owned(),
        after_fen,
        played_uci: played_uci.to_owned(),
        played_san,
        best_uci,
        best_san,
        best_pv_san,
        refutation_pv_san,
        eval_before_white,
        eval_after_white,
        cp_loss,
        reasons,
        voiceline_id: voiceline_id.to_owned(),
        sandrone_quote: line_text(voiceline_id).to_owned(),
        sandrone_mood,
    })
}
