use shakmaty::{Chess, Color, Position, Role};

pub fn piece_value(role: Role) -> i32 {
    match role {
        Role::Pawn => 100,
        Role::Knight => 320,
        Role::Bishop => 330,
        Role::Rook => 500,
        Role::Queen => 900,
        Role::King => 20_000,
    }
}

pub fn evaluate_static(pos: &Chess) -> i32 {
    let board = pos.board();
    let mut white_score = 0i32;
    let mut black_score = 0i32;

    for (sq, piece) in board.iter() {
        let rank = sq.rank() as usize;
        let file = sq.file() as usize;
        let pst_rank = match piece.color {
            Color::White => 7 - rank,
            Color::Black => rank,
        };
        let val = piece_value(piece.role) + pst_bonus(piece.role, pst_rank, file);
        match piece.color {
            Color::White => white_score += val,
            Color::Black => black_score += val,
        }
    }

    let diff = white_score - black_score;
    match pos.turn() {
        Color::White => diff,
        Color::Black => -diff,
    }
}

#[rustfmt::skip]
const PAWN_PST: [[i32; 8]; 8] = [
    [  0,  0,  0,  0,  0,  0,  0,  0],
    [ 50, 50, 50, 50, 50, 50, 50, 50],
    [ 10, 10, 20, 30, 30, 20, 10, 10],
    [  5,  5, 10, 25, 25, 10,  5,  5],
    [  0,  0,  0, 22, 22,  0,  0,  0],
    [  5, -5,-10,  0,  0,-10, -5,  5],
    [  5, 10, 10,-20,-20, 10, 10,  5],
    [  0,  0,  0,  0,  0,  0,  0,  0],
];

#[rustfmt::skip]
const KNIGHT_PST: [[i32; 8]; 8] = [
    [-50,-40,-30,-30,-30,-30,-40,-50],
    [-40,-20,  0,  0,  0,  0,-20,-40],
    [-30,  0, 10, 15, 15, 10,  0,-30],
    [-30,  5, 15, 20, 20, 15,  5,-30],
    [-30,  0, 15, 20, 20, 15,  0,-30],
    [-30,  5, 10, 15, 15, 10,  5,-30],
    [-40,-20,  0,  5,  5,  0,-20,-40],
    [-50,-40,-30,-30,-30,-30,-40,-50],
];

#[rustfmt::skip]
const BISHOP_PST: [[i32; 8]; 8] = [
    [-20,-10,-10,-10,-10,-10,-10,-20],
    [-10,  0,  0,  0,  0,  0,  0,-10],
    [-10,  0,  5, 10, 10,  5,  0,-10],
    [-10,  5,  5, 10, 10,  5,  5,-10],
    [-10,  0, 10, 10, 10, 10,  0,-10],
    [-10, 10, 10, 10, 10, 10, 10,-10],
    [-10,  5,  0,  0,  0,  0,  5,-10],
    [-20,-10,-10,-10,-10,-10,-10,-20],
];

fn pst_bonus(role: Role, rank_from_top: usize, file: usize) -> i32 {
    match role {
        Role::Pawn => PAWN_PST[rank_from_top][file],
        Role::Knight => KNIGHT_PST[rank_from_top][file],
        Role::Bishop => BISHOP_PST[rank_from_top][file],
        Role::Rook => {
            if rank_from_top == 1 {
                20
            } else {
                0
            }
        }
        Role::Queen => 0,
        Role::King => {
            if rank_from_top == 7 && (file <= 2 || file >= 6) {
                20
            } else {
                0
            }
        }
    }
}
