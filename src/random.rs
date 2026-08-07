use std::io::Read as _;

use crate::board::Board;

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        assert_ne!(seed, 0, "Seed must be non-zero");
        Rng { state: seed }
    }
    pub fn seed(&self) -> u64 {
        self.state
    }
}

pub trait Random {
    fn rand(rng: &mut Rng) -> Self;
}

impl<T: Random, const N: usize> Random for [T; N] {
    fn rand(rng: &mut Rng) -> Self {
        std::array::from_fn(|_| T::rand(rng))
    }
}

impl Random for u64 {
    fn rand(rng: &mut Rng) -> u64 {
        // Xorshift64* algorithm
        let mut x = rng.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        rng.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
}

fn urandom() -> u64 {
    // Read /dev/urandom to get a random u64 value
    let mut buf = [0u8; 8];
    std::fs::File::open("/dev/urandom")
        .expect("Failed to open /dev/urandom")
        .read_exact(&mut buf)
        .expect("Failed to read from /dev/urandom");
    u64::from_ne_bytes(buf)
}

pub fn rng() -> Rng {
    let seed = urandom();
    Rng { state: seed }
}

pub fn random_board(rng: &mut Rng) -> Board {
    let mut board = Board::initial();
    let plies = u64::rand(rng) % 200;
    for _ in 0..plies {
        let moves = board.generate_all_moves();
        if moves.is_empty() {
            break;
        }
        let idx = (u64::rand(rng) % moves.len() as u64) as usize;
        board.make_move(moves[idx]);
    }
    board
}
