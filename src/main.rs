mod board;
mod game;
mod piece;
mod score;

use board::{HEIGHT, WIDTH, collides};
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use game::Game;
use piece::rotate;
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
    enable_raw_mode().unwrap();
    execute!(stdout(), EnterAlternateScreen).unwrap();
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout())).unwrap();
    let mut board = [[0u8; WIDTH]; HEIGHT];
    let mut game = Game::new(cli.seed);
    let mut lines = 0;
    let mut level = 1;
    let mut score = 0;
    let mut paused = false;
    let mut game_over = false;
    loop {
        let base = game.base();
        let shape = game.shape();
        if event::poll(Duration::from_millis(10)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('p') if !game_over => paused = !paused,
                        KeyCode::Char('r') if game_over => {
                            board = [[0u8; WIDTH]; HEIGHT];
                            lines = 0;
                            level = 1;
                            score = 0;
                            game.px = 4;
                            game.py = 0;
                            game.rot = 0;
                            game.reset_bag();
                            game_over = false;
                        }
                        KeyCode::Left if !collides(&board, &shape, game.px - 1, game.py) => {
                            game.px -= 1;
                        }
                        KeyCode::Right if !collides(&board, &shape, game.px + 1, game.py) => {
                            game.px += 1;
                        }
                        KeyCode::Down if !collides(&board, &shape, game.px, game.py + 1) => {
                            game.py += 1;
                        }
                        KeyCode::Up => {
                            let mut turned = base;
                            for _ in 0..=game.rot {
                                turned = rotate(&turned);
                            }
                            if !collides(&board, &turned, game.px, game.py) {
                                game.rot += 1;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let piece = game.piece();
        if collides(&board, &shape, game.px, game.py) {
            game_over = true;
        }
        terminal
            .draw(|frame| {
                draw(
                    frame, &board, &piece, lines, level, score, paused, game_over,
                )
            })
            .unwrap();
        if game_over {
            sleep(Duration::from_millis(50));
            continue;
        }
        if paused {
            sleep(Duration::from_millis(50));
            continue;
        }
        if !collides(&board, &shape, game.px, game.py + 1) {
            game.py += 1;
        } else {
            for (x, y) in piece {
                board[y][x] = 1;
            }
            let mut cleared = 0;
            for y in 0..HEIGHT {
                if board[y].iter().all(|&c| c != 0) {
                    for yy in (1..=y).rev() {
                        board[yy] = board[yy - 1];
                    }
                    board[0] = [0; WIDTH];
                    cleared += 1;
                }
            }
            if cleared > 0 {
                score += score::points(cleared, level);
                lines += cleared;
                level = lines / 10 + 1;
            }
            game.next_piece();
            game.rot = 0;
            game.px = 4;
            game.py = 0;
        }
        let speed = 300u64.saturating_sub((level as u64 - 1) * 40).max(80);
        sleep(Duration::from_millis(speed));
    }
    execute!(stdout(), LeaveAlternateScreen).unwrap();
    disable_raw_mode().unwrap();
}
