use crate::board::{HEIGHT, WIDTH, collides};

const SHAPES: [[(i32, i32); 4]; 7] = [
    [(0, 0), (1, 0), (2, 0), (3, 0)],
    [(0, 0), (1, 0), (0, 1), (1, 1)],
    [(0, 0), (-1, 1), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (-1, 1), (0, 1)],
    [(-1, 0), (0, 0), (0, 1), (1, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (-1, 1), (-2, 1)],
];
fn rotate(shape: &[(i32, i32); 4]) -> [(i32, i32); 4] {
    shape.map(|(x, y)| (-y, x))
}

const KICKS: [(i32, i32); 6] = [(0, 0), (-1, 0), (1, 0), (-2, 0), (2, 0), (0, -1)];

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9e3779b97f4a7c15 } else { seed })
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 15;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545f4914f6cdd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

pub struct Game {
    pub board: [[u8; WIDTH]; HEIGHT],
    pub next: usize,
    pub px: i32,
    pub py: i32,
    pub rot: usize,
    pub lines: usize,
    pub level: usize,
    pub score: usize,
    pub paused: bool,
    pub game_over: bool,
    bag: Vec<usize>,
    rng: Rng,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let rng = Rng::new(seed);
        let mut game = Self {
            board: [[0u8; WIDTH]; HEIGHT],
            next: 0,
            px: 4,
            py: 0,
            rot: 0,
            lines: 0,
            level: 1,
            score: 0,
            paused: false,
            game_over: false,
            bag: Vec::new(),
            rng,
        };
        game.refill_bag();
        game.next_piece();
        game
    }

    fn refill_bag(&mut self) {
        self.bag = (0..SHAPES.len()).collect();
        for i in (1..self.bag.len()).rev() {
            let j = self.rng.below(i + 1);
            self.bag.swap(i, j);
        }
    }

    pub fn reset_bag(&mut self) {
        self.refill_bag();
        self.next_piece();
    }

    pub fn next_piece(&mut self) {
        if self.bag.is_empty() {
            self.refill_bag();
        }
        self.next = self.bag.pop().unwrap();
    }

    pub fn base(&self) -> [(i32, i32); 4] {
        SHAPES[self.next]
    }

    pub fn shape(&self) -> [(i32, i32); 4] {
        let mut shape = self.base();
        for _ in 0..self.rot {
            shape = rotate(&shape);
        }
        shape
    }

    pub fn piece(&self) -> [(i32, i32); 4] {
        self.shape().map(|(dx, dy)| (self.px + dx, self.py + dy))
    }
    pub fn shift(&mut self, dx: i32) {
        if self.game_over {
            return;
        }
        let shape = self.shape();
        if !collides(&self.board, &shape, self.px + dx, self.py) {
            self.px += dx;
        }
    }
    pub fn soft_drop(&mut self) {
        if self.game_over {
            return;
        }
        let shape = self.shape();
        if !collides(&self.board, &shape, self.px, self.py + 1) {
            self.py += 1;
        }
    }
    pub fn rotate_cw(&mut self) {
        if self.game_over {
            return;
        }
        let mut turned = self.base();
        for _ in 0..=self.rot {
            turned = rotate(&turned);
        }
        for (kx, ky) in KICKS {
            if !collides(&self.board, &turned, self.px + kx, self.py + ky) {
                self.rot += 1;
                self.px += kx;
                self.py += ky;
                return;
            }
        }
    }
    pub fn blocked(&self) -> bool {
        let shape = self.shape();
        collides(&self.board, &shape, self.px, self.py)
    }

    pub fn clear_lines(&mut self) {
        let mut cleared = 0;
        for y in 0..HEIGHT {
            if self.board[y].iter().all(|&c| c != 0) {
                for yy in (1..=y).rev() {
                    self.board[yy] = self.board[yy - 1];
                }
                self.board[0] = [0; WIDTH];
                cleared += 1;
            }
        }
        if cleared > 0 {
            self.score += points(cleared, self.level);
            self.lines += cleared;
            self.level = self.lines / 10 + 1;
        }
    }

    pub fn tick(&mut self) {
        if self.game_over {
            return;
        }
        let shape = self.shape();
        if !collides(&self.board, &shape, self.px, self.py + 1) {
            self.py += 1;
            return;
        }
        for (x, y) in self.piece() {
            if x >= 0 && x < WIDTH as i32 && y >= 0 && y < HEIGHT as i32 {
                self.board[y as usize][x as usize] = 1;
            }
        }
        self.clear_lines();
        self.next_piece();
        self.rot = 0;
        self.px = 4;
        self.py = 0;
        self.game_over = self.blocked();
    }

    pub fn hard_drop(&mut self) {
        if self.game_over {
            return;
        }
        while !collides(&self.board, &self.shape(), self.px, self.py + 1) {
            self.py += 1;
        }
        self.tick();
    }
}

fn points(cleared: usize, level: usize) -> usize {
    let base = match cleared {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    base * level
}
