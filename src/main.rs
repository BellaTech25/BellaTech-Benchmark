use bellatech_benchmark::engine::{
    controller::Mode, events::BenchmarkEvent, execution, worker::BenchmarkWorker,
};
fn main() {
    let (mode, config) = Mode::parse().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    println!("BELLATECH BENCHMARK v{}", env!("CARGO_PKG_VERSION"));
    let worker =
        BenchmarkWorker::spawn(move |tx, token| execution::execute(mode, config, tx, token))
            .unwrap_or_else(|e| {
                eprintln!("{e}");
                std::process::exit(1)
            });
    let mut exit_code = 1;
    while let Ok(event) = worker.events.recv() {
        match event {
            BenchmarkEvent::Started { mode, passes } => {
                println!("Started: {mode} | {passes} passes")
            }
            BenchmarkEvent::Log(s) => println!("{s}"),
            BenchmarkEvent::Progress { completed, total } => {
                println!("[PROGRESS] {completed}/{total}")
            }
            BenchmarkEvent::Finished { report_path } => {
                println!("Report saved: {report_path}");
                exit_code = 0;
                break;
            }
            BenchmarkEvent::Failed(e) => {
                eprintln!("FAILED: {e}");
                break;
            }
            BenchmarkEvent::Cancelled => {
                println!("Benchmark cancelled");
                exit_code = 130;
                break;
            }
        }
    }
    if let Err(e) = worker.join() {
        eprintln!("{e}");
        exit_code = 1;
    }
    std::process::exit(exit_code);
}
