use serde::Serialize;
use std::{hint::black_box, time::Instant};
#[derive(Debug, Serialize)]
pub struct MemoryResult {
    pub size_bytes: usize,
    pub passes: usize,
    pub elapsed_seconds: f64,
    pub bandwidth_gbs: f64,
    pub checksum: u64,
    pub valid: bool,
}
#[inline(never)]
fn read_buffer(data: &[u64]) -> u64 {
    data.iter().fold(0u64, |sum, &v| sum.wrapping_add(v))
}
pub fn run(size_bytes: usize) -> MemoryResult {
    assert!(size_bytes >= 8 && size_bytes.is_multiple_of(8));
    let count = size_bytes / 8;
    let data: Vec<u64> = (0..count as u64).collect();
    let expected = (count as u64).wrapping_mul(count as u64 - 1) / 2;
    let passes = (512 * 1024 * 1024 / size_bytes).max(2);
    black_box(read_buffer(&data));
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..passes {
        checksum = checksum.wrapping_add(black_box(read_buffer(black_box(&data))));
    }
    let elapsed_seconds = start.elapsed().as_secs_f64();
    MemoryResult {
        size_bytes,
        passes,
        elapsed_seconds,
        bandwidth_gbs: size_bytes as f64 * passes as f64 / elapsed_seconds / 1_000_000_000.0,
        checksum,
        valid: checksum == expected.wrapping_mul(passes as u64),
    }
}
