//! One test program for all the integration tests: nothing here holds process-wide state, and one program links once
//! after an edit instead of four times. These files stay where they are; each is a module here. A new file in
//! `tests/` must be declared here (`autotests = false`), or it is never built or run.
//!
//! Run one file's tests with `cargo test --test main <module>::`.

mod demo;
mod proof_bits;
mod property_tests;
mod public_api;
