//! A playbook file, as `schema/playbook-v1.schema.json` describes it.

use quintet::board::{Board, Player, Point, Points};
use serde::Deserialize;
use std::path::Path;

const SCHEMA: &str = include_str!("../schema/playbook-v1.schema.json");

#[derive(Deserialize)]
pub struct Playbook {
    pub opening: Opening,
    winner: String,
    sources: Sources,
    pub positions: Vec<Position>,
}

#[derive(Deserialize)]
pub struct Opening {
    pub id: String,
    pub name: Name,
    moves: Vec<String>,
}

#[derive(Deserialize)]
pub struct Name {
    pub en: String,
}

#[derive(Deserialize)]
struct Sources {
    estimates: Option<String>,
}

#[derive(Deserialize)]
pub struct Position {
    black: Vec<String>,
    white: Vec<String>,
    #[serde(rename = "move")]
    best: String,
    #[serde(default)]
    delays: Vec<String>,
    pub longest: usize,
    pub size: usize,
    pub estimate: Option<Estimate>,
}

#[derive(Deserialize)]
pub struct Estimate {
    pub difficulty: f64,
    others: Vec<Other>,
}

#[derive(Deserialize)]
struct Other {
    #[serde(rename = "move")]
    point: String,
}

impl Playbook {
    /// Reads `path`, which has to fit the schema.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let schema = serde_json::from_str(SCHEMA).expect("the schema is JSON");
        let schema = jsonschema::validator_for(&schema).expect("the schema is one");
        if let Some(error) = schema.iter_errors(&value).next() {
            return Err(format!("{}: {error}", error.instance_path));
        }
        let book: Self = serde_json::from_value(value).map_err(|e| e.to_string())?;
        let estimated = book.positions.iter().any(|p| p.estimate.is_some());
        if estimated != book.sources.estimates.is_some() {
            return Err("sources.estimates goes with the positions' estimates".into());
        }
        Ok(book)
    }

    pub fn winner(&self) -> Player {
        match self.winner.as_str() {
            "black" => Player::Black,
            _ => Player::White,
        }
    }

    /// The position after the opening's moves.
    pub fn opening_board(&self) -> Board {
        let moves = &self.opening.moves;
        let [first, second, third] = [0, 1, 2].map(|i| point(&moves[i]));
        Board::from_stones(&Points(vec![first, third]), &Points(vec![second]))
    }
}

impl Position {
    pub fn board(&self) -> Board {
        Board::from_stones(&points(&self.black), &points(&self.white))
    }

    pub fn best(&self) -> Point {
        point(&self.best)
    }

    /// The replies said to only delay the loss.
    pub fn delays(&self) -> Vec<Point> {
        points(&self.delays).0
    }

    /// Every stone, to see that no two are on one point.
    pub fn stones(&self) -> Vec<Point> {
        [points(&self.black).0, points(&self.white).0].concat()
    }

    /// The other moves of the estimate.
    pub fn others(&self) -> Vec<Point> {
        let others = self.estimate.iter().flat_map(|e| &e.others);
        others.map(|o| point(&o.point)).collect()
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.black.join(","), self.white.join(","))
    }
}

fn points(names: &[String]) -> Points {
    Points(names.iter().map(|s| point(s)).collect())
}

fn point(name: &str) -> Point {
    name.parse().expect("the schema has checked the points")
}
