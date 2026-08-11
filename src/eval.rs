use std::{cmp::min, time::Duration};

use crate::{
    array::FixedSizeArray,
    board::{
        Board, Piece,
        Side::{self},
    },
    moves::Move,
    perft,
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

    for side in [Side::White, Side::Black] {
        for piece in [
            Piece::Pawn,
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
            Piece::King,
        ] {
            let bitboard = board.board[side][piece];
            for square in bitboard.indices() {
                let score = PSQT[side as usize][piece as usize][square.idx() as usize]
                    + PIECE_VALUES[piece as usize];
                if side == Side::White {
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

fn quiesce(
    board: &Board,
    mut alpha: i16,
    beta: i16,
    search: &mut Search,
    cfg: &SearchOptions,
) -> Option<i16> {
    search.nodes += 1;

    if search.nodes & 4095 == 0 {
        if search.nodes >= cfg.maximum_nodes {
            return None;
        }
        let elapsed = search.start_time.elapsed();
        if elapsed + Duration::from_millis(20) >= search.budget {
            return None;
        }
    }

    let static_eval = board.psqt[board.side as usize] - board.psqt[board.side.opponent() as usize];
    if static_eval >= beta {
        return Some(beta);
    }
    if static_eval > alpha {
        alpha = static_eval;
    }
    let mut best_score = static_eval;

    let mut moves = board.generate_all_moves();
    moves.sort_by(|a, b| mvv_lva(b).cmp(&mvv_lva(a)));

    for mv in moves.iter() {
        if mv.piece_captured().is_some() || matches!(mv.promotion_piece(), Some(Piece::Queen)) {
            let mut new_board = board.clone();
            new_board.make_move(*mv);
            let score = -quiesce(&new_board, -beta, -alpha, search, cfg)?;
            if score >= beta {
                return Some(beta);
            }
            if score > best_score {
                best_score = score;
            }
            if score > alpha {
                alpha = score;
            }
        }
    }
    Some(best_score)
}

fn negamax(
    board: &Board,
    depth: u8,
    alpha: i16,
    beta: i16,
    ply: i16,
    cfg: &SearchOptions,
    search: &mut Search,
) -> Option<i16> {
    if depth == 0 {
        return quiesce(board, alpha, beta, search, cfg);
    }

    if search.nodes & 4095 == 0 {
        if search.nodes >= cfg.maximum_nodes {
            return None;
        }
        let elapsed = search.start_time.elapsed();
        if elapsed + Duration::from_millis(20) >= search.budget {
            return None;
        }
    }

    search.nodes += 1;

    if board.halfmove_clock >= 100 {
        return Some(0);
    }

    // Repetition scan — ANCESTORS ONLY. The parent pushed THIS node's hash
    // before recursing, so the last history entry is us: scanning it would
    // make every node a phantom "repetition" of itself (score 0, tree dead).
    if search
        .history
        .iter()
        .take(search.history.len() - 1)
        .any(|h| *h == board.hash)
    {
        return Some(0);
    }

    let mut alpha = alpha;
    let mut best_score = MIN_SCORE;

    let mut moves = board.generate_all_moves();
    if moves.is_empty() {
        // Checkmate or stalemate
        if board.in_check() {
            return Some(MIN_SCORE + ply); // Checkmate
        } else {
            return Some(0); // Stalemate
        }
    }

    moves.sort_by(|a, b| mvv_lva(b).cmp(&mvv_lva(a)));

    for mv in moves.iter() {
        let mut new_board = board.clone();
        new_board.make_move(*mv);
        search.history.push(new_board.hash);
        let score = negamax(&new_board, depth - 1, -beta, -alpha, ply + 1, cfg, search);
        search.history.pop();
        let score = -score?;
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

    Some(best_score)
}

fn mvv_lva(m: &Move) -> i16 {
    match m.piece_captured() {
        Some(victim) => 1000 + ((victim as i16) << 4) - m.piece_moved() as i16,
        None if m.promotion_piece() == Some(Piece::Queen) => 900, // near queen-capture tier
        None => 0,
    }
}

pub struct SearchOptions {
    pub movetime: std::time::Duration,
    pub time: [std::time::Duration; 2],
    pub inc: [std::time::Duration; 2],
    pub max_depth: u8,
    pub maximum_nodes: usize,
    pub report: bool,
}

pub struct Search {
    pub start_time: std::time::Instant,
    pub nodes: usize,
    pub budget: std::time::Duration,
    pub history: FixedSizeArray<u64, 256>,
    pub max_depth: u8,
}

impl Default for SearchOptions {
    fn default() -> Self {
        SearchOptions {
            max_depth: 8,
            movetime: std::time::Duration::MAX,
            time: [std::time::Duration::MAX, std::time::Duration::MAX],
            inc: [
                std::time::Duration::from_secs(0),
                std::time::Duration::from_secs(0),
            ],
            maximum_nodes: usize::MAX,
            report: false,
        }
    }
}

impl Search {
    pub fn new(board: &Board, cfg: &SearchOptions, history: Vec<u64>) -> Self {
        Search {
            start_time: std::time::Instant::now(),
            nodes: 0,
            budget: min(
                cfg.movetime,
                cfg.time[board.side as usize] / 30 + cfg.inc[board.side as usize],
            ),
            history: FixedSizeArray::from_slice(&history),
            max_depth: cfg.max_depth,
        }
    }
}

fn root_negamax(
    board: &Board,
    options: &SearchOptions,
    search: &mut Search,
) -> Option<(Move, i16)> {
    let mut moves = board.generate_all_moves();
    if moves.is_empty() {
        return None; // No legal moves available
    }
    let mut best_move = moves[0]; // guaranteed non-empty: go's 0000 path ran first
    let mut best_score = MIN_SCORE;

    moves.sort_by(|a, b| mvv_lva(b).cmp(&mvv_lva(a)));

    for mv in moves.iter() {
        let mut child = board.clone();
        child.make_move(*mv);
        search.history.push(child.hash);
        let score = negamax(
            &child,
            search.max_depth,
            MIN_SCORE,
            -best_score.max(MIN_SCORE),
            1,
            options,
            search,
        );
        search.history.pop();
        let score = -score?;
        if score > best_score {
            best_score = score;
            best_move = *mv;
        }
    }
    Some((best_move, best_score))
}

pub fn search(board: &Board, options: &SearchOptions, history: Vec<u64>) -> Option<(Move, i16)> {
    let mut result = None;
    let max_depth = options.max_depth;
    let mut search = Search::new(board, options, history);

    for depth in 1..=max_depth {
        search.max_depth = depth;
        let new_result = root_negamax(board, options, &mut search);
        if let Some((mv, score)) = new_result {
            result = Some((mv, score));
            if options.report {
                println!(
                    "info depth {depth} score cp {score} nodes {} time {} nps {} pv {}",
                    search.nodes,
                    search.start_time.elapsed().as_millis(),
                    search.nodes as u128 * 1000 / search.start_time.elapsed().as_millis().max(1),
                    perft::to_uci(&mv)
                );
            }
        } else {
            break; // Either no legal moves (checkmate/stalemate) or search was interrupted
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use Piece;

    use crate::board::Square;

    use super::*;

    // Semantic anchors: pin the table orientation absolutely. The symmetry
    // between WHITE and BLACK tables survives a double-flip mistake; "advanced
    // pawns score higher" and "castled king scores higher" do not.
    #[test]
    fn tables_are_oriented_for_a1_equals_zero() {
        use Square;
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
