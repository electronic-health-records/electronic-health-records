//! Laboratory results: a flag for a result against a reference range, and a delta check against a prior result.
//!
//! Not for clinical use. No IO, no clock, no randomness: a rule that needs the time takes it as an argument. **No clinical
//! content is built in**: every threshold, range, rule and table is data the caller supplies, with its source.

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

#[path = "../../../decimal_sum.rs"]
#[expect(dead_code, reason = "this crate compares sums and shows none")]
mod decimal_sum;
pub mod delta;
pub mod interpret;
