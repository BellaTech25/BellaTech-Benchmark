use super::{client::check_update, models::UpdateStatus};
use std::sync::mpsc::{self, Receiver};
pub struct UpdateWorker {
    pub receiver: Receiver<Result<UpdateStatus, String>>,
}
impl UpdateWorker {
    pub fn spawn() -> Result<Self, String> {
        let (tx, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("bellatech-update-worker".into())
            .spawn(move || {
                let _ = tx.send(check_update());
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { receiver })
    }
}
