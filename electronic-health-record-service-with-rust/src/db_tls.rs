//! ER-2: in production the database connection verifies the server's name, or the service does not start.
//!
//! `axa` accepts `sslmode=require` and `verify-ca` in production. Both encrypt; neither checks that the
//! certificate is the database's own, so whoever can stand between the service and the database can read and
//! change the record. Only `verify-full` checks it. The connection string is read by the driver
//! (`PgConnectOptions`), so what is judged is what would be connected with.
//!
//! The exemptions are `axa`'s: a database on this machine (loopback or a Unix socket), where there is no
//! network to stand on, and `DB_ALLOW_INSECURE`, set by name.

use std::str::FromStr;

use axa::Environment;
use sqlx::postgres::{PgConnectOptions, PgSslMode};

/// The setting that says, by name, that an unverified connection is accepted.
pub const ALLOW_INSECURE: &str = "DB_ALLOW_INSECURE";

const REFUSAL: &str = "DB_URL must verify the database server's name in production: set sslmode=verify-full \
     (sslmode=require and verify-ca do not check it), or set DB_ALLOW_INSECURE to accept that risk";

/// Refuse `uri` when `environment` is held to production rules and the connection would not verify the
/// server's name. The message never holds the connection string, which carries a password.
///
/// # Errors
///
/// When the connection is to another machine without `sslmode=verify-full`, or cannot be read.
pub fn check(
    environment: &Environment,
    uri: &str,
    allow_insecure: Option<&str>,
) -> Result<(), &'static str> {
    if !environment.is_production_like() || allows(allow_insecure) {
        return Ok(());
    }
    let Ok(options) = PgConnectOptions::from_str(uri) else {
        return Err(REFUSAL);
    };
    if matches!(options.get_ssl_mode(), PgSslMode::VerifyFull) || on_this_machine(uri, &options) {
        Ok(())
    } else {
        Err(REFUSAL)
    }
}

/// The spellings `axa` reads as true. Any other value is not a yes.
pub(crate) fn allows(value: Option<&str>) -> bool {
    value.is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

/// Whether the connection goes no further than this machine. `hostaddr` replaces the host as the address
/// connected to and cannot be read back from the options, so naming one is never treated as local.
fn on_this_machine(uri: &str, options: &PgConnectOptions) -> bool {
    if uri.contains("hostaddr") || std::env::var_os("PGHOSTADDR").is_some() {
        return false;
    }
    if options.get_socket().is_some() {
        return true;
    }
    let host = options.get_host();
    host.starts_with('/')
        || host.eq_ignore_ascii_case("localhost")
        || matches!(host, "127.0.0.1" | "::1" | "[::1]")
}

#[cfg(test)]
mod tests {
    use super::*;

    const REMOTE: &str = "postgres://ehr:secret-pw@db.example.com/ehr";

    fn production(uri: &str) -> Result<(), &'static str> {
        check(&Environment::Production, uri, None)
    }

    #[test]
    fn only_verify_full_passes_to_another_machine() {
        for mode in ["disable", "allow", "prefer", "require", "verify-ca"] {
            let refused = production(&format!("{REMOTE}?sslmode={mode}")).unwrap_err();
            assert!(refused.contains("sslmode=verify-full"), "{mode}: {refused}");
            assert!(!refused.contains("secret-pw"), "{mode}: {refused}");
        }
        assert!(production(REMOTE).is_err(), "no sslmode");
        assert_eq!(production(&format!("{REMOTE}?sslmode=verify-full")), Ok(()));
        // The last of a repeated parameter wins, as in the driver.
        assert!(production(&format!("{REMOTE}?sslmode=verify-full&sslmode=require")).is_err());
    }

    #[test]
    fn a_database_on_this_machine_needs_no_certificate() {
        for uri in [
            "postgres://ehr@localhost/ehr",
            "postgres://ehr@127.0.0.1:5432/ehr?sslmode=disable",
            "postgres://ehr@[::1]/ehr",
            "postgres:///ehr?host=/var/run/postgresql",
        ] {
            assert_eq!(production(uri), Ok(()), "{uri}");
        }
        for uri in [
            "postgres://ehr@localhost/ehr?host=db.example.com",
            "postgres://ehr@localhost/ehr?hostaddr=10.0.0.5",
            "postgres://ehr@localhost.example.com/ehr",
            "not a url",
        ] {
            assert!(production(uri).is_err(), "{uri}");
        }
    }

    #[test]
    fn development_and_an_explicit_yes_are_not_judged() {
        assert_eq!(check(&Environment::Development, REMOTE, None), Ok(()));
        assert_eq!(check(&Environment::Test, REMOTE, None), Ok(()));
        for yes in ["true", "1", " YES ", "on"] {
            assert_eq!(check(&Environment::Production, REMOTE, Some(yes)), Ok(()));
        }
        for no in ["false", "0", "", "tru"] {
            assert!(
                check(&Environment::Production, REMOTE, Some(no)).is_err(),
                "{no}"
            );
        }
        // An unknown environment name is held to production rules.
        assert!(check(&Environment::Other("prod".into()), REMOTE, None).is_err());
    }
}
