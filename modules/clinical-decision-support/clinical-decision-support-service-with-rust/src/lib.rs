//! Clinical decision support service: CDS Hooks 2.0 and a small native API over the explainable engine.
//!
//! Not for clinical use. There is no authentication yet, so the service only listens on this machine
//! ([`config`]).

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(
        clippy::arithmetic_side_effects,
        clippy::integer_division,
        clippy::modulo_arithmetic,
        clippy::default_numeric_fallback,
        clippy::as_conversions,
        clippy::cast_lossless,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::checked_conversions,
        clippy::lossy_float_literal,
        clippy::float_cmp,
        clippy::string_slice,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::allow_attributes,
        clippy::allow_attributes_without_reason
    )
)]

pub mod app;
pub mod cards;
pub mod config;
pub mod feedback;
pub mod fhir;
pub mod hooks;
pub mod knowledge;
pub mod refusal;
pub mod services;
pub mod vitals;
