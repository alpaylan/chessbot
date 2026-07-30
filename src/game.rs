use crate::{
    board::{Board, Side},
    moves::Move,
};

#[derive(Clone)]
pub struct Game {
    pub board: Board,
    pub turn: Side,
    pub history: Vec<Board>,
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
            turn: Side::White,
            history: vec![Board::initial()],
        }
    }

    pub fn parse_move(&self, mv: u32) -> Result<Move, String> {
        Ok(Move(mv))
    }

    pub fn make_move(&mut self, mv: Move) -> Result<(), String> {
        self.board.make_move(mv);

        self.history.push(self.board.clone());

        self.board.switch_side();
        self.turn = match self.turn {
            Side::White => Side::Black,
            Side::Black => Side::White,
        };

        Ok(())
    }
}
