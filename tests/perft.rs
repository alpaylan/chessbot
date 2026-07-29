use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use chessanalyzer::board::{Board, Piece, Side, Square};
use chessanalyzer::moves::Move;

pub fn perft(board: &Board, side: Side, depth: u32) -> u64 {
    let moves = board.generate_all_moves(side);
    if depth == 1 {
        return moves.iter().count() as u64; // bulk counting: skip making leaf moves
    }
    let mut nodes = 0;
    for mv in moves.iter() {
        let mut b = board.clone();
        b.make_move(*mv, side);
        nodes += perft(&b, side.opponent(), depth - 1);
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
            _ => '?',
        });
    }
    s
}

pub fn divide(board: &Board, side: Side, depth: u32) {
    let mut total = 0;
    for (mv, n) in divide_map(board, side, depth) {
        println!("{mv}: {n}");
        total += n;
    }
    println!("total: {total}");
}

/// Perft divide as a map: root move (uci string) -> subtree node count.
fn divide_map(board: &Board, side: Side, depth: u32) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    for mv in board.generate_all_moves(side).iter() {
        let n = if depth == 1 {
            1
        } else {
            let mut b = board.clone();
            b.make_move(*mv, side);
            perft(&b, side.opponent(), depth - 1)
        };
        map.insert(to_uci(mv), n);
    }
    map
}

/// A stockfish process used as the perft oracle.
struct Stockfish {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Stockfish {
    fn spawn() -> Option<Self> {
        let path = std::env::var("STOCKFISH").unwrap_or_else(|_| "stockfish".to_string());
        let mut child = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdin = child.stdin.take()?;
        let stdout = BufReader::new(child.stdout.take()?);
        Some(Stockfish {
            child,
            stdin,
            stdout,
        })
    }

