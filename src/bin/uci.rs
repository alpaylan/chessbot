use std::error::Error;

use chessanalyzer::eval;
use chessanalyzer::random::Random;
use chessanalyzer::{
    board::{Board, Piece, Square},
    game::Game,
    random,
};

#[derive(Debug)]
enum UCIError {
    InvalidPosition,
    InvalidMove,
}

impl std::fmt::Display for UCIError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UCIError::InvalidPosition => write!(f, "Invalid position"),
            UCIError::InvalidMove => write!(f, "Invalid move"),
        }
    }
}

impl Error for UCIError {}

fn handle_position(
    mut stream: std::str::SplitWhitespace<'_>,
    game: &mut Game,
) -> Result<(), Box<dyn std::error::Error>> {
    let fen = stream.next().ok_or(UCIError::InvalidPosition)?;
    match fen {
        "startpos" => {
            *game = Game::default();
        }
        "fen" => {
            let fen = stream.by_ref().take(6).collect::<Vec<_>>().join(" ");
            let board = Board::from_fen(&fen)?;
            *game = Game::new(board);
        }
        _ => {
            return Err(Box::new(UCIError::InvalidPosition));
        }
    }

    let Some("moves") = stream.next() else {
        return Err(Box::new(UCIError::InvalidPosition));
    };

    for mv in stream {
        if !mv.is_ascii() || mv.len() < 4 || mv.len() > 5 {
            return Err(Box::new(UCIError::InvalidMove));
        }
        let from = Square::try_from(&mv[0..2]).map_err(|_| UCIError::InvalidMove)?;
        let to = Square::try_from(&mv[2..4]).map_err(|_| UCIError::InvalidMove)?;
        let promotion = match mv.chars().nth(4) {
            Some(c) => match c {
                'n' => Some(Piece::Knight),
                'b' => Some(Piece::Bishop),
                'r' => Some(Piece::Rook),
                'q' => Some(Piece::Queen),
                'k' => Some(Piece::King),
                _ => return Err(Box::new(UCIError::InvalidMove)),
            },
            None => None,
        };

        let moves = game.board.generate_all_moves();
        let mv = moves.iter().find(|&m| {
            m.from() == from.into() && m.to() == to.into() && m.promotion_piece() == promotion
        });
        let mv = mv.ok_or(UCIError::InvalidMove)?;
        game.make_move(*mv)
            .map_err(|_| Box::new(UCIError::InvalidMove))?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut game = Game::default();

    loop {
        // Read a line from stdin
        let mut input = String::new();
        let result = std::io::stdin().read_line(&mut input)?;
        if result == 0 {
            break; // EOF
        }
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
                game = Game::default();
            }
            Some("quit") => {
                break;
            }
            Some("stop") => {}
            Some("position") => {
                // CHECKME: Throwing away failures
                let _ = handle_position(stream, &mut game);
            }
            Some("go") => {
                let Some((move_, score)) = eval::search(
                    &game.board,
                    &eval::SearchOptions {
                        depth: 5,
                        sort: true,
                    },
                ) else {
                    println!("bestmove 0000");
                    continue;
                };

                let uci_move = chessanalyzer::perft::to_uci(&move_);
                println!("info score cp {score}");
                println!("bestmove {uci_move}");
            }
            _ => {}
        }
    }

    Result::Ok(())
}
