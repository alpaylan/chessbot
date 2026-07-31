fn main() {
    let mut game = chessanalyzer::game::Game::new();

    loop {
        // Read a line from stdin
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        let mut stream = input.split_whitespace();
        match stream.next() {
            Some("uci") => {
                println!("id name ChessAnalyzer");
                println!("id author Alperen Keles");
                println!("uciok");
            }
            Some("isready") => {
                println!("readyok");
            }
            Some("ucinewgame") => {
                game = chessanalyzer::game::Game::new();
            }
            Some("quit") => {
                break;
            }
            Some("stop") => {
                todo!()
            }
            Some("position") => {
                todo!()
            }
            Some("go") => {
                todo!()
            }
            _ => {
                println!("Unknown command: {}", input);
            }
        }
    }
}
