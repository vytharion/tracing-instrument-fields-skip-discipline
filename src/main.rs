//! Minimal binary entry point — see `lib.rs` for the worker + span discipline.
//!
//! Run with `RUST_LOG=info cargo run --release` to see one JSON log line per
//! handled request. The interesting code is in `lib.rs`.

use tracing_instrument_discipline::{run_demo, Worker};

#[tokio::main]
async fn main() {
    init_subscriber();
    let worker = Worker::new("<REDACTED_BEARER_TOKEN>".to_string(), 8);
    run_demo(&worker).await;
}

fn init_subscriber() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .with_current_span(true)
        .init();
}
