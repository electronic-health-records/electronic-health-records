//! Nutrition safety: a screening score, weight change, a check of food against a diet order, intake against a target, and whether a feeding tube was checked, over rules the caller supplies.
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

pub mod diet;
pub mod intake;
pub mod screening;
pub mod tube;
pub mod weight;
