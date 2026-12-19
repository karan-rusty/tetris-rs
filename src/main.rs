use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use std::io::{Write, stdout};
use std::thread::sleep;
use std::time::Duration;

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

fn main() {
    enable_raw_mode().unwrap();
    execute!(stdout(), EnterAlternateScreen).unwrap();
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
    let mut rng = StdRng::seed_from_u64(42);
    let mut bag: Vec<usize> = (0..shapes.len()).collect();
    bag.shuffle(&mut rng);
    let mut next = bag.pop().unwrap();
    let mut rot = 0usize;
    let mut px = 4i32;
    let mut py = 0i32;
    let mut lines = 0i32;
    let mut score = 0;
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
        print!("\x1b[2J\x1b[H");
        println!("lines: {}  score: {}", lines, score);
        let piece = shape.map(|(dx, dy)| ((px + dx) as usize, (py + dy) as usize));
        if collides(&board, &shape, px, py) {
            println!("game over");
            break;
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
        if !collides(&board, &shape, px, py + 1) {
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
            if bag.is_empty() {
                bag = (0..shapes.len()).collect();
                bag.shuffle(&mut rng);
            }
            next = bag.pop().unwrap();
            rot = 0;
            px = 4;
            py = 0;
        }
        sleep(Duration::from_millis(300));
    }
    execute!(stdout(), LeaveAlternateScreen).unwrap();
    disable_raw_mode().unwrap();
}
