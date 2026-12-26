use bellatech_benchmark::{
    hardware::{affinity::AffinityGuard, topology},
    monitoring::frequency::FrequencyMonitor,
};
use std::{
    hint::black_box,
    thread,
    time::{Duration, Instant},
};
fn load(group: u16, cpu: u16) -> Result<(), String> {
    let _guard = AffinityGuard::pin(group, cpu)?;
    let start = Instant::now();
    let mut x = 42u64;
    while start.elapsed() < Duration::from_secs(8) {
        for _ in 0..10000 {
            x = black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
        }
    }
    black_box(x);
    Ok(())
}
fn main() -> Result<(), String> {
    let cores = topology::detect()?;
    let mut monitor = FrequencyMonitor::new(&cores)?;
    let mut classes = std::collections::BTreeSet::new();
    println!("BellaTech Controlled Frequency Validation");
    for c in &cores {
        let Some(&cpu) = c.logical_processors.first() else {
            continue;
        };
        if !classes.insert(c.efficiency_class) {
            continue;
        }
        let group = c.processor_group;
        println!(
            "\nTesting Class {} | Group {} | Thread {}",
            c.efficiency_class, group, cpu
        );
        monitor.sample()?;
        let worker = thread::spawn(move || load(group, cpu));
        for i in 0..6 {
            thread::sleep(Duration::from_secs(1));
            let samples = monitor.sample()?;
            for s in samples
                .iter()
                .filter(|s| s.group == group && s.logical_cpu == cpu)
            {
                println!(
                    "Sample {} | Actual {:?} MHz | Processor {:?} MHz | Performance {:?}%",
                    i + 1,
                    s.reported_actual_mhz,
                    s.reported_processor_mhz,
                    s.performance_percent
                );
            }
        }
        worker
            .join()
            .map_err(|_| "Load worker panicked".to_string())??;
        thread::sleep(Duration::from_secs(3));
    }
    Ok(())
}
