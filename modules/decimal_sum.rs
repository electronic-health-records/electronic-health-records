//! Exact sums of the decimals that numbers are written in. A binary float holds most of them only nearly, so a total
//! exactly on a limit could come out over it: 30.6 and 19.8 make 50.400000000000006.

// The shortest fixed-point spelling of a finite f64 needs at most 309 integer digits or 324 fractional places.
const WHOLE: usize = 329;
const PLACES: usize = 324;

/// ASCII digits, most significant first, so that the order of the bytes is the order of the amounts.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Sum([u8; WHOLE + PLACES]);

impl Sum {
    /// The sum of finite amounts, each taken without its sign. `None` when there is no such number.
    pub(crate) fn of(amounts: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut sum = Self([b'0'; WHOLE + PLACES]);
        for amount in amounts {
            sum.add(amount)?;
        }
        Some(sum)
    }

    fn add(&mut self, amount: f64) -> Option<()> {
        if !amount.is_finite() {
            return None;
        }
        let text = amount.abs().to_string();
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let end = WHOLE.checked_add(fraction.len())?;
        let mut digits = whole.bytes().chain(fraction.bytes()).rev();
        let mut carry = 0_u8;
        for column in self.0.get_mut(..end)?.iter_mut().rev() {
            let next = digits.next();
            if next.is_none() && carry == 0 {
                break;
            }
            let digit = next.unwrap_or(b'0').checked_sub(b'0').filter(|d| *d <= 9)?;
            let total = column.checked_add(digit)?.checked_add(carry)?;
            carry = u8::from(total > b'9');
            *column = if carry == 0 {
                total
            } else {
                total.checked_sub(10)?
            };
        }
        (carry == 0 && digits.next().is_none()).then_some(())
    }

    /// The sum, rounded once. Compare the sums themselves, not this.
    pub(crate) fn value(&self) -> Option<f64> {
        let digits = std::str::from_utf8(&self.0).ok()?;
        let value = format!("{digits}e-{PLACES}").parse::<f64>().ok()?;
        value.is_finite().then_some(value)
    }
}
