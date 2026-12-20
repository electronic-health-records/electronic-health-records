//! REST service for the [`revenue_cycle_management`] library, built with Axum and `axa`.
//!
//! It is stateless: a caller sends a claim, gets it back changed, and keeps it. Nothing is stored or logged from a
//! body, and nothing here decides a rule; every answer is the library's. There is no sign-in, so the service refuses to
//! start in a production environment ([`app::App::run`]).

#![deny(missing_docs)]
#![forbid(unsafe_code)]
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
        clippy::allow_attributes,
        clippy::allow_attributes_without_reason
    )
)]

pub mod api;
pub mod app;
