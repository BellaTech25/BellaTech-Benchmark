use serde::Serialize;
use std::{arch::x86_64::*, hint::black_box, time::Instant};
#[derive(Debug, Serialize)]
pub struct FmaResult {
    pub iterations: u64,
    pub elapsed_seconds: f64,
    pub gflops: f64,
    pub checksum: f32,
}
#[target_feature(enable = "avx,fma")]
unsafe fn workload(n: u64) -> f32 {
    let a = _mm256_set1_ps(black_box(0.999999f32));
    let b = _mm256_set1_ps(black_box(0.000001f32));
    let mut x = [
        _mm256_set1_ps(0.1),
        _mm256_set1_ps(0.2),
        _mm256_set1_ps(0.3),
        _mm256_set1_ps(0.4),
        _mm256_set1_ps(0.5),
        _mm256_set1_ps(0.6),
        _mm256_set1_ps(0.7),
        _mm256_set1_ps(0.8),
    ];
    x = black_box(x);
    for _ in 0..n {
        for v in &mut x {
            *v = _mm256_fmadd_ps(*v, a, b);
        }
    }
    let mut sum = 0.0f32;
    for v in black_box(x) {
        let mut out = [0.0f32; 8];
        unsafe {
            _mm256_storeu_ps(out.as_mut_ptr(), v);
        }
        sum += out.iter().sum::<f32>();
    }
    black_box(sum)
}
pub fn run(n: u64) -> Option<FmaResult> {
    if n == 0 || !is_x86_feature_detected!("avx") || !is_x86_feature_detected!("fma") {
        return None;
    }
    unsafe {
        black_box(workload(100_000));
        let start = Instant::now();
        let checksum = workload(black_box(n));
        let elapsed_seconds = start.elapsed().as_secs_f64();
        Some(FmaResult {
            iterations: n,
            elapsed_seconds,
            gflops: n as f64 * 128.0 / elapsed_seconds / 1_000_000_000.0,
            checksum,
        })
    }
}
