use std::{
    fmt::{Debug, Display},
    ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BitBoard(u64);

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Indice(u32);

impl Indice {
    pub fn shift_north(&self) -> Indice {
        Indice(self.0 + 8)
    }
    pub fn shift_south(&self) -> Indice {
        Indice(self.0 - 8)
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
        writeln!(f, "")?;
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
    pub fn indices(&self) -> impl Iterator<Item = Indice> {
        let mut bb = self.0;
        std::iter::from_fn(move || {
            if bb == 0 {
                return None;
            }
            let i = bb.trailing_zeros();
            bb &= bb - 1;
            Some(Indice(i))
        })
    }
}

impl Into<BitBoard> for Vec<Square> {
    fn into(self) -> BitBoard {
        let mut bitboard = 0u64;
        for square in self {
            let index = Into::<Indice>::into(square).0;
            bitboard |= 1u64 << index;
        }
        BitBoard(bitboard)
    }
}

#[derive(Clone, Copy)]
enum Direction {
    North = 0,
    South = 1,
    East = 2,
    West = 3,
    Northeast = 4,
    Northwest = 5,
    Southeast = 6,
    Southwest = 7,
}

pub fn ray_maps() -> [[BitBoard; 64]; 8] {
    let mut maps = [[BitBoard(0); 64]; 8];
    for dir in 0..8 {
        for square in 0..64 {
            let mut ray = BitBoard(0);
            let mut current = BitBoard(1u64 << square);
            loop {
                current = match dir {
                    0 => current.shift_north(),
                    1 => current.shift_south(),
                    2 => current.shift_east(),
                    3 => current.shift_west(),
                    4 => current.shift_northeast(),
                    5 => current.shift_northwest(),
                    6 => current.shift_southeast(),
                    7 => current.shift_southwest(),
                    _ => unreachable!(),
                };
                if current.0 == 0 {
                    break;
                }
                ray.0 |= current.0;
            }
            maps[dir][square] = ray;
        }
    }
    maps
}

impl BitBoard {
    pub fn shift_south(&self) -> BitBoard {
        BitBoard(self.0 >> 8)
    }
    pub fn shift_north(&self) -> BitBoard {
        BitBoard(self.0 << 8)
    }
    const NOT_FILE_A: u64 = 0xFEFEFEFEFEFEFEFE;
    const NOT_FILE_H: u64 = 0x7F7F7F7F7F7F7F7F;
    pub fn shift_east(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_H) << 1)
    }
    pub fn shift_west(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_A) >> 1)
    }
    pub fn shift_northeast(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_H) << 9)
    }
    pub fn shift_northwest(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_A) << 7)
    }
    pub fn shift_southeast(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_H) >> 7)
    }
    pub fn shift_southwest(&self) -> BitBoard {
        BitBoard((self.0 & Self::NOT_FILE_A) >> 9)
    }
}

#[derive(Clone)]
pub struct Board {
    white_pawns: BitBoard,
    black_pawns: BitBoard,
    white_knights: BitBoard,
    black_knights: BitBoard,
    white_bishops: BitBoard,
    black_bishops: BitBoard,
    white_rooks: BitBoard,
    black_rooks: BitBoard,
    white_queens: BitBoard,
    black_queens: BitBoard,
    white_king: BitBoard,
    black_king: BitBoard,
    rays: [[BitBoard; 64]; 8],
}

impl Board {
    pub fn empty() -> Board {
        Board {
            white_pawns: BitBoard(0),
            black_pawns: BitBoard(0),
            white_knights: BitBoard(0),
            black_knights: BitBoard(0),
            white_bishops: BitBoard(0),
            black_bishops: BitBoard(0),
            white_rooks: BitBoard(0),
            black_rooks: BitBoard(0),
            white_queens: BitBoard(0),
            black_queens: BitBoard(0),
            white_king: BitBoard(0),
            black_king: BitBoard(0),
            rays: ray_maps(),
        }
    }

    pub fn initial() -> Board {
        Board {
            white_pawns: vec![
                "a2".into(),
                "b2".into(),
                "c2".into(),
                "d2".into(),
                "e2".into(),
                "f2".into(),
                "g2".into(),
                "h2".into(),
            ]
            .into(),
            black_pawns: vec![
                "a7".into(),
                "b7".into(),
                "c7".into(),
                "d7".into(),
                "e7".into(),
                "f7".into(),
                "g7".into(),
                "h7".into(),
            ]
            .into(),
            white_knights: vec!["b1".into(), "g1".into()].into(),
            black_knights: vec!["b8".into(), "g8".into()].into(),
            white_bishops: vec!["c1".into(), "f1".into()].into(),
            black_bishops: vec!["c8".into(), "f8".into()].into(),
            white_rooks: vec!["a1".into(), "h1".into()].into(),
            black_rooks: vec!["a8".into(), "h8".into()].into(),
            white_queens: vec!["d1".into()].into(),
            black_queens: vec!["d8".into()].into(),
            white_king: vec!["e1".into()].into(),
            black_king: vec!["e8".into()].into(),
            rays: ray_maps(),
        }
    }
}

impl Board {
    pub fn empty_squares(&self) -> BitBoard {
        let occupied = self.white_pawns
            | self.black_pawns
            | self.white_knights
            | self.black_knights
            | self.white_bishops
            | self.black_bishops
            | self.white_rooks
            | self.black_rooks
            | self.white_queens
            | self.black_queens
            | self.white_king
            | self.black_king;
        !occupied
    }

