//! Per-operation microbench for the copy-make decision:
//!   cargo run --release --bin bench
//! Measures clone, clone+make_move, and movegen per-op, then sizes them
//! against the full search's ns/node to bound what unmake_move could save.

use std::hint::black_box;
use std::time::Instant;

use chessanalyzer::board::Board;

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

fn per_op(total: std::time::Duration, iters: u64) -> f64 {
    total.as_nanos() as f64 / iters as f64
}

/// Run `f` in `batches` batches of `iters`, return best (min) ns/op.
/// Min-of-N is the microbench statistic least polluted by scheduling,
/// E-core placement, and thermal noise.
fn best_of<F: FnMut(u64)>(batches: u32, iters: u64, mut f: F) -> f64 {
    let mut best = f64::INFINITY;
    for _ in 0..batches {
        let t0 = Instant::now();
        f(iters);
        best = best.min(per_op(t0.elapsed(), iters));
    }
    best
}

fn main() {
    let board = Board::from_fen(KIWIPETE).unwrap();
    let moves = board.generate_all_moves();

    // Warmup: give the scheduler time to migrate us onto a performance core.
    let t0 = Instant::now();
    while t0.elapsed().as_millis() < 500 {
        black_box(black_box(&board).generate_all_moves());
    }

    let n: u64 = 5_000_000;

    // 1. clone only
    let clone_ns = best_of(5, n, |iters| {
        for _ in 0..iters {
            black_box(black_box(&board).clone());
        }
    });

    // 2. clone + make_move: the copy-make step exactly as search performs it
    let cm_ns = best_of(5, n, |iters| {
        for i in 0..iters {
            let mut b = black_box(&board).clone();
            b.make_move(moves[(i as usize) % moves.len()]);
            black_box(&b);
        }
    });

    // 3. movegen (the other big per-node cost)
    let movegen_ns = best_of(5, 500_000, |iters| {
        for _ in 0..iters {
            black_box(black_box(&board).generate_all_moves());
        }
    });

    println!("clone:            {clone_ns:8.1} ns");
    println!(
        "clone+make_move:  {cm_ns:8.1} ns  (make alone ≈ {:.1} ns)",
        cm_ns - clone_ns
    );
    println!("generate_moves:   {movegen_ns:8.1} ns");
    println!();
    println!(
        "unmake ceiling: saving the clone entirely would cut ≤ {:.1} ns/node \
         of a node that costs ≥ {:.1} ns (movegen alone) — ≤ {:.1}%",
        clone_ns,
        movegen_ns + cm_ns,
        100.0 * clone_ns / (movegen_ns + cm_ns)
    );
}
