//! The one error type. A message names a field or a figure and a reason, never a patient's value.

use crate::{claim::ClaimStatus, money::Currency};

/// Why an operation was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The true result does not fit its type. There is no fallback: an amount that overflows is an error.
    #[error("{figure}: {operation} is out of range")]
    OutOfRange {
        /// The figure being computed.
        figure: &'static str,
        /// The operation that failed.
        operation: &'static str,
    },
    /// Two amounts in different currencies met. Nothing here converts.
    #[error("{figure}: currencies differ ({expected} and {found})")]
    CurrencyMismatch {
        /// The figure being computed.
        figure: &'static str,
        /// The currency the figure is in.
        expected: Currency,
        /// The currency that was supplied.
        found: Currency,
    },
    /// A supplied value is malformed or outside its range.
    #[error("{field}: {reason}")]
    Invalid {
        /// The field.
        field: &'static str,
        /// What is wrong with it.
        reason: &'static str,
    },
    /// A claim cannot move between these two statuses.
    #[error("a claim cannot go from {from:?} to {to:?}")]
    Transition {
        /// The status it is in.
        from: ClaimStatus,
        /// The status that was asked for.
        to: ClaimStatus,
    },
}

/// An [`Error::Invalid`].
pub(crate) fn invalid(field: &'static str, reason: &'static str) -> Error {
    Error::Invalid { field, reason }
}

/// An [`Error::OutOfRange`], for `ok_or_else` after a checked operation.
pub(crate) fn out_of_range(figure: &'static str, operation: &'static str) -> Error {
    Error::OutOfRange { figure, operation }
}

/// Refuses an identifier with nothing in it.
pub(crate) fn require_id(field: &'static str, value: &str) -> Result<(), Error> {
    if value.trim().is_empty() {
        return Err(invalid(field, "must not be empty"));
    }
    Ok(())
}
