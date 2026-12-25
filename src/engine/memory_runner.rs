use super::{
    latency::{self, LatencyResult},
    memory::{self, MemoryResult},
    memory_write::{self, WriteResult},
    runner::{self, RepeatedResult},
};
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct MemorySuiteResult {
    pub size_bytes: usize,
    pub read: RepeatedResult<MemoryResult>,
    pub write: RepeatedResult<WriteResult>,
    pub latency: RepeatedResult<LatencyResult>,
}
pub fn run(size: usize, passes: usize) -> Result<MemorySuiteResult, String> {
    let read = runner::repeat(
        passes,
        || memory::run(size),
        |r| r.bandwidth_gbs,
        |r| r.valid,
    )?;
    let write = runner::repeat(
        passes,
        || memory_write::run(size),
        |r| r.bandwidth_gbs,
        |r| r.valid,
    )?;
    let latency = runner::repeat(passes, || latency::run(size), |r| r.latency_ns, |r| r.valid)?;
    Ok(MemorySuiteResult {
        size_bytes: size,
        read,
        write,
        latency,
    })
}
