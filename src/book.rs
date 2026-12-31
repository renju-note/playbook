//! The positions as a graph, and the checks that need no search.

use crate::file::Playbook;
use crate::rules;
use quintet::board::{Board, Player, Point};
use std::collections::{HashMap, HashSet};

/// The stones of a position under the symmetry that makes them smallest.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key(Vec<u8>, Vec<u8>);

impl Key {
    pub fn of(board: &Board) -> Self {
        let side = |player, s| {
            let mut own: Vec<u8> = board.stones(player).map(|p| turned(p, s).into()).collect();
            own.sort_unstable();
            own
        };
        (0..8)
            .map(|s| Self(side(Player::Black, s), side(Player::White, s)))
            .min()
            .expect("eight symmetries")
    }
}

/// `p` under the symmetry `s` of the board, 0 to 7.
fn turned(p: Point, s: u8) -> Point {
    let x = if s & 1 != 0 { 14 - p.x() } else { p.x() };
    let y = if s & 2 != 0 { 14 - p.y() } else { p.y() };
    let (x, y) = if s & 4 != 0 { (y, x) } else { (x, y) };
    Point::new(x, y).expect("still on the board")
}

pub struct Book {
    pub file: Playbook,
    pub winner: Player,
    /// The positions' places in the file.
    index: HashMap<Key, usize>,
    /// For each position, those that a reply to its move leads to.
    next: Vec<Vec<usize>>,
    /// The same without the replies that only delay the loss: what the
    /// numbers count.
    counted: Vec<Vec<usize>>,
}

impl Book {
    /// The file's positions, each legal, there once and with the winner to
    /// move.
    pub fn new(file: Playbook) -> Result<Self, String> {
        let winner = file.winner();
        let mut index = HashMap::new();
        for (i, position) in file.positions.iter().enumerate() {
            let wrong = |what: &str| Err(format!("{position}: {what}"));
            let stones: HashSet<u8> = position.stones().into_iter().map(u8::from).collect();
            if stones.len() != position.stones().len() {
                return wrong("two stones on one point");
            }
            let board = position.board();
            let [black, white] =
                [Player::Black, Player::White].map(|player| board.stones(player).count());
            if black != white + usize::from(winner.is_white()) {
                return wrong("not the winner's turn");
            }
            if rules::winner(&board).is_some() {
                return wrong("the game is over");
            }
            let mut moves = position.others();
            moves.push(position.best());
            if !moves.iter().all(|&p| rules::is_legal(&board, winner, p)) {
                return wrong("a move is not legal");
            }
            let led = moves.iter().map(|&p| Key::of(&board.with_stone(winner, p)));
            if led.collect::<HashSet<_>>().len() != moves.len() {
                return wrong("a move is told twice, or two that symmetry makes the same");
            }
            if index.insert(Key::of(&board), i).is_some() {
                return wrong("here twice");
            }
        }
        let mut book = Self {
            file,
            winner,
            index,
            next: vec![],
            counted: vec![],
        };
        let all = 0..book.file.positions.len();
        book.next = all
            .clone()
            .map(|i| book.followers(&book.after(i)))
            .collect();
        book.counted = all.map(|i| book.without_delays(i)).collect();
        Ok(book)
    }

    /// Whether the numbers agree with the positions, and all of these come
    /// from the opening.
    pub fn check_numbers(&self) -> Result<(), String> {
        let opening = self.file.opening_board();
        let roots = match rules::to_move(&opening) == self.winner {
            true => self.find(&opening).into_iter().collect(),
            false => self.followers(&opening),
        };
        let reached = reach(&self.next, roots);
        let positions = self.file.positions.iter().enumerate();
        if let Some((_, lost)) = positions.into_iter().find(|(i, _)| !reached.contains(i)) {
            return Err(format!("{lost}: the opening does not lead here"));
        }
        for (i, position) in self.file.positions.iter().enumerate() {
            let wrong = |what: String| Err(format!("{position}: {what}"));
            let size = reach(&self.counted, vec![i]).len();
            if position.size != size {
                return wrong(format!("size {}, counted {size}", position.size));
            }
            for &j in &self.counted[i] {
                let after = &self.file.positions[j];
                if position.longest < after.longest + 2 {
                    return wrong(format!("longest is less than from {after}"));
                }
                let hard = |p: &crate::file::Position| p.estimate.as_ref().map(|e| e.difficulty);
                if hard(position) < hard(after) {
                    return wrong(format!("difficulty is less than from {after}"));
                }
            }
        }
        Ok(())
    }

    pub fn find(&self, board: &Board) -> Option<usize> {
        self.index.get(&Key::of(board)).copied()
    }

    /// The board after the winner's move at the `i`th position.
    pub fn after(&self, i: usize) -> Board {
        let position = &self.file.positions[i];
        position.board().with_stone(self.winner, position.best())
    }

    /// The winner's move on `board`: in more than one place if the position
    /// is symmetric, none if it is not in the file.
    pub fn answers(&self, board: &Board) -> Vec<Point> {
        let Some(i) = self.find(board) else {
            return vec![];
        };
        let position = &self.file.positions[i];
        let own = position.board();
        let fits = |s: &u8| {
            [Player::Black, Player::White].into_iter().all(|player| {
                let mut stones = own.stones(player);
                stones.all(|p| board.stone(turned(p, *s)) == Some(player))
            })
        };
        let turns = (0..8).filter(fits);
        turns.map(|s| turned(position.best(), s)).collect()
    }

    fn without_delays(&self, i: usize) -> Vec<usize> {
        let after = self.after(i);
        let loser = self.winner.opponent();
        let delays = self.file.positions[i].delays().into_iter();
        let left_out: Vec<usize> = delays
            .filter(|&p| after.stone(p).is_none())
            .filter_map(|p| self.find(&after.with_stone(loser, p)))
            .collect();
        let next = self.next[i].iter().copied();
        next.filter(|j| !left_out.contains(j)).collect()
    }

    /// The positions that a reply on `board` leads to.
    fn followers(&self, board: &Board) -> Vec<usize> {
        let loser = self.winner.opponent();
        let replies = rules::legal_moves(board, loser).into_iter();
        let mut found: Vec<usize> = replies
            .filter_map(|p| self.find(&board.with_stone(loser, p)))
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    }
}

/// The positions that `next` leads to from those of `from`, these included.
fn reach(next: &[Vec<usize>], from: Vec<usize>) -> HashSet<usize> {
    let mut seen: HashSet<usize> = from.iter().copied().collect();
    let mut rest = from;
    while let Some(i) = rest.pop() {
        for &j in &next[i] {
            if seen.insert(j) {
                rest.push(j);
            }
        }
    }
    seen
}
