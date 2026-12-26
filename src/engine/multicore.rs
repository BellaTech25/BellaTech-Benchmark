use crate::{
    engine::integer,
    hardware::affinity::{AffinityGuard, current_processor},
};
use serde::Serialize;
use std::{
    sync::{Arc, Condvar, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
#[derive(Clone, Copy, PartialEq, Eq)]
enum StartState {
    Waiting,
    Running,
    Aborted,
}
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
    let gate = Arc::new((Mutex::new(StartState::Waiting), Condvar::new()));
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    let mut handles = Vec::new();
    let mut failure = None;
    for &(group, cpu) in cpus {
        let g = Arc::clone(&gate);
        let ready = tx.clone();
        match thread::Builder::new()
            .name(format!("benchmark-{group}-{cpu}"))
            .spawn(move || -> Result<(), String> {
                let guard = AffinityGuard::pin(group, cpu).and_then(|guard| {
                    if current_processor() != (group, cpu as u8) {
                        Err("CPU affinity mismatch".into())
                    } else {
                        Ok(guard)
                    }
                });
                let _guard = match guard {
                    Ok(v) => v,
                    Err(e) => {
                        let _ = ready.send(Err(e.clone()));
                        return Err(e);
                    }
                };
                ready.send(Ok(())).map_err(|e| e.to_string())?;
                drop(ready);
                let (lock, cv) = &*g;
                let state = cv
                    .wait_while(lock.lock().unwrap_or_else(|e| e.into_inner()), |s| {
                        *s == StartState::Waiting
                    })
                    .unwrap_or_else(|e| e.into_inner());
                let running = *state == StartState::Running;
                drop(state);
                if !running {
                    return Err("Benchmark aborted".into());
                }
                let result = integer::run(iterations);
                if result.checksum != 0xE52862D1942FB516 {
                    return Err("Integer checksum mismatch".into());
                }
                Ok(())
            }) {
            Ok(h) => handles.push(h),
            Err(e) => {
                failure = Some(format!("Worker creation failed: {e}"));
                break;
            }
        }
    }
    drop(tx);
    let start = Instant::now();
    if failure.is_none() {
        for _ in 0..handles.len() {
            match rx.recv_timeout(Duration::from_secs(10)) {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    failure = Some(e);
                    break;
                }
                Err(e) => {
                    failure = Some(format!("Worker initialization failed: {e}"));
                    break;
                }
            }
        }
    }
    {
        let (lock, cv) = &*gate;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = if failure.is_some() {
            StartState::Aborted
        } else {
            StartState::Running
        };
        cv.notify_all();
    }
    for handle in handles {
        match handle.join() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if failure.is_none() {
                    failure = Some(e);
                }
            }
            Err(_) => {
                if failure.is_none() {
                    failure = Some("Worker panic".into());
                }
            }
        }
    }
    if let Some(e) = failure {
        return Err(e);
    }
    let elapsed_seconds = start.elapsed().as_secs_f64();
    let total_iterations = iterations * cpus.len() as u64;
    Ok(MultiResult {
        threads: cpus.len(),
        elapsed_seconds,
        total_iterations,
        million_iterations_per_second: total_iterations as f64 / elapsed_seconds / 1_000_000.0,
        valid: true,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_empty_workload() {
        assert!(run(&[], 100_000_000).is_err());
    }
    #[test]
    fn rejects_invalid_iterations() {
        assert!(run(&[(0, 0)], 1).is_err());
    }
    #[test]
    fn aborts_on_invalid_affinity() {
        let (group, cpu) = current_processor();
        let result = run(&[(group, cpu as u16), (group, 64)], 100_000_000);
        assert!(result.is_err());
    }
}
