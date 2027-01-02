//! The number that a [`Sum`] comes to, for the crates that show one. Apart, so that a crate that only compares sums
//! holds no unused code.

use crate::decimal_sum::Sum;

impl Sum {
    /// The sum, rounded once, or `None` when it is larger than any number. Compare the sums themselves, not this.
    pub(crate) fn value(&self) -> Option<f64> {
        let digits = String::from_utf8_lossy(&self.0);
        // The 324 is the number of decimal places a sum holds.
        let value = format!("{digits}e-324").parse::<f64>().ok();
        value.filter(|v| v.is_finite())
    }
}
