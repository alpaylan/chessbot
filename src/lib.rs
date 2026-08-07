pub mod array;
pub mod board;
pub mod eval;
pub mod fen;
pub mod game;
pub mod moves;
pub mod perft;
pub mod pgn;
pub mod random;
pub mod stockfish;
pub mod tables;
pub mod trace;
pub mod zobrist;

macro_rules! ensure {
    ($cond:expr, $($msg:tt)*) => {
        if !$cond {
            return Err(format!($($msg)*));
        }
    };
}
pub(crate) use ensure;
