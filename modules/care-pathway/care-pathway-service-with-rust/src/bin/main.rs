//! `care-pathway-service` binary entrypoint — boots the axa CLI
//! (`care-pathway-service`), wiring the `App` hooks and the database
//! migrator. See the crate library docs for the service overview.

#![warn(clippy::pedantic)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use axa::cli;
use care_pathway_service::app::App;

/// Parse the command line and run it.
///
/// # Errors
///
/// Returns the failure from [`App::run`].
#[tokio::main]
async fn main() -> axa::Result<()> {
    // Two TLS providers are compiled in (`sqlx` brings `ring`), so name the
    // default: `aws-lc-rs`, which offers the post-quantum hybrid first.
    // spec/post-quantum-cryptography/main-x-service.md
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    App::run(cli::parse(
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_DESCRIPTION"),
    ))
    .await
}

#[cfg(all(test, not(target_env = "msvc")))]
mod tests {
    /// The global allocator of this binary is jemalloc: its own count of allocated bytes sees an allocation.
    #[test]
    fn jemalloc_is_the_global_allocator() {
        use tikv_jemalloc_ctl::{epoch, stats};
        let allocated = || {
            epoch::advance().expect("advance the statistics epoch");
            stats::allocated::read().expect("read stats.allocated")
        };
        let before = allocated();
        let held = std::hint::black_box(vec![1_u8; 64 << 20]);
        assert!(allocated() >= before + held.len());
    }
}
