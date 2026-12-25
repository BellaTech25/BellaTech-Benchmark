use serde::Serialize;
#[derive(Debug, Clone, Serialize)]
pub struct Statistics {
    pub samples: Vec<f64>,
    pub count: usize,
    pub minimum: f64,
    pub maximum: f64,
    pub mean: f64,
    pub median: f64,
    pub standard_deviation: f64,
    pub coefficient_of_variation_percent: f64,
}
impl Statistics {
    pub fn calculate(values: &[f64]) -> Result<Self, String> {
        if values.len() < 2 || values.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err("Invalid statistical samples".into());
        }
        let mut sorted = values.to_vec();
        sorted.sort_by(f64::total_cmp);
        let count = sorted.len();
        let mean = sorted.iter().sum::<f64>() / count as f64;
        let median = if count.is_multiple_of(2) {
            (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
        } else {
            sorted[count / 2]
        };
        let variance = sorted.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (count - 1) as f64;
        let standard_deviation = variance.sqrt();
        Ok(Self {
            samples: values.to_vec(),
            count,
            minimum: sorted[0],
            maximum: sorted[count - 1],
            mean,
            median,
            standard_deviation,
            coefficient_of_variation_percent: standard_deviation / mean * 100.0,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn odd_median() {
        let s = Statistics::calculate(&[30.0, 10.0, 20.0]).unwrap();
        assert_eq!(s.median, 20.0);
        assert_eq!(s.mean, 20.0);
        assert_eq!(s.minimum, 10.0);
        assert_eq!(s.maximum, 30.0);
        assert_eq!(s.standard_deviation, 10.0);
        assert_eq!(s.count, 3);
        assert_eq!(s.samples, vec![30.0, 10.0, 20.0]);
    }
    #[test]
    fn even_median() {
        assert_eq!(
            Statistics::calculate(&[10.0, 20.0, 30.0, 40.0])
                .unwrap()
                .median,
            25.0
        );
    }
    #[test]
    fn identical_samples() {
        let s = Statistics::calculate(&[100.0, 100.0, 100.0]).unwrap();
        assert_eq!(s.standard_deviation, 0.0);
        assert_eq!(s.coefficient_of_variation_percent, 0.0);
    }
    #[test]
    fn invalid_samples() {
        assert!(Statistics::calculate(&[]).is_err());
        assert!(Statistics::calculate(&[1.0]).is_err());
        assert!(Statistics::calculate(&[1.0, f64::NAN]).is_err());
        assert!(Statistics::calculate(&[1.0, f64::INFINITY]).is_err());
        assert!(Statistics::calculate(&[0.0, 0.0]).is_err());
        assert!(Statistics::calculate(&[-1.0, 2.0]).is_err());
    }
}
