use super::{
    multicore::{self, MultiResult},
    runner::RepeatedResult,
    statistics::Statistics,
};
pub fn run(cpus: &[(u16, u16)], passes: usize) -> Result<RepeatedResult<MultiResult>, String> {
    if !(1..=10).contains(&passes) {
        return Err("Invalid repetition count".into());
    }
    let mut measurements = Vec::with_capacity(passes);
    let mut samples = Vec::with_capacity(passes);
    for index in 0..passes {
        let result = multicore::run(cpus, 100_000_000)
            .map_err(|e| format!("Multicore repetition {}/{}: {}", index + 1, passes, e))?;
        let value = result.million_iterations_per_second;
        if !result.valid || !value.is_finite() || value <= 0.0 {
            return Err(format!(
                "Invalid multicore measurement at repetition {}",
                index + 1
            ));
        }
        samples.push(value);
        measurements.push(result);
    }
    let statistics = if passes >= 2 {
        Some(Statistics::calculate(&samples)?)
    } else {
        None
    };
    Ok(RepeatedResult {
        repetitions: passes,
        measurements,
        statistics,
    })
}
