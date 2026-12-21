//! The service's command line: it takes no arguments, and its settings come from the environment.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(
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
)]

use intensive_care_unit::{app, config::Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    axa::logger::init(env!("CARGO_CRATE_NAME"), &app::plumbing()?.logger);
    let config = Config::from_lookup(|name| std::env::var(name).ok())?;
    let bind = config.bind;
    if config.clinical_safety_officer.is_none() {
        tracing::warn!("no Clinical Safety Officer is named: set ICU_CLINICAL_SAFETY_OFFICER");
    }
    let router = app::router(config)?;
    let listener = tokio::net::TcpListener::bind(bind).await?;
    tracing::info!(%bind, "listening; not for clinical use");
    axa::server::serve_until(router, listener, axa::server::shutdown_signal()).await?;
    Ok(())
}
