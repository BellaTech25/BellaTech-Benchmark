use serde::Serialize;
use std::{arch::x86_64::*, hint::black_box, time::Instant};
#[derive(Debug, Serialize)]
pub struct SimdResult {
    pub instruction_set: String,
    pub iterations: u64,
    pub elapsed_seconds: f64,
    pub gflops: f64,
    pub checksum: f32,
}
#[target_feature(enable = "avx")]
unsafe fn workload(n: u64) -> f32 {
    let mut x = _mm256_set1_ps(black_box(0.75));
    let a = _mm256_set1_ps(black_box(0.999999));
    let b = _mm256_set1_ps(black_box(0.000001));
    for _ in 0..n {
        x = _mm256_add_ps(_mm256_mul_ps(x, a), b);
    }
    let mut out = [0.0f32; 8];
    unsafe {
        _mm256_storeu_ps(out.as_mut_ptr(), black_box(x));
    }
    black_box(out.iter().sum())
}
pub fn run(n: u64) -> Option<SimdResult> {
    if !is_x86_feature_detected!("avx") || n == 0 {
        return None;
    }
    unsafe {
        black_box(workload(100_000));
        let start = Instant::now();
        let checksum = workload(black_box(n));
        let elapsed_seconds = start.elapsed().as_secs_f64();
        Some(SimdResult {
            instruction_set: "AVX FP32 256-bit".into(),
            iterations: n,
            elapsed_seconds,
            gflops: n as f64 * 16.0 / elapsed_seconds / 1_000_000_000.0,
            checksum,
        })
    }
}
