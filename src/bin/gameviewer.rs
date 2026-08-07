//! Render a match PGN (fastchess output) as a self-contained HTML game viewer:
//!   cargo run --bin gameviewer -- sprt0.pgn [out.html]
//! Games are replayed through our own parser/movegen/make_move, so the viewer
//! inherits the engine's rules instead of re-implementing chess in JS.

use chessanalyzer::{
    board::{Board, Indice, Side, Square},
    fen::print_fen,
    moves::Move,
    perft::to_uci,
    pgn,
};

const TEMPLATE: &str = include_str!("games_viewer.html");

struct Ply {
    san: String,
    uci: String,
    fen: String,
    comment: String,
}

struct GameData {
    tags: Vec<(String, String)>,
    start_fen: String,
    plies: Vec<Ply>,
    error: Option<String>,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(input) = args.next() else {
        eprintln!("usage: gameviewer <match.pgn> [out.html]");
        std::process::exit(2);
    };
    let output = args
        .next()
        .unwrap_or_else(|| format!("{}.html", input.trim_end_matches(".pgn")));

    let text = std::fs::read_to_string(&input).expect("failed to read pgn file");
    let games: Vec<GameData> = split_games(&text).into_iter().map(replay_game).collect();
    if games.is_empty() {
        eprintln!("no games found in {input}");
        std::process::exit(1);
    }

    let html = TEMPLATE.replace("/*__DATA__*/null", &to_json(&input, &games));
    std::fs::write(&output, html).expect("failed to write html");
    println!(
        "{} game(s) -> {}{}",
        games.len(),
        output,
        games
            .iter()
            .filter(|g| g.error.is_some())
            .count()
            .checked_sub(0)
            .filter(|n| *n > 0)
            .map(|n| format!(" ({n} with replay errors)"))
            .unwrap_or_default()
    );
}

/// Split a PGN file into (tag-lines, movetext) chunks.
fn split_games(text: &str) -> Vec<(Vec<(String, String)>, String)> {
    let mut games = Vec::new();
    let mut tags: Vec<(String, String)> = Vec::new();
    let mut movetext = String::new();

    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            if !movetext.trim().is_empty() {
                games.push((std::mem::take(&mut tags), std::mem::take(&mut movetext)));
            }
            if let Some((key, rest)) = line[1..line.len() - 1].split_once(' ') {
                tags.push((key.to_string(), rest.trim().trim_matches('"').to_string()));
            }
        } else if !line.is_empty() {
            movetext.push_str(line);
            movetext.push(' ');
        }
    }
    if !movetext.trim().is_empty() {
        games.push((tags, movetext));
    }
    games
}

/// Movetext -> ordered (san, comment) pairs; move numbers/results dropped.
fn tokenize(movetext: &str) -> Vec<(String, String)> {
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_comment = false;
    for c in movetext.chars() {
        if in_comment {
            cur.push(c);
            if c == '}' {
                tokens.push(std::mem::take(&mut cur));
                in_comment = false;
            }
        } else if c == '{' {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            cur.push('{');
            in_comment = true;
        } else if c.is_whitespace() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }

    let mut plies: Vec<(String, String)> = Vec::new();
    for t in tokens {
        if t.starts_with('{') {
            if let Some(last) = plies.last_mut() {
                last.1 = t.trim_matches(['{', '}']).trim().to_string();
            }
        } else if t.ends_with('.') || matches!(t.as_str(), "1-0" | "0-1" | "1/2-1/2" | "*") {
            continue;
        } else {
            plies.push((t, String::new()));
        }
    }
    plies
}

fn replay_game((tags, movetext): (Vec<(String, String)>, String)) -> GameData {
    let mut board = Board::initial();
    let start_fen = print_fen(&board);
    let mut plies = Vec::new();
    let mut error = None;

    for (san, comment) in tokenize(&movetext) {
        let mut pm = pgn::parse_move_pgn(&san);
        // The single-move parser leaves the castle target as a placeholder;
        // resolve it for the side to move.
        match pm.castle {
            Some(true) => {
                pm.to = if board.side() == Side::White {
                    Square::C1
                } else {
                    Square::C8
                }
            }
            Some(false) => {
                pm.to = if board.side() == Side::White {
                    Square::G1
                } else {
                    Square::G8
                }
            }
            None => {}
        }
        let Some(mv) = find_matching_move(&board, &pm) else {
            error = Some(format!(
                "no legal move matches '{san}' at ply {}",
                plies.len() + 1
            ));
            break;
        };
        board.make_move(mv);
        plies.push(Ply {
            san,
            uci: to_uci(&mv),
            fen: print_fen(&board),
            comment,
        });
    }

    GameData {
        tags,
        start_fen,
        plies,
        error,
    }
}

fn find_matching_move(board: &Board, pm: &pgn::Move) -> Option<Move> {
    board.generate_all_moves().iter().copied().find(|m| {
        let from = Square::from(m.from());
        Indice::from(pm.to) == m.to()
            && pm.piece == m.piece_moved()
            && pm.from_vrank.is_none_or(|f| f == from.file())
            && pm.from_hrank.is_none_or(|r| r == from.rank())
            && pm.promoting == m.promotion_piece()
    })
}

fn to_json(file: &str, games: &[GameData]) -> String {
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
    let games: Vec<String> = games
        .iter()
        .map(|g| {
            let tags: Vec<String> = g
                .tags
                .iter()
                .map(|(k, v)| format!("{}:{}", s(k), s(v)))
                .collect();
            let plies: Vec<String> = g
                .plies
                .iter()
                .map(|p| {
                    format!(
                        "{{\"san\":{},\"uci\":{},\"fen\":{},\"comment\":{}}}",
                        s(&p.san),
                        s(&p.uci),
                        s(&p.fen),
                        s(&p.comment)
                    )
                })
                .collect();
            format!(
                "{{\"tags\":{{{}}},\"startFen\":{},\"plies\":[{}],\"error\":{}}}",
                tags.join(","),
                s(&g.start_fen),
                plies.join(","),
                g.error.as_deref().map(s).unwrap_or_else(|| "null".into()),
            )
        })
        .collect();
    format!("{{\"file\":{},\"games\":[{}]}}", s(file), games.join(","))
}
