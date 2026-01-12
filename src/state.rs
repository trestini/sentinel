use std::sync::Arc;

use anyhow::Context;
use dashmap::{DashMap, Entry};
use futures::{FutureExt, future::Shared};
use sqlx::PgPool;
use tokio::sync::oneshot;
use tracing::instrument;

use crate::{
    error::AppError,
    features::flags::{db::FlagsRepository, models::Flag},
    infra::metrics::PROM_CACHE_HIT,
    infra::metrics::PROM_CACHE_MISS,
};
use metrics::counter;

pub type SharedRx = Shared<oneshot::Receiver<Flag>>;

#[derive(Clone, Debug)]
pub struct AppState {
    pub db: PgPool,
    pub flags_cache: Arc<DashMap<String, Flag>>,
    pub inflight_requests: Arc<DashMap<String, SharedRx>>,
}

struct InflightGuard<'a> {
    map: &'a DashMap<String, SharedRx>,
    key: String,
}

impl<'a> Drop for InflightGuard<'a> {
    fn drop(&mut self) {
        self.map.remove(&self.key);
        tracing::debug!("Inflight for key {} removed", &self.key);
    }
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        Self {
            db,
            flags_cache: Arc::new(DashMap::new()),
            inflight_requests: Arc::new(DashMap::new()),
        }
    }

    #[instrument(
        name = "get_cached_flag",
        fields(request_id = %"TODO_UUID")
    )]
    pub async fn get_cached_flag(&self, key: &str) -> Result<Flag, AppError> {
        if let Some(flag) = self.flags_cache.get(key) {
            counter!(PROM_CACHE_HIT, "type" => "memory").increment(1);
            return Ok(flag.clone());
        }

        let entry = self.inflight_requests.entry(key.to_string());

        let (shared_rx, leader_tx) = match entry {
            Entry::Occupied(e) => {
                tracing::debug!("Waiting for key [{}] update", key);
                counter!(PROM_CACHE_HIT, "type" => "coalesce").increment(1);
                (e.get().clone(), None)
            }
            Entry::Vacant(e) => {
                tracing::debug!("Creating new inflight request to update cache key {}", key);

                counter!(PROM_CACHE_MISS).increment(1);
                let (tx, rx) = oneshot::channel::<Flag>();
                let shared_rx = rx.shared();

                e.insert(shared_rx.clone());

                (shared_rx, Some(tx))
            }
        };

        if let Some(tx) = leader_tx {
            let _guard = InflightGuard {
                map: &self.inflight_requests,
                key: key.to_string(),
            };

            let repo = FlagsRepository::new(self.db.clone());
            let flag_result = repo
                .find_by_key(key)
                .await
                .context(format!("Can't get flag using key {}", key));

            match flag_result {
                Ok(Some(flag)) => {
                    self.flags_cache.insert(key.to_string(), flag.clone());
                    let _ = tx.send(flag.clone());
                    return Ok(flag);
                }
                Ok(None) => {
                    return Err(AppError::NotAvailableError(key.to_string()));
                }
                Err(e) => {
                    return Err(AppError::UnexpectedError(e));
                }
            }
        }

        Ok(shared_rx
            .await
            .context("Failed to wait for inflight request")?)
    }
}
