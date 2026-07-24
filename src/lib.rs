//! Lesson 1 — naive `#[instrument]` on `Worker::handle`.
//!
//! The default macro capture is "record every argument via Debug". That
//! means `self` (which owns a bearer token) and the raw payload both end
//! up in the span's field set. Look at a log line from `cargo run` and
//! you will see the secret and the byte vector.

use tracing::instrument;
use uuid::Uuid;

pub struct Worker {
    pub bearer_token: String,
    pub pool_size: usize,
}

impl std::fmt::Debug for Worker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Intentionally derives-like: shows both fields, secret included.
        // Lesson 1's whole point is that this ends up in the log stream.
        f.debug_struct("Worker")
            .field("bearer_token", &self.bearer_token)
            .field("pool_size", &self.pool_size)
            .finish()
    }
}

impl Worker {
    pub fn new(bearer_token: String, pool_size: usize) -> Self {
        Self {
            bearer_token,
            pool_size,
        }
    }

    /// Handle one request. Default `#[instrument]` — no `skip`, no `fields`.
    /// Every argument gets recorded via Debug.
    #[instrument]
    pub async fn handle(&self, req: IngestRequest) -> Result<usize, WorkerError> {
        tracing::info!("received");
        if req.payload.is_empty() {
            return Err(WorkerError::EmptyPayload);
        }
        Ok(req.payload.len())
    }
}

#[derive(Debug)]
pub struct IngestRequest {
    pub id: Uuid,
    pub user_id: u64,
    pub payload: Vec<u8>,
}

impl IngestRequest {
    pub fn new(user_id: u64, payload: Vec<u8>) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            payload,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WorkerError {
    #[error("empty payload rejected")]
    EmptyPayload,
}

pub async fn run_demo(worker: &Worker) {
    let req = IngestRequest::new(42, vec![0u8; 512]);
    let _ = worker.handle(req).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_test::traced_test;

    #[traced_test]
    #[tokio::test]
    async fn lesson_1_naive_instrument_leaks_secret() {
        let w = Worker::new("secret-abc123".into(), 8);
        let req = IngestRequest::new(1, vec![1, 2, 3]);
        let _ = w.handle(req).await;
        // The default Debug capture puts the token into the span field set,
        // which shows up in the emitted event. That is the leak.
        assert!(logs_contain("secret-abc123"));
    }
}
