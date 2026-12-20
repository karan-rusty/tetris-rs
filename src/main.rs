mod board;
mod cli;
mod game;
mod piece;
mod render;
mod replay;
mod score;
mod selftest;
mod ui;

use board::{HEIGHT, WIDTH};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use game::Game;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use render::draw;
use std::io::stdout;
use std::thread::sleep;
use std::time::Duration;

fn main() -> anyhow::Result<()> {
    let cli = cli::parse();
    if cli.selftest {
        let n = selftest::run().map_err(anyhow::Error::msg)?;
        println!("selftest ok checks={n}");
        return Ok(());
    }
    if let Some(path) = &cli.replay {
        let r = replay::load(path).map_err(anyhow::Error::msg)?;
        let game = replay::run(&r).map_err(anyhow::Error::msg)?;
        println!(
            "replay ok lines={} score={} game_over={}",
            game.lines, game.score, game.game_over
        );
        return Ok(());
    }
    enable_raw_mode().unwrap();
    execute!(stdout(), EnterAlternateScreen).unwrap();
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout())).unwrap();
    let mut game = Game::new(cli.seed);
    loop {
        if event::poll(Duration::from_millis(10)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('p') if !game.game_over => game.paused = !game.paused,
                        KeyCode::Char('r') if game.game_over => {
                            game.board = [[0u8; WIDTH]; HEIGHT];
                            game.lines = 0;
                            game.level = 1;
                            game.score = 0;
                            game.px = 4;
                            game.py = 0;
                            game.rot = 0;
                            game.reset_bag();
                            game.game_over = false;
                        }
                        KeyCode::Left => game.shift(-1),
                        KeyCode::Right => game.shift(1),
                        KeyCode::Down => game.soft_drop(),
                        KeyCode::Up => game.rotate_cw(),
                        _ => {}
                    }
                }
            }
        }
        let piece = game.piece();
        if game.blocked() {
            game.game_over = true;
        }
        terminal
            .draw(|frame| {
                draw(
                    frame,
                    &game.board,
                    &piece,
                    game.lines,
                    game.level,
                    game.score,
                    game.paused,
                    game.game_over,
                )
            })
            .unwrap();
        if game.game_over {
            sleep(Duration::from_millis(50));
            continue;
        }
        if game.paused {
            sleep(Duration::from_millis(50));
            continue;
        }
        game.tick();
        let speed = 300u64.saturating_sub((game.level as u64 - 1) * 40).max(80);
        sleep(Duration::from_millis(speed));
    }
    execute!(stdout(), LeaveAlternateScreen).unwrap();
    disable_raw_mode().unwrap();
    Ok(())
}
