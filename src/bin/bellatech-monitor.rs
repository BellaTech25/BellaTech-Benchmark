use bellatech_benchmark::{
    hardware::topology,
    monitoring::{cpu::CpuMonitor, history::SAMPLE_INTERVAL_MS, memory},
};
use std::{thread, time::Duration};
fn main() -> Result<(), String> {
    let cores = topology::detect()?;
    let mut cpu = CpuMonitor::new(&cores)?;
    let mut native = SystemCpuMonitor::new()?;
    println!("BellaTech Live Monitoring");
    for i in 0..30 {
        thread::sleep(Duration::from_millis(SAMPLE_INTERVAL_MS));
        let c = cpu.sample()?;
        let native_usage = native.sample()?;
        println!("CPU Native: {}", percent(native_usage));
        let m = memory::sample()?;
        println!("\n--- Sample {} ---", i + 1);
        println!("CPU Total: {}", percent(c.total_usage_percent));
        println!(
            "RAM: {:.2}% | {:.2} GiB / {:.2} GiB",
            m.usage_percent,
            m.used_bytes as f64 / 1073741824.0,
            m.total_bytes as f64 / 1073741824.0
        );
        println!("CPU Calculated: {}", percent(c.calculated_usage_percent));
        for t in c.logical_processors {
            println!("Parking Thread {:02}: {:?}", t.logical_cpu, t.parked);
            println!(
                "Group {} | Thread {:02} | Core {:02} | Class {} | {}",
                t.group,
                t.logical_cpu,
                t.physical_core,
                t.efficiency_class,
                percent(t.usage_percent)
            );
        }
    }
    Ok(())
}
fn percent(v: Option<f64>) -> String {
    v.map(|x| format!("{x:6.2}%"))
        .unwrap_or_else(|| "N/A".into())
}
use bellatech_benchmark::monitoring::system_cpu::SystemCpuMonitor;
