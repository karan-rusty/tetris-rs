use std::thread::sleep;
use std::time::Duration;

const WIDTH: usize = 10;
const HEIGHT: usize = 20;

fn main() {
    let board = [[0u8; WIDTH]; HEIGHT];
    let mut py = 0usize;
    loop {
        let piece = [(4, py), (3, py + 1), (4, py + 1), (5, py + 1)];
        for y in 0..HEIGHT {
            print!("|");
            for x in 0..WIDTH {
                let filled = board[y][x] != 0 || piece.contains(&(x, y));
                print!("{}", if filled { "#" } else { "." });
            }
            println!("|");
        }
        py += 1;
        if py > 18 {
            py = 0;
        }
        sleep(Duration::from_millis(300));
    }
}
