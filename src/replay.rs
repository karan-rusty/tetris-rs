use crate::game::Game;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize)]
pub struct Replay {
    pub seed: u64,
    pub moves: Vec<String>,
}

pub fn load(path: &str) -> Result<Replay, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let cleaned: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    serde_json::from_str(&cleaned).map_err(|e| e.to_string())
}

pub fn run(replay: &Replay) -> Result<Game, String> {
    let mut game = Game::new(replay.seed);
    for (i, m) in replay.moves.iter().enumerate() {
        match m.as_str() {
            "left" => game.shift(-1),
            "right" => game.shift(1),
            "down" => game.soft_drop(),
            "rotate" => game.rotate_cw(),
            "drop" => game.hard_drop(),
            "tick" => game.tick(),
            other => return Err(format!("move {}: unknow move {}", i + 1, other)),
        }
    }
    Ok(game)
}
