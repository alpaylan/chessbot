use crate::{
    board::{
        Board, Piece,
        Side::{Black, White},
    },
    moves::Move,
};

pub const PIECE_VALUES: [i16; 6] = [
    100, // Pawn
    300, // Knight
    300, // Bishop
    450, // Rook
    950, // Queen
    0,   // King (not used in evaluation)
];

type PieceSquareTable = [i16; 64];

// Piece-square tables: Tomasz Michniewski, "Simplified Evaluation Function",
// Chess Programming Wiki, https://www.chessprogramming.org/Simplified_Evaluation_Function
// (retrieved via web.archive.org snapshot, 2026-07-31). Transcribed verbatim;
// zero-centered bonuses, with material kept separately in PIECE_VALUES above.
// (Michniewski pairs these tables with P=100 N=320 B=330 R=500 Q=900 —
// our PIECE_VALUES deviate deliberately; revisit when tuning.)
//
// Published orientation is White's visual view: first row = rank 8, so
// index 0 = a8. `flip` converts to our a1 = 0 layout — which also means
// each *_SEF constant below is byte-for-byte diffable against the source.

#[rustfmt::skip]
const PAWN_SEF: PieceSquareTable = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 25, 25, 10,  5,  5,
     0,  0,  0, 20, 20,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];

#[rustfmt::skip]
const KNIGHT_SEF: PieceSquareTable = [
    -50,-40,-30,-30,-30,-30,-40,-50,
    -40,-20,  0,  0,  0,  0,-20,-40,
    -30,  0, 10, 15, 15, 10,  0,-30,
    -30,  5, 15, 20, 20, 15,  5,-30,
    -30,  0, 15, 20, 20, 15,  0,-30,
    -30,  5, 10, 15, 15, 10,  5,-30,
    -40,-20,  0,  5,  5,  0,-20,-40,
    -50,-40,-30,-30,-30,-30,-40,-50,
];

#[rustfmt::skip]
const BISHOP_SEF: PieceSquareTable = [
    -20,-10,-10,-10,-10,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5, 10, 10,  5,  0,-10,
    -10,  5,  5, 10, 10,  5,  5,-10,
    -10,  0, 10, 10, 10, 10,  0,-10,
    -10, 10, 10, 10, 10, 10, 10,-10,
    -10,  5,  0,  0,  0,  0,  5,-10,
    -20,-10,-10,-10,-10,-10,-10,-20,
];

#[rustfmt::skip]
const ROOK_SEF: PieceSquareTable = [
      0,  0,  0,  0,  0,  0,  0,  0,
      5, 10, 10, 10, 10, 10, 10,  5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
     -5,  0,  0,  0,  0,  0,  0, -5,
      0,  0,  0,  5,  5,  0,  0,  0,
];

#[rustfmt::skip]
const QUEEN_SEF: PieceSquareTable = [
    -20,-10,-10, -5, -5,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5,  5,  5,  5,  0,-10,
     -5,  0,  5,  5,  5,  5,  0, -5,
      0,  0,  5,  5,  5,  5,  0, -5,
    -10,  5,  5,  5,  5,  5,  0,-10,
    -10,  0,  5,  0,  0,  0,  0,-10,
    -20,-10,-10, -5, -5,-10,-10,-20,
];

#[rustfmt::skip]
const KING_MG_SEF: PieceSquareTable = [
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -20,-30,-30,-40,-40,-30,-30,-20,
    -10,-20,-20,-20,-20,-20,-20,-10,
     20, 20,  0,  0,  0,  0, 20, 20,
     20, 30, 10,  0,  0, 10, 30, 20,
];

/// Michniewski also gives a king endgame table; unused until tapered eval.
#[allow(dead_code)]
#[rustfmt::skip]
const KING_EG_SEF: PieceSquareTable = [
    -50,-40,-30,-20,-20,-30,-40,-50,
    -30,-20,-10,  0,  0,-10,-20,-30,
    -30,-10, 20, 30, 30, 20,-10,-30,
    -30,-10, 30, 40, 40, 30,-10,-30,
    -30,-10, 30, 40, 40, 30,-10,-30,
    -30,-10, 20, 30, 30, 20,-10,-30,
    -30,-30,  0,  0,  0,  0,-30,-30,
    -50,-30,-30,-30,-30,-30,-30,-50,
];

const WHITE_PAWN: PieceSquareTable = flip(PAWN_SEF);
const WHITE_KNIGHT: PieceSquareTable = flip(KNIGHT_SEF);
const WHITE_BISHOP: PieceSquareTable = flip(BISHOP_SEF);
const WHITE_ROOK: PieceSquareTable = flip(ROOK_SEF);
const WHITE_QUEEN: PieceSquareTable = flip(QUEEN_SEF);
const WHITE_KING: PieceSquareTable = flip(KING_MG_SEF);

const fn flip(t: [i16; 64]) -> [i16; 64] {
    let mut out = [0; 64];
    let mut i = 0;
    while i < 64 {
        out[i] = t[i ^ 56];
        i += 1;
    }
    out
}

const BLACK_PAWN: PieceSquareTable = flip(WHITE_PAWN);
const BLACK_KNIGHT: PieceSquareTable = flip(WHITE_KNIGHT);
const BLACK_BISHOP: PieceSquareTable = flip(WHITE_BISHOP);
const BLACK_ROOK: PieceSquareTable = flip(WHITE_ROOK);
const BLACK_QUEEN: PieceSquareTable = flip(WHITE_QUEEN);
const BLACK_KING: PieceSquareTable = flip(WHITE_KING);

