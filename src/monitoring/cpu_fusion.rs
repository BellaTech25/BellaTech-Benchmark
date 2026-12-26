use super::{
    cpu::{CpuMonitor, CpuSample},
    system_cpu::SystemCpuMonitor,
};
use crate::hardware::topology::CoreInfo;
use serde::Serialize;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CpuUsageSource {
    NativeSystemTimes,
    PdhTotal,
    PdhAggregate,
    Unavailable,
}
#[derive(Debug, Clone, Serialize)]
pub struct UnifiedCpuSample {
    pub usage_percent: Option<f64>,
    pub source: CpuUsageSource,
    pub native_usage_percent: Option<f64>,
    pub pdh: Option<CpuSample>,
    pub native_error: Option<String>,
    pub pdh_error: Option<String>,
}
pub struct CpuFusionMonitor {
    native: Option<SystemCpuMonitor>,
    pdh: Option<CpuMonitor>,
    native_error: Option<String>,
    pdh_error: Option<String>,
}
fn valid(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite() && (0.0..=100.0).contains(x))
}
fn select(
    native: Option<f64>,
    pdh: Option<f64>,
    aggregate: Option<f64>,
) -> (Option<f64>, CpuUsageSource) {
    for (v, s) in [
        (native, CpuUsageSource::NativeSystemTimes),
        (pdh, CpuUsageSource::PdhTotal),
        (aggregate, CpuUsageSource::PdhAggregate),
    ] {
        if let Some(x) = valid(v) {
            return (Some(x), s);
        }
    }
    (None, CpuUsageSource::Unavailable)
}
fn native_supported(cores: &[CoreInfo]) -> bool {
    !cores.is_empty()
        && cores.iter().all(|c| c.processor_group == 0)
        && cores
            .iter()
            .map(|c| c.logical_processors.len())
            .sum::<usize>()
            <= 64
}
impl CpuFusionMonitor {
    pub fn new(cores: &[CoreInfo]) -> Self {
        let n = if native_supported(cores) {
            SystemCpuMonitor::new()
        } else {
            Err("Native system-wide monitoring unavailable for this topology".into())
        };
        let p = CpuMonitor::new(cores);
        let (native, native_error) = match n {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(e)),
        };
        let (pdh, pdh_error) = match p {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(e)),
        };
        Self {
            native,
            pdh,
            native_error,
            pdh_error,
        }
    }
    pub fn sample(&mut self) -> UnifiedCpuSample {
        let mut native_error = self.native_error.clone();
        let mut pdh_error = self.pdh_error.clone();
        let mut native_usage_percent = None;
        let mut pdh = None;
        if let Some(n) = self.native.as_mut() {
            match n.sample() {
                Ok(v) => native_usage_percent = valid(v),
                Err(e) => native_error = Some(e),
            }
        }
        if let Some(p) = self.pdh.as_mut() {
            match p.sample() {
                Ok(v) => pdh = Some(v),
                Err(e) => pdh_error = Some(e),
            }
        }
        let (usage_percent, source) = select(
            native_usage_percent,
            pdh.as_ref().and_then(|p| p.total_usage_percent),
            pdh.as_ref().and_then(|p| p.calculated_usage_percent),
        );
        UnifiedCpuSample {
            usage_percent,
            source,
            native_usage_percent,
            pdh,
            native_error,
            pdh_error,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_priority() {
        assert_eq!(
            select(Some(10.0), Some(20.0), Some(30.0)),
            (Some(10.0), CpuUsageSource::NativeSystemTimes)
        );
    }
    #[test]
    fn pdh_fallback() {
        assert_eq!(
            select(None, Some(20.0), Some(30.0)),
            (Some(20.0), CpuUsageSource::PdhTotal)
        );
    }
    #[test]
    fn aggregate_fallback() {
        assert_eq!(
            select(None, None, Some(30.0)),
            (Some(30.0), CpuUsageSource::PdhAggregate)
        );
    }
    #[test]
    fn unavailable() {
        assert_eq!(
            select(None, None, None),
            (None, CpuUsageSource::Unavailable)
        );
    }
    #[test]
    fn invalid_sources() {
        assert_eq!(
            select(Some(f64::NAN), Some(101.0), Some(-1.0)),
            (None, CpuUsageSource::Unavailable)
        );
    }
    #[test]
    fn genuine_zero() {
        assert_eq!(
            select(Some(0.0), Some(20.0), None),
            (Some(0.0), CpuUsageSource::NativeSystemTimes)
        );
    }
    #[test]
    fn empty_topology() {
        assert!(!native_supported(&[]));
    }
}
