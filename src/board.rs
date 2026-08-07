use std::{
    fmt::{Debug, Display},
    ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr},
};

// Route this module's `println!` through the trace debugger. The existing calls
// are unchanged and still print to stdout, but each is also recorded with its
// file/line, so it can be searched, stepped through, and breakpointed. The
// enclosing `#[instrument]` spans give those prints a call stack. See
// `crate::trace` for how to record a run.
use crate::{
    board::{
        Piece::Rook,
        Side::{Black, White},
    },
    eval, fen,
    moves::{Move, MoveArray},
    tables::TABLES,
    zobrist::ZOBRIST,
};
use tracing::instrument;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BitBoard(pub u64);

impl BitBoard {
    pub const EMPTY: BitBoard = BitBoard(0);
    pub const FULL: BitBoard = BitBoard(u64::MAX);

    pub const FILE_A: BitBoard = BitBoard(0x0101010101010101);
    pub const FILE_B: BitBoard = BitBoard(0x0202020202020202);
    pub const FILE_C: BitBoard = BitBoard(0x0404040404040404);
    pub const FILE_D: BitBoard = BitBoard(0x0808080808080808);
    pub const FILE_E: BitBoard = BitBoard(0x1010101010101010);
    pub const FILE_F: BitBoard = BitBoard(0x2020202020202020);
    pub const FILE_G: BitBoard = BitBoard(0x4040404040404040);
    pub const FILE_H: BitBoard = BitBoard(0x8080808080808080);

    pub const RANK_1: BitBoard = BitBoard(0x00000000000000FF);
    pub const RANK_2: BitBoard = BitBoard(0x000000000000FF00);
    pub const RANK_3: BitBoard = BitBoard(0x0000000000FF0000);
    pub const RANK_4: BitBoard = BitBoard(0x00000000FF000000);
    pub const RANK_5: BitBoard = BitBoard(0x000000FF00000000);
    pub const RANK_6: BitBoard = BitBoard(0x0000FF0000000000);
    pub const RANK_7: BitBoard = BitBoard(0x00FF000000000000);
    pub const RANK_8: BitBoard = BitBoard(0xFF00000000000000);
}

impl BitBoard {
    #[inline]
    pub fn shift_south(&self) -> BitBoard {
        BitBoard(self.0 >> 8)
    }
    #[inline]
    pub fn shift_north(&self) -> BitBoard {
        BitBoard(self.0 << 8)
    }
    #[inline]
    pub fn shift_forward(&self, side: Side) -> BitBoard {
        match side {
            Side::White => self.shift_north(),
            Side::Black => self.shift_south(),
        }
    }
    #[inline]
    pub fn shift_backward(&self, side: Side) -> BitBoard {
        match side {
            Side::White => self.shift_south(),
            Side::Black => self.shift_north(),
        }
    }

    const NOT_FILE_A: u64 = 0xFEFEFEFEFEFEFEFE;
    const NOT_FILE_H: u64 = 0x7F7F7F7F7F7F7F7F;

    #[inline]
    pub fn shift_east(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_H) << 1)
    }
    #[inline]
    pub fn shift_west(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_A) >> 1)
    }
    #[inline]
    pub fn shift_northeast(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_H) << 9)
    }
    #[inline]
    pub fn shift_northwest(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_A) << 7)
    }
    #[inline]
    pub fn shift_southeast(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_H) >> 7)
    }
    #[inline]
    pub fn shift_southwest(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_A) >> 9)
    }
}

impl BitAnd for BitBoard {
    type Output = BitBoard;

    fn bitand(self, rhs: Self) -> Self::Output {
        BitBoard(self.0 & rhs.0)
    }
}
impl BitAndAssign for BitBoard {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}
impl BitOr for BitBoard {
    type Output = BitBoard;

    fn bitor(self, rhs: Self) -> Self::Output {
        BitBoard(self.0 | rhs.0)
    }
}
impl BitOrAssign for BitBoard {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}
impl BitXor for BitBoard {
    type Output = BitBoard;

    fn bitxor(self, rhs: Self) -> Self::Output {
        BitBoard(self.0 ^ rhs.0)
    }
}
impl BitXorAssign for BitBoard {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}
impl Not for BitBoard {
    type Output = BitBoard;

    fn not(self) -> Self::Output {
        BitBoard(!self.0)
    }
}
impl Shl<u32> for BitBoard {
    type Output = BitBoard;

    fn shl(self, rhs: u32) -> Self::Output {
        BitBoard(self.0 << rhs)
    }
}
impl Shr<u32> for BitBoard {
    type Output = BitBoard;

    fn shr(self, rhs: u32) -> Self::Output {
        BitBoard(self.0 >> rhs)
    }
}

impl Debug for BitBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f)?;
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;
            for file in 0..8 {
                let index = rank * 8 + file;
                let mask = 1u64 << index;
                let piece = if (self.0 & mask) != 0 { '1' } else { '.' };
                write!(f, "{} ", piece)?;
            }
            writeln!(f)?;
        }
        write!(f, "  a b c d e f g h")
    }
}

impl BitBoard {
    #[inline]
    pub fn indices(self) -> impl Iterator<Item = Indice> {
        let mut bb = self.0;
        std::iter::from_fn(move || {
            if bb == 0 {
                return None;
            }
            let i = bb.trailing_zeros() as u8;
            bb &= bb - 1;
            Some(Indice(i))
        })
    }

    #[inline]
    pub fn contains(self, idx: Indice) -> bool {
        (self.0 & (1u64 << idx.0)) != 0
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }

    /// The square of the single set bit. Caller must ensure exactly one bit is set.
    #[inline]
    pub fn sole(self) -> Indice {
        debug_assert_eq!(
            self.count(),
            1,
            "sole() on BitBoard with {} bits ({:#018x})",
            self.count(),
            self.0
        );
        Indice(self.0.trailing_zeros() as u8)
    }
}

impl From<Vec<Square>> for BitBoard {
    fn from(sqs: Vec<Square>) -> BitBoard {
        let mut bitboard = BitBoard(0);
        for sq in sqs {
            bitboard |= BitBoard::from(Indice::from(sq));
        }
        bitboard
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Indice(u8);

impl Debug for Indice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", Square::from(*self))
    }
}

impl Indice {
    #[inline]
    pub fn new(idx: u8) -> Indice {
        debug_assert!(idx < 64, "Indice must be in range 0..64");
        Indice(idx)
    }

    #[inline]
    pub fn idx(self) -> u8 {
        self.0
    }

    #[inline]
    pub fn shift_forward(&self, side: Side) -> Indice {
        match side {
            Side::White => Indice(self.0 + 8),
            Side::Black => Indice(self.0 - 8),
        }
    }
    #[inline]
    pub fn shift_backward(&self, side: Side) -> Indice {
        match side {
            Side::White => Indice(self.0 - 8),
            Side::Black => Indice(self.0 + 8),
        }
    }
    #[inline]
    pub fn file(&self) -> u8 {
        self.0 % 8
    }
    #[inline]
    pub fn rank(&self) -> u8 {
        self.0 / 8
    }
}

impl From<Indice> for BitBoard {
    #[inline]
    fn from(idx: Indice) -> Self {
        BitBoard(1 << idx.0)
    }
}

