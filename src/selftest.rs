use crate::board::{HEIGHT, WIDTH};
use crate::game::Game;

pub fn run() -> Result<usize, String> {
    let mut checks = 0;
    let mut game = Game::new(7);
    if !game.board.iter().all(|row| row.iter().all(|&c| c == 0)) {
        return Err("new board was not empty".into());
    }
    checks += 1;
    let mut seen = [false; 7];
    for _ in 0..7 {
        seen[game.next] = true;
        game.next_piece();
    }
    if !seen.iter().all(|&b| b) {
        return Err("7-bag repeated a piece".into());
    }
    checks += 1;
    game.shift(-100);
    if game.px < 0 {
        return Err("shift moved out of bounds".into());
    }
    checks += 1;

    let mut game = Game::new(1);
    game.board = [[0u8; WIDTH]; HEIGHT];
    for y in 12..16 {
        for x in 0..WIDTH {
            if x != 4 {
                game.board[y][x] = 1;
            }
        }
    }
    game.board[16][4] = 1;
    game.next = 0;
    game.rot = 1;
    game.px = 4;
    game.py = 12;
    game.tick();
    if game.lines != 4 || game.score != 800 {
        return Err(format!(
            "tetris clear game lines={} score={}",
            game.lines, game.score
        ));
    }
    checks += 1;
    if game.level != 1 {
        return Err("level changed too early".into());
    }
    checks += 1;
    Ok(checks)
}
