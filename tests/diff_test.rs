use std::io::Read as _;

use chessanalyzer::{board::Board, fen::print_fen, perft::assert_perft, stockfish::Stockfish};

fn urandom() -> u64 {
    // Read /dev/urandom to get a random u64 value
    let mut buf = [0u8; 8];
    std::fs::File::open("/dev/urandom")
        .expect("Failed to open /dev/urandom")
        .read_exact(&mut buf)
        .expect("Failed to read from /dev/urandom");
    u64::from_ne_bytes(buf)
}

/// splitmix64: every bit of the output is well-mixed, unlike a raw LCG.
fn rand(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

fn random_board(seed: u64) -> Board {
    let mut state = seed;
    let mut board = Board::initial();
    let plies = rand(&mut state) % 200;
    for _ in 0..plies {
        let moves = board.generate_all_moves();
        if moves.is_empty() {
            break;
        }
        let idx = (rand(&mut state) % moves.len() as u64) as usize;
        board.make_move(moves[idx]);
        board.switch_side();
    }
    board
}

#[test]
pub fn differential_random_against_stockfish() {
    let mut stockfish = Stockfish::spawn().expect("Failed to spawn Stockfish");
    let seed = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(urandom);
    let games: u64 = std::env::var("DIFF_GAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let depth = 4;

    println!("differential fuzz: seed {seed}, {games} positions, depth {depth}");

    for i in 0..games {
        let board = random_board(seed.wrapping_add(i));
        println!("Game {i}");
        println!("{}", board);
        let fen = print_fen(&board);
        let expected = stockfish.perft_divide(&fen, &[], depth).values().sum();
        assert_perft(&fen, depth, expected);
    }
}
