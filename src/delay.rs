//! The replies that only delay the loss: fours whose block leaves the win as
//! it was.

use crate::book::Book;
use crate::rules;
use quintet::board::{Board, Player, Point};
use std::collections::HashMap;

pub struct Delays<'a> {
    book: &'a Book,
    /// By the stones after the winner's move, the four and its block.
    known: HashMap<(Vec<u8>, Point, Point), bool>,
}

impl<'a> Delays<'a> {
    pub fn new(book: &'a Book) -> Self {
        Self {
            book,
            known: HashMap::new(),
        }
    }

    /// Whether each reply that the file calls a delay is one.
    pub fn check(&mut self) -> Result<(), String> {
        for (i, position) in self.book.file.positions.iter().enumerate() {
            let after = self.book.after(i);
            for reply in position.delays() {
                if !self.only_delays(&after, reply) {
                    return Err(format!("{position}: {reply} does more than delay"));
                }
            }
        }
        Ok(())
    }

    /// Whether `reply` to the winner's move, the last on `after`, makes a
    /// four that changes nothing once blocked.
    fn only_delays(&mut self, after: &Board, reply: Point) -> bool {
        let winner = self.book.winner;
        let loser = winner.opponent();
        // One that blocks the winner's four is forced.
        if !rules::is_legal(after, loser, reply) || !rules::four_eyes(after, winner).is_empty() {
            return false;
        }
        let four = after.with_stone(loser, reply);
        let [block] = rules::four_eyes(&four, loser)[..] else {
            return false;
        };
        self.book.answers(&four).contains(&block) && self.changes_nothing(after, reply, block)
    }

    /// Whether every reply that needs an answer with `reply` and `block` on
    /// the board has the same one without them, to the end of each line.
    fn changes_nothing(&mut self, after: &Board, reply: Point, block: Point) -> bool {
        let key = (stones(after), reply, block);
        if let Some(&known) = self.known.get(&key) {
            return known;
        }
        let winner = self.book.winner;
        let loser = winner.opponent();
        let blocked = after.with_stone(loser, reply).with_stone(winner, block);
        let nothing = rules::legal_moves(&blocked, loser).into_iter().all(|p| {
            let answers = self.book.answers(&blocked.with_stone(loser, p));
            if answers.is_empty() {
                return true;
            }
            if !rules::is_legal(after, loser, p) {
                return false;
            }
            let plain = after.with_stone(loser, p);
            let without = self.book.answers(&plain);
            let same = answers.into_iter().find(|m| without.contains(m));
            same.is_some_and(|m| self.changes_nothing(&plain.with_stone(winner, m), reply, block))
        });
        self.known.insert(key, nothing);
        nothing
    }
}

fn stones(board: &Board) -> Vec<u8> {
    let side = |player| {
        let mut own: Vec<u8> = board.stones(player).map(u8::from).collect();
        own.sort_unstable();
        own
    };
    // No point is 255.
    [side(Player::Black), vec![255], side(Player::White)].concat()
}
