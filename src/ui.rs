use crate::board::{HEIGHT, WIDTH};
use crate::game::Game;
use std::io::{Write, stdout};

pub fn draw(game: &Game) {
    let piece = game.piece();
    let mut out = String::from("\x1b[2J\x1b[H");
    out.push_str(&format!(
        "lines: {}  level: {}  score: {}",
        game.lines, game.level, game.score
    ));
    if game.game_over {
        out.push_str("  GAME OVER - r restarts");
    } else if game.paused {
        out.push_str("  PAUSED");
    }
    out.push_str("\r\n+--------------------+\r\n");
    for (y, row) in game.board.iter().enumerate() {
        out.push('|');
        for (x, &cell) in row.iter().enumerate() {
            let filled = cell != 0 || piece.contains(&(x as i32, y as i32));
            out.push_str(if filled { "##" } else { "  " });
        }
        out.push_str("|\r\n");
    }

    out.push_str("+--------------------+\r\n");
    let mut stdout = stdout();
    let _ = stdout.write_all(out.as_bytes());
    let _ = stdout.flush();
}
