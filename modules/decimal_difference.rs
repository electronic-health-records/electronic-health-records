//! Signed decimal changes for the standalone measurement rules (AD-71).
//! Compare before rounding. Inputs use their shortest round-trip decimal spelling.

/// A signed change and the result of comparing it to the positive limit.
pub(crate) struct Difference {
    /// Rounded once, for display.
    pub(crate) by: f64,
    /// Whether the exact change is at least the limit.
    pub(crate) reaches: bool,
}

/// Compute `a - b`. A non-finite input or unrepresentable output has no answer.
pub(crate) fn difference(a: f64, b: f64, limit: f64) -> Option<Difference> {
    if !a.is_finite() || !b.is_finite() || !limit.is_finite() || limit <= 0.0_f64 {
        return None;
    }
    // Subtract the smaller magnitude from the larger, or add across zero.
    let inputs = [a.abs().max(b.abs()), a.abs().min(b.abs()), limit].map(|v| v.to_string());
    let parts = inputs
        .each_ref()
        .map(|s| s.split_once('.').unwrap_or((s.as_str(), "")));
    // Align the decimal points, leaving an extra column for a carry. Equal widths
    // make the byte ordering of the resulting digits the ordering of the amounts.
    let (whole, places) = parts
        .iter()
        .fold((0_usize, 0_usize), |(w, p), (head, tail)| {
            (w.max(head.len()), p.max(tail.len()))
        });
    let width = whole.checked_add(1)?;
    let [mut digits, other, threshold] =
        parts.map(|(whole, tail)| format!("{whole:0>width$}{tail:0<places$}").into_bytes());
    let add = a.is_sign_negative() != b.is_sign_negative();
    let mut carry = 0_i16;
    for (digit, rhs) in digits.iter_mut().zip(other).rev() {
        let lhs = i16::from(digit.checked_sub(b'0')?);
        let rhs = i16::from(rhs.checked_sub(b'0')?);
        let combined = if add {
            lhs.checked_add(rhs)?
        } else {
            lhs.checked_sub(rhs)?
        };
        let column = combined.checked_add(carry)?;
        carry = column.checked_div_euclid(10)?;
        *digit = b'0'.checked_add(u8::try_from(column.checked_rem_euclid(10)?).ok()?)?;
    }
    let reaches = a > b && digits >= threshold;
    let text = std::str::from_utf8(&digits).ok()?;
    let amount = format!("{text}e-{places}").parse::<f64>().ok()?;
    let by = if a < b { -amount } else { amount };
    by.is_finite().then_some(Difference { by, reaches })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_before_rounding_the_display_value() {
        let short = difference(1.0, 1e-200, 1.0).unwrap();
        assert_eq!(short.by, 1.0);
        assert!(!short.reaches);
        let across_zero = difference(9.9, -0.2, 10.1).unwrap();
        assert!(across_zero.reaches);
        assert_eq!(across_zero.by, 10.1);
        let reverse = difference(-0.2, 9.9, 10.1).unwrap();
        assert!(!reverse.reaches);
        assert_eq!(reverse.by, -10.1);
        let tiny = f64::from_bits(1);
        assert!(difference(tiny, 0.0, tiny).unwrap().reaches);
        assert!(difference(f64::MAX, -f64::MAX, 1.0).is_none());
        assert!(difference(f64::NAN, 0.0, 1.0).is_none());
    }
}
