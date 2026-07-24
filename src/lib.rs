//! Scaffold — placeholder types before Lesson 1 introduces the handler.
//!
//! This starting point compiles and exposes just enough public surface for
//! `main.rs` to link. Each subsequent commit rewrites `Worker::handle` to
//! demonstrate one span-discipline lesson.

use uuid::Uuid;

/// A stand-in for whatever real work the daemon does.
///
/// In production, imagine this owning a database pool, an HTTP client, and
/// a bearer token used to sign outgoing requests. That mix is exactly why
/// the span macro needs discipline: the token is a secret, the pool is
/// noisy under Debug, and none of it belongs in the log stream.
pub struct Worker {
    #[allow(dead_code)]
    bearer_token: String,
    #[allow(dead_code)]
    pool_size: usize,
}

impl Worker {
    pub fn new(bearer_token: String, pool_size: usize) -> Self {
        Self {
            bearer_token,
            pool_size,
        }
    }
}

/// An inbound job. The payload is arbitrary bytes — could be 4 KB, could be
/// 4 MB. Either way it does not belong in the log record.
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

/// Placeholder demo entrypoint. Lesson 1 replaces this with a real handler
/// call so `cargo run` produces a log line.
pub async fn run_demo(_worker: &Worker) {
    tracing::info!("scaffold-only build; no handler wired yet");
}
