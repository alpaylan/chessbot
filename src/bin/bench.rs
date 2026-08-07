use std::time::Duration;

use chessanalyzer::{
    eval::SearchOptions,
    random::{self, random_board, rng},
};

fn run_once(rng: &mut random::Rng, config: &SearchOptions) -> Option<Duration> {
    let board = random_board(rng);
    let t0 = std::time::Instant::now();
    let rs = chessanalyzer::eval::search(&board, config, vec![]);
    let duration = t0.elapsed();

    if rs.is_some() {
        Some(duration)
    } else {
        None
    }
}

fn run_one_batch(mut rng: random::Rng, config: SearchOptions) {
    let mut total_duration = std::time::Duration::new(0, 0);
    let mut count = 0;

    for _ in 0..10 {
        if let Some(duration) = run_once(&mut rng, &config) {
            total_duration += duration;
            count += 1;
        }
    }

    println!(
        "\tAverage duration for {} random boards: {:?} (depth={})",
        count,
        total_duration / count,
        config.max_depth,
    );
}

fn main() {
    let root = rng();

    for depth in 1..=9 {
        let config = SearchOptions {
            max_depth: depth,
            report: true,
            ..Default::default()
        };
        run_one_batch(root.clone(), config);
    }
}
