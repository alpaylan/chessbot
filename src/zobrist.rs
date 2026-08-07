use std::sync::LazyLock;

use crate::{
    board::{Board, Indice, Piece, Side},
    random::Random,
};

pub struct Zobrist {
    pieces: [[[u64; 64]; 6]; 2], // [side][piece_type][square]
    side_to_move: u64,
    castling_rights: [[u64; 2]; 2], // [side][kingside/queenside]
    en_passant: [u64; 8],           // [file]
}

pub static ZOBRIST: LazyLock<Zobrist> = LazyLock::new(|| Zobrist::new(0xC0FFEE_D00D_5EED));

impl Zobrist {
    pub fn new(seed: u64) -> Self {
        let mut rng = crate::random::Rng::new(seed);
        let pieces = <[[[u64; 64]; 6]; 2]>::rand(&mut rng);
        let side_to_move = u64::rand(&mut rng);
        let castling_rights = <[[u64; 2]; 2]>::rand(&mut rng);
        let en_passant = <[u64; 8]>::rand(&mut rng);

        Zobrist {
            pieces,
            side_to_move,
            castling_rights,
            en_passant,
        }
    }

    pub fn hash_from_scratch(&self, board: &Board) -> u64 {
        let mut hash = 0u64;

        for side in [Side::White, Side::Black] {
            for piece in [
                Piece::Pawn,
                Piece::Rook,
                Piece::Knight,
                Piece::Bishop,
                Piece::Queen,
                Piece::King,
            ] {
                let bitboard = board.board[side][piece];
                for square in bitboard.indices() {
                    hash ^= self.pieces[side as usize][piece as usize][square.idx() as usize];
                }
            }
        }

        if board.side == Side::White {
            hash ^= self.side_to_move;
        }

        for (i, &available) in board.short_castle_available.iter().enumerate() {
            if available {
                hash ^= self.castling_rights[i][0];
            }
        }

        for (i, &available) in board.long_castle_available.iter().enumerate() {
            if available {
                hash ^= self.castling_rights[i][1];
            }
        }

        if !board.en_passant.capturer.is_empty() {
            let file = board.en_passant.target.sole().file() as usize;
            hash ^= self.en_passant[file];
        }

        hash
    }

    #[inline]
    pub fn piece_hash(&self, side: Side, piece: Piece, sq: Indice) -> u64 {
        self.pieces[side as usize][piece as usize][sq.idx() as usize]
    }
    #[inline]
    pub fn side_to_move_hash(&self) -> u64 {
        self.side_to_move
    }
    #[inline]
    pub fn castling_rights_hash(&self, side: Side, kingside: bool) -> u64 {
        let side_idx = side as usize;
        let castle_idx = if kingside { 0 } else { 1 };
        self.castling_rights[side_idx][castle_idx]
    }
    #[inline]
    pub fn en_passant_hash(&self, file: u8) -> u64 {
        self.en_passant[file as usize]
    }

    pub fn state_hash(&self, board: &Board) -> u64 {
        let mut hash = 0u64;

        if board.side == Side::White {
            hash ^= self.side_to_move;
        }

        for side in [Side::White, Side::Black] {
            if board.short_castle_available[side as usize] {
                hash ^= self.castling_rights_hash(side, true);
            }
            if board.long_castle_available[side as usize] {
                hash ^= self.castling_rights_hash(side, false);
            }
        }

        if !board.en_passant.capturer.is_empty() {
            let file = board.en_passant.target.sole().file() as usize;
            hash ^= self.en_passant[file];
        }

        tracing::debug!("Zobrist hash: {hash:016x}");

        hash
    }
}
