use super::{
    client::CloudClient,
    models::{HealthResponse, RankingResponse, StatsResponse},
};
use std::sync::mpsc::{self, Receiver};
use std::thread;
pub struct CloudSnapshot {
    pub health: HealthResponse,
    pub stats: StatsResponse,
    pub ranking: RankingResponse,
}
pub struct CloudWorker {
    pub receiver: Receiver<Result<CloudSnapshot, String>>,
}
impl CloudWorker {
    pub fn spawn(category: String, limit: u32) -> Result<Self, String> {
        let (tx, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("bellatech-cloud".into())
            .spawn(move || {
                let result = (|| {
                    let client = CloudClient::production()?;
                    let health = client.health()?;
                    let stats = client.stats()?;
                    let ranking = client.ranking(&category, limit)?;
                    if !health.success
                        || !stats.success
                        || !ranking.success
                        || health.api_version != 1
                        || health.score_version != 1
                        || stats.score_version != 1
                        || ranking.score_version != 1
                        || ranking.category != category
                    {
                        return Err("Incompatible cloud response".into());
                    }
                    Ok(CloudSnapshot {
                        health,
                        stats,
                        ranking,
                    })
                })();
                let _ = tx.send(result);
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { receiver })
    }
}
