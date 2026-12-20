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
    for y in 0..HEIGHT {
        out.push('|');
        for x in 0..WIDTH {
            let filled = game.board[y][x] != 0 || piece.contains(&(x, y));
            out.push_str(if filled { "##" } else { "  " });
        }
        out.push_str("|\r\n");
    }

    out.push_str("+--------------------+\r\n");
    let mut stdout = stdout();
    let _ = stdout.write_all(out.as_bytes());
    let _ = stdout.flush();
}
