//! Checks playbooks: `playbook-check [--proof [--all-replies]] FILE...`
//!
//! Without options, what takes seconds: the schema, that the positions are
//! legal, unique and reached from the opening, and that the numbers agree
//! with them and the delays are ones. `--proof` also proves with quintet that every reply loses,
//! which takes minutes for a file. `--all-replies` searches a mate afresh
//! after each reply, instead of asking whether the winner's threat still
//! holds, which takes hours.

mod book;
mod delay;
mod file;
mod prover;
mod rules;

use book::{Book, Key};
use delay::Delays;
use file::Playbook;
use prover::Prover;
use quintet::board::Board;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;

fn main() -> ExitCode {
    let mut files: Vec<PathBuf> = vec![];
    let (mut proof, mut all_replies) = (false, false);
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--proof" => proof = true,
            "--all-replies" => all_replies = true,
            _ if arg.starts_with('-') => return usage(),
            _ => files.push(arg.into()),
        }
    }
    if files.is_empty() || (all_replies && !proof) {
        return usage();
    }
    let mut failed = false;
    for path in files {
        match check(&path, proof, all_replies) {
            Ok(said) => println!("{}: {said}", path.display()),
            Err(why) => {
                println!("{}: FAILED: {why}", path.display());
                failed = true;
            }
        }
    }
    ExitCode::from(u8::from(failed))
}

fn usage() -> ExitCode {
    eprintln!("playbook-check [--proof [--all-replies]] FILE...");
    ExitCode::from(2)
}

fn check(path: &Path, proof: bool, all_replies: bool) -> Result<String, String> {
    let book = Book::new(Playbook::read(path)?)?;
    let opening = &book.file.opening;
    let name = format!("{}-{}", opening.id, opening.name.en.to_lowercase());
    if path.file_stem().is_none_or(|stem| *stem != *name) {
        return Err(format!("the file's name is not {name}.json"));
    }
    book.check_numbers()?;
    Delays::new(&book).check()?;
    let count = book.file.positions.len();
    if !proof {
        return Ok(format!("{count} positions, not proven"));
    }
    let mates = prove(&book, all_replies)?;
    Ok(format!("{count} positions, {mates} mates: proven"))
}

/// Proves that every reply, to the opening and to each move, leads to a
/// position of the book or loses to a mate. Returns how many mates it took.
fn prove(book: &Book, all_replies: bool) -> Result<usize, String> {
    let opening = book.file.opening_board();
    let positions = 0..book.file.positions.len();
    let mut boards: Vec<Board> = positions.map(|i| book.after(i)).collect();
    if rules::to_move(&opening) == book.winner {
        book.find(&opening).ok_or("the opening has no move")?;
    } else {
        boards.push(opening);
    }
    let total = boards.len();
    let rest = Mutex::new(boards.iter().enumerate());
    let mates = Mutex::new(HashSet::new());
    let open = Mutex::new(vec![]);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut prover = Prover::new(book.winner);
                loop {
                    let next = rest.lock().expect("no thread panics").next();
                    let Some((i, board)) = next else { break };
                    if i % 100 == 0 {
                        eprintln!("{i} of {total}");
                    }
                    match prove_replies(book, &mut prover, board, all_replies, &mates) {
                        Ok(()) => {}
                        Err(why) => open.lock().expect("no thread panics").push(why),
                    }
                }
            });
        }
    });
    let open = open.into_inner().expect("no thread panics");
    match open.first() {
        None => Ok(mates.into_inner().expect("no thread panics").len()),
        Some(first) => Err(format!("{} positions are open: {first}", open.len())),
    }
}