pub const PSQT: [[PieceSquareTable; 6]; 2] = [
    [
        WHITE_PAWN,
        WHITE_KNIGHT,
        WHITE_BISHOP,
        WHITE_ROOK,
        WHITE_QUEEN,
        WHITE_KING,
    ],
    [
        BLACK_PAWN,
        BLACK_KNIGHT,
        BLACK_BISHOP,
        BLACK_ROOK,
        BLACK_QUEEN,
        BLACK_KING,
    ],
];

pub fn apply(board: &Board) -> [i16; 2] {
    let mut white_score = 0;
    let mut black_score = 0;

    for side in [crate::board::Side::White, crate::board::Side::Black] {
        for piece in [
            crate::board::Piece::Pawn,
            crate::board::Piece::Knight,
            crate::board::Piece::Bishop,
            crate::board::Piece::Rook,
            crate::board::Piece::Queen,
            crate::board::Piece::King,
        ] {
            let bitboard = board.board[side][piece];
            for square in bitboard.indices() {
                let score = PSQT[side as usize][piece as usize][square.idx() as usize];
                if side == crate::board::Side::White {
                    white_score += score;
                } else {
                    black_score += score;
                }
            }
        }
    }

    [white_score, black_score]
}

const MIN_SCORE: i16 = -30000;

pub static NODE_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn negamax(board: &Board, depth: u8, alpha: i16, beta: i16, ply: i16, cfg: &SearchOptions) -> i16 {
    NODE_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if depth == 0 {
        let score = board.psqt[White as usize] - board.psqt[Black as usize];
        return score * if board.side == White { 1 } else { -1 };
    }

    let mut alpha = alpha;
    let mut best_score = MIN_SCORE;

    let mut moves = board.generate_all_moves();
    if moves.is_empty() {
        // Checkmate or stalemate
        if board.in_check() {
            return MIN_SCORE + ply; // Checkmate
        } else {
            return 0; // Stalemate
        }
    }
    if cfg.sort {
        moves.sort_by(|a, b| mvv_lva(b).cmp(&mvv_lva(a)));
    }

    for mv in moves.iter() {
        let mut new_board = board.clone();
        new_board.make_move(*mv);
        let score = -negamax(&new_board, depth - 1, -beta, -alpha, ply + 1, cfg);

        if score > best_score {
            best_score = score;
        }
        if score > alpha {
            alpha = score;
        }
        if alpha >= beta {
            break; // Beta cutoff
        }
    }

    best_score
}

fn mvv_lva(m: &Move) -> i16 {
    match m.piece_captured() {
        Some(victim) => 1000 + ((victim as i16) << 4) - m.piece_moved() as i16,
        None if m.promotion_piece() == Some(Piece::Queen) => 900, // near queen-capture tier
        None => 0,
    }
}

pub struct SearchOptions {
    pub depth: u8,
    pub sort: bool,
}
pub fn search(board: &Board, options: &SearchOptions) -> Option<(Move, i16)> {
    let mut moves = board.generate_all_moves();
    if moves.is_empty() {
        return None; // No legal moves available
    }
    let mut best_move = moves[0]; // guaranteed non-empty: go's 0000 path ran first
    let mut best_score = MIN_SCORE;

    if options.sort {
        moves.sort_by(|a, b| mvv_lva(b).cmp(&mvv_lva(a)));
    }

    for mv in moves.iter() {
        let mut child = board.clone();
        child.make_move(*mv);
        let score = -negamax(
            &child,
            options.depth,
            MIN_SCORE,
            -best_score.max(MIN_SCORE),
            1,
            options,
        );
        if score > best_score {
            best_score = score;
            best_move = *mv;
        }
    }
    Some((best_move, best_score))
}

#[cfg(test)]
mod tests {
    use crate::board::Piece;

    use super::*;

    // Semantic anchors: pin the table orientation absolutely. The symmetry
    // between WHITE and BLACK tables survives a double-flip mistake; "advanced
    // pawns score higher" and "castled king scores higher" do not.
    #[test]
    fn tables_are_oriented_for_a1_equals_zero() {
        use crate::board::Square;
        // e5 (+25) must beat e2 (-20) for White...
        assert!(WHITE_PAWN[Square::E5 as usize] > WHITE_PAWN[Square::E2 as usize]);
        // ...and mirrored for Black: e4 must beat e7.
        assert!(BLACK_PAWN[Square::E4 as usize] > BLACK_PAWN[Square::E7 as usize]);
        // White king: g1 (castled, +10... actually +30 region) beats e4 (center, -40).
        assert!(WHITE_KING[Square::G1 as usize] > WHITE_KING[Square::E4 as usize]);
    }

    #[test]
    fn test_piece_values() {
        assert_eq!(PIECE_VALUES[Piece::PAWN as usize], 100);
        assert_eq!(PIECE_VALUES[Piece::KNIGHT as usize], 300);
        assert_eq!(PIECE_VALUES[Piece::BISHOP as usize], 300);
        assert_eq!(PIECE_VALUES[Piece::ROOK as usize], 450);
        assert_eq!(PIECE_VALUES[Piece::QUEEN as usize], 950);
        assert_eq!(PIECE_VALUES[Piece::KING as usize], 0);
    }
}
