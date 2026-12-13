use super::eval::{evaluate_static, piece_value};
use super::MATE_SCORE;
use shakmaty::{Chess, Move, Outcome, Position};

const INF: i32 = 100_000;

pub fn search_root(pos: &Chess, depth: u8) -> Vec<(i32, Move)> {
    let mut moves = pos.legal_moves();
    order_moves(pos, &mut moves);
    let mut results = Vec::with_capacity(moves.len());

    for mv in moves {
        let mut next = pos.clone();
        next.play_unchecked(&mv);
        let score = -alphabeta(&next, depth.saturating_sub(1), -INF, INF, 1);
        results.push((score, mv));
    }
    results
}

fn alphabeta(pos: &Chess, depth: u8, mut alpha: i32, beta: i32, ply: i32) -> i32 {
    if let Some(outcome) = pos.outcome() {
        return match outcome {
            Outcome::Decisive { .. } => -MATE_SCORE + ply,
            Outcome::Draw => 0,
        };
    }

    if depth == 0 {
        return quiescence(pos, alpha, beta, 0);
    }

    let mut moves = pos.legal_moves();
    order_moves(pos, &mut moves);

    let mut best = -INF;
    for mv in moves {
        let mut next = pos.clone();
        next.play_unchecked(&mv);
        let score = -alphabeta(&next, depth - 1, -beta, -alpha, ply + 1);
        if score > best {
            best = score;
        }
        if score > alpha {
            alpha = score;
        }
        if alpha >= beta {
            break;
        }
    }
    best
}

fn quiescence(pos: &Chess, mut alpha: i32, beta: i32, qply: i32) -> i32 {
    if let Some(outcome) = pos.outcome() {
        return match outcome {
            Outcome::Decisive { .. } => -MATE_SCORE + 50,
            Outcome::Draw => 0,
        };
    }

    let stand_pat = evaluate_static(pos);
    if stand_pat >= beta || qply >= 4 {
        return stand_pat;
    }
    if stand_pat > alpha {
        alpha = stand_pat;
    }

    let mut captures: Vec<Move> = pos
        .legal_moves()
        .into_iter()
        .filter(|m| m.is_capture() || m.promotion().is_some())
        .collect();
    order_moves(pos, &mut captures);

    for mv in captures {
        let mut next = pos.clone();
        next.play_unchecked(&mv);
        let score = -quiescence(&next, -beta, -alpha, qply + 1);
        if score >= beta {
            return beta;
        }
        if score > alpha {
            alpha = score;
        }
    }
    alpha
}

fn order_moves(pos: &Chess, moves: &mut [Move]) {
    moves.sort_by_key(|m| {
        let mut score = 0i32;
        if let Some(captured) = m.capture() {
            let attacker = m.role();
            score += 10 * piece_value(captured) - piece_value(attacker);
        } else if pos.board().piece_at(m.to()).is_some() {
            score += 500;
        }
        if let Some(promo) = m.promotion() {
            score += piece_value(promo);
        }
        -score
    });
}
