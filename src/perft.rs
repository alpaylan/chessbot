//! Perft (move-path enumeration) with a stockfish-backed self-diagnosis:
//! on a count mismatch, `assert_perft` diffs our divide against stockfish's,
//! descending into the first mismatched subtree until the culprit move is named.

use std::collections::HashMap;

use crate::board::{Board, Piece, Side, Square};
use crate::moves::Move;
use crate::stockfish::Stockfish;

pub fn perft(board: &Board, depth: u32) -> u64 {
    let moves = board.generate_all_moves();
    if depth == 1 {
        return moves.iter().count() as u64; // bulk counting: skip making leaf moves
    }
    let mut nodes = 0;
    for mv in moves.iter() {
        let mut b = board.clone();
        b.make_move(*mv);
        b.side_to_move = b.side_to_move.opponent();
        nodes += perft(&b, depth - 1);
    }
    nodes
}

/// Coordinate notation matching stockfish's `go perft` output: e2e4, e7e8q.
pub fn to_uci(mv: &Move) -> String {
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
pub fn divide_map(board: &Board, depth: u32) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    for mv in board.generate_all_moves().iter() {
        let n = if depth == 1 {
            1
        } else {
            let mut b = board.clone();
            b.make_move(*mv);
            b.side_to_move = b.side_to_move.opponent();
            perft(&b, depth - 1)
        };
        map.insert(to_uci(mv), n);
    }
    map
}

/// The node where our movegen and stockfish's disagree, with both divide maps.
pub struct Divergence {
    pub root_fen: String,
    pub root_depth: u32,
    /// Moves played from the root to reach the divergence node.
    pub path: Vec<String>,
    pub node_fen: String,
    pub node_depth: u32,
    pub side_to_move: Side,
    /// Our divide at the node: uci move -> subtree count. Sorted by move.
    pub ours: Vec<(String, u64)>,
    /// Stockfish's divide at the node. Sorted by move.
    pub theirs: Vec<(String, u64)>,
}

/// On a perft mismatch, diff our divide against stockfish's, descending into
/// the first mismatched subtree until the culprit move is named.
pub fn diagnose(fen: &str, depth: u32) -> String {
    diagnose_full(fen, depth).0
}

/// Like [`diagnose`], but also returns the structured divergence for rendering.
pub fn diagnose_full(fen: &str, mut depth: u32) -> (String, Option<Divergence>) {
    let Some(mut sf) = Stockfish::spawn() else {
        return (
            "(stockfish not found: install it or set STOCKFISH=/path to get an automatic divide diff)"
                .to_string(),
            None,
        );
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
        let divergence = |ours: &HashMap<String, u64>, theirs: &HashMap<String, u64>| {
            let mut o: Vec<(String, u64)> = ours.iter().map(|(m, n)| (m.clone(), *n)).collect();
            let mut t: Vec<(String, u64)> = theirs.iter().map(|(m, n)| (m.clone(), *n)).collect();
            o.sort();
            t.sort();
            Divergence {
                root_fen: fen.to_string(),
                root_depth: depth + path.len() as u32,
                path: path.clone(),
                node_fen: crate::fen::print_fen(&board),
                node_depth: depth,
                side_to_move: board.side_to_move,
                ours: o,
                theirs: t,
            }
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
            let d = divergence(&ours, &theirs);
            return (report, Some(d));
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
                 the expected count may be wrong\n"
            );
            return (report, None);
        };
        report += &format!("{at}: {mv} subtree is {ours_n}, stockfish says {sf_n} — descending\n");

        if depth == 1 {
            // Same move set, same (unit) counts can't mismatch at depth 1;
            // defensive: stop with what we have rather than descend to 0.
            let d = divergence(&ours, &theirs);
            return (report, Some(d));
        }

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

/// The side to move according to a FEN string's second field.
pub fn side_to_move(fen: &str) -> Side {
    match fen.split_whitespace().nth(1) {
        Some("b") => Side::Black,
        _ => Side::White,
    }
}

/// Assert a perft count; on mismatch, panic with an automatic divide diff
/// against stockfish that names the exact missing/illegal move, and write a
/// self-contained HTML report (board + both engines' moves) to
/// `perft_failures/` for visual inspection.
pub fn assert_perft(fen: &str, depth: u32, expected: u64) {
    let board = Board::from_fen(fen);
    let got = perft(&board, depth);
    if got != expected {
        let (report, divergence) = diagnose_full(fen, depth);
        let visual = match divergence.as_ref().map(write_report) {
            Some(Ok(path)) => format!("visual report: {}", path.display()),
            Some(Err(e)) => format!("(failed to write visual report: {e})"),
            None => String::new(),
        };
        panic!("perft({depth}) = {got}, expected {expected} for {fen}\n{report}{visual}");
    }
}

const REPORT_DIR: &str = "perft_failures";
const REPORT_TEMPLATE: &str = include_str!("perft_report.html");

/// Render a divergence as a self-contained HTML page in `perft_failures/`.
/// The file name is a stable hash of the root position and depth, so the same
/// failure overwrites its previous report instead of accumulating copies.
pub fn write_report(d: &Divergence) -> std::io::Result<std::path::PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (&d.root_fen, d.root_depth).hash(&mut h);
    let path =
        std::path::PathBuf::from(REPORT_DIR).join(format!("failure_{:016x}.html", h.finish()));

    std::fs::create_dir_all(REPORT_DIR)?;
    let html = REPORT_TEMPLATE.replace("/*__DATA__*/null", &report_json(d));
    std::fs::write(&path, html)?;
    Ok(path)
}

fn report_json(d: &Divergence) -> String {
    fn s(v: &str) -> String {
        let mut out = String::with_capacity(v.len() + 2);
        out.push('"');
        for c in v.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
    fn map(entries: &[(String, u64)]) -> String {
        let body: Vec<String> = entries
            .iter()
            .map(|(m, n)| format!("{}:{n}", s(m)))
            .collect();
        format!("{{{}}}", body.join(","))
    }
    let path: Vec<String> = d.path.iter().map(|m| s(m)).collect();
    format!(
        "{{\"rootFen\":{},\"rootDepth\":{},\"path\":[{}],\"nodeFen\":{},\"nodeDepth\":{},\"sideToMove\":{},\"ours\":{},\"theirs\":{}}}",
        s(&d.root_fen),
        d.root_depth,
        path.join(","),
        s(&d.node_fen),
        d.node_depth,
        s(match d.side_to_move {
            Side::White => "white",
            Side::Black => "black",
        }),
        map(&d.ours),
        map(&d.theirs),
    )
}
