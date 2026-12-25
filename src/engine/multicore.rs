use crate::{
    engine::integer,
    hardware::affinity::{AffinityGuard, current_processor},
};
use serde::Serialize;
use std::{
    sync::{Arc, Barrier},
    thread,
    time::Instant,
};
#[derive(Debug, Serialize)]
pub struct MultiResult {
    pub threads: usize,
    pub elapsed_seconds: f64,
    pub total_iterations: u64,
    pub million_iterations_per_second: f64,
    pub valid: bool,
}
pub fn run(cpus: &[(u16, u16)], iterations: u64) -> Result<MultiResult, String> {
    if cpus.is_empty() || iterations != 100_000_000 {
        return Err("Invalid workload".into());
    }
    let barrier = Arc::new(Barrier::new(cpus.len() + 1));
    let mut handles = Vec::new();
    for &(group, cpu) in cpus {
        let barrier = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            let guard = AffinityGuard::pin(group, cpu);
            let pinned = guard.is_ok() && current_processor() == (group, cpu as u8);
            barrier.wait();
            if !pinned {
                return false;
            }
            let result = integer::run(iterations);
            result.checksum == 0xE52862D1942FB516
        }));
    }
    let start = Instant::now();
    barrier.wait();
    let mut valid = true;
    for handle in handles {
        valid &= handle.join().unwrap_or(false);
    }
    let elapsed_seconds = start.elapsed().as_secs_f64();
    let total_iterations = iterations * cpus.len() as u64;
    Ok(MultiResult {
        threads: cpus.len(),
        elapsed_seconds,
        total_iterations,
        million_iterations_per_second: total_iterations as f64 / elapsed_seconds / 1_000_000.0,
        valid,
    })
}
