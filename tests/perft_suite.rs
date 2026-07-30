//! Runs the classic 127-position perft suite (Ethereal's standard.epd, the
//! lineage of ROCE's perftsuite.epd). Each line: `<fen> ;D1 n ;D2 n ...`.
//!
//! The always-on test runs every position at the depths whose expected node
//! count fits a small budget; the full suite runs behind --ignored:
//!   cargo test --release --test perft_suite -- --ignored

use chessanalyzer::perft::assert_perft;

const SUITE: &str = include_str!("data/standard.epd");

/// (fen, [(depth, expected_nodes), ...])
fn parse_suite() -> Vec<(&'static str, Vec<(u32, u64)>)> {
    SUITE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut parts = line.split(" ;D");
            let fen = parts.next().expect("epd line has a fen").trim();
            let depths = parts
                .map(|p| {
                    let (d, n) = p
                        .trim()
                        .split_once(' ')
                        .expect("`;Dn count` field is well-formed");
                    (
                        d.parse().expect("depth is a number"),
                        n.trim().parse().expect("count is a number"),
                    )
                })
                .collect();
            (fen, depths)
        })
        .collect()
}

fn run_suite(node_budget: u64) {
    let mut positions = 0;
    let mut assertions = 0;
    for (fen, depths) in parse_suite() {
        println!("perft suite: testing {fen}");
        positions += 1;
        for (depth, expected) in depths {
            if expected > node_budget {
                break; // depths are ascending; everything further is bigger
            }
            assert_perft(fen, depth, expected);
            assertions += 1;
        }
    }
    println!("perft suite: {assertions} assertions over {positions} positions");
}

#[test]
fn perft_suite_fast() {
    // Small budget per assertion: whole run stays in seconds, still covers
    // all 127 positions at their shallow depths.
    run_suite(50_000_000);
}

#[test]
#[ignore = "heavy: run with --release -- --ignored"]
fn perft_suite_full() {
    // Everything the file lists, capped to keep single entries bounded
    // (largest are startpos D6 ~119M and kiwipete D5 ~194M).
    run_suite(250_000_000);
}
