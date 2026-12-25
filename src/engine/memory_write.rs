use serde::Serialize;
use std::{hint::black_box, time::Instant};
#[derive(Debug, Serialize)]
pub struct WriteResult {
    pub size_bytes: usize,
    pub bandwidth_gbs: f64,
    pub elapsed_seconds: f64,
    pub valid: bool,
}
#[inline(never)]
fn write_buffer(data: &mut [u64], value: u64) {
    data.fill(value);
}
pub fn run(size_bytes: usize) -> WriteResult {
    assert!(size_bytes >= 8 && size_bytes.is_multiple_of(8));
    let mut data = vec![0u64; size_bytes / 8];
    let passes = (512 * 1024 * 1024 / size_bytes).max(2);
    write_buffer(&mut data, 1);
    let start = Instant::now();
    for i in 0..passes {
        write_buffer(black_box(&mut data), black_box(i as u64 + 1));
        black_box(&data);
    }
    let elapsed_seconds = start.elapsed().as_secs_f64();
    let valid = data.iter().all(|&v| v == passes as u64);
    WriteResult {
        size_bytes,
        bandwidth_gbs: size_bytes as f64 * passes as f64 / elapsed_seconds / 1e9,
        elapsed_seconds,
        valid,
    }
}
