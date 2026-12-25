//! Vaccination safety: the next dose of a course, the questions before a dose, whether a vial may be used, and who had a withdrawn batch.
//!
//! Not for clinical use. No IO, no clock, no randomness: a rule that needs the time takes it as an argument. **The rules
//! hold no clinical figure**: each threshold, range and table is data that the caller supplies with its source, or that
//! [`content`] holds, copied from published documents that it names. No clinician has reviewed either.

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

mod blank;

pub mod content;
pub mod schedule;
pub mod screen;
pub mod trace;
pub mod vial;
