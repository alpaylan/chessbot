use std::collections::HashMap;

use chessanalyzer::board::{Board, Piece, Side, Square};
use chessanalyzer::moves::Move;
use chessanalyzer::stockfish::Stockfish;

pub fn perft(board: &Board, depth: u32) -> u64 {
    let moves = board.generate_all_moves();
    if depth == 1 {
        return moves.iter().count() as u64; // bulk counting: skip making leaf moves
    }
    let mut nodes = 0;
    for mv in moves.iter() {
        let mut b = board.clone();
        b.make_move(*mv);
        b.switch_side();
        nodes += perft(&b, depth - 1);
    }
    nodes
}

/// Coordinate notation matching stockfish's `go perft` output: e2e4, e7e8q.
fn to_uci(mv: &Move) -> String {
    let mut s = format!("{}{}", Square::from(mv.from()), Square::from(mv.to()));
    if let Some(p) = mv.promotion_piece() {
        s.push(match p {
            Piece::Knight => 'n',
            Piece::Bishop => 'b',
            Piece::Rook => 'r',
            Piece::Queen => 'q',
            _ => panic!("invalid promotion piece: {p:?}"),
        });
    }
    s
}

pub fn divide(board: &Board, depth: u32) {
    let mut total = 0;
    for (mv, n) in divide_map(board, depth) {
        println!("{mv}: {n}");
        total += n;
    }
    println!("total: {total}");
}

/// Perft divide as a map: root move (uci string) -> subtree node count.
fn divide_map(board: &Board, depth: u32) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    for mv in board.generate_all_moves().iter() {
        let n = if depth == 1 {
            1
        } else {
            let mut b = board.clone();
            b.make_move(*mv);
            b.switch_side();
            perft(&b, depth - 1)
        };
        map.insert(to_uci(mv), n);
    }
    map
}

/// On a perft mismatch, diff our divide against stockfish's, descending into
/// the first mismatched subtree until the culprit move is named.
fn diagnose(fen: &str, mut depth: u32) -> String {
    let Some(mut sf) = Stockfish::spawn() else {
        return "(stockfish not found: install it or set STOCKFISH=/path to get an automatic divide diff)"
            .to_string();
    };
    let mut board = Board::from_fen(fen);
    let mut path: Vec<String> = Vec::new();
    let mut report = String::new();

    loop {
        let ours = divide_map(&board, depth);
        let theirs = sf.perft_divide(fen, &path, depth);
        let at = if path.is_empty() {
            "root".to_string()
        } else {
            format!("after {}", path.join(" "))
        };

        let mut missing: Vec<&String> = theirs.keys().filter(|m| !ours.contains_key(*m)).collect();
        let mut extra: Vec<&String> = ours.keys().filter(|m| !theirs.contains_key(*m)).collect();
        missing.sort();
        extra.sort();
        if !missing.is_empty() {
            report +=
                &format!("{at}: MISSING moves (stockfish generates, we don't): {missing:?}\n");
        }
        if !extra.is_empty() {
            report += &format!("{at}: ILLEGAL moves (we generate, stockfish doesn't): {extra:?}\n");
        }
        if !missing.is_empty() || !extra.is_empty() {
            return report;
        }

        // Same move set at this level: descend into the first subtree whose count differs.
        let mut mismatched: Vec<(&String, u64, u64)> = ours
            .iter()
            .filter_map(|(m, n)| {
                let t = theirs[m];
                (*n != t).then_some((m, *n, t))
            })
            .collect();
        mismatched.sort();
        let Some(&(mv, ours_n, sf_n)) = mismatched.first() else {
            report += &format!(
                "{at}: divide fully agrees with stockfish at depth {depth} — \
                 the expected constant in the test may be wrong\n"
            );
            return report;
        };
        report += &format!("{at}: {mv} subtree is {ours_n}, stockfish says {sf_n} — descending\n");

        let moves = board.generate_all_moves();
        let m = *moves
            .iter()
            .find(|m| to_uci(m) == *mv)
            .expect("divide key came from this move list");
        let mut b = board.clone();
        b.make_move(m);
        board = b;
        board.switch_side();
        path.push(mv.clone());
        depth -= 1;
    }
}

