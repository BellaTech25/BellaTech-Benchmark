use crate::hardware::{gpu, gpu_opengl};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
#[derive(Debug, Clone)]
pub struct GpuSnapshot {
    pub inventory: Result<gpu::GpuInventory, String>,
    pub opengl: Result<gpu_opengl::OpenGlInfo, String>,
}
pub struct GpuWorker {
    receiver: Receiver<Result<GpuSnapshot, String>>,
}
impl GpuWorker {
    pub fn start() -> Result<Self, String> {
        let (tx, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("bellatech-gpu-inspector".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(|| GpuSnapshot {
                    inventory: gpu::detect_inventory(),
                    opengl: gpu_opengl::detect(),
                })
                .map_err(|_| "GPU inspector worker panicked".to_string());
                let _ = tx.send(result);
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { receiver })
    }
    pub fn poll(&self) -> Option<Result<GpuSnapshot, String>> {
        match self.receiver.try_recv() {
            Ok(v) => Some(v),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err("GPU inspector worker disconnected".into()))
            }
        }
    }
}
