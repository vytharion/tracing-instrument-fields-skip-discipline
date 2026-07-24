//! Lesson 2 — `skip(self, req)` closes the leak and drops the payload dump.
//!
//! `#[instrument(skip(...))]` tells the macro NOT to record the listed
//! arguments as span fields. Everything else is still captured via Debug,
//! but here everything else is nothing — we skipped both `self` and `req`.
//! The span now has zero contextual fields. That is safe but useless; the
//! next lesson re-introduces just the identifiers you actually want.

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

    /// Handle one request. `skip(self, req)` prevents the Debug capture of
    /// the bearer token AND the payload vector. Fields list stays empty
    /// for now; Lesson 3 introduces `%request_id` + `%user_id`.
    #[instrument(skip(self, req))]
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
    async fn lesson_2_skip_hides_secret_and_payload() {
        let w = Worker::new("secret-abc123".into(), 8);
        let req = IngestRequest::new(1, vec![0xAA, 0xBB, 0xCC]);
        let _ = w.handle(req).await;
        // With skip(self, req) the span field set is empty and the
        // captured event never mentions the token nor the byte vector.
        assert!(!logs_contain("secret-abc123"));
        assert!(!logs_contain("0xaa"));
        assert!(logs_contain("received"));
    }
}
