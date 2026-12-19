// show game over and r to
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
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

const WIDTH: usize = 10;
const HEIGHT: usize = 20;

fn collides(board: &[[u8; WIDTH]; HEIGHT], shape: &[(i32, i32); 4], px: i32, py: i32) -> bool {
    for &(dx, dy) in shape {
        let x = px + dx;
        let y = py + dy;
        if x < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            return true;
        }
        if y >= 0 && board[y as usize][x as usize] != 0 {
            return true;
        }
    }
    false
}

fn rotate(shape: &[(i32, i32); 4]) -> [(i32, i32); 4] {
    shape.map(|(x, y)| (-y, x))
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
    let shapes: [[(i32, i32); 4]; 7] = [
        [(0, 0), (1, 0), (2, 0), (3, 0)],
        [(0, 0), (1, 0), (0, 1), (1, 1)],
        [(0, 0), (-1, 1), (0, 1), (1, 1)],
        [(0, 0), (1, 0), (-1, 1), (0, 1)],
        [(-1, 0), (0, 0), (0, 1), (1, 1)],
        [(0, 0), (0, 1), (1, 1), (2, 1)],
        [(0, 0), (0, 1), (-1, 1), (-2, 1)],
    ];
    let mut rng = StdRng::seed_from_u64(cli.seed);
    let mut bag: Vec<usize> = (0..shapes.len()).collect();
    bag.shuffle(&mut rng);
    let mut next = bag.pop().unwrap();
    let mut rot = 0usize;
    let mut px = 4i32;
    let mut py = 0i32;
    let mut lines = 0;
    let mut level = 1;
    let mut score = 0;
    let mut paused = false;
    let mut game_over = false;
    loop {
        let base = shapes[next];
        let mut shape = base;
        for _ in 0..rot {
            shape = rotate(&shape);
        }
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
                            px = 4;
                            py = 0;
                            rot = 0;
                            bag = (0..shapes.len()).collect();
                            bag.shuffle(&mut rng);
                            next = bag.pop().unwrap();
                            game_over = false;
                        }
                        KeyCode::Left if !collides(&board, &shape, px - 1, py) => px -= 1,
                        KeyCode::Right if !collides(&board, &shape, px + 1, py) => px += 1,
                        KeyCode::Down if !collides(&board, &shape, px, py + 1) => py += 1,
                        KeyCode::Up => {
                            let mut turned = base;
                            for _ in 0..=rot {
                                turned = rotate(&turned);
                            }
                            if !collides(&board, &turned, px, py) {
                                rot += 1;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let piece = shape.map(|(dx, dy)| ((px + dx) as usize, (py + dy) as usize));
        if collides(&board, &shape, px, py) {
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
        if !collides(&board, &shape, px, py + 1) {
            py += 1;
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
                let base = match cleared {
                    1 => 100,
                    2 => 300,
                    3 => 500,
                    4 => 800,
                    _ => 0,
                };
                score += base * level;
                lines += cleared;
                level = lines / 10 + 1;
            }
            if bag.is_empty() {
                bag = (0..shapes.len()).collect();
                bag.shuffle(&mut rng);
            }
            next = bag.pop().unwrap();
            rot = 0;
            px = 4;
            py = 0;
        }
        let speed = 300u64.saturating_sub((level as u64 - 1) * 40).max(80);
        sleep(Duration::from_millis(speed));
    }
    execute!(stdout(), LeaveAlternateScreen).unwrap();
    disable_raw_mode().unwrap();
}
