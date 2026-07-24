# tracing-instrument-fields-skip-discipline

Companion repository for the article at https://rust.nicedx.com/tracing-instrument-fields-skip-discipline/.

A tiny async worker daemon that starts with a naive `#[tracing::instrument]` macro on its handler, then walks through five refactors that turn its spans into something you would actually want in production: no leaked secrets, no dumped payloads, controlled tag cardinality, and post-work fields recorded after the handler finishes. Every commit compiles and every test passes.

## What this project demonstrates

1. A baseline `#[instrument]` macro applied without thought — captures `self`, captures the raw payload, and prints a bearer token into the log stream.
2. Adding `skip(self, req)` to close the secret leak and drop the payload dump, then re-introducing only the identifiers you actually want.
3. The difference between `?field` (Debug — bloats UUIDs and adds quotes) and `%field` (Display — one clean string per value) and why cardinality decisions live at the span, not the log aggregator.
4. Derived fields — computing `payload_bytes`, `payload_sha`, and a low-cardinality `tier` string once at span open instead of dumping the raw source.
5. `tracing::field::Empty` + `Span::current().record(...)` — declaring fields at span open whose values are only known after the handler runs (status code, response size, retry count).

## Tech stack

- Rust 2021 edition, MSRV 1.75
- `tracing` 0.1 + `tracing-subscriber` 0.3 (env-filter + JSON formatter)
- `tokio` 1.40 (multi-thread runtime)
- `uuid` 1.10 for request identifiers
- `tracing-test` 0.2 for span capture in unit tests

## Prerequisites

- Rust toolchain ≥ 1.75 — install via [`rustup`](https://rustup.rs/): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- No system-level dependencies. Everything runs on the tokio runtime bundled with the crate.

## Quick start

```bash
git clone https://github.com/vytharion/tracing-instrument-fields-skip-discipline.git
cd tracing-instrument-fields-skip-discipline
cargo build --release       # compile the worker binary
cargo test --release        # runs the span-capture tests — expect 5 passing
cargo run --release         # emits one JSON log line per handled request
```

You should see five green tests and, on `cargo run`, a JSON log line per handled request with fields such as `request_id`, `user_id`, `payload_bytes`, `tier`, and `status`.

## License

MIT.
