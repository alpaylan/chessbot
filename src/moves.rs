use crate::board::{Direction, Indice, Piece};
use std::{
    fmt::Debug,
    ops::{Index, IndexMut},
};

#[derive(Clone, Debug)]
pub struct MoveArray {
    moves: [Move; 256],
    len: usize,
}

impl Default for MoveArray {
    fn default() -> Self {
        Self::new()
    }
}

impl MoveArray {
    #[inline]
    pub fn new() -> Self {
        MoveArray {
            moves: [Move::NULL; 256],
            len: 0,
        }
    }
    #[inline]
    pub fn push(&mut self, mv: Move) {
        debug_assert!(self.len < 256, "MoveArray overflow");
        self.moves[self.len] = mv;
        self.len += 1;
    }

    #[inline]
    pub fn extend<const M: usize>(&mut self, other: MoveArray) {
        debug_assert!(self.len + other.len <= 256, "MoveArray overflow on extend");
        for i in 0..other.len {
            self.moves[self.len + i] = other.moves[i];
        }
        self.len += other.len;
    }

    #[inline]
    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&Move) -> bool,
    {
        let mut i = 0;
        for j in 0..self.len {
            if f(&self.moves[j]) {
                self.moves[i] = self.moves[j];
                i += 1;
            }
        }
        self.len = i;
    }

    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = &Move> {
        self.moves[..self.len].iter()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub fn sort_by<F>(&mut self, mut compare: F)
    where
        F: FnMut(&Move, &Move) -> std::cmp::Ordering,
    {
        self.moves[..self.len].sort_by(|a, b| compare(a, b));
    }
}

impl Index<usize> for MoveArray {
    type Output = Move;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.moves[index]
    }
}

impl IndexMut<usize> for MoveArray {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.moves[index]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Move(pub u32);
// Bits 0-5: from square (0-63)
// Bits 6-11: to square (0-63)
// Bits 12-15: piece moved (0=pawn, 1=knight, 2=bishop, 3=rook, 4=queen, 5=king, 7=Piece::NONE)
// Bits 16-19: piece captured (same encoding)
// Bits 20-23: promotion piece (same encoding)
// Bit 24: En passant
impl Move {
    pub const NULL: Move =
        Move((Piece::NONE as u32) << 12 | (Piece::NONE as u32) << 16 | (Piece::NONE as u32) << 20);

    #[inline]
    pub fn inner(self) -> u32 {
        self.0
    }

    #[inline]
    pub fn from_u32(value: u32) -> Option<Move> {
        let from = Indice::new((value & 0x3F) as u8);
        let to = Indice::new(((value >> 6) & 0x3F) as u8);
        let piece_moved = ((value >> 12) & 0x0F) as u8;
        let piece_captured = ((value >> 16) & 0x0F) as u8;
        let promotion_piece = ((value >> 20) & 0x0F) as u8;

        if from.idx() > 63 || to.idx() > 63 || from == to {
            return None;
        }

        match piece_moved {
            Piece::PAWN..=Piece::KING => {}
            _ => return None,
        };

        match piece_captured {
            Piece::PAWN..=Piece::KING | Piece::NONE => {}
            _ => return None,
        };

        match promotion_piece {
            Piece::KNIGHT..=Piece::QUEEN | Piece::NONE => {}
            _ => return None,
        };

        Some(Move(value))
    }

    #[inline]
    pub fn moved(from: Indice, to: Indice, piece_moved: Piece) -> Move {
        Move::new(from, to, piece_moved, None, None)
    }

    #[inline]
    pub fn captured(from: Indice, to: Indice, piece_moved: Piece, piece_captured: Piece) -> Move {
        Move::new(from, to, piece_moved, Some(piece_captured), None)
    }

    #[inline]
    pub fn promoted(from: Indice, to: Indice, piece_moved: Piece, promotion_piece: Piece) -> Move {
        Move::new(from, to, piece_moved, None, Some(promotion_piece))
    }

    pub fn new(
        from: Indice,
        to: Indice,
        piece_moved: Piece,
        piece_captured: Option<Piece>,
        promotion_piece: Option<Piece>,
    ) -> Move {
        debug_assert_ne!(from, to, "From should never be the same");
        let mut value = 0u32;
        value |= (from.idx() & 0x3F) as u32;
        value |= (to.idx() as u32 & 0x3F) << 6;
        value |= (piece_moved as u32 & 0x0F) << 12;
        value |= (piece_captured.map_or(Piece::NONE as u32, |p| p as u32) & 0x0F) << 16;
        value |= (promotion_piece.map_or(Piece::NONE as u32, |p| p as u32) & 0x0F) << 20;
        Move(value)
    }

    pub fn mk_en_passant(from: Indice, to: Indice) -> Move {
        let mut move_ = Move::new(from, to, Piece::Pawn, None, None);
        move_.0 |= 1 << 24;
        move_
    }

    #[inline]
    pub fn from(self) -> Indice {
        Indice::new((self.0 & 0x3F) as u8)
    }
    #[inline]
    pub fn to(self) -> Indice {
        Indice::new(((self.0 >> 6) & 0x3F) as u8)
    }
    #[inline]
    pub fn piece_moved(self) -> Piece {
        unsafe { std::mem::transmute(((self.0 >> 12) & 0x0F) as u8) }
    }
    #[inline]
    pub fn piece_captured(self) -> Option<Piece> {
        let captured = ((self.0 >> 16) & 0x0F) as u8;
        if captured == Piece::NONE {
            None
        } else {
            Some(unsafe { std::mem::transmute::<u8, Piece>(captured) })
        }
    }

    #[inline]
    pub fn promotion_piece(self) -> Option<Piece> {
        let promoted = ((self.0 >> 20) & 0x0F) as u8;
        if promoted == Piece::NONE {
            None
        } else {
            Some(unsafe { std::mem::transmute::<u8, Piece>(promoted) })
        }
    }
    #[inline]
    pub fn en_passant(self) -> bool {
        (self.0 & (1 << 24)) != 0
    }

    #[inline]
    pub fn direction(self) -> Option<Direction> {
        Direction::between(self.from(), self.to())
    }
}

impl Debug for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Move")
            .field("repr", &self.0)
            .field("from", &self.from())
            .field("to", &self.to())
            .field("moved", &self.piece_moved())
            .field("captured", &self.piece_captured())
            .field("promoted", &self.promotion_piece())
            .field("en_passant", &self.en_passant())
            .finish()
    }
}
