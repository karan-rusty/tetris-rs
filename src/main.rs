use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::io::{Write, stdout};
use std::thread::sleep;
use std::time::Duration;

const WIDTH: usize = 10;
const HEIGHT: usize = 20;

fn main() {
    enable_raw_mode().unwrap();
    execute!(stdout(), EnterAlternateScreen).unwrap();
    let mut board = [[0u8; WIDTH]; HEIGHT];
    let shapes: [[(i32, i32); 4]; 3] = [
        [(0, 0), (-1, 1), (0, 1), (1, 1)],
        [(0, 0), (0, 1), (0, 2), (0, 3)],
        [(-1, 0), (0, 0), (1, 0), (2, 0)],
    ];
    let mut next = 0usize;
    let mut py = 0usize;
    let mut lines = 0;
    let mut score = 0;
    loop {
        if event::poll(Duration::from_millis(10)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
        print!("\x1b[2J\x1b[H");
        println!("lines: {}  score: {}", lines, score);
        let shape = shapes[next % shapes.len()];
        let piece = shape.map(|(dx, dy)| ((4 + dx) as usize, (py as i32 + dy) as usize));
        if piece.iter().any(|&(x, y)| board[y][x] != 0) {
            println!("game over");
            break;
        }
        let mut can_fall = true;
        for (x, y) in piece {
            if y + 1 >= HEIGHT || board[y + 1][x] != 0 {
                can_fall = false;
            }
        }
        for y in 0..HEIGHT {
            print!("|");
            for x in 0..WIDTH {
                let filled = board[y][x] != 0 || piece.contains(&(x, y));
                print!("{}", if filled { "#" } else { "." });
            }
            println!("|");
        }
        stdout().flush().unwrap();
        if can_fall {
            py += 1;
        } else {
            for (x, y) in piece {
                board[y][x] = 1;
            }
            for y in 0..HEIGHT {
                if board[y].iter().all(|&c| c != 0) {
                    for yy in (1..=y).rev() {
                        board[yy] = board[yy - 1];
                    }
                    board[0] = [0; WIDTH];
                    lines += 1;
                    score += 100;
                }
            }
            next += 1;
            py = 0;
        }
        sleep(Duration::from_millis(300));
    }
    execute!(stdout(), LeaveAlternateScreen).unwrap();
    disable_raw_mode().unwrap();
}