    pub fn wpawn_single_push_targets(&self) -> BitBoard {
        let empty = self.empty_squares();
        self.white_pawns.shift_north() & empty
    }

    pub fn wpawn_double_push_targets(&self) -> BitBoard {
        let empty = self.empty_squares();
        let single_push_targets = self.white_pawns.shift_north() & empty;
        let rank4 = BitBoard(0x00000000FF000000);
        let double_push_targets = single_push_targets.shift_north() & rank4 & empty;
        double_push_targets
    }

    pub fn pawn_moves(&self, side: Side) -> Vec<Move> {
        println!("Generating pawn moves for side: {:?}", side);
        let mut moves = Vec::new();
        // FIXME: handle promotions
        let single_push_targets = match side {
            Side::White => self.wpawn_single_push_targets(),
            Side::Black => self.bpawn_single_push_targets(),
        };
        for to in single_push_targets.indices() {
            let from = match side {
                Side::White => to.shift_south(),
                Side::Black => to.shift_north(),
            };
            moves.push(Move::new(from, to, Piece::Pawn, Piece::None, Piece::None));
        }

        let double_push_targets = match side {
            Side::White => self.wpawn_double_push_targets(),
            Side::Black => self.bpawn_double_push_targets(),
        };
        for to in double_push_targets.indices() {
            let from = match side {
                Side::White => to.shift_south().shift_south(),
                Side::Black => to.shift_north().shift_north(),
            };
            moves.push(Move::new(from, to, Piece::Pawn, Piece::None, Piece::None));
        }

        moves
    }

    pub fn pawn_captures(&self, side: Side) -> Vec<Move> {
        let mut moves = Vec::new();
        // FIXME: handle promotions, en passant
        let attack_targets = match side {
            Side::White => self.wpawn_attack_targets() & self.black_pieces(),
            Side::Black => self.bpawn_attack_targets() & self.white_pieces(),
        };
        for to in attack_targets.indices() {
            let from = match side {
                Side::White => to.shift_south(),
                Side::Black => to.shift_north(),
            };
            moves.push(Move::new(
                from,
                to,
                Piece::Pawn,
                Piece::None, // FIXME: determine captured piece
                Piece::None,
            ));
        }

        moves
    }

    pub fn bpawn_single_push_targets(&self) -> BitBoard {
        let empty = self.empty_squares();
        self.black_pawns.shift_south() & empty
    }

    pub fn bpawn_double_push_targets(&self) -> BitBoard {
        let empty = self.empty_squares();
        let single_push_targets = self.black_pawns.shift_south() & empty;
        let rank5 = BitBoard(0x000000FF00000000);
        let double_push_targets = single_push_targets.shift_south() & rank5 & empty;
        double_push_targets
    }

    pub fn wpawn_attack_targets(&self) -> BitBoard {
        let left_attacks = self.white_pawns.shift_northwest();
        let right_attacks = self.white_pawns.shift_northeast();
        left_attacks | right_attacks
    }
    pub fn bpawn_attack_targets(&self) -> BitBoard {
        let left_attacks = self.black_pawns.shift_southwest();
        let right_attacks = self.black_pawns.shift_southeast();
        left_attacks | right_attacks
    }

    pub fn white_pieces(&self) -> BitBoard {
        self.white_pawns
            | self.white_knights
            | self.white_bishops
            | self.white_rooks
            | self.white_queens
            | self.white_king
    }
    pub fn black_pieces(&self) -> BitBoard {
        self.black_pawns
            | self.black_knights
            | self.black_bishops
            | self.black_rooks
            | self.black_queens
            | self.black_king
    }

