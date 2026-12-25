use super::{cancel::CancellationToken, events::BenchmarkEvent};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
};
pub struct BenchmarkWorker {
    pub events: Receiver<BenchmarkEvent>,
    pub cancellation: CancellationToken,
    handle: JoinHandle<()>,
}
impl BenchmarkWorker {
    pub fn spawn<F>(task: F) -> Result<Self, String>
    where
        F: FnOnce(Sender<BenchmarkEvent>, CancellationToken) + Send + 'static,
    {
        let (tx, rx) = mpsc::channel();
        let cancellation = CancellationToken::default();
        let token = cancellation.clone();
        let handle = thread::Builder::new()
            .name("bellatech-benchmark-worker".into())
            .spawn(move || {
                let errors = tx.clone();
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task(tx, token)))
                    .is_err()
                {
                    let _ = errors.send(BenchmarkEvent::Failed("Benchmark worker panicked".into()));
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            events: rx,
            cancellation,
            handle,
        })
    }
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }
    pub fn is_finished(&self) -> bool {
        self.handle.is_finished()
    }
    pub fn join(self) -> Result<(), String> {
        self.handle.join().map_err(|_| "Worker join failed".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn worker_communicates() {
        let worker = BenchmarkWorker::spawn(|tx, _| {
            tx.send(BenchmarkEvent::Log("Worker ready".into())).unwrap();
        })
        .unwrap();
        let event = worker.events.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(event,BenchmarkEvent::Log(ref s) if s=="Worker ready"));
        assert!(worker.join().is_ok());
    }
    #[test]
    fn worker_reports_panic() {
        let worker = BenchmarkWorker::spawn(|_, _| panic!("Test panic")).unwrap();
        let event = worker.events.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(event, BenchmarkEvent::Failed(_)));
        assert!(worker.join().is_ok());
    }
}
