use super::{
    multicore::{self, MultiResult},
    runner::{self, RepeatedResult},
};
pub fn run(cpus: &[(u16, u16)], passes: usize) -> Result<RepeatedResult<MultiResult>, String> {
    let result = runner::repeat(
        passes,
        || multicore::run(cpus, 100_000_000),
        |r| {
            r.as_ref()
                .map(|v| v.million_iterations_per_second)
                .unwrap_or(f64::NAN)
        },
        |r| r.as_ref().is_ok_and(|v| v.valid),
    )?;
    let measurements = result
        .measurements
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    Ok(RepeatedResult {
        repetitions: result.repetitions,
        measurements,
        statistics: result.statistics,
    })
}