    /// `go perft <depth>` from `fen` after playing `moves`; parses the divide output.
    fn perft_divide(&mut self, fen: &str, moves: &[String], depth: u32) -> HashMap<String, u64> {
        if moves.is_empty() {
            writeln!(self.stdin, "position fen {fen}").unwrap();
        } else {
            writeln!(self.stdin, "position fen {fen} moves {}", moves.join(" ")).unwrap();
        }
        writeln!(self.stdin, "go perft {depth}").unwrap();
        self.stdin.flush().unwrap();

        let mut map = HashMap::new();
        let mut line = String::new();
        loop {
            line.clear();
            if self.stdout.read_line(&mut line).unwrap() == 0 {
                break; // process died; return what we have
            }
            let line = line.trim();
            if line.starts_with("Nodes searched") {
                break;
            }
            if let Some((mv, count)) = line.split_once(':') {
                if (4..=5).contains(&mv.len()) {
                    if let Ok(n) = count.trim().parse::<u64>() {
                        map.insert(mv.to_string(), n);
                    }
                }
            }
        }
        map
    }
}

impl Drop for Stockfish {
    fn drop(&mut self) {
        let _ = writeln!(self.stdin, "quit");
        let _ = self.child.wait();
    }
}

/// On a perft mismatch, diff our divide against stockfish's, descending into
/// the first mismatched subtree until the culprit move is named.
fn diagnose(fen: &str, mut side: Side, mut depth: u32) -> String {
    let Some(mut sf) = Stockfish::spawn() else {
        return "(stockfish not found: install it or set STOCKFISH=/path to get an automatic divide diff)"
            .to_string();
    };
    let mut board = Board::from_fen(fen);
    let mut path: Vec<String> = Vec::new();
    let mut report = String::new();

    loop {
        let ours = divide_map(&board, side, depth);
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
            report += &format!("{at}: MISSING moves (stockfish generates, we don't): {missing:?}\n");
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

        let moves = board.generate_all_moves(side);
        let m = *moves
            .iter()
            .find(|m| to_uci(m) == *mv)
            .expect("divide key came from this move list");
        let mut b = board.clone();
        b.make_move(m, side);
        board = b;
        side = side.opponent();
        path.push(mv.clone());
        depth -= 1;
    }
}

/// Assert a perft count; on mismatch, panic with an automatic divide diff
/// against stockfish that names the exact missing/illegal move.
fn assert_perft(fen: &str, side: Side, depth: u32, expected: u64) {
    let board = Board::from_fen(fen);
    let got = perft(&board, side, depth);
    if got != expected {
        let report = diagnose(fen, side, depth);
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
        assert_perft(STARTPOS, Side::White, 1, 20);
        assert_perft(STARTPOS, Side::White, 2, 400);
        assert_perft(STARTPOS, Side::White, 3, 8_902);
        assert_perft(STARTPOS, Side::White, 4, 197_281);
        assert_perft(STARTPOS, Side::White, 5, 4_865_609);
    }

    // Castling (both sides, through check), pins, ep, checks.
    #[test]
    fn perft_kiwipete_position() {
        assert_perft(KIWIPETE, Side::White, 1, 48);
        assert_perft(KIWIPETE, Side::White, 2, 2_039);
        assert_perft(KIWIPETE, Side::White, 3, 97_862);
        assert_perft(KIWIPETE, Side::White, 4, 4_085_603);
    }

    // En passant legality, including ep capture exposing the king along rank 5.
    #[test]
    fn perft_position_3() {
        assert_perft(POSITION_3, Side::White, 1, 14);
        assert_perft(POSITION_3, Side::White, 2, 191);
        assert_perft(POSITION_3, Side::White, 3, 2_812);
        assert_perft(POSITION_3, Side::White, 4, 43_238);
        assert_perft(POSITION_3, Side::White, 5, 674_624);
    }

    // Promotions (incl. capture-promotions and underpromotions), and
    // castling-rights removal when a rook is captured on its home square.
    #[test]
    fn perft_position_4() {
        assert_perft(POSITION_4, Side::White, 1, 6);
        assert_perft(POSITION_4, Side::White, 2, 264);
        assert_perft(POSITION_4, Side::White, 3, 9_467);
        assert_perft(POSITION_4, Side::White, 4, 422_333);
    }

    // Color-mirrored twin of position 4: identical counts, black to move.
    // A free white/black asymmetry test.
    #[test]
    fn perft_position_4_mirrored() {
        assert_perft(POSITION_4_MIRRORED, Side::Black, 1, 6);
        assert_perft(POSITION_4_MIRRORED, Side::Black, 2, 264);
        assert_perft(POSITION_4_MIRRORED, Side::Black, 3, 9_467);
        assert_perft(POSITION_4_MIRRORED, Side::Black, 4, 422_333);
    }

    // Promotions plus tactically constrained castling.
    #[test]
    fn perft_position_5() {
        assert_perft(POSITION_5, Side::White, 1, 44);
        assert_perft(POSITION_5, Side::White, 2, 1_486);
        assert_perft(POSITION_5, Side::White, 3, 62_379);
        assert_perft(POSITION_5, Side::White, 4, 2_103_487);
    }

    // Quiet, realistic middlegame as a general-coverage backstop.
    #[test]
    fn perft_position_6() {
        assert_perft(POSITION_6, Side::White, 1, 46);
        assert_perft(POSITION_6, Side::White, 2, 2_079);
        assert_perft(POSITION_6, Side::White, 3, 89_890);
        assert_perft(POSITION_6, Side::White, 4, 3_894_594);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_initial_position_deep() {
        assert_perft(STARTPOS, Side::White, 6, 119_060_324);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_kiwipete_deep() {
        assert_perft(KIWIPETE, Side::White, 5, 193_690_690);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_3_deep() {
        assert_perft(POSITION_3, Side::White, 6, 11_030_083);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_4_deep() {
        assert_perft(POSITION_4, Side::White, 5, 15_833_292);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_5_deep() {
        assert_perft(POSITION_5, Side::White, 5, 89_941_194);
    }

    #[test]
    #[ignore = "heavy: run with --release -- --ignored"]
    fn perft_position_6_deep() {
        assert_perft(POSITION_6, Side::White, 5, 164_075_551);
    }
}
