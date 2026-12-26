use bellatech_benchmark::{hardware::topology, monitoring::frequency::FrequencyMonitor};
use std::{thread, time::Duration};
fn value(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.2}")).unwrap_or_else(|| "N/A".into())
}
fn main() -> Result<(), String> {
    let cores = topology::detect()?;
    let mut monitor = FrequencyMonitor::new(&cores)?;
    println!("BellaTech CPU Frequency Diagnostic");
    for i in 0..20 {
        thread::sleep(Duration::from_secs(1));
        let samples = monitor.sample()?;
        println!("\n--- Sample {} ---", i + 1);
        for s in samples {
            println!(
                "Group {} | Thread {:02} | Core {:02} | Class {} | Actual {} MHz | Processor {} MHz | Performance {}%",
                s.group,
                s.logical_cpu,
                s.physical_core,
                s.efficiency_class,
                value(s.reported_actual_mhz),
                value(s.reported_processor_mhz),
                value(s.performance_percent)
            );
        }
    }
    Ok(())
}