/// Proves that every reply on `board` loses, adding to `mates` the positions
/// that a mate was found for: many moves share them.
fn prove_replies(
    book: &Book,
    prover: &mut Prover,
    board: &Board,
    all_replies: bool,
    mates: &Mutex<HashSet<Key>>,
) -> Result<(), String> {
    let loser = book.winner.opponent();
    let replies = prover.replies(board, all_replies);
    for reply in replies.ok_or_else(|| format!("the loser has a five\n{board}"))? {
        let next = board.with_stone(loser, reply);
        let key = Key::of(&next);
        let known = || mates.lock().expect("no thread panics").contains(&key);
        if book.find(&next).is_some() || known() {
            continue;
        }
        if rules::winner(&next).is_some() || !prover.has_mate(&next) {
            return Err(format!("{reply} has no answer\n{board}"));
        }
        mates.lock().expect("no thread panics").insert(key);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Yusei cut down to its first position, with `change` made to the text.
    fn small(change: impl Fn(String) -> String) -> Result<Book, String> {
        let text = r#"{
            "$schema": "", "version": 1, "winner": "white",
            "opening": { "id": "D13", "name": { "ja": "遊星", "en": "Yusei" }, "moves": ["H8", "H9", "J6"] },
            "sources": { "moves": "", "proof": "" },
            "positions": [
                { "black": ["H8", "J6"], "white": ["H9"], "move": "G8", "longest": 3, "size": 2 },
                { "black": ["H8", "J6", "A1"], "white": ["H9", "G8"], "move": "G9", "longest": 1, "size": 1 }
            ]
        }"#;
        Book::new(Playbook::parse(&change(text.into()))?)
    }

    fn failure(from: &str, to: &str) -> String {
        let book = small(|text| {
            assert!(text.contains(from));
            text.replacen(from, to, 1)
        });
        let result = book.and_then(|b| b.check_numbers());
        result.expect_err("the change is a mistake")
    }

    #[test]
    fn a_sound_file_passes() {
        small(|text| text).unwrap().check_numbers().unwrap();
    }

    #[test]
    fn the_schema_is_checked() {
        assert!(failure("\"J6\"]", "\"P6\"]").contains("P6"));
        assert!(failure("\"size\": 1", "\"sise\": 1").contains("sise"));
    }

    #[test]
    fn the_positions_are_checked() {
        assert!(failure("\"G8\"]", "\"H8\"]").contains("two stones"));
        assert!(failure(", \"A1\"]", "]").contains("turn"));
        assert!(failure("\"move\": \"G9\"", "\"move\": \"A1\"").contains("not legal"));
        assert!(failure("\"G8\"]", "\"G7\"]").contains("does not lead"));
        // The book's own move among the others.
        let twins = small(|text| {
            text.replace(r#""proof": """#, r#""proof": "", "estimates": """#)
                .replace(
                    r#""size": 1 }"#,
                    r#""size": 1, "estimate": { "difficulty": 0, "miss": 0,
                    "others": [{ "move": "G9", "verdict": "good" }] } }"#,
                )
        });
        assert!(twins.err().unwrap().contains("told twice"));
    }

    #[test]
    fn the_numbers_are_checked() {
        assert!(failure("\"size\": 2", "\"size\": 3").contains("counted 2"));
        assert!(failure("\"longest\": 3", "\"longest\": 2").contains("longest"));
    }

    #[test]
    fn a_reply_without_an_answer_is_found() {
        let book = small(|text| text).unwrap();
        let after = book.after(0);
        let mut prover = Prover::new(book.winner);
        let why = prove_replies(&book, &mut prover, &after, false, &Mutex::default()).unwrap_err();
        assert!(why.contains("has no answer"), "{why}");
    }

    /// White wins: after F1, Black's M8 makes a four with J8, K8 and L8 that
    /// I8 blocks, and what follows is as without them, unless `change`d.
    fn delayed(change: impl Fn(String) -> String) -> Result<(), String> {
        let text = r#"{
            "$schema": "", "version": 1, "winner": "white",
            "opening": { "id": "D13", "name": { "ja": "遊星", "en": "Yusei" }, "moves": ["J8", "N8", "K8"] },
            "sources": { "moves": "", "proof": "" },
            "positions": [
                { "black": ["J8", "K8"], "white": ["N8"], "move": "A1", "longest": 7, "size": 3 },
                { "black": ["J8", "K8", "L8"], "white": ["N8", "A1"], "move": "F1", "delays": ["M8"], "longest": 5, "size": 2 },
                { "black": ["J8", "K8", "L8", "M8"], "white": ["N8", "A1", "F1"], "move": "I8", "longest": 5, "size": 2 },
                { "black": ["J8", "K8", "L8", "C3"], "white": ["N8", "A1", "F1"], "move": "E5", "longest": 3, "size": 1 },
                { "black": ["J8", "K8", "L8", "M8", "C3"], "white": ["N8", "A1", "F1", "I8"], "move": "E5", "longest": 3, "size": 1 }
            ]
        }"#;
        let book = Book::new(Playbook::parse(&change(text.into()))?)?;
        book.check_numbers()?;
        Delays::new(&book).check()
    }

    #[test]
    fn a_four_that_changes_nothing_is_a_delay() {
        delayed(|text| text).unwrap();
        // Counted, it would add two positions.
        let counted = delayed(|text| text.replace(r#""delays": ["M8"], "#, ""));
        assert!(counted.unwrap_err().contains("size 3, counted 5"));
    }

    #[test]
    fn a_reply_that_does_more_is_no_delay() {
        // The last move differs from the one without the four.
        let other = delayed(|text| {
            let at = text.rfind("E5").unwrap();
            format!("{}E6{}", &text[..at], &text[at + 2..])
        });
        assert!(other.unwrap_err().contains("M8 does more"));
        // Not a four.
        let quiet = delayed(|text| {
            text.replace(r#"["M8"]"#, r#"["C3"]"#)
                .replacen(
                    r#""longest": 7, "size": 3"#,
                    r#""longest": 9, "size": 4"#,
                    1,
                )
                .replacen(
                    r#""longest": 5, "size": 2"#,
                    r#""longest": 7, "size": 3"#,
                    1,
                )
        });
        assert!(quiet.unwrap_err().contains("C3 does more"));
    }
}
