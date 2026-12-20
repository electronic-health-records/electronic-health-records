//! What is owed, how old it is, and two measures of how well the cycle runs.

use crate::{
    date::Date,
    error::{Error, invalid, out_of_range},
    money::{Currency, Money},
};
use serde::{Deserialize, Serialize};

/// A balance and the day its age counts from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receivable {
    /// The caller's identifier: a claim, an invoice or an account.
    pub id: String,
    /// What is owed. Below zero, it is a credit.
    pub balance: Money,
    /// The day it became due, or was billed: the caller chooses one and keeps to it.
    pub since: Date,
}

/// Balances by age. Credits are kept apart, so that they do not hide a debt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Aging {
    /// 0 to 30 days.
    pub days_0_to_30: Money,
    /// 31 to 60 days.
    pub days_31_to_60: Money,
    /// 61 to 90 days.
    pub days_61_to_90: Money,
    /// 91 to 120 days.
    pub days_91_to_120: Money,
    /// 121 days and more.
    pub over_120_days: Money,
    /// The credits, below zero or nothing.
    pub credits: Money,
}

/// Puts balances in one currency into bands by age.
///
/// # Errors
/// [`Error::CurrencyMismatch`]; [`Error::Invalid`] for a balance dated after `on`; [`Error::OutOfRange`].
pub fn age(receivables: &[Receivable], currency: Currency, on: Date) -> Result<Aging, Error> {
    let zero = Money::zero(currency);
    let mut aging = Aging {
        days_0_to_30: zero,
        days_31_to_60: zero,
        days_61_to_90: zero,
        days_91_to_120: zero,
        over_120_days: zero,
        credits: zero,
    };
    for receivable in receivables {
        let days = on.days_since(receivable.since)?;
        let band = match days {
            ..0 => {
                return Err(invalid(
                    "receivable.since",
                    "is after the day of the report",
                ));
            }
            _ if receivable.balance.is_negative() => &mut aging.credits,
            0..=30 => &mut aging.days_0_to_30,
            31..=60 => &mut aging.days_31_to_60,
            61..=90 => &mut aging.days_61_to_90,
            91..=120 => &mut aging.days_91_to_120,
            _ => &mut aging.over_120_days,
        };
        *band = band.add(receivable.balance, "aging_band")?;
    }
    Ok(aging)
}

/// `numerator * scale / denominator`, to the nearest whole number, a half going up. The caller has checked the signs.
fn ratio(
    numerator: i128,
    scale: i128,
    denominator: i128,
    figure: &'static str,
) -> Result<i128, Error> {
    let doubled = numerator
        .checked_mul(scale)
        .and_then(|n| n.checked_mul(2))
        .and_then(|n| n.checked_add(denominator));
    doubled
        .zip(denominator.checked_mul(2))
        .and_then(|(n, d)| n.checked_div(d))
        .ok_or_else(|| out_of_range(figure, "division"))
}

/// Claims the payer accepted the first time, in hundredths of one per cent: 9,500 is 95%. `None` when none were sent,
/// because no rate is not a rate of zero.
///
/// # Errors
/// [`Error::Invalid`] when more were accepted than sent.
pub fn clean_claim_rate(accepted_first_time: u32, sent: u32) -> Result<Option<u32>, Error> {
    if accepted_first_time > sent {
        return Err(invalid(
            "accepted_first_time",
            "must not be more than were sent",
        ));
    }
    if sent == 0 {
        return Ok(None);
    }
    let rate = ratio(
        i128::from(accepted_first_time),
        10_000,
        i128::from(sent),
        "clean_claim_rate",
    )?;
    u32::try_from(rate)
        .map(Some)
        .map_err(|_| out_of_range("clean_claim_rate", "conversion"))
}

/// Days in receivables, in tenths of a day: what is owed, over the average charged per day in a period. 425 is 42.5 days.
/// `None` when nothing was charged in the period.
///
/// # Errors
/// [`Error::Invalid`] for an amount below zero or a period of no days; [`Error::CurrencyMismatch`];
/// [`Error::OutOfRange`].
pub fn days_in_receivables(
    owed: Money,
    charged: Money,
    period_days: u32,
) -> Result<Option<u64>, Error> {
    owed.expect_charge(charged.currency(), "owed")?;
    charged.expect_charge(charged.currency(), "charged")?;
    if period_days == 0 {
        return Err(invalid("period_days", "must be at least 1"));
    }
    if charged.minor() == 0 {
        return Ok(None);
    }
    let scale = i128::from(period_days)
        .checked_mul(10)
        .ok_or_else(|| out_of_range("days_in_receivables", "multiplication"))?;
    let tenths = ratio(
        i128::from(owed.minor()),
        scale,
        i128::from(charged.minor()),
        "days_in_receivables",
    )?;
    u64::try_from(tenths)
        .map(Some)
        .map_err(|_| out_of_range("days_in_receivables", "conversion"))
}
