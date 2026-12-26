use bellatech_benchmark::{
    hardware::topology,
    monitoring::{cpu_fusion::CpuFusionMonitor, history::SAMPLE_INTERVAL_MS, memory},
};
use std::{thread, time::Duration};
fn main() -> Result<(), String> {
    let cores = topology::detect()?;
    let mut monitor = CpuFusionMonitor::new(&cores);
    println!("BellaTech CPU Fusion Engine");
    for i in 0..15 {
        thread::sleep(Duration::from_millis(SAMPLE_INTERVAL_MS));
        let cpu = monitor.sample();
        let ram = memory::sample()?;
        println!("\n--- Sample {} ---", i + 1);
        println!("CPU: {:?}% | Source: {:?}", cpu.usage_percent, cpu.source);
        println!("RAM: {:.2}%", ram.usage_percent);
        println!(
            "Native error: {:?} | PDH error: {:?}",
            cpu.native_error, cpu.pdh_error
        );
        if let Some(p) = cpu.pdh {
            for t in p.logical_processors {
                println!(
                    "Group {} | Thread {:02} | Usage {:?}% | Parked {:?}",
                    t.group, t.logical_cpu, t.usage_percent, t.parked
                );
            }
        }
    }
    Ok(())
}
