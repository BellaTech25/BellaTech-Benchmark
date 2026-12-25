use serde::{Deserialize, Serialize};
use serde_json::Value;
pub const SCORE_VERSION: u32 = 1;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BellaScore {
    pub version: u32,
    pub cpu: String,
    pub single_core: Option<f64>,
    pub multi_core: Option<f64>,
    pub fp32: Option<f64>,
    pub fp64: Option<f64>,
    pub avx: Option<f64>,
    pub fma: Option<f64>,
    pub memory_read: Option<f64>,
    pub memory_write: Option<f64>,
    pub memory_latency: Option<f64>,
    pub overall: Option<f64>,
}
fn positive(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite() && *x > 0.0)
}
fn metric(entry: &Value, key: &str) -> Option<f64> {
    let r = &entry["result"];
    let m = r["measurements"].as_array()?;
    if m.is_empty()
        || m.iter()
            .any(|v| v["valid"].as_bool() == Some(false) || positive(&v[key]).is_none())
    {
        return None;
    }
    if m.len() == 1 {
        return positive(&m[0][key]);
    }
    let mut values: Vec<f64> = m.iter().filter_map(|v| positive(&v[key])).collect();
    values.sort_by(f64::total_cmp);
    let n = values.len();
    Some(if n.is_multiple_of(2) {
        (values[n / 2 - 1] + values[n / 2]) / 2.0
    } else {
        values[n / 2]
    })
}
fn best(entries: &[Value], name: &str, key: &str) -> Option<f64> {
    entries
        .iter()
        .filter(|e| e["benchmark"].as_str() == Some(name))
        .filter_map(|e| metric(e, key))
        .max_by(f64::total_cmp)
}
fn memory(entries: &[Value], name: &str, key: &str) -> Option<f64> {
    entries
        .iter()
        .find(|e| {
            e["benchmark"].as_str() == Some(name)
                && e["context"]["size_bytes"].as_u64() == Some(268435456)
        })
        .and_then(|e| metric(e, key))
}
impl BellaScore {
    pub fn from_report(report: &Value) -> Result<Self, String> {
        if report["schema_version"].as_u64() != Some(2) {
            return Err("Unsupported report schema".into());
        }
        let data = &report["data"];
        let entries = data["results"]
            .as_array()
            .ok_or("Missing benchmark results")?;
        let cpu = data["hardware"]["cpu"]["brand"]
            .as_str()
            .ok_or("Missing CPU identity")?
            .to_owned();
        let single_core =
            best(entries, "integer64", "million_iterations_per_second").map(|v| v / 400.0 * 1000.0);
        let multi_core = entries
            .iter()
            .find(|e| {
                e["benchmark"] == "multicore_integer64" && e["context"]["mode"] == "All Threads"
            })
            .and_then(|e| metric(e, "million_iterations_per_second"))
            .map(|v| v / 4000.0 * 1000.0);
        let fp32 = best(entries, "fp32", "mflops");
        let fp64 = best(entries, "fp64", "mflops");
        let avx = best(entries, "avx", "gflops").map(|v| v / 10.0 * 1000.0);
        let fma = best(entries, "fma", "gflops").map(|v| v / 60.0 * 1000.0);
        let memory_read =
            memory(entries, "memory_read", "bandwidth_gbs").map(|v| v / 20.0 * 1000.0);
        let memory_write =
            memory(entries, "memory_write", "bandwidth_gbs").map(|v| v / 15.0 * 1000.0);
        let memory_latency =
            memory(entries, "memory_latency", "latency_ns").map(|v| 100.0 / v * 1000.0);
        let weighted = [
            (single_core, 0.25),
            (multi_core, 0.30),
            (fp32, 0.075),
            (fp64, 0.075),
            (avx, 0.05),
            (fma, 0.05),
            (memory_read, 0.075),
            (memory_write, 0.075),
            (memory_latency, 0.05),
        ];
        let overall = if weighted
            .iter()
            .all(|(v, _)| v.is_some_and(|x| x.is_finite() && x > 0.0))
        {
            Some(
                weighted
                    .iter()
                    .map(|(v, w)| v.unwrap().ln() * w)
                    .sum::<f64>()
                    .exp(),
            )
        } else {
            None
        };
        Ok(Self {
            version: SCORE_VERSION,
            cpu,
            single_core,
            multi_core,
            fp32,
            fp64,
            avx,
            fma,
            memory_read,
            memory_write,
            memory_latency,
            overall,
        })
    }
}
pub fn load(path: impl AsRef<std::path::Path>) -> Result<BellaScore, String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let report: Value = serde_json::from_str(&content).map_err(|e| e.to_string())?;
    BellaScore::from_report(&report)
}
