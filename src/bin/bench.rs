use std::time::Duration;

use chessanalyzer::{
    eval::{SearchOptions, NODE_COUNTER},
    random::{self, random_board, rng},
};

fn run_once(rng: &mut random::Rng, config: &SearchOptions) -> Option<(Duration, usize)> {
    let board = random_board(rng);
    let t0 = std::time::Instant::now();
    let rs = chessanalyzer::eval::search(&board, &config);
    let duration = t0.elapsed();
    let result = if rs.is_some() {
        Some((
            duration,
            NODE_COUNTER.load(std::sync::atomic::Ordering::Relaxed),
        ))
    } else {
        None
    };
    NODE_COUNTER.store(0, std::sync::atomic::Ordering::Relaxed);
    result
}

fn run_one_batch(mut rng: random::Rng, config: SearchOptions) {
    let mut total_duration = std::time::Duration::new(0, 0);
    let mut count = 0;
    let mut node_count = 0;

    for _ in 0..1 {
        if let Some((duration, nodes)) = run_once(&mut rng, &config) {
            total_duration += duration;
            count += 1;
            node_count += nodes;
        }
    }

    println!(
        "Average duration for {} random boards: {:?} for {} (depth={}, sort={})",
        count,
        total_duration / count,
        node_count as u32 / count,
        config.depth,
        config.sort
    );
}

fn main() {
    let root = rng();

    for depth in 1..=5 {
        let config = SearchOptions { depth, sort: false };
        run_one_batch(root.clone(), config);
    }

    for depth in 1..=9 {
        let config = SearchOptions { depth, sort: true };
        run_one_batch(root.clone(), config);
    }
}
