//! Charge capture: from what was done to what it costs, with a list of what could not be charged.

use crate::{
    code::Code,
    date::{Date, within},
    error::Error,
    money::{Currency, Money},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Something done for a patient, as the clinical record coded it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    /// The source record's identifier. One identifier is charged once.
    pub id: String,
    /// Who it was done for: an opaque reference.
    pub patient: String,
    /// The day it was done.
    pub date: Date,
    /// What was done.
    pub code: Code,
    /// Modifiers, as the payer's rules name them.
    #[serde(default)]
    pub modifiers: Vec<String>,
    /// How many.
    pub quantity: u32,
    /// Why it was done.
    #[serde(default)]
    pub diagnoses: Vec<Code>,
}

/// A price for one unit of a service, over a period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Price {
    /// The service.
    pub code: Code,
    /// The price of one. Zero is a price: free of charge is not the same as unpriced.
    pub unit: Money,
    /// The first day it applies.
    pub valid_from: Date,
    /// The last day, or `None` when it has no end date.
    pub valid_to: Option<Date>,
}

/// Prices in one currency: a tariff, a fee schedule or a self-pay list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawPriceList")]
pub struct PriceList {
    currency: Currency,
    prices: Vec<Price>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPriceList {
    currency: Currency,
    prices: Vec<Price>,
}

impl TryFrom<RawPriceList> for PriceList {
    type Error = Error;
    fn try_from(raw: RawPriceList) -> Result<Self, Error> {
        Self::new(raw.currency, raw.prices)
    }
}

impl PriceList {
    /// A price list.
    ///
    /// # Errors
    /// [`Error::CurrencyMismatch`] for a price in another currency, [`Error::Invalid`] for one below zero.
    pub fn new(currency: Currency, prices: Vec<Price>) -> Result<Self, Error> {
        prices
            .iter()
            .try_for_each(|price| price.unit.expect_charge(currency, "unit_price"))?;
        Ok(Self { currency, prices })
    }

    /// The currency of every price.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }

    /// The one price for a service on a day.
    fn price(&self, code: &Code, on: Date) -> Result<Money, UncapturedReason> {
        let mut found = self
            .prices
            .iter()
            .filter(|p| p.code == *code && within(on, p.valid_from, p.valid_to));
        match (found.next(), found.next()) {
            (Some(price), None) => Ok(price.unit),
            (None, _) => Err(UncapturedReason::NoPrice),
            (Some(_), Some(_)) => Err(UncapturedReason::SeveralPrices),
        }
    }
}

/// An activity with its price.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Charge {
    /// The activity.
    pub activity: Activity,
    /// The unit price times the quantity.
    pub amount: Money,
}

/// Why an activity was not charged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UncapturedReason {
    /// The price list has nothing for this code on this day.
    NoPrice,
    /// The price list has more than one, and choosing is a person's decision.
    SeveralPrices,
    /// An activity with this identifier is already in the batch.
    RepeatedActivity,
    /// The quantity is zero.
    NoQuantity,
}

/// An activity that needs a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Uncaptured {
    /// The activity's identifier.
    pub activity_id: String,
    /// Why.
    pub reason: UncapturedReason,
}

/// The result of a capture. Every activity given is in exactly one of the two lists, in the order given.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    /// What can be billed.
    pub charges: Vec<Charge>,
    /// What cannot, yet.
    pub uncaptured: Vec<Uncaptured>,
}

/// Prices a batch of activities. Nothing is dropped: what cannot be priced is listed with its reason.
///
/// Repeats are found within the batch only; the caller keeps what it has charged before.
///
/// # Errors
/// [`Error::OutOfRange`] when a price times a quantity does not fit.
pub fn capture(activities: &[Activity], prices: &PriceList) -> Result<Capture, Error> {
    let mut result = Capture::default();
    let mut seen = BTreeSet::new();
    for activity in activities {
        let priced = if !seen.insert(activity.id.as_str()) {
            Err(UncapturedReason::RepeatedActivity)
        } else if activity.quantity == 0 {
            Err(UncapturedReason::NoQuantity)
        } else {
            prices.price(&activity.code, activity.date)
        };
        match priced {
            Ok(unit) => result.charges.push(Charge {
                activity: activity.clone(),
                amount: unit.times(activity.quantity, "charge_amount")?,
            }),
            Err(reason) => {
                result.uncaptured.push(Uncaptured {
                    activity_id: activity.id.clone(),
                    reason,
                });
            }
        }
    }
    Ok(result)
}
