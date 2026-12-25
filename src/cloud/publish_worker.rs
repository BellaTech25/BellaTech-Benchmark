use super::{models::UploadResponse, publisher};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
};
pub struct PublishWorker {
    pub receiver: Receiver<Result<UploadResponse, String>>,
}
impl PublishWorker {
    pub fn spawn(path: PathBuf) -> Result<Self, String> {
        let (tx, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("bellatech-publisher".into())
            .spawn(move || {
                let result = publisher::publish(&path);
                let _ = tx.send(result);
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { receiver })
    }
}
