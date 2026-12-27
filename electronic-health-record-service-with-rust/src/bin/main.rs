//! `electronic-health-record` binary entrypoint.

#![forbid(unsafe_code)]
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
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason
)]

use clap::CommandFactory;
use electronic_health_record::app::App;

/// Only render help here. All execution goes through axa's environment and data-loss checks.
fn service_help() {
    if std::env::args_os().any(|arg| arg == "help" || arg == "--help" || arg == "-h") {
        let help = axa::cli::Cli::command()
            .name(env!("CARGO_PKG_NAME"))
            .version(env!("CARGO_PKG_VERSION"))
            .about(env!("CARGO_PKG_DESCRIPTION"))
            .mut_subcommand("task", |cmd| cmd.hide(true).about("This service registers no tasks"))
            .mut_subcommand("check", |cmd| cmd.about("Check framework configuration, setting names, database TLS, audit key and reminder interval offline. Other service values are checked at startup."));
        if let Err(e) = help.try_get_matches()
            && e.kind() == clap::error::ErrorKind::DisplayHelp
        {
            e.exit();
        }
    }
}

/// Run the command line for this application: `start`, `db migrate` and the rest.
#[tokio::main]
async fn main() -> axa::Result<()> {
    service_help();
    App::run(axa::cli::parse(
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_DESCRIPTION"),
    ))
    .await
}
