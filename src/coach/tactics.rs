use crate::engine::fallback::piece_value;
use shakmaty::san::SanPlus;
use shakmaty::uci::UciMove;
use shakmaty::{Bitboard, Chess, Color, Move, Position, Role, Square};

/// Convert a UCI PV list into readable SAN notation starting from `pos`.
pub fn pv_uci_to_san(pos: &Chess, pv_uci: &[String], max_plies: usize) -> Vec<String> {
    let mut cur = pos.clone();
    let mut out = Vec::new();
    for uci_str in pv_uci.iter().take(max_plies) {
        let Ok(uci) = uci_str.parse::<UciMove>() else {
            break;
        };
        let Ok(mv) = uci.to_move(&cur) else {
            break;
        };
        let san = SanPlus::from_move_and_play_unchecked(&mut cur, &mv);
        out.push(san.to_string());
    }
    out
}

pub fn role_zh(role: Role) -> &'static str {
    match role {
        Role::Pawn => "兵",
        Role::Knight => "騎士",
        Role::Bishop => "主教",
        Role::Rook => "城堡",
        Role::Queen => "皇后",
        Role::King => "國王",
    }
}

pub fn is_center_square(sq: Square) -> bool {
    matches!(sq, Square::D4 | Square::D5 | Square::E4 | Square::E5)
}

pub fn is_opening_minor_development(pos: &Chess, mv: &Move, color: Color) -> bool {
    if pos.fullmoves().get() > 10 {
        return false;
    }
    let Some(from) = mv.from() else {
        return false;
    };
    let back_rank = match color {
        Color::White => shakmaty::Rank::First,
        Color::Black => shakmaty::Rank::Eighth,
    };
    matches!(mv.role(), Role::Knight | Role::Bishop) && from.rank() == back_rank
}

pub fn is_reckless_king_shield_push(pos: &Chess, mv: &Move, color: Color) -> bool {
    if mv.role() != Role::Pawn {
        return false;
    }
    let Some(from) = mv.from() else {
        return false;
    };
    let f_sq = match color {
        Color::White => Square::F2,
        Color::Black => Square::F7,
    };
    from == f_sq && pos.fullmoves().get() <= 8
}

pub fn is_square_defended(pos: &Chess, sq: Square, defender: Color) -> bool {
    let board = pos.board();
    let occupied = board.occupied();
    !board.attacks_to(sq, defender, occupied).is_empty()
}

pub fn attacked_valuable_squares(
    pos: &Chess,
    attacker_sq: Square,
    attacker_color: Color,
    target_color: Color,
) -> Vec<Square> {
    let board = pos.board();
    let Some(piece) = board.piece_at(attacker_sq) else {
        return Vec::new();
    };
    if piece.color != attacker_color {
        return Vec::new();
    }
    let attacks = board.attacks_from(attacker_sq);
    let targets: Bitboard = attacks & board.by_color(target_color);
    targets
        .into_iter()
        .filter(|sq| {
            board.piece_at(*sq).is_some_and(|p| {
                matches!(
                    p.role,
                    Role::Queen | Role::Rook | Role::King | Role::Bishop | Role::Knight
                ) && (piece_value(p.role) > piece_value(piece.role)
                    || !is_square_defended(pos, *sq, target_color))
            })
        })
        .collect()
}

pub fn material_balance(pos: &Chess, perspective: Color) -> i32 {
    let mut white = 0i32;
    let mut black = 0i32;
    for (_sq, p) in pos.board().iter() {
        if p.role == Role::King {
            continue;
        }
        match p.color {
            Color::White => white += piece_value(p.role),
            Color::Black => black += piece_value(p.role),
        }
    }
    match perspective {
        Color::White => white - black,
        Color::Black => black - white,
    }
}

pub fn simulate_material_after_pv(
    pos: &Chess,
    pv_uci: &[String],
    max_plies: usize,
    perspective: Color,
) -> i32 {
    let mut cur = pos.clone();
    for uci_str in pv_uci.iter().take(max_plies) {
        let Ok(uci) = uci_str.parse::<UciMove>() else {
            break;
        };
        let Ok(mv) = uci.to_move(&cur) else {
            break;
        };
        cur.play_unchecked(&mv);
    }
    material_balance(&cur, perspective)
}
