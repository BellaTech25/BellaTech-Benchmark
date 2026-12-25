use serde::Serialize;
use std::{hint::black_box, time::Instant};
#[derive(Debug, Serialize)]
pub struct LatencyResult {
    pub size_bytes: usize,
    pub accesses: usize,
    pub latency_ns: f64,
    pub valid: bool,
}
#[inline(never)]
fn chase(data: &[usize], steps: usize, mut index: usize) -> usize {
    for _ in 0..steps {
        index = data[index];
    }
    black_box(index)
}
pub fn run(size_bytes: usize) -> LatencyResult {
    let n = size_bytes / std::mem::size_of::<usize>();
    assert!(n > 1);
    let mut order: Vec<usize> = (0..n).collect();
    let mut rng = 0x123456789ABCDEFu64;
    for i in (1..n).rev() {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        order.swap(i, (rng % (i as u64 + 1)) as usize);
    }
    let mut data = vec![0usize; n];
    for i in 0..n {
        data[order[i]] = order[(i + 1) % n];
    }
    drop(order);
    let steps = n * ((2_000_000usize / n).max(1));
    let initial = black_box(0usize);
    black_box(chase(&data, n, initial));
    let start = Instant::now();
    let result = chase(black_box(&data), black_box(steps), initial);
    let elapsed = start.elapsed().as_secs_f64();
    LatencyResult {
        size_bytes,
        accesses: steps,
        latency_ns: elapsed * 1e9 / steps as f64,
        valid: result == initial,
    }
}
