//! Money as whole minor units (pence, cents, yen) with its currency.

use crate::error::{Error, invalid, out_of_range};
use serde::{Deserialize, Serialize};
use std::fmt;

/// An ISO 4217 alphabetic code, such as `GBP`. The shape is checked, not whether ISO has issued the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Currency([char; 3]);

impl Currency {
    /// A currency from its three upper-case letters.
    ///
    /// # Errors
    /// [`Error::Invalid`] when the text is not three letters A to Z.
    pub fn new(code: &str) -> Result<Self, Error> {
        let mut letters = code.chars();
        match (
            letters.next(),
            letters.next(),
            letters.next(),
            letters.next(),
        ) {
            (Some(a), Some(b), Some(c), None) if [a, b, c].iter().all(char::is_ascii_uppercase) => {
                Ok(Self([a, b, c]))
            }
            _ => Err(invalid("currency", "must be three letters A to Z")),
        }
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|c| write!(f, "{c}"))
    }
}

impl From<Currency> for String {
    fn from(currency: Currency) -> Self {
        currency.0.iter().collect()
    }
}

impl TryFrom<String> for Currency {
    type Error = Error;
    fn try_from(code: String) -> Result<Self, Error> {
        Self::new(&code)
    }
}

/// An amount in whole minor units of one currency. It may be negative: a balance in credit is.
///
/// How many minor units make a major one (100, 1 or 1,000) is not held here; a display needs it from the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Money {
    minor: i64,
    currency: Currency,
}

impl Money {
    /// An amount in minor units.
    #[must_use]
    pub const fn new(minor: i64, currency: Currency) -> Self {
        Self { minor, currency }
    }

    /// Nothing, in a currency.
    #[must_use]
    pub const fn zero(currency: Currency) -> Self {
        Self::new(0, currency)
    }

    /// The minor units.
    #[must_use]
    pub const fn minor(self) -> i64 {
        self.minor
    }

    /// The currency.
    #[must_use]
    pub const fn currency(self) -> Currency {
        self.currency
    }

    /// Whether the amount is below zero.
    #[must_use]
    pub const fn is_negative(self) -> bool {
        self.minor < 0
    }

    /// `self + other`, naming `figure` in any error.
    ///
    /// # Errors
    /// [`Error::CurrencyMismatch`] or [`Error::OutOfRange`].
    pub fn add(self, other: Self, figure: &'static str) -> Result<Self, Error> {
        other.expect_currency(self.currency, figure)?;
        let minor = self.minor.checked_add(other.minor);
        Ok(Self::new(
            minor.ok_or_else(|| out_of_range(figure, "addition"))?,
            self.currency,
        ))
    }

    /// `self - other`, naming `figure` in any error.
    ///
    /// # Errors
    /// [`Error::CurrencyMismatch`] or [`Error::OutOfRange`].
    pub fn subtract(self, other: Self, figure: &'static str) -> Result<Self, Error> {
        other.expect_currency(self.currency, figure)?;
        let minor = self.minor.checked_sub(other.minor);
        Ok(Self::new(
            minor.ok_or_else(|| out_of_range(figure, "subtraction"))?,
            self.currency,
        ))
    }

    /// The amount a whole number of times.
    ///
    /// # Errors
    /// [`Error::OutOfRange`].
    pub fn times(self, quantity: u32, figure: &'static str) -> Result<Self, Error> {
        let minor = self.minor.checked_mul(i64::from(quantity));
        Ok(Self::new(
            minor.ok_or_else(|| out_of_range(figure, "multiplication"))?,
            self.currency,
        ))
    }

    /// The sum of amounts that must all be in `currency`; nothing sums to zero.
    ///
    /// # Errors
    /// [`Error::CurrencyMismatch`] or [`Error::OutOfRange`].
    pub fn total(
        amounts: impl IntoIterator<Item = Self>,
        currency: Currency,
        figure: &'static str,
    ) -> Result<Self, Error> {
        amounts
            .into_iter()
            .try_fold(Self::zero(currency), |sum, amount| sum.add(amount, figure))
    }

    /// Refuses an amount in another currency.
    pub(crate) fn expect_currency(
        self,
        expected: Currency,
        figure: &'static str,
    ) -> Result<(), Error> {
        if self.currency == expected {
            return Ok(());
        }
        Err(Error::CurrencyMismatch {
            figure,
            expected,
            found: self.currency,
        })
    }

    /// Refuses an amount in another currency, or below zero.
    pub(crate) fn expect_charge(
        self,
        expected: Currency,
        figure: &'static str,
    ) -> Result<(), Error> {
        self.expect_currency(expected, figure)?;
        if self.is_negative() {
            return Err(invalid(figure, "must not be negative"));
        }
        Ok(())
    }
}
