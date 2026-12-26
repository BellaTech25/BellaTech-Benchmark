use super::pdh::Query;
use crate::hardware::topology::CoreInfo;
use serde::Serialize;
#[derive(Debug, Clone, Serialize)]
pub struct LogicalCpuSample {
    pub group: u16,
    pub logical_cpu: u16,
    pub physical_core: usize,
    pub efficiency_class: u8,
    pub usage_percent: Option<f64>,
    pub parked: Option<bool>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CpuSample {
    pub total_usage_percent: Option<f64>,
    pub calculated_usage_percent: Option<f64>,
    pub logical_processors: Vec<LogicalCpuSample>,
}
struct LogicalCounter {
    group: u16,
    cpu: u16,
    physical: usize,
    efficiency: u8,
    index: Option<usize>,
    parking_index: Option<usize>,
}
pub struct CpuMonitor {
    query: Query,
    total: Option<usize>,
    logical: Vec<LogicalCounter>,
}
impl CpuMonitor {
    pub fn new(cores: &[CoreInfo]) -> Result<Self, String> {
        let mut query = Query::new()?;
        let total = query
            .add(r"\Processor Information(_Total)\% Processor Time")
            .ok();
        let mut logical = Vec::new();
        for core in cores {
            for &cpu in &core.logical_processors {
                let path = format!(
                    r"\Processor Information({},{})\% Processor Time",
                    core.processor_group, cpu
                );
                let index = query.add(&path).ok();
                let parking_path = format!(
                    r"\Processor Information({},{})\Parking Status",
                    core.processor_group, cpu
                );
                let parking_index = query.add(&parking_path).ok();
                logical.push(LogicalCounter {
                    group: core.processor_group,
                    cpu,
                    physical: core.physical_id,
                    efficiency: core.efficiency_class,
                    index,
                    parking_index,
                });
            }
        }
        if total.is_none() && logical.iter().all(|c| c.index.is_none()) {
            return Err("No CPU performance counters available".into());
        }
        query.collect()?;
        Ok(Self {
            query,
            total,
            logical,
        })
    }
    pub fn sample(&mut self) -> Result<CpuSample, String> {
        self.query.collect()?;
        let total_usage_percent = self
            .total
            .and_then(|i| self.query.value(i))
            .and_then(valid_usage);
        let logical_processors: Vec<LogicalCpuSample> = self
            .logical
            .iter()
            .map(|c| LogicalCpuSample {
                group: c.group,
                logical_cpu: c.cpu,
                physical_core: c.physical,
                efficiency_class: c.efficiency,
                parked: c
                    .parking_index
                    .and_then(|i| self.query.value(i))
                    .and_then(parking_status),
                usage_percent: c
                    .index
                    .and_then(|i| self.query.value(i))
                    .and_then(valid_usage),
            })
            .collect();
        let calculated_usage_percent = aggregate_usage(&logical_processors);
        Ok(CpuSample {
            calculated_usage_percent,
            total_usage_percent,
            logical_processors,
        })
    }
}
fn valid_usage(v: f64) -> Option<f64> {
    (v.is_finite() && (0.0..=100.0).contains(&v)).then_some(v)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_percentages() {
        assert_eq!(valid_usage(0.0), Some(0.0));
        assert_eq!(valid_usage(50.0), Some(50.0));
        assert_eq!(valid_usage(100.0), Some(100.0));
    }
    #[test]
    fn invalid_percentages() {
        for v in [-1.0, 101.0, f64::NAN, f64::INFINITY] {
            assert!(valid_usage(v).is_none());
        }
    }
}

fn parking_status(v: f64) -> Option<bool> {
    match v {
        0.0 => Some(false),
        1.0 => Some(true),
        _ => None,
    }
}
#[cfg(test)]
mod parking_tests {
    use super::*;
    #[test]
    fn valid_parking() {
        assert_eq!(parking_status(0.0), Some(false));
        assert_eq!(parking_status(1.0), Some(true));
    }
    #[test]
    fn invalid_parking() {
        for v in [-1.0, 2.0, 0.5, f64::NAN, f64::INFINITY] {
            assert_eq!(parking_status(v), None);
        }
    }
}
fn aggregate_usage(threads: &[LogicalCpuSample]) -> Option<f64> {
    if threads.is_empty() {
        return None;
    }
    let mut sum = 0.0;
    for t in threads {
        sum += valid_usage(t.usage_percent?)?;
    }
    Some(sum / threads.len() as f64)
}

#[cfg(test)]
mod aggregate_tests {
    use super::*;
    fn thread(v: Option<f64>) -> LogicalCpuSample {
        LogicalCpuSample {
            group: 0,
            logical_cpu: 0,
            physical_core: 0,
            efficiency_class: 0,
            usage_percent: v,
            parked: None,
        }
    }
    #[test]
    fn complete_aggregate() {
        assert_eq!(
            aggregate_usage(&[thread(Some(20.0)), thread(Some(80.0))]),
            Some(50.0)
        );
    }
    #[test]
    fn incomplete_aggregate() {
        assert_eq!(aggregate_usage(&[thread(Some(20.0)), thread(None)]), None);
    }
    #[test]
    fn empty_aggregate() {
        assert_eq!(aggregate_usage(&[]), None);
    }
    #[test]
    fn invalid_aggregate() {
        assert_eq!(aggregate_usage(&[thread(Some(101.0))]), None);
    }
}
