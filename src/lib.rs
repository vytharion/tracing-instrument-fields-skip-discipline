//! Lesson 5 — `field::Empty` + `Span::current().record(...)` for post-work fields.
//!
//! The `payload_bytes` value existed at span open. `status` and
//! `response_bytes` do not — they are only known after the handler runs.
//! You still want them on the SAME span (one log line, all context in
//! place) instead of emitting a second event. The pattern: declare the
//! field as `field::Empty` in the macro, then call
//! `tracing::Span::current().record("status", ...)` before the function
//! returns. The span records the value as its final field, and the
//! `close` event carries it. No orphan event, no re-scoping.

use tracing::{field, instrument, Span};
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

    /// Handle one request. `status` + `response_bytes` are declared
    /// `field::Empty` at span open and recorded via `Span::current()`
    /// before return. Every branch (ok, error) records both fields — the
    /// single span row now carries the full request-response story.
    #[instrument(
        skip(self, req),
        fields(
            request_id = %req.id,
            user_id = %req.user_id,
            payload_bytes = req.payload.len(),
            tier = %tier_for(req.user_id),
            status = field::Empty,
            response_bytes = field::Empty,
        ),
    )]
    pub async fn handle(&self, req: IngestRequest) -> Result<usize, WorkerError> {
        tracing::info!("received");
        let span = Span::current();
        if req.payload.is_empty() {
            span.record("status", "rejected");
            span.record("response_bytes", 0_u64);
            tracing::info!("complete");
            return Err(WorkerError::EmptyPayload);
        }
        let n = req.payload.len();
        span.record("status", "ok");
        span.record("response_bytes", n as u64);
        tracing::info!("complete");
        Ok(n)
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

/// Bounded-cardinality classifier — three possible values, safe to record
/// as a span tag. Compare with recording the raw `user_id`, which has as
/// many distinct values as you have users.
pub fn tier_for(user_id: u64) -> &'static str {
    match user_id % 100 {
        0..=9 => "internal",
        10..=49 => "free",
        _ => "paid",
    }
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
        assert!(!logs_contain("secret-abc123"));
        assert!(!logs_contain("0xaa"));
        assert!(logs_contain("received"));
    }

    #[traced_test]
    #[tokio::test]
    async fn lesson_3_display_fields_record_bare_uuid() {
        let w = Worker::new("secret".into(), 8);
        let req = IngestRequest {
            id: Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap(),
            user_id: 42,
            payload: vec![1],
        };
        let _ = w.handle(req).await;
        assert!(logs_contain("550e8400-e29b-41d4-a716-446655440000"));
        assert!(!logs_contain("Uuid("));
    }

    #[traced_test]
    #[tokio::test]
    async fn lesson_4_derived_fields_bounded_cardinality() {
        let w = Worker::new("secret".into(), 8);
        let req = IngestRequest::new(53, vec![0u8; 4096]);
        let _ = w.handle(req).await;
        assert!(logs_contain("payload_bytes"));
        assert!(logs_contain("4096"));
        assert!(logs_contain("tier"));
        assert!(logs_contain("paid"));
    }

    #[test]
    fn tier_classifier_is_bounded() {
        let seen: std::collections::HashSet<&'static str> =
            (0..1000u64).map(tier_for).collect();
        assert!(seen.len() <= 3);
    }

    #[traced_test]
    #[tokio::test]
    async fn lesson_5_status_recorded_after_handler_runs() {
        let w = Worker::new("secret".into(), 8);
        let ok = w.handle(IngestRequest::new(53, vec![0u8; 32])).await;
        assert_eq!(ok.unwrap(), 32);
        assert!(logs_contain("status"));
        assert!(logs_contain("\"ok\""));

        let err = w.handle(IngestRequest::new(53, vec![])).await;
        assert!(err.is_err());
        assert!(logs_contain("\"rejected\""));
    }
}
