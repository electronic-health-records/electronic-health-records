//! Intensive care unit scores, explained.
//!
//! Pure library: no IO, no clocks, no randomness.
//!
//! - [`sofa`]: the Sequential Organ Failure Assessment, original form (Vincent et al. 1996; the table in Singer et al.,
//!   JAMA 2016, Sepsis-3). **Not SOFA-2** (2025), which changes several thresholds.
//! - [`cam_icu`]: the Confusion Assessment Method for the ICU (Ely et al. 2001), with the Richmond Agitation-Sedation
//!   Scale (Sessler et al. 2002) that decides whether a patient can be assessed at all.
//! - [`bundle`]: the six elements (A to F) of the SCCM ICU Liberation bundle, as a day's record in which an
//!   element nobody recorded is never read as done.
//! - [`flowsheet`]: a device reading and a nurse-validated reading are different things, and only the second is charted.
//!
//! A value that is missing or impossible is not scored. Then there is no total, only a floor that the true total cannot be
//! below. Absent evidence is `None` with a reason, never zero.
//!
//! Not for clinical use. No clinician has reviewed this.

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
pub mod bundle;
pub mod cam_icu;
pub mod flowsheet;
pub mod sofa;
