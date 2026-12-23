//! The tests that need the `outbox` event transport. It is read once per process (a `OnceLock`), and `main.rs` runs
//! with the default, `memory`. Every test here sets `outbox` before it boots the app.

mod fluvio_relay;
mod merge_event;
mod outbox_audit;
mod relay_drain;
