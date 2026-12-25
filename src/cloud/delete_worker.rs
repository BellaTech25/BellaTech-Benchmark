use super::{identity_manager, models::DeleteResponse};
use std::sync::mpsc::{self, Receiver};
pub struct DeleteWorker {
    pub receiver: Receiver<Result<Option<DeleteResponse>, String>>,
}
impl DeleteWorker {
    pub fn spawn(remove_installation: bool) -> Result<Self, String> {
        let (tx, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("bellatech-data-control".into())
            .spawn(move || {
                let _ = tx.send(identity_manager::delete_data(remove_installation));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { receiver })
    }
}