    pub fn all_pieces(&self) -> BitBoard {
        self.white_pieces() | self.black_pieces()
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

    fn positive_rays(&self, direction: Direction, idx: Indice) -> BitBoard {
        let mut attacks = self.rays[direction as usize][idx.0 as usize];
        let occupied = self.all_pieces();
        let blocker = occupied.0 & attacks.0;
        if blocker != 0 {
            let square = Self::bit_scan_forward(blocker);
            attacks.0 ^= self.rays[direction as usize][square as usize].0;
        }
        attacks
    }
    fn negative_rays(&self, direction: Direction, idx: Indice) -> BitBoard {
        let mut attacks = self.rays[direction as usize][idx.0 as usize];
        let occupied = self.all_pieces();
        let blocker = occupied.0 & attacks.0;
        if blocker != 0 {
            let square = Self::bit_scan_reverse(blocker);
            attacks.0 ^= self.rays[direction as usize][square as usize].0;
        }
        attacks
    }

    pub fn king_moves(&self, mut king: BitBoard) -> BitBoard {
        let mut attacks = king.shift_east().0 | king.shift_west().0;
        king.0 |= attacks;
        attacks |= king.shift_north().0 | king.shift_south().0;
        BitBoard(attacks)
    }

    pub fn rook_moves(&self, rook: Indice) -> BitBoard {
        let north = self.positive_rays(Direction::North, rook);
        let south = self.negative_rays(Direction::South, rook);
        let east = self.positive_rays(Direction::East, rook);
        let west = self.negative_rays(Direction::West, rook);
        BitBoard(north.0 | south.0 | east.0 | west.0)
    }
    pub fn bishop_moves(&self, bishop: Indice) -> BitBoard {
        let northeast = self.positive_rays(Direction::Northeast, bishop);
        let northwest = self.positive_rays(Direction::Northwest, bishop);
        let southeast = self.negative_rays(Direction::Southeast, bishop);
        let southwest = self.negative_rays(Direction::Southwest, bishop);
        BitBoard(northeast.0 | northwest.0 | southeast.0 | southwest.0)
    }
    pub fn queen_moves(&self, queen: Indice) -> BitBoard {
        let rook_moves = self.rook_moves(queen);
        let bishop_moves = self.bishop_moves(queen);
        BitBoard(rook_moves.0 | bishop_moves.0)
    }

    pub fn piece_at(&self, indice: Indice) -> Piece {
        let sq_bb = BitBoard(1u64 << indice.0);
        if ((self.white_pawns | self.black_pawns) & sq_bb).0 != 0 {
            Piece::Pawn
        } else if ((self.white_knights | self.black_knights) & sq_bb).0 != 0 {
            Piece::Knight
        } else if ((self.white_bishops | self.black_bishops) & sq_bb).0 != 0 {
            Piece::Bishop
        } else if ((self.white_rooks | self.black_rooks) & sq_bb).0 != 0 {
            Piece::Rook
        } else if ((self.white_queens | self.black_queens) & sq_bb).0 != 0 {
            Piece::Queen
        } else if ((self.white_king | self.black_king) & sq_bb).0 != 0 {
            Piece::King
        } else {
            Piece::None
        }
    }

    pub fn generate_all_moves(&self, side: Side) -> Vec<Move> {
        let mut moves = Vec::new();

        moves.extend(self.pawn_moves(side));
        moves.extend(self.pawn_captures(side));

        let knights = match side {
            Side::White => self.white_knights,
            Side::Black => self.black_knights,
        }
        .indices();
        for knight in knights {
            let all_targets = Self::knight_targets(BitBoard(1u64 << knight.0));
            let move_targets = all_targets & self.empty_squares();
            let attack_targets = all_targets
                & match side {
                    Side::White => self.black_pieces(),
                    Side::Black => self.white_pieces(),
                };
            for to in move_targets.indices() {
                moves.push(Move::new(
                    knight,
                    to,
                    Piece::Knight,
                    Piece::None,
                    Piece::None,
                ));
            }
            // FIXME: handle captures
            for to in attack_targets.indices() {
                let captured_piece = self.piece_at(to);
                moves.push(Move::new(
                    knight,
                    to,
                    Piece::Knight,
                    captured_piece,
                    Piece::None,
                ));
            }
        }

        let bishops = match side {
            Side::White => self.white_bishops,
            Side::Black => self.black_bishops,
        }
        .indices();
        for bishop in bishops {
            println!("Generating moves for bishop at index {}", bishop.0);
            let all_targets = self.bishop_moves(bishop);
            println!("All targets bitboard: {:064b}", all_targets.0);
            let move_targets = all_targets & self.empty_squares();
            let attack_targets = all_targets
                & match side {
                    Side::White => self.black_pieces(),
                    Side::Black => self.white_pieces(),
                };
            for to in move_targets.indices() {
                moves.push(Move::new(
                    bishop,
                    to,
                    Piece::Bishop,
                    Piece::None,
                    Piece::None,
                ));
            }

            for to in attack_targets.indices() {
                let captured_piece = self.piece_at(to);
                moves.push(Move::new(
                    bishop,
                    to,
                    Piece::Bishop,
                    captured_piece,
                    Piece::None,
                ));
            }
        }

        moves
    }

    pub fn make_move(&mut self, mv: Move, side: Side) {
        debug_assert!(mv.to() < 64, "mv.to out of range");
        debug_assert!(mv.from() < 64, "mv.from out of range");

        let (pieces, opp_pieces) = match side {
            Side::White => (self.white_pieces(), self.black_pieces()),
            Side::Black => (self.black_pieces(), self.white_pieces()),
        };

        let from_sq = 1u64 << mv.from();

        debug_assert!(
            (pieces.0 & from_sq) != 0,
            "No piece at from square {from_sq}"
        );

        let to_sq = 1u64 << mv.to();
        debug_assert!(
            (pieces.0 & to_sq) == 0,
            "Cannot move to a square occupied by own piece {to_sq}"
        );
        let is_capture = (opp_pieces.0 & to_sq) != 0;
        debug_assert!(
            !is_capture || mv.piece_captured() != Piece::None,
            "Capture move must specify captured piece"
        );

        if is_capture {
            match side {
                Side::White => match mv.piece_captured() {
                    Piece::Pawn => self.black_pawns.0 &= !to_sq,
                    Piece::Knight => self.black_knights.0 &= !to_sq,
                    Piece::Bishop => self.black_bishops.0 &= !to_sq,
                    Piece::Rook => self.black_rooks.0 &= !to_sq,
                    Piece::Queen => self.black_queens.0 &= !to_sq,
                    Piece::King => self.black_king.0 &= !to_sq,
                    _ => panic!("Invalid captured piece"),
                },
                Side::Black => match mv.piece_captured() {
                    Piece::Pawn => self.white_pawns.0 &= !to_sq,
                    Piece::Knight => self.white_knights.0 &= !to_sq,
                    Piece::Bishop => self.white_bishops.0 &= !to_sq,
                    Piece::Rook => self.white_rooks.0 &= !to_sq,
                    Piece::Queen => self.white_queens.0 &= !to_sq,
                    Piece::King => self.white_king.0 &= !to_sq,
                    _ => panic!("Invalid captured piece"),
                },
                Side::Black => match mv.piece_captured() {
                    Piece::Pawn => self.white_pawns.0 &= !to_sq,
                    Piece::Knight => self.white_knights.0 &= !to_sq,
                    Piece::Bishop => self.white_bishops.0 &= !to_sq,
                    Piece::Rook => self.white_rooks.0 &= !to_sq,
                    Piece::Queen => self.white_queens.0 &= !to_sq,
                    Piece::King => self.white_king.0 &= !to_sq,
                    _ => panic!("Invalid captured piece"),
                },
            }
        } else {
            debug_assert!(
                mv.piece_captured() == Piece::None,
                "Non-capture move cannot specify captured piece"
            );
        }
        match side {
            Side::White => match mv.piece_moved() {
                Piece::Pawn => {
                    self.white_pawns.0 &= !from_sq;
                    self.white_pawns.0 |= to_sq;
                }
                Piece::Knight => {
                    self.white_knights.0 &= !from_sq;
                    self.white_knights.0 |= to_sq;
                }
                Piece::Bishop => {
                    self.white_bishops.0 &= !from_sq;
                    self.white_bishops.0 |= to_sq;
                }
                Piece::Rook => {
                    self.white_rooks.0 &= !from_sq;
                    self.white_rooks.0 |= to_sq;
                }
                Piece::Queen => {
                    self.white_queens.0 &= !from_sq;
                    self.white_queens.0 |= to_sq;
                }
                Piece::King => {
                    self.white_king.0 &= !from_sq;
                    self.white_king.0 |= to_sq;
                }
                _ => panic!("Invalid moved piece"),
            },
            Side::Black => match mv.piece_moved() {
                Piece::Pawn => {
                    self.black_pawns.0 &= !from_sq;
                    self.black_pawns.0 |= to_sq;
                }
                Piece::Knight => {
                    self.black_knights.0 &= !from_sq;
                    self.black_knights.0 |= to_sq;
                }
                Piece::Bishop => {
                    self.black_bishops.0 &= !from_sq;
                    self.black_bishops.0 |= to_sq;
                }
                Piece::Rook => {
                    self.black_rooks.0 &= !from_sq;
                    self.black_rooks.0 |= to_sq;
                }
                Piece::Queen => {
                    self.black_queens.0 &= !from_sq;
                    self.black_queens.0 |= to_sq;
                }
                Piece::King => {
                    self.black_king.0 &= !from_sq;
                    self.black_king.0 |= to_sq;
                }
                _ => panic!("Invalid moved piece"),
            },
        }
    }
}

pub enum Piece {
    None = 0,
    Pawn = 1,
    Knight = 2,
    Bishop = 3,
    Rook = 4,
    Queen = 5,
    King = 6,
}

impl Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Piece::None => "None",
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Move(pub u32);
// Bits 0-5: from square (0-63)
// Bits 6-11: to square (0-63)
// Bits 12-15: piece moved (1=pawn, 2=knight, 3=bishop, 4=rook, 5=queen, 6=king)
// Bits 16-19: piece captured (0=none, 1=pawn, 2=knight, 3=bishop, 4=rook, 5=queen, 6=king)
// Bits 20-23: promotion piece (0=none, 2=knight, 3=bishop, 4=rook, 5=queen)
impl Move {
    #[inline]
    pub fn inner(self) -> u32 {
        self.0
    }

