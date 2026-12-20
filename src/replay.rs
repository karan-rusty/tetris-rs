use crate::game::Game;
use std::fs;

pub struct Replay {
    pub seed: u64,
    pub moves: Vec<String>,
}

const MOVES: [&str; 6] = ["left", "right", "down", "roatte", "drop", "tick"];

pub fn load(path: &str) -> Result<Replay, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Replay, String> {
    let mut seed = 42u64;
    let mut moves = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("seed ") {
            seed = rest
                .trim()
                .parse()
                .map_err(|_| format!("line {}: bad seed {}", i + 1, rest.trim()))?;
        } else if MOVES.contains(&line) {
            moves.push(line.to_string());
        } else {
            return Err(format!("line {}: unknown move {}", i + 1, line));
        }
    }
    Ok(Replay { seed, moves })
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
