use chessanalyzer::board::Board;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fen = std::env::args().nth(1).expect("FEN argument missing");
    let board = Board::from_fen(&fen)?;
    println!("Board from FEN:\n{}", board);
    chessanalyzer::trace::capture();
    let moves = board.generate_all_moves();
    println!("Legal moves for position:\n{fen}");
    for mv in moves.iter() {
        println!("{:?}", mv);
    }
    Ok(())
}
