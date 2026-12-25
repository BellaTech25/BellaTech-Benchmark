#[derive(Debug, Clone)]
pub enum BenchmarkEvent {
    Started { mode: String, passes: usize },
    Log(String),
    Progress { completed: usize, total: usize },
    Finished { report_path: String },
    Failed(String),
    Cancelled,
}
