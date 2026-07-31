use crate::{
    board::{Board, Piece},
    moves::Move,
};

#[derive(Clone)]
pub struct Game {
    pub board: Board,
    pub history: Vec<u64>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        Self {
            board: Board::initial(),
            history: vec![],
        }
    }

    pub fn parse_move(&self, mv: u32) -> Result<Move, String> {
        let mv = Move::from_u32(mv).ok_or_else(|| format!("invalid move: {mv}"))?;
        if !self.board.generate_all_moves().iter().any(|&m| m == mv) {
            return Err(format!("illegal move: {mv:?}"));
        }
        Ok(mv)
    }

    pub fn make_move(&mut self, mv: Move) -> Result<(), String> {
        self.board.make_move(mv);
        if mv.piece_moved() == Piece::Pawn || mv.piece_captured().is_some() {
            self.history.clear(); // reset history on pawn move or capture
        }

        self.history.push(self.board.hash);

        Ok(())
    }

    pub fn is_threefold(&self) -> bool {
        let current = self.board.hash;
        self.history.iter().filter(|&&h| h == current).count() >= 3
    }

    pub fn is_fifty_move_rule(&self) -> bool {
        self.board.halfmove_clock >= 100
    }

    pub fn is_draw(&self) -> bool {
        self.is_threefold() || self.is_fifty_move_rule()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        board::{Indice, Piece, Square},
        fen::print_fen,
        game::Game,
        moves::Move,
    };

    #[test]

    fn clocks_follow_fen_conventions() {
        let mut g = Game::new();
        g.make_move(Move::new(
            Indice::from(Square::from("e2")),
            Indice::from(Square::from("e4")),
            Piece::Pawn,
            None,
            None,
        ))
        .unwrap();
        assert_eq!(
            print_fen(&g.board),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
        );
        g.make_move(Move::new(
            Indice::from(Square::from("c7")),
            Indice::from(Square::from("c5")),
            Piece::Pawn,
            None,
            None,
        ))
        .unwrap();
        assert_eq!(
            print_fen(&g.board),
            "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6 0 2"
        );
        g.make_move(Move::new(
            Indice::from(Square::from("g1")),
            Indice::from(Square::from("f3")),
            Piece::Knight,
            None,
            None,
        ))
        .unwrap();
        assert_eq!(
            print_fen(&g.board),
            "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"
        );
    }
}
