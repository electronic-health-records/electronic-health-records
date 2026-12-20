//! Explainable clinical decision support.
//!
//! Pure library: no IO, no clocks, no randomness. Every result says what it looked at, and evidence that is
//! missing, stale or in the wrong unit gives "unknown" with a reason: never zero, never "normal", never "safe".
//!
//! Not for clinical use. No clinician has reviewed anything here.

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

pub mod allergy;
pub mod news2;
pub mod rule;
pub mod source;

pub use source::{Indicator, Source};
