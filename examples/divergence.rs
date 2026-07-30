//! Render the divergence between our movegen and stockfish's for a position:
//!   cargo run --example divergence -- "<fen>" <depth>
//! Writes a self-contained HTML report to perft_failures/ and prints its path.

use chessanalyzer::perft::{diagnose_full, side_to_move, write_report};

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(fen), Some(depth)) = (args.next(), args.next()) else {
        eprintln!("usage: cargo run --example divergence -- \"<fen>\" <depth>");
        std::process::exit(2);
    };
    let depth: u32 = depth.parse().expect("depth must be a number");

    let (report, divergence) = diagnose_full(&fen, side_to_move(&fen), depth);
    print!("{report}");
    match divergence {
        Some(d) => println!("visual report: {}", write_report(&d).unwrap().display()),
        None => println!("no divergence found at depth {depth}"),
    }
}
