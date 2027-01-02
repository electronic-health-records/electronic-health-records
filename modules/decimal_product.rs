//! Products of the decimals that numbers are written in. A binary float holds most of them only nearly, so a dose exactly on
//! a ceiling could come out over it: 3 by 0.1 makes 0.30000000000000004.

/// Two amounts, neither below zero, multiplied as their decimals are written.
pub(crate) fn product(a: f64, b: f64) -> f64 {
    let parts = |v: f64| {
        let text = v.to_string();
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let digits: u128 = format!("{whole}{fraction}").parse().ok()?;
        Some((digits, fraction.len()))
    };
    let exact = || {
        let ((x, p), (y, q)) = (parts(a)?, parts(b)?);
        let text = format!("{}e-{}", x.checked_mul(y)?, p.checked_add(q)?);
        text.parse::<f64>().ok()
    };
    // Numbers too long to multiply so are multiplied as they are.
    exact().unwrap_or(a * b)
}
