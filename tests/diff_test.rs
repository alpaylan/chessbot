use std::io::Read as _;

use chessanalyzer::{board::Board, fen::print_fen, perft::assert_perft, stockfish::Stockfish};

fn random() -> u64 {
    // Read /dev/urandom to get a random u64 value
    let mut buf = [0u8; 8];
    std::fs::File::open("/dev/urandom")
        .expect("Failed to open /dev/urandom")
        .read_exact(&mut buf)
        .expect("Failed to read from /dev/urandom");
    u64::from_ne_bytes(buf)
}

fn rand(seed: u64) -> u64 {
    // Simple linear congruential generator for reproducible random numbers
    let a = 6364136223846793005u64;
    let c = 1u64;
    a.wrapping_mul(seed).wrapping_add(c)
}

fn random_board(mut rng: u64) -> Board {
    let mut board = Board::initial();

    for _ in 0..(rand(rng) % 200) {
        let moves = board.generate_all_moves();
        if moves.is_empty() {
            break;
        }
        rng = rand(rng);
        let idx = (rng % (moves.len() as u64)) as usize;
        let mv = &moves[idx];
        board.make_move(*mv);
        board.switch_side();
    }

    board
}

#[test]
pub fn differential_random_against_stockfish() {
    let mut stockfish = Stockfish::spawn().expect("Failed to spawn Stockfish");
    let seed = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or_else(|| random());

    for i in 0..1000 {
        let position = random_board(seed + i);
        println!("Testing random position {i}:\n{}", position);
        let fen = print_fen(&position);
        let moves = position
            .generate_all_moves()
            .iter()
            .map(|m| m.inner().to_string())
            .collect::<Vec<_>>();
        let depth = 4;
        assert_perft(
            &fen,
            depth,
            stockfish.perft_divide(&fen, &moves, depth).values().sum(),
        );
    }
}
