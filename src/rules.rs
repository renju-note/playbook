//! The few questions of the rules that the checks ask of quintet.

use quintet::board::{Board, Player, Point, RowKind};

/// Who has a five; an overline is White's win too.
pub fn winner(board: &Board) -> Option<Player> {
    let has = |player, kind| board.rows(player, kind).next().is_some();
    if has(Player::Black, RowKind::Five) {
        Some(Player::Black)
    } else if has(Player::White, RowKind::Five) || has(Player::White, RowKind::Overlined) {
        Some(Player::White)
    } else {
        None
    }
}

pub fn is_legal(board: &Board, player: Player, point: Point) -> bool {
    board.stone(point).is_none() && (player.is_white() || board.forbidden_strict(point).is_none())
}

pub fn legal_moves(board: &Board, player: Player) -> Vec<Point> {
    let empty = board.empty_points();
    empty.filter(|&p| is_legal(board, player, p)).collect()
}

/// The points where `player` makes a five.
pub fn four_eyes(board: &Board, player: Player) -> Vec<Point> {
    let fours = board.rows(player, RowKind::Four);
    let mut eyes: Vec<Point> = fours.flat_map(|row| row.eyes()).collect();
    eyes.sort_by_key(|&p| u8::from(p));
    eyes.dedup();
    eyes
}

pub fn to_move(board: &Board) -> Player {
    let count = |player| board.stones(player).count();
    match count(Player::Black) == count(Player::White) {
        true => Player::Black,
        false => Player::White,
    }
}
