use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkConfig {
    pub repetitions: usize,
}
impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self { repetitions: 3 }
    }
}
impl BenchmarkConfig {
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=10).contains(&self.repetitions) {
            return Err("Repetitions must be between 1 and 10".into());
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_config() {
        assert_eq!(BenchmarkConfig::default().repetitions, 3);
        assert!(BenchmarkConfig::default().validate().is_ok());
    }
    #[test]
    fn invalid_config() {
        assert!(BenchmarkConfig { repetitions: 0 }.validate().is_err());
        assert!(BenchmarkConfig { repetitions: 11 }.validate().is_err());
    }
}
