//! A number as it is written. Weights and heights are written in decimals, which a binary float holds only nearly, so a
//! result exactly on a published figure could land on the wrong side of it. The sums are done on the decimal digits in
//! integers, and divided once.

/// The digits and the number of decimal places of the shortest decimal spelling of a finite number above zero.
pub(crate) fn decimal(value: f64) -> Option<(i128, u32)> {
    if !value.is_finite() || value <= 0.0_f64 {
        return None;
    }
    let mut text = value.to_string();
    // More places than any scale shows come from a conversion (66 in x 2.54), and squared they no longer fit.
    if text.split_once('.').is_some_and(|(_, tail)| tail.len() > 9) {
        text = format!("{value:.9}").trim_end_matches('0').to_string();
    }
    let (whole, tail) = text.split_once('.').unwrap_or((text.as_str(), ""));
    let digits = format!("{whole}{tail}").parse().ok()?;
    Some((digits, u32::try_from(tail.len()).ok()?))
}

/// `n / d`, rounded once. Exact when both are whole numbers that a float holds and the answer is one too.
pub(crate) fn ratio(n: i128, d: i128) -> Option<f64> {
    let float = |v: i128| v.to_string().parse::<f64>().ok();
    Some(float(n)? / float(d)?).filter(|r| r.is_finite())
}

/// `value` with `places` more zeros.
pub(crate) fn shifted(value: i128, places: u32) -> Option<i128> {
    value.checked_mul(10_i128.checked_pow(places)?)
}
