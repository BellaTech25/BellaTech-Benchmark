use super::{
    floating::{self, FloatResult},
    fma::{self, FmaResult},
    integer::{self, IntegerResult},
    runner::{self, RepeatedResult},
    simd::{self, SimdResult},
};
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct CpuSuiteResult {
    pub integer: RepeatedResult<IntegerResult>,
    pub fp32: RepeatedResult<FloatResult>,
    pub fp64: RepeatedResult<FloatResult>,
    pub avx: Option<RepeatedResult<SimdResult>>,
    pub fma: Option<RepeatedResult<FmaResult>>,
}
pub fn run(passes: usize) -> Result<CpuSuiteResult, String> {
    let integer = runner::repeat(
        passes,
        || integer::run(100_000_000),
        |r| r.million_iterations_per_second,
        |r| r.checksum == 0xE52862D1942FB516,
    )?;
    let fp32 = runner::repeat(
        passes,
        || floating::run32(50_000_000),
        |r| r.mflops,
        |r| r.checksum.is_finite(),
    )?;
    let fp64 = runner::repeat(
        passes,
        || floating::run64(50_000_000),
        |r| r.mflops,
        |r| r.checksum.is_finite(),
    )?;
    let avx = if is_x86_feature_detected!("avx") {
        let r = runner::repeat(
            passes,
            || simd::run(50_000_000),
            |r| r.as_ref().map(|v| v.gflops).unwrap_or(f64::NAN),
            |r| r.as_ref().is_some_and(|v| v.checksum.is_finite()),
        )?;
        Some(RepeatedResult {
            repetitions: r.repetitions,
            measurements: r
                .measurements
                .into_iter()
                .collect::<Option<Vec<_>>>()
                .ok_or("AVX measurement missing")?,
            statistics: r.statistics,
        })
    } else {
        None
    };
    let fma = if is_x86_feature_detected!("avx") && is_x86_feature_detected!("fma") {
        let r = runner::repeat(
            passes,
            || fma::run(20_000_000),
            |r| r.as_ref().map(|v| v.gflops).unwrap_or(f64::NAN),
            |r| r.as_ref().is_some_and(|v| v.checksum.is_finite()),
        )?;
        Some(RepeatedResult {
            repetitions: r.repetitions,
            measurements: r
                .measurements
                .into_iter()
                .collect::<Option<Vec<_>>>()
                .ok_or("FMA measurement missing")?,
            statistics: r.statistics,
        })
    } else {
        None
    };
    Ok(CpuSuiteResult {
        integer,
        fp32,
        fp64,
        avx,
        fma,
    })
}
