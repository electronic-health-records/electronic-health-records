//! Exact sums of the decimals that numbers are written in. A binary float holds most of them only nearly, so a total
//! exactly on a limit could come out over it: 30.6 and 19.8 make 50.400000000000006.

// The shortest fixed-point spelling of a finite f64 needs at most 309 integer digits or 324 fractional places.
const WHOLE: usize = 329;
const PLACES: usize = 324;

/// ASCII digits, most significant first, so that the order of the bytes is the order of the amounts.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Sum(pub(crate) [u8; WHOLE + PLACES]);

impl Sum {
    /// The sum of amounts, each taken without its sign. Callers give finite numbers; if one cannot be added, the sum is
    /// the largest there is, so that it can only make a total look too large, never too small.
    pub(crate) fn of(amounts: impl IntoIterator<Item = f64>) -> Self {
        amounts
            .into_iter()
            .try_fold(Self([b'0'; WHOLE + PLACES]), |mut sum, amount| {
                sum.add(amount)?;
                Some(sum)
            })
            .unwrap_or(Self([b'9'; WHOLE + PLACES]))
    }

    fn add(&mut self, amount: f64) -> Option<()> {
        // A number that is not finite is written in letters, and is no digit below.
        let text = amount.abs().to_string();
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let end = WHOLE.checked_add(fraction.len())?;
        let mut digits = whole.bytes().chain(fraction.bytes()).rev();
        let mut carry = 0_u8;
        for column in self.0.get_mut(..end)?.iter_mut().rev() {
            let digit = digits
                .next()
                .unwrap_or(b'0')
                .checked_sub(b'0')
                .filter(|d| *d <= 9)?;
            let total = column.checked_add(digit)?.checked_add(carry)?;
            carry = u8::from(total > b'9');
            *column = total.checked_sub(carry.checked_mul(10)?)?;
        }
        Some(())
    }
}
