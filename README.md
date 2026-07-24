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

## Commit walkthrough

Step through the lessons chronologically. Each commit leaves the tree in a runnable state — `cargo test --release` works at every commit.

| Step | Commit | Description |
|---|---|---|
| 0 | [`b70f070`](https://github.com/vytharion/tracing-instrument-fields-skip-discipline/commit/b70f070) | init: project scaffold — Cargo manifest, `.gitignore`, placeholder `Worker`. |
| 1 | [`4209f84`](https://github.com/vytharion/tracing-instrument-fields-skip-discipline/commit/4209f84) | Lesson 1 — naive `#[instrument]` leaks bearer token and payload. |
| 2 | [`746858f`](https://github.com/vytharion/tracing-instrument-fields-skip-discipline/commit/746858f) | Lesson 2 — `skip(self, req)` closes the leak. |
| 3 | [`146b766`](https://github.com/vytharion/tracing-instrument-fields-skip-discipline/commit/146b766) | Lesson 3 — `fields(request_id = %req.id, user_id = %req.user_id)` via Display. |
| 4 | [`a9cf1af`](https://github.com/vytharion/tracing-instrument-fields-skip-discipline/commit/a9cf1af) | Lesson 4 — derived fields `payload_bytes` + `tier` bound the cardinality. |
| 5 | [`ac03d96`](https://github.com/vytharion/tracing-instrument-fields-skip-discipline/commit/ac03d96) | Lesson 5 — `field::Empty` + `Span::current().record()` for post-work fields. |

To replay a specific step:

```bash
git checkout <step-sha>
cargo test --release
```

## Repo layout

```
src/
  lib.rs        — Worker + IngestRequest + the #[instrument] macro under study
  main.rs       — binary entrypoint, JSON subscriber setup, demo request
Cargo.toml      — dependencies pinned (tracing 0.1, tokio 1.40, uuid 1.10)
tests           — inline in src/lib.rs behind #[cfg(test)] + tracing-test
```

## License

MIT.
