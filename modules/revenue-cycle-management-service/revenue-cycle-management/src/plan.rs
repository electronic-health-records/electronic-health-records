//! A payment plan: a balance split into monthly instalments, with no interest and no fee.

use crate::{
    date::Date,
    error::{Error, invalid, out_of_range},
    money::Money,
};
use serde::Serialize;

/// One payment of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Instalment {
    /// The day it is due.
    pub due: Date,
    /// How much.
    pub amount: Money,
}

/// Monthly instalments that add up to the balance exactly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaymentPlan {
    instalments: Vec<Instalment>,
}

impl PaymentPlan {
    /// The most instalments a plan may have: fifty years of months.
    pub const LONGEST: u32 = 600;

    /// Splits a balance into `count` monthly instalments. They differ by at most one minor unit, the larger ones first.
    /// Each is due on the first one's day of the month, or on the last day of a shorter month.
    ///
    /// # Errors
    /// [`Error::Invalid`] when `count` is zero or over [`PaymentPlan::LONGEST`], or the balance is too small for each
    /// instalment to be at least one minor unit; [`Error::OutOfRange`] past the year 9999.
    pub fn monthly(balance: Money, count: u32, first_due: Date) -> Result<Self, Error> {
        if !(1..=Self::LONGEST).contains(&count) {
            return Err(invalid("instalments", "must be between 1 and 600"));
        }
        let number = i64::from(count);
        if balance.minor() < number {
            return Err(invalid("balance", "is too small for this many instalments"));
        }
        let failed = || out_of_range("instalment", "division");
        let base = balance.minor().checked_div(number).ok_or_else(failed)?;
        let larger = balance.minor().checked_rem(number).ok_or_else(failed)?;
        let instalments = (0..count).map(|index| {
            let extra = i64::from(i64::from(index) < larger);
            let minor = base.checked_add(extra).ok_or_else(failed)?;
            Ok(Instalment {
                due: first_due.months_later(index)?,
                amount: Money::new(minor, balance.currency()),
            })
        });
        Ok(Self {
            instalments: instalments.collect::<Result<_, Error>>()?,
        })
    }

    /// The instalments, first due first.
    #[must_use]
    pub fn instalments(&self) -> &[Instalment] {
        &self.instalments
    }
}
