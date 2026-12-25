use serde::Serialize;
use std::{hint::black_box, time::Instant};
#[derive(Debug, Serialize)]
pub struct IntegerResult {
    pub iterations: u64,
    pub elapsed_seconds: f64,
    pub million_iterations_per_second: f64,
    pub checksum: u64,
}
#[inline(never)]
fn workload(iterations: u64, seed: u64) -> u64 {
    let mut x = black_box(seed);
    for i in 0..iterations {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(i ^ 1442695040888963407);
        x = x.rotate_left(17) ^ x.rotate_right(11);
    }
    black_box(x)
}
pub fn run(iterations: u64) -> IntegerResult {
    black_box(workload(1_000_000, 42));
    let start = Instant::now();
    let checksum = workload(black_box(iterations), black_box(42));
    let elapsed_seconds = start.elapsed().as_secs_f64();
    IntegerResult {
        iterations,
        elapsed_seconds,
        million_iterations_per_second: iterations as f64 / elapsed_seconds / 1_000_000.0,
        checksum,
    }
}
