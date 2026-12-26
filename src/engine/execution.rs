use super::{
    cancel::CancellationToken, config::BenchmarkConfig, controller::Mode, cpu_runner,
    events::BenchmarkEvent, memory_runner, multi_runner, report, session::Session,
};
use crate::hardware::{
    affinity::{AffinityGuard, current_processor},
    cpu::CpuInfo,
    topology,
};
use serde_json::json;
use std::sync::mpsc::Sender;
fn emit(tx: &Sender<BenchmarkEvent>, event: BenchmarkEvent) {
    let _ = tx.send(event);
}
fn log(tx: &Sender<BenchmarkEvent>, message: String) {
    emit(tx, BenchmarkEvent::Log(message));
}
fn checkpoint(token: &CancellationToken) -> Result<(), String> {
    if token.is_cancelled() {
        Err("CANCELLED".into())
    } else {
        Ok(())
    }
}
pub fn execute(
    mode: Mode,
    config: BenchmarkConfig,
    tx: Sender<BenchmarkEvent>,
    token: CancellationToken,
) {
    emit(
        &tx,
        BenchmarkEvent::Started {
            mode: mode.label().into(),
            passes: config.repetitions,
        },
    );
    match run(mode, config, &tx, &token) {
        Ok(path) => emit(&tx, BenchmarkEvent::Finished { report_path: path }),
        Err(e) if e == "CANCELLED" => emit(&tx, BenchmarkEvent::Cancelled),
        Err(e) => emit(&tx, BenchmarkEvent::Failed(e)),
    }
}
fn run(
    mode: Mode,
    config: BenchmarkConfig,
    tx: &Sender<BenchmarkEvent>,
    token: &CancellationToken,
) -> Result<String, String> {
    config.validate()?;
    checkpoint(token)?;
    let info = CpuInfo::detect();
    let cores = topology::detect()?;
    if cores.is_empty() {
        return Err("No CPU cores detected".into());
    }
    let hardware = json!({"cpu":&info,"physical_cores":cores.len(),"topology":&cores});
    log(tx, format!("CPU: {}", info.brand));
    if mode == Mode::Hardware {
        log(
            tx,
            serde_json::to_string_pretty(&hardware).map_err(|e| e.to_string())?,
        );
        checkpoint(token)?;
        return Ok(report::save("hardware", &hardware)?.display().to_string());
    }
    let highest = cores.iter().map(|c| c.efficiency_class).max().unwrap_or(0);
    let hybrid = cores.iter().any(|c| c.efficiency_class != highest);
    let mut physical = Vec::new();
    let mut performance = Vec::new();
    let mut efficiency = Vec::new();
    let mut all = Vec::new();
    for c in &cores {
        if c.efficiency_class == highest
            && let Some(&cpu) = c.logical_processors.first()
        {
            physical.push((c.processor_group, cpu));
        }
        for &cpu in &c.logical_processors {
            let id = (c.processor_group, cpu);
            all.push(id);
            if c.efficiency_class == highest {
                performance.push(id);
            } else {
                efficiency.push(id);
            }
        }
    }
    let total = (if mode.includes(Mode::Cpu) {
        all.len()
    } else {
        0
    }) + (if mode.includes(Mode::Multicore) {
        if hybrid { 4 } else { 2 }
    } else {
        0
    }) + (if mode.includes(Mode::Memory) { 5 } else { 0 });
    let mut completed = 0usize;
    let mut session = Session::default();
    emit(tx, BenchmarkEvent::Progress { completed, total });
    if mode.includes(Mode::Cpu) {
        log(tx, "=== STATISTICAL CPU SUITE ===".into());
        for core in &cores {
            for &cpu in &core.logical_processors {
                checkpoint(token)?;
                let _guard = AffinityGuard::pin(core.processor_group, cpu)?;
                if current_processor() != (core.processor_group, cpu as u8) {
                    return Err("CPU affinity mismatch".into());
                }
                let ctx = json!({"group":core.processor_group,"logical_cpu":cpu,"physical_core":core.physical_id,"efficiency_class":core.efficiency_class});
                log(
                    tx,
                    format!(
                        "Testing CPU {}:{} | {} passes",
                        core.processor_group, cpu, config.repetitions
                    ),
                );
                let r = cpu_runner::run(config.repetitions)?;
                log(
                    tx,
                    format!(
                        "INT {:.2} Miter/s | FP32 {:.2} MFLOPS | FP64 {:.2} MFLOPS | AVX {} GFLOPS | FMA {} GFLOPS",
                        r.integer.score(|v| v.million_iterations_per_second),
                        r.fp32.score(|v| v.mflops),
                        r.fp64.score(|v| v.mflops),
                        r.avx
                            .as_ref()
                            .map(|v| format!("{:.3}", v.score(|m| m.gflops)))
                            .unwrap_or_else(|| "N/A".into()),
                        r.fma
                            .as_ref()
                            .map(|v| format!("{:.3}", v.score(|m| m.gflops)))
                            .unwrap_or_else(|| "N/A".into())
                    ),
                );
                if let Some(cv) = r.integer.variation() {
                    log(tx, format!("Integer64 CV: {:.2}%", cv));
                }
                session.record("integer64", ctx.clone(), &r.integer);
                session.record("fp32", ctx.clone(), &r.fp32);
                session.record("fp64", ctx.clone(), &r.fp64);
                session.record("avx", ctx.clone(), &r.avx);
                session.record("fma", ctx, &r.fma);
                completed += 1;
                emit(tx, BenchmarkEvent::Progress { completed, total });
            }
        }
    }
    if mode.includes(Mode::Multicore) {
        log(tx, "=== MULTICORE INTEGER64 ===".into());
        let modes = if hybrid {
            vec![
                ("Performance Physical", physical),
                ("Performance All Threads", performance),
                ("Efficiency Only", efficiency),
                ("All Threads", all),
            ]
        } else {
            vec![("Physical Cores", physical), ("All Threads", all)]
        };
        for (name, cpus) in modes {
            checkpoint(token)?;
            log(
                tx,
                format!(
                    "[TEST] {} | {} threads | {} repetitions",
                    name,
                    cpus.len(),
                    config.repetitions
                ),
            );
            let r = multi_runner::run(&cpus, config.repetitions)?;
            log(
                tx,
                format!(
                    "{} | {} threads | {:.2} Miter/s | PASS",
                    name,
                    cpus.len(),
                    r.score(|v| v.million_iterations_per_second)
                ),
            );
            if let Some(s) = &r.statistics {
                log(
                    tx,
                    format!(
                        "Min: {:.2} | Max: {:.2} | CV: {:.2}%",
                        s.minimum, s.maximum, s.coefficient_of_variation_percent
                    ),
                );
            }
            session.record("multicore_integer64", json!({"mode":name,"cpus":cpus}), &r);
            completed += 1;
            emit(tx, BenchmarkEvent::Progress { completed, total });
            for _ in 0..20 {
                checkpoint(token)?;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    }
    if mode.includes(Mode::Memory) {
        log(tx, "=== STATISTICAL MEMORY SUITE ===".into());
        for size in [
            16usize * 1024,
            256 * 1024,
            4 * 1024 * 1024,
            64 * 1024 * 1024,
            256 * 1024 * 1024,
        ] {
            checkpoint(token)?;
            log(
                tx,
                format!(
                    "[TEST] Memory | {} KiB | {} repetitions",
                    size / 1024,
                    config.repetitions
                ),
            );
            let r = memory_runner::run(size, config.repetitions)?;
            log(
                tx,
                format!(
                    "{} KiB | Read {:.2} GB/s | Write {:.2} GB/s | Latency {:.2} ns | PASS",
                    size / 1024,
                    r.read.score(|v| v.bandwidth_gbs),
                    r.write.score(|v| v.bandwidth_gbs),
                    r.latency.score(|v| v.latency_ns)
                ),
            );
            if let (Some(a), Some(b), Some(c)) = (
                r.read.variation(),
                r.write.variation(),
                r.latency.variation(),
            ) {
                log(
                    tx,
                    format!("CV Read: {:.2}% | Write: {:.2}% | Latency: {:.2}%", a, b, c),
                );
            }
            let ctx = json!({"size_bytes":size});
            session.record("memory_read", ctx.clone(), &r.read);
            session.record("memory_write", ctx.clone(), &r.write);
            session.record("memory_latency", ctx, &r.latency);
            completed += 1;
            emit(tx, BenchmarkEvent::Progress { completed, total });
        }
    }
    checkpoint(token)?;
    log(tx, format!("Recorded results: {}", session.len()));
    let data = json!({"hardware":hardware,"mode":format!("{:?}",mode),"configuration":config,"result_count":session.len(),"results":session.entries});
    Ok(report::save("benchmark", &data)?.display().to_string())
}
