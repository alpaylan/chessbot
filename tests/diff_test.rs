use chessanalyzer::{
    fen::print_fen,
    perft::assert_perft,
    random::{random_board, rng, Rng},
    stockfish::Stockfish,
};

#[test]
pub fn differential_random_against_stockfish() {
    let mut stockfish = Stockfish::spawn().expect("Failed to spawn Stockfish");
    let mut rng = std::env::var("DIFF_SEED")
        .ok()
        .and_then(|s| {
            let seed: u64 = s.parse().ok()?;
            Some(Rng::new(seed))
        })
        .unwrap_or_else(|| rng());

    let games: u64 = std::env::var("DIFF_GAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let depth = 4;

    println!(
        "differential fuzz: seed {}, {games} positions, depth {depth}",
        rng.seed()
    );

    for i in 0..games {
        let board = random_board(&mut rng);
        println!("Game {i}");
        println!("{}", board);
        let fen = print_fen(&board);
        let expected = stockfish.perft_divide(&fen, &[], depth).values().sum();
        assert_perft(&fen, depth, expected);
    }
}