    pub fn new(
        from: Indice,
        to: Indice,
        piece_moved: Piece,
        piece_captured: Piece,
        promotion_piece: Piece,
    ) -> Move {
        println!("Creating move from: {}, to: {}, piece_moved: {}, piece_captured: {}, promotion_piece: {}", from.0, to.0, piece_moved, piece_captured, promotion_piece);
        let mut value = 0u32;
        value |= from.0 & 0x3F;
        value |= (to.0 & 0x3F) << 6;
        value |= ((piece_moved as u32) & 0x0F) << 12;
        value |= ((piece_captured as u32) & 0x0F) << 16;
        value |= ((promotion_piece as u32) & 0x0F) << 20;
        println!("Encoded move value: {}", value);
        Move(value)
    }
    #[inline]
    pub fn from(self) -> u8 {
        (self.0 & 0x3F) as u8
    }
    #[inline]
    pub fn to(self) -> u8 {
        ((self.0 >> 6) & 0x3F) as u8
    }
    #[inline]
    pub fn piece_moved(self) -> Piece {
        unsafe { std::mem::transmute(((self.0 >> 12) & 0x0F) as u8) }
    }
    #[inline]
    pub fn piece_captured(self) -> Piece {
        unsafe { std::mem::transmute(((self.0 >> 16) & 0x0F) as u8) }
    }
    #[inline]
    pub fn promotion_piece(self) -> Piece {
        unsafe { std::mem::transmute(((self.0 >> 20) & 0x0F) as u8) }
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
        let piece_captured = Piece::None;
        let promotion_piece = Piece::None;

        let mv = Move::new(from, to, piece_moved, piece_captured, promotion_piece);
        assert_eq!(mv.from(), from.0 as u8);
        assert_eq!(mv.to(), to.0 as u8);
        assert_eq!(mv.piece_moved(), piece_moved);
        assert_eq!(mv.piece_captured(), piece_captured);
        assert_eq!(mv.promotion_piece(), promotion_piece);
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Side {
    White,
    Black,
}

impl Board {
    pub fn king_square(&self, side: Side) -> u32 {
        let bb = match side {
            Side::White => self.white_king.0,
            Side::Black => self.black_king.0,
        };
        debug_assert!(bb != 0);
        bb.trailing_zeros()
    }

    pub fn own_pieces(&self, side: Side) -> BitBoard {
        match side {
            Side::White => self.white_pieces(),
            Side::Black => self.black_pieces(),
        }
    }
    pub fn opp_pieces(&self, side: Side) -> BitBoard {
        match side {
            Side::White => self.black_pieces(),
            Side::Black => self.white_pieces(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum VRank {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

impl Into<VRank> for u64 {
    fn into(self) -> VRank {
        match self % 8 {
            0 => VRank::A,
            1 => VRank::B,
            2 => VRank::C,
            3 => VRank::D,
            4 => VRank::E,
            5 => VRank::F,
            6 => VRank::G,
            7 => VRank::H,
            _ => panic!("Invalid file index"),
        }
    }
}

#[derive(Clone, Copy)]
pub enum HRank {
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    R8,
}

impl Into<HRank> for u64 {
    fn into(self) -> HRank {
        match self / 8 {
            0 => HRank::R1,
            1 => HRank::R2,
            2 => HRank::R3,
            3 => HRank::R4,
            4 => HRank::R5,
            5 => HRank::R6,
            6 => HRank::R7,
            7 => HRank::R8,
            _ => panic!("Invalid rank index"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Square {
    pub v_rank: VRank,
    pub h_rank: HRank,
}

impl Into<Square> for Indice {
    fn into(self) -> Square {
        let v_rank: VRank = (self.0 as u64 % 8).into();
        let h_rank: HRank = (self.0 as u64 / 8).into();
        Square { v_rank, h_rank }
    }
}

impl From<Square> for Indice {
    fn from(square: Square) -> Indice {
        let v_index = match square.v_rank {
            VRank::A => 0,
            VRank::B => 1,
            VRank::C => 2,
            VRank::D => 3,
            VRank::E => 4,
            VRank::F => 5,
            VRank::G => 6,
            VRank::H => 7,
        };
        let h_index = match square.h_rank {
            HRank::R1 => 0,
            HRank::R2 => 1,
            HRank::R3 => 2,
            HRank::R4 => 3,
            HRank::R5 => 4,
            HRank::R6 => 5,
            HRank::R7 => 6,
            HRank::R8 => 7,
        };
        Indice((h_index * 8 + v_index) as u32)
    }
}

impl Square {
    pub fn new(v_rank: VRank, h_rank: HRank) -> Square {
        Square { v_rank, h_rank }
    }

    pub fn shift_north(&self) -> Square {
        Square {
            v_rank: self.v_rank,
            h_rank: match self.h_rank {
                HRank::R1 => HRank::R2,
                HRank::R2 => HRank::R3,
                HRank::R3 => HRank::R4,
                HRank::R4 => HRank::R5,
                HRank::R5 => HRank::R6,
                HRank::R6 => HRank::R7,
                HRank::R7 => HRank::R8,
                HRank::R8 => panic!("Cannot shift north from rank 8"),
            },
        }
    }
    pub fn shift_south(&self) -> Square {
        Square {
            v_rank: self.v_rank,
            h_rank: match self.h_rank {
                HRank::R1 => panic!("Cannot shift south from rank 1"),
                HRank::R2 => HRank::R1,
                HRank::R3 => HRank::R2,
                HRank::R4 => HRank::R3,
                HRank::R5 => HRank::R4,
                HRank::R6 => HRank::R5,
                HRank::R7 => HRank::R6,
                HRank::R8 => HRank::R7,
            },
        }
    }
}

impl Into<Square> for &str {
    fn into(self) -> Square {
        let bytes = self.as_bytes();
        let v_rank = match bytes[0] as char {
            'a' | 'A' => VRank::A,
            'b' | 'B' => VRank::B,
            'c' | 'C' => VRank::C,
            'd' | 'D' => VRank::D,
            'e' | 'E' => VRank::E,
            'f' | 'F' => VRank::F,
            'g' | 'G' => VRank::G,
            'h' | 'H' => VRank::H,
            _ => panic!("Invalid file"),
        };
        let h_rank = match bytes[1] as char {
            '1' => HRank::R1,
            '2' => HRank::R2,
            '3' => HRank::R3,
            '4' => HRank::R4,
            '5' => HRank::R5,
            '6' => HRank::R6,
            '7' => HRank::R7,
            '8' => HRank::R8,
            _ => panic!("Invalid rank"),
        };
        Square { v_rank, h_rank }
    }
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;
            for file in 0..8 {
                let index = rank * 8 + file;
                let mask = BitBoard(1u64 << index);
                let piece = if (self.white_pawns & mask) != BitBoard(0) {
                    'P'
                } else if (self.black_pawns & mask) != BitBoard(0) {
                    'p'
                } else if (self.white_knights & mask) != BitBoard(0) {
                    'N'
                } else if (self.black_knights & mask) != BitBoard(0) {
                    'n'
                } else if (self.white_bishops & mask) != BitBoard(0) {
                    'B'
                } else if (self.black_bishops & mask) != BitBoard(0) {
                    'b'
                } else if (self.white_rooks & mask) != BitBoard(0) {
                    'R'
                } else if (self.black_rooks & mask) != BitBoard(0) {
                    'r'
                } else if (self.white_queens & mask) != BitBoard(0) {
                    'Q'
                } else if (self.black_queens & mask) != BitBoard(0) {
                    'q'
                } else if (self.white_king & mask) != BitBoard(0) {
                    'K'
                } else if (self.black_king & mask) != BitBoard(0) {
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
        let board = Board {
            white_pawns: vec![
                "a2".into(),
                "b2".into(),
                "c2".into(),
                "d2".into(),
                "e2".into(),
                "f2".into(),
                "g2".into(),
                "h2".into(),
            ]
            .into(),
            black_pawns: vec![
                "a7".into(),
                "b7".into(),
                "c7".into(),
                "d7".into(),
                "e7".into(),
                "f7".into(),
                "g7".into(),
                "h7".into(),
            ]
            .into(),
            white_knights: vec!["b1".into(), "g1".into()].into(),
            black_knights: vec!["b8".into(), "g8".into()].into(),
            white_bishops: vec!["c1".into(), "f1".into()].into(),
            black_bishops: vec!["c8".into(), "f8".into()].into(),
            white_rooks: vec!["a1".into(), "h1".into()].into(),
            black_rooks: vec!["a8".into(), "h8".into()].into(),
            white_queens: vec!["d1".into()].into(),
            black_queens: vec!["d8".into()].into(),
            white_king: vec!["e1".into()].into(),
            black_king: vec!["e8".into()].into(),
            rays: ray_maps(),
        };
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
}

#[cfg(test)]
mod move_tests {
    use super::*;
    #[test]
    fn test_wpawn_push_targets() {
        let board = Board {
            white_pawns: vec!["e2".into()].into(),
            black_pawns: BitBoard(0),
            white_knights: BitBoard(0),
            black_knights: BitBoard(0),
            white_bishops: BitBoard(0),
            black_bishops: BitBoard(0),
            white_rooks: BitBoard(0),
            black_rooks: BitBoard(0),
            white_queens: BitBoard(0),
            black_queens: BitBoard(0),
            white_king: BitBoard(0),
            black_king: BitBoard(0),
            rays: ray_maps(),
        };
        let targets = board.wpawn_single_push_targets() | board.wpawn_double_push_targets();
        let expected_targets: BitBoard = vec!["e3".into(), "e4".into()].into();
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_bpawn_push_targets() {
        let board = Board {
            white_pawns: BitBoard(0),
            black_pawns: vec!["d7".into()].into(),
            white_knights: BitBoard(0),
            black_knights: BitBoard(0),
            white_bishops: BitBoard(0),
            black_bishops: BitBoard(0),
            white_rooks: BitBoard(0),
            black_rooks: BitBoard(0),
            white_queens: BitBoard(0),
            black_queens: BitBoard(0),
            white_king: BitBoard(0),
            black_king: BitBoard(0),
            rays: ray_maps(),
        };
        let targets = board.bpawn_single_push_targets() | board.bpawn_double_push_targets();
        let expected_targets: BitBoard = vec!["d6".into(), "d5".into()].into();
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_wpawn_push_blocked() {
        let board = Board {
            white_pawns: vec!["e2".into()].into(),
            black_pawns: vec!["e3".into()].into(),
            white_knights: BitBoard(0),
            black_knights: BitBoard(0),
            white_bishops: BitBoard(0),
            black_bishops: BitBoard(0),
            white_rooks: BitBoard(0),
            black_rooks: BitBoard(0),
            white_queens: BitBoard(0),
            black_queens: BitBoard(0),
            white_king: BitBoard(0),
            black_king: BitBoard(0),
            rays: ray_maps(),
        };
        let targets = board.wpawn_single_push_targets() | board.wpawn_double_push_targets();
        let expected_targets: BitBoard = BitBoard(0);
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_many_wbpawn_push_targets() {
        let board = Board {
            white_pawns: vec!["a2".into(), "b2".into(), "c2".into(), "d2".into()].into(),
            black_pawns: vec!["c7".into(), "d7".into(), "e7".into(), "f7".into()].into(),
            white_knights: BitBoard(0),
            black_knights: BitBoard(0),
            white_bishops: BitBoard(0),
            black_bishops: BitBoard(0),
            white_rooks: BitBoard(0),
            black_rooks: BitBoard(0),
            white_queens: BitBoard(0),
            black_queens: BitBoard(0),
            white_king: BitBoard(0),
            black_king: BitBoard(0),
            rays: ray_maps(),
        };
        let targets = board.wpawn_single_push_targets() | board.wpawn_double_push_targets();
        let expected_targets: BitBoard = vec![
            "a3".into(),
            "a4".into(),
            "b3".into(),
            "b4".into(),
            "c3".into(),
            "c4".into(),
            "d3".into(),
            "d4".into(),
        ]
        .into();
        assert_eq!(targets.0, expected_targets.0);
        let targets = board.bpawn_single_push_targets() | board.bpawn_double_push_targets();
        let expected_targets: BitBoard = vec![
            "c6".into(),
            "c5".into(),
            "d6".into(),
            "d5".into(),
            "e6".into(),
            "e5".into(),
            "f6".into(),
            "f5".into(),
        ]
        .into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_wpawn_attack_targets() {
        let mut board = Board::empty();
        board.white_pawns = vec!["d4".into()].into();
        let targets = board.wpawn_attack_targets();
        let expected_targets: BitBoard = vec!["c5".into(), "e5".into()].into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_bpawn_attack_targets() {
        let mut board = Board::empty();
        board.black_pawns = vec!["e5".into()].into();
        let targets = board.bpawn_attack_targets();
        let expected_targets: BitBoard = vec!["d4".into(), "f4".into()].into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_knight_attacks() {
        let knights: BitBoard = vec!["d4".into()].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![
            "c6".into(),
            "e6".into(),
            "b5".into(),
            "f5".into(),
            "b3".into(),
            "f3".into(),
            "c2".into(),
            "e2".into(),
        ]
        .into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_knight_attacks_edge() {
        let knights: BitBoard = vec!["a1".into()].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec!["b3".into(), "c2".into()].into();
        assert_eq!(targets.0, expected_targets.0);
    }
    #[test]
    fn test_knight_attacks_corner() {
        let knights: BitBoard = vec!["h8".into()].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec!["g6".into(), "f7".into()].into();
        assert_eq!(targets.0, expected_targets.0);
    }

    #[test]
    fn test_knight_attacks_multiple() {
        let knights: BitBoard = vec!["b1".into(), "g1".into()].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![
            "a3".into(),
            "c3".into(),
            "d2".into(),
            "e2".into(),
            "f3".into(),
            "h3".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }
    #[test]
    fn test_overlapping_knight_attacks() {
        let knights: BitBoard = vec!["c4".into(), "e4".into()].into();
        let targets = Board::knight_targets(knights);
        let expected_targets: BitBoard = vec![
            "b6".into(),
            "d6".into(),
            "f6".into(),
            "g5".into(),
            "g3".into(),
            "a5".into(),
            "a3".into(),
            "c5".into(),
            "c3".into(),
            "e5".into(),
            "e3".into(),
            "f2".into(),
            "d2".into(),
            "b2".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_north() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.positive_rays(Direction::North, square.into());
        let expected_targets: BitBoard =
            vec!["d5".into(), "d6".into(), "d7".into(), "d8".into()].into();
        assert_eq!(targets, expected_targets);
    }
    #[test]
    fn test_ray_south() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.negative_rays(Direction::South, square.into());
        let expected_targets: BitBoard = vec!["d3".into(), "d2".into(), "d1".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_east() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.positive_rays(Direction::East, square.into());
        let expected_targets: BitBoard =
            vec!["e4".into(), "f4".into(), "g4".into(), "h4".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_west() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.negative_rays(Direction::West, square.into());
        let expected_targets: BitBoard = vec!["c4".into(), "b4".into(), "a4".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_northeast() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.positive_rays(Direction::Northeast, square.into());
        let expected_targets: BitBoard =
            vec!["e5".into(), "f6".into(), "g7".into(), "h8".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_northwest() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.positive_rays(Direction::Northwest, square.into());
        let expected_targets: BitBoard = vec!["c5".into(), "b6".into(), "a7".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_southeast() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.negative_rays(Direction::Southeast, square.into());
        let expected_targets: BitBoard = vec!["e3".into(), "f2".into(), "g1".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_southwest() {
        let board = Board::empty();
        let square: Square = "d4".into();
        let targets = board.negative_rays(Direction::Southwest, square.into());
        let expected_targets: BitBoard = vec!["c3".into(), "b2".into(), "a1".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_blocked() {
        let mut board = Board::empty();
        board.white_pawns = vec!["d6".into()].into();
        let square: Square = "d4".into();
        let targets = board.positive_rays(Direction::North, square.into());
        let expected_targets: BitBoard = vec!["d5".into(), "d6".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_ray_blocked_multiple() {
        let mut board = Board::empty();
        board.white_pawns = vec!["d6".into(), "f4".into()].into();
        let square: Square = "d4".into();
        let targets_north = board.positive_rays(Direction::North, square.into());
        let expected_targets_north: BitBoard = vec!["d5".into(), "d6".into()].into();
        assert_eq!(targets_north, expected_targets_north);
        let targets_east = board.positive_rays(Direction::East, square.into());
        let expected_targets_east: BitBoard = vec!["e4".into(), "f4".into()].into();
        assert_eq!(targets_east, expected_targets_east);
    }

    #[test]
    fn test_ray_west_blocked() {
        let mut board = Board::empty();
        board.white_pawns = vec!["b4".into()].into(); // blocker to the West
        let src: Square = "d4".into();
        let targets = board.negative_rays(Direction::West, src.into());
        let expected: BitBoard = vec!["c4".into(), "b4".into()].into();
        assert_eq!(targets, expected);
    }

    #[test]
    fn test_ray_south_blocked() {
        let mut board = Board::empty();
        board.white_pawns = vec!["d2".into()].into(); // blocker to the South
        let src: Square = "d4".into();
        let targets = board.negative_rays(Direction::South, src.into());
        let expected: BitBoard = vec!["d3".into(), "d2".into()].into();
        assert_eq!(targets, expected);
    }

    #[test]
    fn test_king_moves() {
        let mut board = Board::empty();
        board.white_king = vec!["d4".into()].into();
        let targets = board.king_moves(board.white_king);
        let expected_targets: BitBoard = vec![
            "c4".into(),
            "e4".into(),
            "d5".into(),
            "d3".into(),
            "c5".into(),
            "e5".into(),
            "c3".into(),
            "e3".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_king_moves_edge() {
        let mut board = Board::empty();
        board.white_king = vec!["a1".into()].into();
        let targets = board.king_moves(board.white_king);
        let expected_targets: BitBoard = vec!["a2".into(), "b1".into(), "b2".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_king_moves_corner() {
        let mut board = Board::empty();
        board.white_king = vec!["h8".into()].into();
        let targets = board.king_moves(board.white_king);
        let expected_targets: BitBoard = vec!["h7".into(), "g8".into(), "g7".into()].into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_rook_moves() {
        let mut board = Board::empty();
        board.white_rooks = vec!["d4".into()].into();
        let d4: Square = "d4".into();
        let targets = board.rook_moves(d4.into());
        let expected_targets: BitBoard = vec![
            "d5".into(),
            "d6".into(),
            "d7".into(),
            "d8".into(),
            "d3".into(),
            "d2".into(),
            "d1".into(),
            "e4".into(),
            "f4".into(),
            "g4".into(),
            "h4".into(),
            "c4".into(),
            "b4".into(),
            "a4".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }
    #[test]
    fn test_rook_move_blocked() {
        let mut board = Board::empty();
        board.white_rooks = vec!["d4".into()].into();
        board.black_pawns = vec!["d6".into(), "f4".into()].into();
        let d4: Square = "d4".into();
        let targets = board.rook_moves(d4.into());
        let expected_targets: BitBoard = vec![
            "d5".into(),
            "d6".into(),
            "d3".into(),
            "d2".into(),
            "d1".into(),
            "e4".into(),
            "f4".into(),
            "c4".into(),
            "b4".into(),
            "a4".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_bishop_moves() {
        let mut board = Board::empty();
        board.white_bishops = vec!["d4".into()].into();
        let d4: Square = "d4".into();
        let targets = board.bishop_moves(d4.into());
        let expected_targets: BitBoard = vec![
            "e5".into(),
            "f6".into(),
            "g7".into(),
            "h8".into(),
            "c5".into(),
            "b6".into(),
            "a7".into(),
            "e3".into(),
            "f2".into(),
            "g1".into(),
            "c3".into(),
            "b2".into(),
            "a1".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_bishop_move_blocked() {
        let mut board = Board::empty();
        board.white_bishops = vec!["d4".into()].into();
        board.black_pawns = vec!["f6".into(), "b6".into()].into();
        let d4: Square = "d4".into();
        let targets = board.bishop_moves(d4.into());
        let expected_targets: BitBoard = vec![
            "e5".into(),
            "f6".into(),
            "c5".into(),
            "b6".into(),
            "e3".into(),
            "f2".into(),
            "g1".into(),
            "c3".into(),
            "b2".into(),
            "a1".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_queen_moves() {
        let mut board = Board::empty();
        board.white_queens = vec!["d4".into()].into();
        let d4: Square = "d4".into();
        let targets = board.queen_moves(d4.into());
        let expected_targets: BitBoard = vec![
            // Rook moves
            "d5".into(),
            "d6".into(),
            "d7".into(),
            "d8".into(),
            "d3".into(),
            "d2".into(),
            "d1".into(),
            "e4".into(),
            "f4".into(),
            "g4".into(),
            "h4".into(),
            "c4".into(),
            "b4".into(),
            "a4".into(),
            // Bishop moves
            "e5".into(),
            "f6".into(),
            "g7".into(),
            "h8".into(),
            "c5".into(),
            "b6".into(),
            "a7".into(),
            "e3".into(),
            "f2".into(),
            "g1".into(),
            "c3".into(),
            "b2".into(),
            "a1".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }

    #[test]
    fn test_queen_move_blocked() {
        let mut board = Board::empty();
        board.white_queens = vec!["d4".into()].into();
        board.black_pawns = vec!["d6".into(), "f4".into(), "b6".into()].into();
        let d4: Square = "d4".into();
        let targets = board.queen_moves(d4.into());
        let expected_targets: BitBoard = vec![
            // Rook moves
            "d5".into(),
            "d6".into(),
            "d3".into(),
            "d2".into(),
            "d1".into(),
            "e4".into(),
            "f4".into(),
            "c4".into(),
            "b4".into(),
            "a4".into(),
            // Bishop moves
            "e5".into(),
            "f6".into(),
            "c5".into(),
            "b6".into(),
            "e3".into(),
            "f2".into(),
            "g1".into(),
            "c3".into(),
            "b2".into(),
            "a1".into(),
            "g7".into(),
            "h8".into(),
        ]
        .into();
        assert_eq!(targets, expected_targets);
    }
}
