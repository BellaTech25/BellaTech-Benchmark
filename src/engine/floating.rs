use serde::Serialize;
use std::{hint::black_box, time::Instant};
#[derive(Debug, Serialize)]
pub struct FloatResult {
    pub precision: u32,
    pub iterations: u64,
    pub elapsed_seconds: f64,
    pub mflops: f64,
    pub checksum: f64,
}
#[inline(never)]
fn workload32(n: u64) -> f32 {
    let mut x = black_box(0.75f32);
    let a = black_box(0.999999f32);
    let b = black_box(0.000001f32);
    for _ in 0..n {
        x = x * a + b;
    }
    black_box(x)
}
#[inline(never)]
fn workload64(n: u64) -> f64 {
    let mut x = black_box(0.75f64);
    let a = black_box(0.999999f64);
    let b = black_box(0.000001f64);
    for _ in 0..n {
        x = x * a + b;
    }
    black_box(x)
}
pub fn run32(n: u64) -> FloatResult {
    black_box(workload32(100_000));
    let start = Instant::now();
    let checksum = workload32(black_box(n)) as f64;
    let elapsed_seconds = start.elapsed().as_secs_f64();
    FloatResult {
        precision: 32,
        iterations: n,
        elapsed_seconds,
        mflops: n as f64 * 2.0 / elapsed_seconds / 1_000_000.0,
        checksum,
    }
}
pub fn run64(n: u64) -> FloatResult {
    black_box(workload64(100_000));
    let start = Instant::now();
    let checksum = workload64(black_box(n));
    let elapsed_seconds = start.elapsed().as_secs_f64();
    FloatResult {
        precision: 64,
        iterations: n,
        elapsed_seconds,
        mflops: n as f64 * 2.0 / elapsed_seconds / 1_000_000.0,
        checksum,
    }
}
