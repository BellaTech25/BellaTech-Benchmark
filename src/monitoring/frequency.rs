use super::pdh::Query;
use crate::hardware::topology::CoreInfo;
use serde::Serialize;
#[derive(Debug, Clone, Serialize)]
pub struct FrequencySample {
    pub group: u16,
    pub logical_cpu: u16,
    pub physical_core: usize,
    pub efficiency_class: u8,
    pub reported_actual_mhz: Option<f64>,
    pub reported_processor_mhz: Option<f64>,
    pub performance_percent: Option<f64>,
}
struct FrequencyCounter {
    group: u16,
    cpu: u16,
    physical: usize,
    efficiency: u8,
    actual: Option<usize>,
    processor: Option<usize>,
    performance: Option<usize>,
}
pub struct FrequencyMonitor {
    query: Query,
    counters: Vec<FrequencyCounter>,
}
fn valid(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite() && *x >= 0.0)
}
impl FrequencyMonitor {
    pub fn new(cores: &[CoreInfo]) -> Result<Self, String> {
        let mut query = Query::new()?;
        let mut counters = Vec::new();
        for c in cores {
            for &cpu in &c.logical_processors {
                let path = format!(r"\Processor Information({},{})", c.processor_group, cpu);
                let actual = query.add(&format!(r"{}\Actual Frequency", path)).ok();
                let processor = query.add(&format!(r"{}\Processor Frequency", path)).ok();
                let performance = query
                    .add(&format!(r"{}\% Processor Performance", path))
                    .ok();
                counters.push(FrequencyCounter {
                    group: c.processor_group,
                    cpu,
                    physical: c.physical_id,
                    efficiency: c.efficiency_class,
                    actual,
                    processor,
                    performance,
                });
            }
        }
        if !counters
            .iter()
            .any(|c| c.actual.is_some() || c.processor.is_some() || c.performance.is_some())
        {
            return Err("No frequency counters available".into());
        }
        query.collect()?;
        Ok(Self { query, counters })
    }
    pub fn sample(&mut self) -> Result<Vec<FrequencySample>, String> {
        self.query.collect()?;
        Ok(self
            .counters
            .iter()
            .map(|c| FrequencySample {
                group: c.group,
                logical_cpu: c.cpu,
                physical_core: c.physical,
                efficiency_class: c.efficiency,
                reported_actual_mhz: valid(c.actual.and_then(|i| self.query.value(i))),
                reported_processor_mhz: valid(c.processor.and_then(|i| self.query.value(i))),
                performance_percent: valid(c.performance.and_then(|i| self.query.value(i))),
            })
            .collect())
    }
}
