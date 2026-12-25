use super::statistics::Statistics;
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct RepeatedResult<T> {
    pub repetitions: usize,
    pub measurements: Vec<T>,
    pub statistics: Option<Statistics>,
}
pub fn repeat<T, F, M, V>(
    repetitions: usize,
    mut workload: F,
    metric: M,
    validate: V,
) -> Result<RepeatedResult<T>, String>
where
    F: FnMut() -> T,
    M: Fn(&T) -> f64,
    V: Fn(&T) -> bool,
{
    if !(1..=10).contains(&repetitions) {
        return Err("Repetitions must be between 1 and 10".into());
    }
    let mut measurements = Vec::with_capacity(repetitions);
    let mut samples = Vec::with_capacity(repetitions);
    for index in 0..repetitions {
        let result = workload();
        if !validate(&result) {
            return Err(format!("Validation failed at repetition {}", index + 1));
        }
        let value = metric(&result);
        if !value.is_finite() || value <= 0.0 {
            return Err("Invalid measurement".into());
        }
        samples.push(value);
        measurements.push(result);
    }
    let statistics = if repetitions >= 2 {
        Some(Statistics::calculate(&samples)?)
    } else {
        None
    };
    Ok(RepeatedResult {
        repetitions,
        measurements,
        statistics,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_valid() {
        let mut n = 0;
        let r = repeat(
            3,
            || {
                n += 1;
                n
            },
            |v| *v as f64,
            |_| true,
        )
        .unwrap();
        assert_eq!(r.repetitions, 3);
        assert_eq!(r.measurements, vec![1, 2, 3]);
        assert_eq!(r.statistics.unwrap().median, 2.0);
    }
    #[test]
    fn reject_invalid() {
        assert!(repeat(3, || 1, |v| *v as f64, |_| false).is_err());
    }
    #[test]
    fn reject_invalid_count() {
        assert!(repeat(0, || 1, |v| *v as f64, |_| true).is_err());
    }
    #[test]
    fn reject_invalid_metric() {
        assert!(repeat(3, || 1, |_| f64::NAN, |_| true).is_err());
    }
}

#[cfg(test)]
mod single_pass_tests {
    use super::*;
    #[test]
    fn single_pass() {
        let r = repeat(1, || 42, |v| *v as f64, |_| true).unwrap();
        assert_eq!(r.measurements, vec![42]);
        assert!(r.statistics.is_none());
    }
    #[test]
    fn reject_excessive_passes() {
        assert!(repeat(11, || 42, |v| *v as f64, |_| true).is_err());
    }
}
impl<T> RepeatedResult<T> {
    pub fn score(&self, metric: impl Fn(&T) -> f64) -> f64 {
        self.statistics
            .as_ref()
            .map(|s| s.median)
            .unwrap_or_else(|| metric(&self.measurements[0]))
    }
    pub fn variation(&self) -> Option<f64> {
        self.statistics
            .as_ref()
            .map(|s| s.coefficient_of_variation_percent)
    }
}
