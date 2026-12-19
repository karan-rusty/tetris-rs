use crate::piece::SHAPES;
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

pub struct Game {
    pub next: usize,
    bag: Vec<usize>,
    rng: StdRng,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Self {
            next: 0,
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
}
