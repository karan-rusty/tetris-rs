use crate::board::{HEIGHT, WIDTH, collides};
use crate::piece::{SHAPES, rotate};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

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
    rng: StdRng,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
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

    pub fn refill_bag(&mut self) {
        self.bag = (0..SHAPES.len()).collect();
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

    pub fn piece(&self) -> [(usize, usize); 4] {
        self.shape()
            .map(|(dx, dy)| ((self.px + dx) as usize, (self.py + dy) as usize))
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
        if !collides(&self.board, &turned, self.px, self.py) {
            self.rot += 1;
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
            self.score += crate::score::points(cleared, self.level);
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
        let piece = self.piece();
        for (x, y) in piece {
            self.board[y][x] = 1;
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