impl From<Indice> for usize {
    fn from(idx: Indice) -> Self {
        idx.0 as usize
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    North = 0,
    South = 1,
    East = 2,
    West = 3,
    Northeast = 4,
    Northwest = 5,
    Southeast = 6,
    Southwest = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Vertical = 0,
    Horizontal = 1,
    TopDiagonal = 2,
    BottomDiagonal = 3,
}

impl Direction {
    /// Ray direction from `from` to `to`, or None if the squares don't
    /// share a rank, file, or diagonal (e.g. a knight move).
    pub fn between(from: Indice, to: Indice) -> Option<Direction> {
        let df = (to.0 % 8) as i8 - (from.0 % 8) as i8;
        let dr = (to.0 / 8) as i8 - (from.0 / 8) as i8;
        match (df.signum(), dr.signum()) {
            (0, 1) => Some(Direction::North),
            (0, -1) => Some(Direction::South),
            (1, 0) => Some(Direction::East),
            (-1, 0) => Some(Direction::West),
            (1, 1) if df == dr => Some(Direction::Northeast),
            (-1, 1) if df == -dr => Some(Direction::Northwest),
            (1, -1) if df == -dr => Some(Direction::Southeast),
            (-1, -1) if df == dr => Some(Direction::Southwest),
            _ => None, // knight move, or from == to
        }
    }
}

impl From<Direction> for Line {
    fn from(dir: Direction) -> Self {
        match dir {
            Direction::North | Direction::South => Line::Vertical,
            Direction::East | Direction::West => Line::Horizontal,
            Direction::Northeast | Direction::Southwest => Line::TopDiagonal,
            Direction::Northwest | Direction::Southeast => Line::BottomDiagonal,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SidePieces([BitBoard; 6]);

impl std::ops::Index<Piece> for SidePieces {
    type Output = BitBoard;
    #[inline]
    fn index(&self, p: Piece) -> &BitBoard {
        &self.0[p as usize]
    }
}

impl std::ops::IndexMut<Piece> for SidePieces {
    #[inline]
    fn index_mut(&mut self, p: Piece) -> &mut BitBoard {
        &mut self.0[p as usize]
    }
}

impl SidePieces {
    #[inline]
    pub fn pawns(&self) -> BitBoard {
        self[Piece::Pawn]
    }
    #[inline]
    pub fn knights(&self) -> BitBoard {
        self[Piece::Knight]
    }
    #[inline]
    pub fn bishops(&self) -> BitBoard {
        self[Piece::Bishop]
    }
    #[inline]
    pub fn rooks(&self) -> BitBoard {
        self[Piece::Rook]
    }
    #[inline]
    pub fn queens(&self) -> BitBoard {
        self[Piece::Queen]
    }
    #[inline]
    pub fn king(&self) -> BitBoard {
        self[Piece::King]
    }
    #[inline]
    pub fn sliders(&self) -> BitBoard {
        self.bishops() | self.rooks() | self.queens()
    }
    #[inline]
    pub fn diagonals(&self) -> BitBoard {
        self.bishops() | self.queens()
    }
    #[inline]
    pub fn straight(&self) -> BitBoard {
        self.rooks() | self.queens()
    }
    #[inline]
    pub fn all(&self) -> BitBoard {
        self.pawns() | self.knights() | self.bishops() | self.rooks() | self.queens() | self.king()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoardArray([SidePieces; 2]);

impl std::ops::Index<Side> for BoardArray {
    type Output = SidePieces;
    #[inline]
    fn index(&self, s: Side) -> &SidePieces {
        &self.0[s as usize]
    }
}

impl std::ops::IndexMut<Side> for BoardArray {
    #[inline]
    fn index_mut(&mut self, s: Side) -> &mut SidePieces {
        &mut self.0[s as usize]
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct EnPassant {
    pub capturer: BitBoard,
    pub target: BitBoard,
}

#[derive(Clone, Eq, PartialEq)]
pub struct Board {
    // Board representation: board[side][piece] = bitboard of squares occupied by that piece for that side
    pub(crate) board: BoardArray,
    // Castling rights: short_castle_available[White] = true if White can castle kingside, etc.
    pub(crate) short_castle_available: [bool; 2],
    // Castling rights: long_castle_available[White] = true if White can castle queenside, etc.
    pub(crate) long_castle_available: [bool; 2],
    // En passant target square and capturer: if a pawn has just moved two squares,
    // this indicates the square behind it and the pawn that can capture it.
    pub(crate) en_passant: EnPassant,
    // Side to move: White or Black
    pub(crate) side: Side,
    // Halfmove clock: number of halfmoves since the last capture or pawn move (for the fifty-move rule)
    pub(crate) halfmove_clock: u32,
    // Fullmove number: starts at 1 and increments after Black's move
    pub(crate) fullmove_number: u32,
    // Zobrist hash of the current position, used for transposition tables and repetition detection
    pub(crate) hash: u64,
    // Piece-square table scores for evaluation: psqt[White] and psqt[Black] store the sum of piece-square values for each side
    pub(crate) psqt: [i16; 2],
}

impl Debug for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Board {{")?;
        writeln!(f, "  side: {:?}", self.side)?;
        writeln!(
            f,
            "  short_castle_available: {:?}",
            self.short_castle_available
        )?;
        writeln!(
            f,
            "  long_castle_available: {:?}",
            self.long_castle_available
        )?;
        writeln!(f, "  en_passant: {:?}", self.en_passant)?;
        writeln!(f, "  halfmove_clock: {}", self.halfmove_clock)?;
        writeln!(f, "  fullmove_number: {}", self.fullmove_number)?;
        writeln!(f, "  hash: {:#x}", self.hash)?;
        writeln!(f, "  board:")?;
        for rank in (0..8).rev() {
            write!(f, "    {} ", rank + 1)?;
            for file in 0..8 {
                let sq = Square::new(
                    File::new(file as u8).unwrap(),
                    Rank::new(rank as u8).unwrap(),
                );
                let piece = self.maybe_piece_at(sq.into());
                let c = match piece {
                    Some((Piece::Pawn, Side::White)) => 'P',
                    Some((Piece::Knight, Side::White)) => 'N',
                    Some((Piece::Bishop, Side::White)) => 'B',
                    Some((Piece::Rook, Side::White)) => 'R',
                    Some((Piece::Queen, Side::White)) => 'Q',
                    Some((Piece::King, Side::White)) => 'K',
                    Some((Piece::Pawn, Side::Black)) => 'p',
                    Some((Piece::Knight, Side::Black)) => 'n',
                    Some((Piece::Bishop, Side::Black)) => 'b',
                    Some((Piece::Rook, Side::Black)) => 'r',
                    Some((Piece::Queen, Side::Black)) => 'q',
                    Some((Piece::King, Side::Black)) => 'k',
                    None => '.',
                };
                write!(f, "{} ", c)?;
            }
            writeln!(f)?;
        }
        writeln!(f, "    a b c d e f g h")?;
        writeln!(f, "}}")
    }
}

impl Board {
    pub fn empty() -> Board {
        Board {
            board: BoardArray([SidePieces([BitBoard(0); 6]); 2]),
            short_castle_available: [false; 2],
            long_castle_available: [false; 2],
            en_passant: EnPassant {
                capturer: BitBoard(0),
                target: BitBoard(0),
            },
            side: Side::White,
            halfmove_clock: 0,
            fullmove_number: 1,
            hash: 0,
            psqt: [0; 2],
        }
    }

    pub fn from_fen(fen: &str) -> Result<Board, Box<dyn std::error::Error>> {
        let mut board = fen::parse_fen(fen)?;
        board.hash = ZOBRIST.hash_from_scratch(&board);
        Ok(board)
    }

    #[inline]
    pub fn white(&self) -> &SidePieces {
        &self.board[White]
    }
    #[inline]
    pub fn black(&self) -> &SidePieces {
        &self.board[Black]
    }
    #[inline]
    pub fn white_mut(&mut self) -> &mut SidePieces {
        &mut self.board[White]
    }
    #[inline]
    pub fn black_mut(&mut self) -> &mut SidePieces {
        &mut self.board[Black]
    }

    #[inline]
    pub fn side(&self) -> Side {
        self.side
    }

    #[inline]
    pub fn pawns(&self) -> BitBoard {
        self.white().pawns() | self.black().pawns()
    }
    #[inline]
    pub fn knights(&self) -> BitBoard {
        self.white().knights() | self.black().knights()
    }
    #[inline]
    pub fn bishops(&self) -> BitBoard {
        self.white().bishops() | self.black().bishops()
    }
    #[inline]
    pub fn rooks(&self) -> BitBoard {
        self.white().rooks() | self.black().rooks()
    }
    #[inline]
    pub fn queens(&self) -> BitBoard {
        self.white().queens() | self.black().queens()
    }
    #[inline]
    pub fn kings(&self) -> BitBoard {
        self.white().king() | self.black().king()
    }

    pub fn initial() -> Board {
        let mut board = Board::empty();
        board.white_mut()[Piece::Pawn] = BitBoard::from(vec![
            Square::A2,
            Square::B2,
            Square::C2,
            Square::D2,
            Square::E2,
            Square::F2,
            Square::G2,
            Square::H2,
        ]);
        board.black_mut()[Piece::Pawn] = BitBoard::from(vec![
            Square::A7,
            Square::B7,
            Square::C7,
            Square::D7,
            Square::E7,
            Square::F7,
            Square::G7,
            Square::H7,
        ]);

        board.white_mut()[Piece::Knight] = BitBoard::from(vec![Square::B1, Square::G1]);
        board.black_mut()[Piece::Knight] = BitBoard::from(vec![Square::B8, Square::G8]);

        board.white_mut()[Piece::Bishop] = BitBoard::from(vec![Square::C1, Square::F1]);
        board.black_mut()[Piece::Bishop] = BitBoard::from(vec![Square::C8, Square::F8]);

        board.white_mut()[Piece::Rook] = BitBoard::from(vec![Square::A1, Square::H1]);
        board.black_mut()[Piece::Rook] = BitBoard::from(vec![Square::A8, Square::H8]);

        board.white_mut()[Piece::Queen] = BitBoard::from(vec![Square::D1]);
        board.black_mut()[Piece::Queen] = BitBoard::from(vec![Square::D8]);

        board.white_mut()[Piece::King] = BitBoard::from(vec![Square::E1]);
        board.black_mut()[Piece::King] = BitBoard::from(vec![Square::E8]);

        board.short_castle_available[White as usize] = true;
        board.long_castle_available[White as usize] = true;
        board.short_castle_available[Black as usize] = true;
        board.long_castle_available[Black as usize] = true;

        board.hash = ZOBRIST.hash_from_scratch(&board);

        board.psqt = eval::apply(&board);

        board
    }

    pub fn switch_side(&mut self) {
        self.side = self.side.opponent();
    }
}

impl Board {
    #[inline]
    pub fn empty_squares(&self) -> BitBoard {
        let occupied = self.white().all() | self.black().all();
        !occupied
    }

    pub fn pawn_single_push_targets(&self, empty: BitBoard, side: Side) -> BitBoard {
        self.board[side].pawns().shift_forward(side) & empty
    }

    pub fn pawn_double_push_targets(&self, empty: BitBoard, side: Side) -> BitBoard {
        let single_push_targets = self.board[side].pawns().shift_forward(side) & empty;

        single_push_targets.shift_forward(side) & side.pawn_double_push_rank() & empty
    }

    pub fn pawn_moves(&self, side: Side, moves: &mut MoveArray, empty: BitBoard) {
        let single_push_targets = self.pawn_single_push_targets(empty, side);

        let promotion_rank = side.promotion_rank();

        let promotion_targets = single_push_targets & promotion_rank;
        let non_promotion_targets = single_push_targets & !promotion_rank;

        for to in non_promotion_targets.indices() {
            let from = to.shift_backward(side);

            moves.push(Move::moved(from, to, Piece::Pawn));
        }

        for to in promotion_targets.indices() {
            let from = to.shift_backward(side);

            moves.push(Move::promoted(from, to, Piece::Pawn, Piece::Rook));
            moves.push(Move::promoted(from, to, Piece::Pawn, Piece::Knight));
            moves.push(Move::promoted(from, to, Piece::Pawn, Piece::Bishop));
            moves.push(Move::promoted(from, to, Piece::Pawn, Piece::Queen));
        }

        let double_push_targets = self.pawn_double_push_targets(empty, side);

        for to in double_push_targets.indices() {
            let from = to.shift_backward(side).shift_backward(side);
            moves.push(Move::moved(from, to, Piece::Pawn));
        }
    }

    pub fn pawn_captures(&self, side: Side, moves: &mut MoveArray) {
        let enemy = self.board[side.opponent()].all();
        let promotion_rank = side.promotion_rank();

        for from in self.board[side].pawns().indices() {
            let targets = TABLES.pawn_attacks[side as usize][usize::from(from)] & enemy;
            for to in targets.indices() {
                let captured = self.piece_at(to);
                if promotion_rank.contains(to) {
                    for pp in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
                        moves.push(Move::new(from, to, Piece::Pawn, Some(captured), Some(pp)));
                    }
                } else {
                    moves.push(Move::captured(from, to, Piece::Pawn, captured));
                }
            }
        }

        for from in self.en_passant.capturer.indices() {
            let to = self.en_passant.target.sole(); // `to` in en passant has to exist, so we can use `sole()` here
            moves.push(Move::mk_en_passant(from, to));
        }
    }

    #[inline]
    pub fn pawn_attack_targets(&self, side: Side) -> BitBoard {
        let pawns = self.board[side].pawns();
        let pawns = pawns.shift_forward(side);
        pawns.shift_east() | pawns.shift_west()
    }

    pub fn knight_targets(knights: BitBoard) -> BitBoard {
        let east = knights.shift_east();
        let west = knights.shift_west();
        // .     .
        // |     |
        // |--K--|
        // |     |
        // .     .
        let mut attacks = (east | west) << 16 | (east | west) >> 16;
        let east2 = east.shift_east();
        let west2 = west.shift_west();
        // .       .
        // |---K---|
        // .       .
        attacks |= (east2 | west2) << 8 | (east2 | west2) >> 8;
        attacks
    }

    #[inline]
    fn bit_scan_forward(bb: u64) -> u32 {
        bb.trailing_zeros()
    }

    #[inline]
    fn bit_scan_reverse(bb: u64) -> u32 {
        63 - bb.leading_zeros()
    }

    fn positive_rays(&self, direction: Direction, idx: Indice, occupied: BitBoard) -> BitBoard {
        let mut attacks = TABLES.rays[direction as usize][usize::from(idx)];
        let blocker = occupied.0 & attacks.0;
        if blocker != 0 {
            let square = Self::bit_scan_forward(blocker);
            attacks.0 ^= TABLES.rays[direction as usize][square as usize].0;
        }
        attacks
    }
    fn negative_rays(&self, direction: Direction, idx: Indice, occupied: BitBoard) -> BitBoard {
        let mut attacks: BitBoard = TABLES.rays[direction as usize][usize::from(idx)];
        let blocker = occupied.0 & attacks.0;
        if blocker != 0 {
            let square = Self::bit_scan_reverse(blocker);
            attacks.0 ^= TABLES.rays[direction as usize][square as usize].0;
        }
        attacks
    }

    fn between(from: Indice, to: Indice) -> BitBoard {
        TABLES.between[usize::from(from)][usize::from(to)]
    }

    pub fn king_moves(king: BitBoard) -> BitBoard {
        TABLES.king[usize::from(king.sole())]
    }

    pub fn rook_moves(&self, rook: Indice, occupied: BitBoard) -> BitBoard {
        let north = self.positive_rays(Direction::North, rook, occupied);
        let south = self.negative_rays(Direction::South, rook, occupied);
        let east = self.positive_rays(Direction::East, rook, occupied);
        let west = self.negative_rays(Direction::West, rook, occupied);
        BitBoard(north.0 | south.0 | east.0 | west.0)
    }
    pub fn bishop_moves(&self, bishop: Indice, occupied: BitBoard) -> BitBoard {
        let northeast = self.positive_rays(Direction::Northeast, bishop, occupied);
        let northwest = self.positive_rays(Direction::Northwest, bishop, occupied);
        let southeast = self.negative_rays(Direction::Southeast, bishop, occupied);
        let southwest = self.negative_rays(Direction::Southwest, bishop, occupied);
        BitBoard(northeast.0 | northwest.0 | southeast.0 | southwest.0)
    }
    pub fn queen_moves(&self, queen: Indice, occupied: BitBoard) -> BitBoard {
        let rook_moves = self.rook_moves(queen, occupied);
        let bishop_moves = self.bishop_moves(queen, occupied);
        BitBoard(rook_moves.0 | bishop_moves.0)
    }

    pub fn piece_at(&self, indice: Indice) -> Piece {
        let sq_bb = BitBoard(1u64 << indice.0);
        if ((self.white().pawns() | self.black().pawns()) & sq_bb).0 != 0 {
            Piece::Pawn
        } else if ((self.white().knights() | self.black().knights()) & sq_bb).0 != 0 {
            Piece::Knight
        } else if ((self.white().bishops() | self.black().bishops()) & sq_bb).0 != 0 {
            Piece::Bishop
        } else if ((self.white().rooks() | self.black().rooks()) & sq_bb).0 != 0 {
            Piece::Rook
        } else if ((self.white().queens() | self.black().queens()) & sq_bb).0 != 0 {
            Piece::Queen
        } else if ((self.white().king() | self.black().king()) & sq_bb).0 != 0 {
            Piece::King
        } else {
            unreachable!("Only call piece_at on squares that are occupied by a piece");
        }
    }

    pub fn maybe_piece_at(&self, indice: Indice) -> Option<(Piece, Side)> {
        if self.white().pawns().contains(indice) {
            Some((Piece::Pawn, Side::White))
        } else if self.black().pawns().contains(indice) {
            Some((Piece::Pawn, Side::Black))
        } else if self.white().knights().contains(indice) {
            Some((Piece::Knight, Side::White))
        } else if self.black().knights().contains(indice) {
            Some((Piece::Knight, Side::Black))
        } else if self.white().bishops().contains(indice) {
            Some((Piece::Bishop, Side::White))
        } else if self.black().bishops().contains(indice) {
            Some((Piece::Bishop, Side::Black))
        } else if self.white().rooks().contains(indice) {
            Some((Piece::Rook, Side::White))
        } else if self.black().rooks().contains(indice) {
            Some((Piece::Rook, Side::Black))
        } else if self.white().queens().contains(indice) {
            Some((Piece::Queen, Side::White))
        } else if self.black().queens().contains(indice) {
            Some((Piece::Queen, Side::Black))
        } else if self.white().king().contains(indice) {
            Some((Piece::King, Side::White))
        } else if self.black().king().contains(indice) {
            Some((Piece::King, Side::Black))
        } else {
            None
        }
    }

    pub fn attack_map(&self, side: Side, occupied: BitBoard) -> BitBoard {
        let pawns = self.board[side].pawns();
        let knights = self.board[side].knights();
        let bishops = self.board[side].bishops();
        let rooks = self.board[side].rooks();
        let queens = self.board[side].queens();
        let king = self.board[side].king();

        let pawn_attacks = match side {
            Side::White => pawns.shift_northwest() | pawns.shift_northeast(),
            Side::Black => pawns.shift_southwest() | pawns.shift_southeast(),
        };

        let knight_attacks = Self::knight_targets(knights);
        let bishop_attacks = bishops
            .indices()
            .fold(BitBoard(0), |acc, b| acc | self.bishop_moves(b, occupied));
        let rook_attacks = rooks
            .indices()
            .fold(BitBoard(0), |acc, r| acc | self.rook_moves(r, occupied));
        let queen_attacks = queens
            .indices()
            .fold(BitBoard(0), |acc, q| acc | self.queen_moves(q, occupied));
        let king_attacks = Self::king_moves(king);

        pawn_attacks | knight_attacks | bishop_attacks | rook_attacks | queen_attacks | king_attacks
    }

    #[instrument(skip(self))]
    pub fn checks(&self, side: Side) -> (BitBoard, BitBoard, BitBoard) {
        let king = self.board[side].king();
        let pieces = self.board[side].all();
        let opp_pieces = self.board[side.opponent()].all();
        let opp_knights = self.board[side.opponent()].knights();
        let opp_bishops = self.board[side.opponent()].bishops();
        let opp_rooks = self.board[side.opponent()].rooks();
        let opp_queens = self.board[side.opponent()].queens();

        let king_idx = king.sole();

        // Leaper checks: knights, and pawns via symmetry (the squares an enemy
        // pawn checks our king from = our own pawn-attack pattern from the king).
        let opp_pawns = self.board[side.opponent()].pawns();
        let mut checkers = (TABLES.knight[usize::from(king_idx)] & opp_knights)
            | (TABLES.pawn_attacks[side as usize][usize::from(king_idx)] & opp_pawns);
        let mut check_span = BitBoard(0);
        let mut blockers = BitBoard(0);

        let mut snipers = BitBoard(0);

        let orth = TABLES.rays[Direction::North as usize][usize::from(king_idx)]
            | TABLES.rays[Direction::South as usize][usize::from(king_idx)]
            | TABLES.rays[Direction::East as usize][usize::from(king_idx)]
            | TABLES.rays[Direction::West as usize][usize::from(king_idx)];
        snipers |= orth & (opp_rooks | opp_queens);

        let diag = TABLES.rays[Direction::Northeast as usize][usize::from(king_idx)]
            | TABLES.rays[Direction::Northwest as usize][usize::from(king_idx)]
            | TABLES.rays[Direction::Southeast as usize][usize::from(king_idx)]
            | TABLES.rays[Direction::Southwest as usize][usize::from(king_idx)];
        snipers |= diag & (opp_bishops | opp_queens);

        for sniper in snipers.indices() {
            let seg = Board::between(king_idx, sniper);
            let b = seg & (pieces | opp_pieces);
            if b.is_empty() {
                checkers |= sniper.into();
                check_span |= seg;
            } else if b.count() == 1 {
                blockers |= b;
            }
        }
        let pinned = blockers & pieces;

        (checkers, check_span, pinned)
    }

    pub fn in_check(&self) -> bool {
        let (checkers, _, _) = self.checks(self.side);
        !checkers.is_empty()
    }

    #[instrument(skip(self))]
    pub fn generate_all_moves(&self) -> MoveArray {
        let mut moves = MoveArray::new();
        let side = self.side;
        let empty = self.empty_squares();

        self.pawn_moves(side, &mut moves, empty);
        self.pawn_captures(side, &mut moves);

        let opp_pieces = self.board[side.opponent()].all();
        let pieces = self.board[side].all();
        // Full occupancy with our king removed: sliders must see "through" the
        // king's current square so retreating along a check ray is detected.
        let occ_no_king = (pieces | opp_pieces) & !self.board[side].king();
        let all_occ = pieces | opp_pieces;

        let knights = self.board[side].knights();

        for knight in knights.indices() {
            let all_targets = TABLES.knight[usize::from(knight)];
            let move_targets = all_targets & empty;

            for to in move_targets.indices() {
                moves.push(Move::moved(knight, to, Piece::Knight));
            }
            for to in (all_targets & opp_pieces).indices() {
                let captured_piece = self.piece_at(to);
                moves.push(Move::captured(knight, to, Piece::Knight, captured_piece));
            }
        }

        let bishops = self.board[side].bishops();

        for bishop in bishops.indices() {
            let all_targets = self.bishop_moves(bishop, all_occ);
            let move_targets = all_targets & empty;

            for to in move_targets.indices() {
                moves.push(Move::moved(bishop, to, Piece::Bishop));
            }

            for to in (all_targets & opp_pieces).indices() {
                let captured_piece = self.piece_at(to);
                moves.push(Move::captured(bishop, to, Piece::Bishop, captured_piece));
            }
        }

        let rooks = self.board[side].rooks();
        for rook in rooks.indices() {
            let all_targets = self.rook_moves(rook, all_occ);
            let move_targets = all_targets & empty;

            for to in move_targets.indices() {
                moves.push(Move::moved(rook, to, Piece::Rook));
            }

            for to in (all_targets & opp_pieces).indices() {
                let captured_piece = self.piece_at(to);
                moves.push(Move::captured(rook, to, Piece::Rook, captured_piece));
            }
        }

        let queens = self.board[side].queens();

        for queen in queens.indices() {
            let all_targets = self.queen_moves(queen, all_occ);
            let move_targets = all_targets & empty;

            for to in move_targets.indices() {
                moves.push(Move::moved(queen, to, Piece::Queen));
            }

            for to in (all_targets & opp_pieces).indices() {
                let captured_piece = self.piece_at(to);
                moves.push(Move::captured(queen, to, Piece::Queen, captured_piece));
            }
        }

        let king = self.board[side].king().sole();

        let all_targets = TABLES.king[usize::from(king)];
        let move_targets = all_targets & empty;

        for to in move_targets.indices() {
            moves.push(Move::moved(king, to, Piece::King));
        }

        for to in (all_targets & opp_pieces).indices() {
            let captured_piece = self.piece_at(to);
            moves.push(Move::captured(king, to, Piece::King, captured_piece));
        }

        let attacks = self.attack_map(side.opponent(), occ_no_king);

        // Castle
        let back_rank = side.opponent().promotion_rank(); // our own back rank

        // Short (kingside): f,g empty; e,f,g not attacked.
        let short_empty = (BitBoard::FILE_F | BitBoard::FILE_G) & back_rank;
        let short_safe = (BitBoard::FILE_E | BitBoard::FILE_F | BitBoard::FILE_G) & back_rank;
        if self.short_castle_available[side as usize]
            && (all_occ & short_empty).is_empty()
            && (attacks & short_safe).is_empty()
        {
            moves.push(Move::moved(
                king,
                (back_rank & BitBoard::FILE_G).sole(),
                Piece::King,
            ));
        }

        // Long (queenside): b,c,d empty; c,d,e not attacked (b may be attacked).
        let long_empty = (BitBoard::FILE_B | BitBoard::FILE_C | BitBoard::FILE_D) & back_rank;
        let long_safe = (BitBoard::FILE_C | BitBoard::FILE_D | BitBoard::FILE_E) & back_rank;
        if self.long_castle_available[side as usize]
            && (all_occ & long_empty).is_empty()
            && (attacks & long_safe).is_empty()
        {
            moves.push(Move::moved(
                king,
                (back_rank & BitBoard::FILE_C).sole(),
                Piece::King,
            ));
        }

        tracing::debug!("Board state:");
        tracing::debug!("{self}");
        tracing::debug!("Generated Moves:");
        tracing::debug!(
            "\t{}",
            moves
                .iter()
                .map(|mv| format!("{mv:?}"))
                .collect::<Vec<_>>()
                .join("\n\t")
        );

        let (checkers, check_span, pinned) = self.checks(side);
        tracing::debug!("Check Sources: {checkers:?}");
        tracing::debug!("Pinned Pieces: {pinned:?}");
        let targets = match checkers.count() {
            0 => BitBoard::FULL,
            1 => check_span | checkers,
            _ => BitBoard::EMPTY,
        };
        let legal = |mv: &Move| {
            if mv.piece_moved() == Piece::King {
                !attacks.contains(mv.to())
            } else if mv.en_passant() {
                let from_bb = BitBoard::from(mv.from());
                let to_bb = BitBoard::from(mv.to());
                // The victim sits one step BEHIND the capture square from the
                // mover's perspective, i.e. one step in the opponent's forward.
                let victim_bb = BitBoard::from(mv.to().shift_forward(side.opponent()));

                // Ep must still resolve any existing check: capture the checking pawn,
                // or (rarely) land on the checking ray as a block.
                let resolves = checkers.is_empty()
                                    || checkers == victim_bb          // the victim is the sole checker
                                    || targets.contains(mv.to()); // or `to` interposes on the span

                // Discovered exposure: vacating two squares can only reveal sliders
                // (leaper attacks are occupancy-independent, and removal never adds them).
                let occ2 = (all_occ ^ from_bb ^ victim_bb) | to_bb;
                let ksq = self.board[side].king().sole();

                resolves
                    && (self.rook_moves(ksq, occ2) & self.board[side.opponent()].straight())
                        .is_empty()
                    && (self.bishop_moves(ksq, occ2) & self.board[side.opponent()].diagonals())
                        .is_empty()
            } else {
                targets.contains(mv.to())
                    && (!pinned.contains(mv.from())
                        || TABLES.line[king.0 as usize][mv.from().0 as usize].contains(mv.to()))
            }
        };

        for mv in moves.iter() {
            tracing::trace!("Move: {mv:?}");
            tracing::trace!("\tDirection: {:?}", mv.direction());
            tracing::trace!("\tLine: {:?}", mv.direction().map(Line::from));
        }

        moves.retain(|mv| legal(mv));

        tracing::trace!("Remaining Moves:");
        tracing::trace!(
            "\t{}",
            moves
                .iter()
                .map(|mv| format!("{mv:?}"))
                .collect::<Vec<_>>()
                .join("\n\t")
        );

        moves
    }

    #[inline]
    fn add_piece(&mut self, side: Side, piece: Piece, square: Indice) {
        let sq_bb = BitBoard::from(square);
        self.board[side][piece] ^= sq_bb;
        self.hash ^= ZOBRIST.piece_hash(side, piece, square);
        self.psqt[side as usize] += eval::PIECE_VALUES[piece as usize]
            + eval::PSQT[side as usize][piece as usize][square.0 as usize];
    }

    #[inline]
    fn remove_piece(&mut self, side: Side, piece: Piece, square: Indice) {
        let sq_bb = BitBoard::from(square);
        self.board[side][piece] ^= sq_bb;
        self.hash ^= ZOBRIST.piece_hash(side, piece, square);
        self.psqt[side as usize] -= eval::PIECE_VALUES[piece as usize]
            + eval::PSQT[side as usize][piece as usize][square.0 as usize];
    }

    pub fn make_move(&mut self, mv: Move) {
        tracing::debug!("Making move: {mv:?}");
        debug_assert!(mv.to().0 < 64, "mv.to out of range");
        debug_assert!(mv.from().0 < 64, "mv.from out of range");

        let side = self.side;
        let pieces = self.board[side].all();
        let opp_pieces = self.board[side.opponent()].all();

        self.halfmove_clock += 1;

        let from_sq = BitBoard::from(mv.from());
        debug_assert!(
            !(pieces & from_sq).is_empty(),
            "No piece at from square {from_sq:?}"
        );

        let to_sq = BitBoard::from(mv.to());
        debug_assert!(
            (pieces & to_sq).is_empty(),
            "Cannot move to a square occupied by own piece {to_sq:?}"
        );

        let is_capture = !(opp_pieces & to_sq).is_empty();
        debug_assert!(
            !is_capture || mv.piece_captured().is_some(),
            "Capture move must specify captured piece"
        );

        let promotion_rank = side.promotion_rank();

        let pawns = self.board[side].pawns();

        let is_promotion = !(promotion_rank & to_sq).is_empty() && !(pawns & from_sq).is_empty();
        debug_assert!(
            !is_promotion || mv.promotion_piece().is_some(),
            "Promotion move must specify promotion piece"
        );

        if is_capture {
            let Some(piece) = mv.piece_captured() else {
                unreachable!("Capture move must specify captured piece");
            };

            self.remove_piece(side.opponent(), piece, mv.to());

            self.halfmove_clock = 0; // reset halfmove clock on capture
        }

        let own_back = side.opponent().promotion_rank(); // our own back rank
        let opp_back = side.promotion_rank(); // opponent's back rank

        let state_hash = ZOBRIST.state_hash(self);

        // If the rook isn't at the corner, we can no longer castle on that side.
        self.short_castle_available[side as usize] &=
            !(own_back & BitBoard::FILE_H).contains(mv.from());
        self.long_castle_available[side as usize] &=
            !(own_back & BitBoard::FILE_A).contains(mv.from());

        // If we move into the opponent's rook corner, they can no longer castle on that side.
        self.short_castle_available[side.opponent() as usize] &=
            !(opp_back & BitBoard::FILE_H).contains(mv.to());
        self.long_castle_available[side.opponent() as usize] &=
            !(opp_back & BitBoard::FILE_A).contains(mv.to());

        let piece = mv.piece_moved();

        // Remove the piece from the from square
        self.remove_piece(side, piece, mv.from());
        // Add the piece to the to square
        self.add_piece(side, piece, mv.to());

        // En passant is only available for the single move after a double push;
        // clear any stale state, then re-set it below if this move is a double push.
        self.en_passant = EnPassant {
            capturer: BitBoard(0),
            target: BitBoard(0),
        };

        match piece {
            Piece::Pawn => {
                if from_sq.shift_forward(side).shift_forward(side) == to_sq {
                    self.en_passant.capturer = (to_sq.shift_east() | to_sq.shift_west())
                        & self.board[side.opponent()].pawns();
                    // The capture target is the square the pawn skipped over.
                    self.en_passant.target = to_sq.shift_forward(side.opponent());
                    tracing::debug!(
                        "En passant available: from\n{:?}\nto\n{:?}",
                        self.en_passant.capturer,
                        self.en_passant.target
                    );
                }
                self.halfmove_clock = 0; // reset halfmove clock on pawn move
            }
            Piece::King => {
                // Castling: the generic code above already moved the king; relocate the rook.
                if from_sq.shift_west().shift_west() == to_sq {
                    // O-O-O: rook a-file -> d-file
                    self.remove_piece(side, Rook, (own_back & BitBoard::FILE_A).sole());
                    self.add_piece(side, Rook, (own_back & BitBoard::FILE_D).sole());
                } else if from_sq.shift_east().shift_east() == to_sq {
                    // O-O: rook h-file -> f-file
                    self.remove_piece(side, Rook, (own_back & BitBoard::FILE_H).sole());
                    self.add_piece(side, Rook, (own_back & BitBoard::FILE_F).sole());
                }
                self.long_castle_available[side as usize] = false;
                self.short_castle_available[side as usize] = false;
            }
            _ => {}
        }

        if is_promotion {
            self.remove_piece(side, Piece::Pawn, mv.to());

            let Some(piece) = mv.promotion_piece() else {
                panic!("Promotion move must specify promotion piece");
            };

            debug_assert!(
                piece != Piece::Pawn && piece != Piece::King,
                "Promotion piece must be Knight, Bishop, Rook, or Queen"
            );
            self.add_piece(side, piece, mv.to());
        }

        if mv.en_passant() {
            // The captured pawn sits one step behind the capture square,
            // i.e. one step in the opponent's forward direction.
            let captured_sq = to_sq.shift_forward(side.opponent());
            debug_assert!(
                !(self.board[side.opponent()].pawns() & captured_sq).is_empty(),
                "En passant capture must have a pawn to capture"
            );
            self.remove_piece(side.opponent(), Piece::Pawn, captured_sq.sole());
        }

        self.fullmove_number += if side == Side::Black { 1 } else { 0 };

        self.switch_side();

        self.hash ^= state_hash ^ ZOBRIST.state_hash(self);

        debug_assert_eq!(
            self.hash,
            ZOBRIST.hash_from_scratch(self),
            "incremental hash drifted"
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Piece {
    Pawn = Piece::PAWN,
    Knight = Piece::KNIGHT,
    Bishop = Piece::BISHOP,
    Rook = Piece::ROOK,
    Queen = Piece::QUEEN,
    King = Piece::KING,
}

impl Piece {
    pub const PAWN: u8 = 0;
    pub const KNIGHT: u8 = 1;
    pub const BISHOP: u8 = 2;
    pub const ROOK: u8 = 3;
    pub const QUEEN: u8 = 4;
    pub const KING: u8 = 5;
    pub const NONE: u8 = 6;
}

impl Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Piece::Pawn => "Pawn",
            Piece::Knight => "Knight",
            Piece::Bishop => "Bishop",
            Piece::Rook => "Rook",
            Piece::Queen => "Queen",
            Piece::King => "King",
        };
        write!(f, "{}", s)
    }
}

#[cfg(test)]
mod move_serde_tests {
    use super::*;

    #[test]
    fn test_move_serialization() {
        let from = Indice(12);
        let to = Indice(28);
        let piece_moved = Piece::Pawn;
        let piece_captured = None;
        let promotion_piece = None;

        let mv = Move::new(from, to, piece_moved, piece_captured, promotion_piece);
        assert_eq!(mv.from(), from);
        assert_eq!(mv.to(), to);
        assert_eq!(mv.piece_moved(), piece_moved);
        assert_eq!(mv.piece_captured(), piece_captured);
        assert_eq!(mv.promotion_piece(), promotion_piece);
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Side {
    White = 0,
    Black = 1,
}
impl Side {
    #[inline]
    pub fn opponent(self) -> Side {
        unsafe { std::mem::transmute(self as u8 ^ 1u8) }
    }

    #[inline]
    // rank8
    pub fn promotion_rank(self) -> BitBoard {
        match self {
            Side::White => BitBoard::RANK_8,
            Side::Black => BitBoard::RANK_1,
        }
    }

    #[inline]
    // rank2
    pub fn pawn_rank(self) -> BitBoard {
        match self {
            Side::White => BitBoard::RANK_2,
            Side::Black => BitBoard::RANK_7,
        }
    }

    #[inline]
    // rank3
    pub fn pawn_single_push_rank(self) -> BitBoard {
        match self {
            Side::White => BitBoard::RANK_3,
            Side::Black => BitBoard::RANK_6,
        }
    }

    #[inline]
    // rank4
    pub fn pawn_double_push_rank(self) -> BitBoard {
        match self {
            Side::White => BitBoard::RANK_4,
            Side::Black => BitBoard::RANK_5,
        }
    }
}

impl Board {
    #[inline]
    pub fn king_square(&self, side: Side) -> u32 {
        let bb = self.board[side].king().0;
        debug_assert!(bb != 0);
        bb.trailing_zeros()
    }

    #[inline]
    pub fn own_pieces(&self, side: Side) -> BitBoard {
        self.board[side].all()
    }
    #[inline]
    pub fn opp_pieces(&self, side: Side) -> BitBoard {
        self.board[side.opponent()].all()
    }
}

#[derive(Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum File {
    A = 0,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

impl File {
    pub const ALL: [File; 8] = [
        File::A,
        File::B,
        File::C,
        File::D,
        File::E,
        File::F,
        File::G,
        File::H,
    ];

    #[inline]
    pub fn new(file: u8) -> Option<File> {
        if file < 8 {
            Some(unsafe { std::mem::transmute::<u8, File>(file) })
        } else {
            None
        }
    }
}

impl Display for File {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            File::A => write!(f, "a"),
            File::B => write!(f, "b"),
            File::C => write!(f, "c"),
            File::D => write!(f, "d"),
            File::E => write!(f, "e"),
            File::F => write!(f, "f"),
            File::G => write!(f, "g"),
            File::H => write!(f, "h"),
        }
    }
}

impl From<File> for char {
    fn from(file: File) -> char {
        match file {
            File::A => 'a',
            File::B => 'b',
            File::C => 'c',
            File::D => 'd',
            File::E => 'e',
            File::F => 'f',
            File::G => 'g',
            File::H => 'h',
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum Rank {
    R1 = 0,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    R8,
}

impl Rank {
    pub const ALL: [Rank; 8] = [
        Rank::R1,
        Rank::R2,
        Rank::R3,
        Rank::R4,
        Rank::R5,
        Rank::R6,
        Rank::R7,
        Rank::R8,
    ];

    #[inline]
    pub fn new(rank: u8) -> Option<Rank> {
        if rank < 8 {
            Some(unsafe { std::mem::transmute::<u8, Rank>(rank) })
        } else {
            None
        }
    }
}

impl Display for Rank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", (*self as u8 + b'1') as char)
    }
}

impl From<Rank> for char {
    fn from(rank: Rank) -> char {
        (rank as u8 + b'1') as char
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Square {
    A1 = 0,
    B1,
    C1,
    D1,
    E1,
    F1,
    G1,
    H1,
    A2,
    B2,
    C2,
    D2,
    E2,
    F2,
    G2,
    H2,
    A3,
    B3,
    C3,
    D3,
    E3,
    F3,
    G3,
    H3,
    A4,
    B4,
    C4,
    D4,
    E4,
    F4,
    G4,
    H4,
    A5,
    B5,
    C5,
    D5,
    E5,
    F5,
    G5,
    H5,
    A6,
    B6,
    C6,
    D6,
    E6,
    F6,
    G6,
    H6,
    A7,
    B7,
    C7,
    D7,
    E7,
    F7,
    G7,
    H7,
    A8,
    B8,
    C8,
    D8,
    E8,
    F8,
    G8,
    H8,
}

impl Square {
    pub const ALL: [Square; 64] = {
        use Square::*;
        [
            A1, B1, C1, D1, E1, F1, G1, H1, A2, B2, C2, D2, E2, F2, G2, H2, A3, B3, C3, D3, E3, F3,
            G3, H3, A4, B4, C4, D4, E4, F4, G4, H4, A5, B5, C5, D5, E5, F5, G5, H5, A6, B6, C6, D6,
            E6, F6, G6, H6, A7, B7, C7, D7, E7, F7, G7, H7, A8, B8, C8, D8, E8, F8, G8, H8,
        ]
    };

    #[inline]
    pub const fn from_index(n: u8) -> Option<Square> {
        if n < 64 {
            Some(Self::ALL[n as usize])
        } else {
            None
        }
    }

    #[inline]
    pub const fn file(self) -> File {
        File::ALL[(self as u8 % 8) as usize]
    }

    #[inline]
    pub const fn rank(self) -> Rank {
        Rank::ALL[(self as u8 / 8) as usize]
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.file(), self.rank())
    }
}

impl From<Indice> for Square {
    fn from(idx: Indice) -> Square {
        Square::from_index(idx.0).unwrap()
    }
}

impl From<Square> for Indice {
    fn from(square: Square) -> Indice {
        Indice(square as u8)
    }
}

impl Square {
    #[inline]
    pub fn new(file: File, rank: Rank) -> Square {
        let file_idx = file as u8;
        let rank_idx = rank as u8;
        let square_index = rank_idx * 8 + file_idx;
        Self::ALL[square_index as usize]
    }

    // TODO: Check efficiency
    pub fn shift_north(&self) -> Square {
        Square::new(
            self.file(),
            match self.rank() {
                Rank::R1 | Rank::R2 | Rank::R3 | Rank::R4 | Rank::R5 | Rank::R6 | Rank::R7 => unsafe {
                    std::mem::transmute::<u8, Rank>(self.rank() as u8 + 1)
                },
                Rank::R8 => panic!("Cannot shift north from rank 8"),
            },
        )
    }
    // TODO: Check efficiency
    pub fn shift_south(&self) -> Square {
        Square::new(
            self.file(),
            match self.rank() {
                Rank::R1 => panic!("Cannot shift south from rank 1"),
                Rank::R2 | Rank::R3 | Rank::R4 | Rank::R5 | Rank::R6 | Rank::R7 | Rank::R8 => unsafe {
                    std::mem::transmute::<u8, Rank>(self.rank() as u8 - 1)
                },
            },
        )
    }
}

impl TryFrom<&str> for Square {
    type Error = ();
    fn try_from(s: &str) -> Result<Square, ()> {
        let bytes = s.as_bytes();
        // todo: remove explicit match
        let file = match bytes[0] as char {
            'a' | 'A' => File::A,
            'b' | 'B' => File::B,
            'c' | 'C' => File::C,
            'd' | 'D' => File::D,
            'e' | 'E' => File::E,
            'f' | 'F' => File::F,
            'g' | 'G' => File::G,
            'h' | 'H' => File::H,
            _ => return Err(()),
        };
        let rank = match bytes[1] as char {
            '1' => Rank::R1,
            '2' => Rank::R2,
            '3' => Rank::R3,
            '4' => Rank::R4,
            '5' => Rank::R5,
            '6' => Rank::R6,
            '7' => Rank::R7,
            '8' => Rank::R8,
            _ => return Err(()),
        };
        Ok(Square::new(file, rank))
    }
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;
            for file in 0..8 {
                let index = rank * 8 + file;
                let mask = BitBoard(1u64 << index);
                let piece = if (self.white().pawns() & mask) != BitBoard(0) {
                    'P'
                } else if (self.black().pawns() & mask) != BitBoard(0) {
                    'p'
                } else if (self.white().knights() & mask) != BitBoard(0) {
                    'N'
                } else if (self.black().knights() & mask) != BitBoard(0) {
                    'n'
                } else if (self.white().bishops() & mask) != BitBoard(0) {
                    'B'
                } else if (self.black().bishops() & mask) != BitBoard(0) {
                    'b'
                } else if (self.white().rooks() & mask) != BitBoard(0) {
                    'R'
                } else if (self.black().rooks() & mask) != BitBoard(0) {
                    'r'
                } else if (self.white().queens() & mask) != BitBoard(0) {
                    'Q'
                } else if (self.black().queens() & mask) != BitBoard(0) {
                    'q'
                } else if (self.white().king() & mask) != BitBoard(0) {
                    'K'
                } else if (self.black().king() & mask) != BitBoard(0) {
                    'k'
                } else {
                    '.'
                };
                write!(f, "{} ", piece)?;
            }
            writeln!(f)?;
        }
        writeln!(f, "  a b c d e f g h")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_board_display() {
        let board = Board::initial();
        let expected = "\
8 r n b q k b n r 
7 p p p p p p p p 
6 . . . . . . . . 
5 . . . . . . . . 
4 . . . . . . . . 
3 . . . . . . . . 
2 P P P P P P P P 
1 R N B Q K B N R 
  a b c d e f g h
";
        assert_eq!(format!("{}", board), expected);
    }

    #[test]
    fn square_indice_roundtrip() {
        for i in 0..64u8 {
            let idx = Indice(i);
            assert_eq!(Indice::from(Square::from(idx)), idx);
        }
        assert_eq!(Indice::from(Square::B1), Indice(1)); // pins the convention itself
    }
}

#[cfg(test)]
mod move_tests {
    use super::*;
    use crate::board::Square::*;
    use crate::{board::Piece::Pawn, tables::TABLES};

    #[test]
    fn test_wpawn_push_targets() {
        let mut board = Board::empty();
        board.white_mut()[Pawn] = vec![E2].into();
        let empty = board.empty_squares();
        let targets = board.pawn_single_push_targets(empty, Side::White)
            | board.pawn_double_push_targets(empty, Side::White);
        let expected_targets: BitBoard = vec![E3, E4].into();
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_bpawn_push_targets() {
        let mut board = Board::empty();
        board.black_mut()[Pawn] = vec![D7].into();
        let empty = board.empty_squares();
        let targets = board.pawn_single_push_targets(empty, Side::Black)
            | board.pawn_double_push_targets(empty, Side::Black);
        let expected_targets: BitBoard = vec![D6, D5].into();
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_wpawn_push_blocked() {
        let mut board = Board::empty();

        board.white_mut()[Pawn] = vec![Square::E2].into();
        board.black_mut()[Pawn] = vec![Square::E3].into();

        let empty = board.empty_squares();
        let targets = board.pawn_single_push_targets(empty, Side::White)
            | board.pawn_double_push_targets(empty, Side::White);
        let expected_targets: BitBoard = BitBoard(0);
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_many_wbpawn_push_targets() {
        let mut board = Board::empty();

        board.white_mut()[Pawn] = vec![Square::A2, Square::B2, Square::C2, Square::D2].into();
        board.black_mut()[Pawn] = vec![Square::C7, Square::D7, Square::E7, Square::F7].into();

        let empty = board.empty_squares();
        let targets = board.pawn_single_push_targets(empty, Side::White)
            | board.pawn_double_push_targets(empty, Side::White);
        let expected_targets: BitBoard = vec![
            Square::A3,
            Square::A4,
            Square::B3,
            Square::B4,
            Square::C3,
            Square::C4,
            Square::D3,
            Square::D4,
        ]
        .into();
        assert_eq!(targets.0, expected_targets.0);
        let targets = board.pawn_single_push_targets(empty, Side::Black)
            | board.pawn_double_push_targets(empty, Side::Black);
        let expected_targets: BitBoard = vec![
            Square::C6,
            Square::C5,
            Square::D6,
            Square::D5,
            Square::E6,
            Square::E5,
            Square::F6,
            Square::F5,
        ]
        .into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_wpawn_attack_targets() {
        let mut board = Board::empty();
        board.white_mut()[Pawn] = vec![Square::D4].into();
        let targets = board.pawn_attack_targets(Side::White);
        let expected_targets: BitBoard = vec![Square::C5, Square::E5].into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_bpawn_attack_targets() {
        let mut board = Board::empty();
        board.black_mut()[Pawn] = vec![Square::E5].into();
        let targets = board.pawn_attack_targets(Side::Black);
        let expected_targets: BitBoard = vec![Square::D4, Square::F4].into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_knight_attacks() {
        let knights: BitBoard = vec![Square::D4].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![
            Square::C6,
            Square::E6,
            Square::B5,
            Square::F5,
            Square::B3,
            Square::F3,
            Square::C2,
            Square::E2,
        ]
        .into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_knight_attacks_edge() {
        let knights: BitBoard = vec![Square::A1].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![Square::B3, Square::C2].into();
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_knight_attacks_corner() {
        let knights: BitBoard = vec![Square::H8].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![Square::G6, Square::F7].into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_knight_attacks_multiple() {
        let knights: BitBoard = vec![Square::B1, Square::G1].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![
            Square::A3,
            Square::C3,
            Square::D2,
            Square::E2,
            Square::F3,
            Square::H3,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }
    #[test]
    fn test_overlapping_knight_attacks() {
        let knights: BitBoard = vec![Square::C4, Square::E4].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![
            Square::B6,
            Square::D6,
            Square::F6,
            Square::G5,
            Square::G3,
            Square::A5,
            Square::A3,
            Square::C5,
            Square::C3,
            Square::E5,
            Square::E3,
            Square::F2,
            Square::D2,
            Square::B2,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_north() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.positive_rays(Direction::North, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard =
            vec![Square::D5, Square::D6, Square::D7, Square::D8].into();
        assert_eq!(targets, expected_targets);
    }
    #[test]
    fn test_ray_south() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.negative_rays(Direction::South, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard = vec![Square::D3, Square::D2, Square::D1].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_east() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.positive_rays(Direction::East, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard =
            vec![Square::E4, Square::F4, Square::G4, Square::H4].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_west() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.negative_rays(Direction::West, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard = vec![Square::C4, Square::B4, Square::A4].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_northeast() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.positive_rays(Direction::Northeast, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard =
            vec![Square::E5, Square::F6, Square::G7, Square::H8].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_northwest() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.positive_rays(Direction::Northwest, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard = vec![Square::C5, Square::B6, Square::A7].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_southeast() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.negative_rays(Direction::Southeast, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard = vec![Square::E3, Square::F2, Square::G1].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_southwest() {
        let board = Board::empty();
        let square: Square = Square::D4;
        let targets = board.negative_rays(Direction::Southwest, square.into(), BitBoard::EMPTY);
        let expected_targets: BitBoard = vec![Square::C3, Square::B2, Square::A1].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_blocked() {
        let mut board = Board::empty();
        board.white_mut()[Pawn] = vec![Square::D6].into();
        let square: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.positive_rays(Direction::North, square.into(), occ);
        let expected_targets: BitBoard = vec![Square::D5, Square::D6].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_blocked_multiple() {
        let mut board = Board::empty();
        board.white_mut()[Pawn] = vec![Square::D6, Square::F4].into();
        let square: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets_north = board.positive_rays(Direction::North, square.into(), occ);
        let expected_targets_north: BitBoard = vec![Square::D5, Square::D6].into();
        assert_eq!(targets_north, expected_targets_north);
        let targets_east = board.positive_rays(Direction::East, square.into(), occ);
        let expected_targets_east: BitBoard = vec![Square::E4, Square::F4].into();
        assert_eq!(targets_east, expected_targets_east);
    }

    #[test]
    fn test_ray_west_blocked() {
        let mut board = Board::empty();
        board.white_mut()[Pawn] = vec![Square::B4].into(); // blocker to the West
        let src: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.negative_rays(Direction::West, src.into(), occ);
        let expected: BitBoard = vec![Square::C4, Square::B4].into();
        assert_eq!(targets, expected);
    }

    #[test]
    fn test_ray_south_blocked() {
        let mut board = Board::empty();
        board.white_mut()[Pawn] = vec![Square::D2].into(); // blocker to the South
        let src: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.negative_rays(Direction::South, src.into(), occ);
        let expected: BitBoard = vec![Square::D3, Square::D2].into();
        assert_eq!(targets, expected);
    }

    #[test]
    fn test_king_moves() {
        let mut board = Board::empty();
        board.white_mut()[Piece::King] = vec![Square::D4].into();
        let targets: BitBoard = TABLES.king[usize::from(board.white().king().sole())];
        let expected_targets: BitBoard = vec![
            Square::C4,
            Square::E4,
            Square::D5,
            Square::D3,
            Square::C5,
            Square::E5,
            Square::C3,
            Square::E3,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_king_moves_edge() {
        let mut board = Board::empty();
        board.white_mut()[Piece::King] = vec![Square::A1].into();
        let targets: BitBoard = TABLES.king[usize::from(board.white().king().sole())];
        let expected_targets: BitBoard = vec![Square::A2, Square::B1, Square::B2].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_king_moves_corner() {
        let mut board = Board::empty();
        board.white_mut()[Piece::King] = vec![Square::H8].into();
        let targets: BitBoard = TABLES.king[usize::from(board.white().king().sole())];
        let expected_targets: BitBoard = vec![Square::H7, Square::G8, Square::G7].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_rook_moves() {
        let mut board = Board::empty();
        board.white_mut()[Piece::Rook] = vec![Square::D4].into();
        let d4: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.rook_moves(d4.into(), occ);
        let expected_targets: BitBoard = vec![
            Square::D5,
            Square::D6,
            Square::D7,
            Square::D8,
            Square::D3,
            Square::D2,
            Square::D1,
            Square::E4,
            Square::F4,
            Square::G4,
            Square::H4,
            Square::C4,
            Square::B4,
            Square::A4,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }
    #[test]
    fn test_rook_move_blocked() {
        let mut board = Board::empty();
        board.white_mut()[Piece::Rook] = vec![Square::D4].into();
        board.black_mut()[Pawn] = vec![Square::D6, Square::F4].into();
        let d4: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.rook_moves(d4.into(), occ);
        let expected_targets: BitBoard = vec![
            Square::D5,
            Square::D6,
            Square::D3,
            Square::D2,
            Square::D1,
            Square::E4,
            Square::F4,
            Square::C4,
            Square::B4,
            Square::A4,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_bishop_moves() {
        let mut board = Board::empty();
        board.white_mut()[Piece::Bishop] = vec![Square::D4].into();
        let d4: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.bishop_moves(d4.into(), occ);
        let expected_targets: BitBoard = vec![
            Square::E5,
            Square::F6,
            Square::G7,
            Square::H8,
            Square::C5,
            Square::B6,
            Square::A7,
            Square::E3,
            Square::F2,
            Square::G1,
            Square::C3,
            Square::B2,
            Square::A1,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_bishop_move_blocked() {
        let mut board = Board::empty();
        board.white_mut()[Piece::Bishop] = vec![Square::D4].into();
        board.black_mut()[Pawn] = vec![Square::F6, Square::B6].into();
        let d4: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.bishop_moves(d4.into(), occ);
        let expected_targets: BitBoard = vec![
            Square::E5,
            Square::F6,
            Square::C5,
            Square::B6,
            Square::E3,
            Square::F2,
            Square::G1,
            Square::C3,
            Square::B2,
            Square::A1,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_queen_moves() {
        let mut board = Board::empty();
        board.white_mut()[Piece::Queen] = vec![Square::D4].into();
        let d4: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.queen_moves(d4.into(), occ);
        let expected_targets: BitBoard = vec![
            // Rook moves
            Square::D5,
            Square::D6,
            Square::D7,
            Square::D8,
            Square::D3,
            Square::D2,
            Square::D1,
            Square::E4,
            Square::F4,
            Square::G4,
            Square::H4,
            Square::C4,
            Square::B4,
            Square::A4,
            // Bishop moves
            Square::E5,
            Square::F6,
            Square::G7,
            Square::H8,
            Square::C5,
            Square::B6,
            Square::A7,
            Square::E3,
            Square::F2,
            Square::G1,
            Square::C3,
            Square::B2,
            Square::A1,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_queen_move_blocked() {
        let mut board = Board::empty();
        board.white_mut()[Piece::Queen] = vec![Square::D4].into();
        board.black_mut()[Pawn] = vec![Square::D6, Square::F4, Square::B6].into();
        let d4: Square = Square::D4;
        let occ = !board.empty_squares();
        let targets = board.queen_moves(d4.into(), occ);
        let expected_targets: BitBoard = vec![
            // Rook moves
            Square::D5,
            Square::D6,
            Square::D3,
            Square::D2,
            Square::D1,
            Square::E4,
            Square::F4,
            Square::C4,
            Square::B4,
            Square::A4,
            // Bishop moves
            Square::E5,
            Square::F6,
            Square::C5,
            Square::B6,
            Square::E3,
            Square::F2,
            Square::G1,
            Square::C3,
            Square::B2,
            Square::A1,
            Square::G7,
            Square::H8,
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_pawn_capture() {
        let mut board = Board::empty();
        board.white_mut()[Pawn] = vec![Square::E4].into();
        board.black_mut()[Pawn] = vec![Square::D5].into();
        let mut moves = MoveArray::new();
        board.pawn_captures(Side::White, &mut moves);

        assert_eq!(
            *moves.iter().next().unwrap(),
            Move::captured(
                Square::E4.into(),
                Square::D5.into(),
                Piece::Pawn,
                Piece::Pawn,
            )
        );
    }
}

#[cfg(test)]
mod pgn_tests {
    use std::io::Read as _;

    use crate::{
        board::{Board, Indice},
        pgn::parse_pgn,
        trace,
    };

    #[test]
    #[ignore = "very slow test, but useful for debugging PGN parsing and move generation"]
    fn test_pgn_conformance() {
        let _trace = trace::capture();
        let mut pgn_file = std::fs::File::open("tests/data/games.pgn").unwrap();
        let mut buf = String::new();
        pgn_file.read_to_string(&mut buf).unwrap();
        let mut games = Vec::new();
        // The lichess export mixes in variant games (Atomic, Antichess, ...)
        // whose moves are illegal in standard chess; keep Standard games only.
        let mut standard = true;
        for line in buf.lines() {
            if line.starts_with("[Variant") {
                standard = line.contains("\"Standard\"");
            }
            if line.starts_with("1.") {
                if standard {
                    games.push(parse_pgn(line));
                }
                standard = true;
            }
        }

        for gr in games {
            tracing::info!("Start playing game");
            let mut board = Board::initial();

            for (mw, mb) in gr.moves {
                let white_moves = board.generate_all_moves();
                let white_move = white_moves
                    .iter()
                    .filter(|mw_| {
                        let to_matches = Indice::from(mw.to) == mw_.to();
                        let piece_matches = mw.piece == mw_.piece_moved();
                        let from_matches = match (mw.from_hrank, mw.from_vrank) {
                            (None, None) => true,
                            (None, Some(file)) => file as u8 == mw_.from().file(),
                            (Some(rank), None) => rank as u8 == mw_.from().rank(),
                            (Some(_), Some(_)) => unreachable!(),
                        };
                        let promotion_matches = mw
                            .promoting
                            .map(|mwp| mw_.promotion_piece() == Some(mwp))
                            .unwrap_or(true);
                        to_matches && piece_matches && from_matches && promotion_matches
                    })
                    .collect::<Vec<_>>();
                debug_assert!(white_move.len() != 0, "Made move '{mw}' does not match the generated legal moves, which are:\n\t{}\nat board state\n{}",
                    white_moves.iter().map(|mw_| format!("{mw_:?}")).collect::<Vec<_>>().join("\n\t"),
                    board
                );
                debug_assert!(white_move.len() == 1, "Made move '{mw}' matches multiple generated legal moves, which are:\n\t{}\nat board state\n{}",
                    white_move.iter().map(|mw_| format!("{mw_:?}")).collect::<Vec<_>>().join("\n\t"),
                    board
                );
                let white_move = white_move[0];
                tracing::debug!("Making white move(pgn): {mw}");
                board.make_move(*white_move);

                let black_moves = board.generate_all_moves();
                let black_move = black_moves
                    .iter()
                    .filter(|mb_| {
                        let to_matches = Indice::from(mb.to) == mb_.to();
                        let piece_matches = mb.piece == mb_.piece_moved();
                        let from_matches = match (mb.from_hrank, mb.from_vrank) {
                            (None, None) => true,
                            (None, Some(file)) => file as u8 == mb_.from().file(),
                            (Some(rank), None) => rank as u8 == mb_.from().rank(),
                            (Some(_), Some(_)) => unreachable!(),
                        };
                        let promotion_matches = mb
                            .promoting
                            .map(|mbp| mb_.promotion_piece() == Some(mbp))
                            .unwrap_or(true);
                        to_matches && piece_matches && from_matches && promotion_matches
                    })
                    .collect::<Vec<_>>();
                debug_assert!(black_move.len() != 0, "Made move '{mb}' does not match the generated legal moves, which are:\n\t{}\nat board state\n{}",
                    black_moves.iter().map(|mb_| format!("{mb_:?}")).collect::<Vec<_>>().join("\n\t"),
                    board
                );
                debug_assert!(black_move.len() == 1, "Made move '{mb}' matches multiple generated legal moves, which are:\n\t{}\nat board state\n{}",
                    black_move.iter().map(|mb_| format!("{mb_:?}")).collect::<Vec<_>>().join("\n\t"),
                    board
                );
                let black_move = black_move[0];
                tracing::debug!("Making black move(pgn): {mb}");
                board.make_move(*black_move);
            }
        }
    }
}
