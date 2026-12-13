use eframe::egui::{Pos2, Rect, Vec2};
use shakmaty::{File, Rank, Square};

/// Compute pixel rectangle for a board square respecting board orientation.
pub fn square_rect(board_rect: Rect, sq: Square, flipped: bool) -> Rect {
    let sq_size = board_rect.width() / 8.0;
    let file_idx = sq.file() as usize;
    let rank_idx = sq.rank() as usize;
    let col = if flipped { 7 - file_idx } else { file_idx } as f32;
    let row = if flipped { rank_idx } else { 7 - rank_idx } as f32;
    let min = Pos2::new(
        board_rect.left() + col * sq_size,
        board_rect.top() + row * sq_size,
    );
    Rect::from_min_size(min, Vec2::splat(sq_size))
}

/// Convert pointer coordinates inside `board_rect` into a `Square`.
pub fn pos_to_square(board_rect: Rect, pos: Pos2, flipped: bool) -> Option<Square> {
    if !board_rect.contains(pos) {
        return None;
    }
    let sq_size = board_rect.width() / 8.0;
    let col = ((pos.x - board_rect.left()) / sq_size).floor() as usize;
    let row = ((pos.y - board_rect.top()) / sq_size).floor() as usize;
    if col >= 8 || row >= 8 {
        return None;
    }
    let file_idx = if flipped { 7 - col } else { col };
    let rank_idx = if flipped { row } else { 7 - row };
    Some(Square::from_coords(
        File::new(file_idx as u32),
        Rank::new(rank_idx as u32),
    ))
}
