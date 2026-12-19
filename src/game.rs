use crate::board::{HEIGHT, WIDTH};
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
}
