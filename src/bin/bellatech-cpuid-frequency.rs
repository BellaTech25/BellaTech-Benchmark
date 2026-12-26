use bellatech_benchmark::hardware::{affinity::AffinityGuard, topology};
use raw_cpuid::CpuId;
fn main() -> Result<(), String> {
    let cores = topology::detect()?;
    println!("BellaTech CPUID Frequency Discovery");
    for c in &cores {
        for &cpu in &c.logical_processors {
            let _guard = AffinityGuard::pin(c.processor_group, cpu)?;
            let id = CpuId::new();
            println!(
                "\nGroup {} | Thread {} | Core {} | Class {}",
                c.processor_group, cpu, c.physical_id, c.efficiency_class
            );
            if let Some(f) = id.get_processor_frequency_info() {
                println!(
                    "Base: {} MHz | Max: {} MHz",
                    f.processor_base_frequency(),
                    f.processor_max_frequency()
                );
            } else {
                println!("CPUID frequency leaf unavailable");
            }
        }
    }
    Ok(())
}