/// Assert a perft count; on mismatch, panic with an automatic divide diff
/// against stockfish that names the exact missing/illegal move.
fn assert_perft(fen: &str, depth: u32, expected: u64) {
    let board = Board::from_fen(fen);
    let got = perft(&board, depth);
    if got != expected {
        let report = diagnose(fen, depth);
        panic!("perft({depth}) = {got}, expected {expected}\n{report}");
    }
}

// Standard perft suite: https://www.chessprogramming.org/Perft_Results
// Each position ambushes a bug class the start position never exercises.
// Heavy depths live in `*_deep` tests: cargo test --release --test perft -- --ignored
#[cfg(test)]
mod tests {
    use super::*;

    const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    const POSITION_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
    const POSITION_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
    const POSITION_4_MIRRORED: &str =
        "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1";
    const POSITION_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
    const POSITION_6: &str =
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

    #[test]
    fn perft_initial_position() {
        assert_perft(STARTPOS, 1, 20);
        assert_perft(STARTPOS, 2, 400);
        assert_perft(STARTPOS, 3, 8_902);
        assert_perft(STARTPOS, 4, 197_281);
        assert_perft(STARTPOS, 5, 4_865_609);
    }

    // Castling (both sides, through check), pins, ep, checks.
    #[test]
    fn perft_kiwipete_position() {
        assert_perft(KIWIPETE, 1, 48);
        assert_perft(KIWIPETE, 2, 2_039);
        assert_perft(KIWIPETE, 3, 97_862);
        assert_perft(KIWIPETE, 4, 4_085_603);
    }

    // En passant legality, including ep capture exposing the king along rank 5.
    #[test]
    fn perft_position_3() {
        assert_perft(POSITION_3, 1, 14);
        assert_perft(POSITION_3, 2, 191);
        assert_perft(POSITION_3, 3, 2_812);
        assert_perft(POSITION_3, 4, 43_238);
        assert_perft(POSITION_3, 5, 674_624);
    }

    // Promotions (incl. capture-promotions and underpromotions), and
    // castling-rights removal when a rook is captured on its home square.
    #[test]
    fn perft_position_4() {
        assert_perft(POSITION_4, 1, 6);
        assert_perft(POSITION_4, 2, 264);
        assert_perft(POSITION_4, 3, 9_467);
        assert_perft(POSITION_4, 4, 422_333);
    }

    // Color-mirrored twin of position 4: identical counts, black to move.
    // A free white/black asymmetry test.
    #[test]
    fn perft_position_4_mirrored() {
        assert_perft(POSITION_4_MIRRORED, 1, 6);
        assert_perft(POSITION_4_MIRRORED, 2, 264);
        assert_perft(POSITION_4_MIRRORED, 3, 9_467);
        assert_perft(POSITION_4_MIRRORED, 4, 422_333);
    }

    // Promotions plus tactically constrained castling.
    #[test]
    fn perft_position_5() {
        assert_perft(POSITION_5, 1, 44);
        assert_perft(POSITION_5, 2, 1_486);
        assert_perft(POSITION_5, 3, 62_379);
        assert_perft(POSITION_5, 4, 2_103_487);
    }

    // Quiet, realistic middlegame as a general-coverage backstop.
    #[test]
    fn perft_position_6() {
        assert_perft(POSITION_6, 1, 46);
        assert_perft(POSITION_6, 2, 2_079);
        assert_perft(POSITION_6, 3, 89_890);
        assert_perft(POSITION_6, 4, 3_894_594);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_initial_position_deep() {
        assert_perft(STARTPOS, 6, 119_060_324);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_kiwipete_deep() {
        assert_perft(KIWIPETE, 5, 193_690_690);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_3_deep() {
        assert_perft(POSITION_3, 6, 11_030_083);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_4_deep() {
        assert_perft(POSITION_4, 5, 15_833_292);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_5_deep() {
        assert_perft(POSITION_5, 5, 89_941_194);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_6_deep() {
        assert_perft(POSITION_6, 5, 164_075_551);
    }
}
