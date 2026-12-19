mod board;
mod game;
mod piece;
mod score;
mod selftest;

use board::{HEIGHT, WIDTH};
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use game::Game;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{Frame, Terminal};
use std::io::stdout;
use std::thread::sleep;
use std::time::Duration;

#[derive(Parser)]
struct Cli {
    #[arg(long, default_value_t = 42)]
    seed: u64,
    #[arg(long)]
    selftest: bool,
}

fn draw(
    frame: &mut Frame,
    board: &[[u8; WIDTH]; HEIGHT],
    piece: &[(usize, usize); 4],
    lines: usize,
    level: usize,
    score: usize,
    paused: bool,
    game_over: bool,
) {
    let area = frame.area();
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(area);
    let status = if game_over {
        "  GAME OVER - r restarts"
    } else if paused {
        "  PAUSED"
    } else {
        ""
    };
    frame.render_widget(
        Paragraph::new(format!(
            "lines: {}  level: {}  score: {}{}",
            lines, level, score, status
        )),
        rows[0],
    );
    let mut text = Vec::new();
    for y in 0..HEIGHT {
        let mut cells = Vec::new();
        for x in 0..WIDTH {
            let filled = board[y][x] != 0 || piece.contains(&(x, y));
            let style = if filled {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            cells.push(Span::styled(if filled { "##" } else { " " }, style));
        }
        text.push(Line::from(cells));
    }
    let block = Block::default().borders(Borders::ALL).title("trp");
    frame.render_widget(Paragraph::new(text).block(block), rows[1]);
}

fn main() {
    let cli = Cli::parse();
    if cli.selftest {
        match selftest::run() {
            Ok(n) => println!("selftest ok checks={n}"),
            Err(e) => {
                eprintln!("selftest failed: {e}");
                std::process::exit(1);
            }
        }
        return;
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
}
