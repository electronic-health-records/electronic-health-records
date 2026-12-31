//! Exact recorded decimal numbers and ratios (EH-25).
//!
//! A recorded clinical decimal (`5.10`, `0.50`) must keep the precision it was recorded with through
//! storage, REST JSON, FHIR R4/R5 and printing. Passing a number through `f64` strips trailing zeros
//! (`5.10` becomes `5.1`) and introduces binary rounding error.
//!
//! [`Decimal`] holds the validated lexical spelling of a finite base-10 JSON number and serialises
//! directly as a JSON number through `serde_json`'s `arbitrary_precision` feature, so the wire
//! format stays a JSON number (`5.10`) without losing its trailing zeros.
//!
//! [`Ratio`] holds an exact numerator and denominator as [`Decimal`] values (refusing a zero
//! denominator) and compares ratios by exact integer cross-multiplication without ever passing
//! through `f64`.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

/// A validated finite JSON decimal number that keeps its recorded lexical spelling (trailing zeros
/// included), such as `"5.10"` or `"0.50"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Decimal {
    raw: String,
}

/// Sign and normalised unsigned base-10 parts of a decimal: `(negative, integer_digits, frac_digits)`.
/// Integer digits have leading zeros stripped (empty means zero); fractional digits have trailing
/// zeros stripped (empty means zero).
fn parts(raw: &str) -> Option<(bool, String, String)> {
    let (negative, rest) = match raw.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, raw),
    };
    if rest.contains(['e', 'E']) {
        return parts_scientific(negative, rest);
    }
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, f),
        None => (rest, ""),
    };
    let int_trimmed = int_part.trim_start_matches('0');
    let frac_trimmed = frac_part.trim_end_matches('0');
    let neg = negative && !(int_trimmed.is_empty() && frac_trimmed.is_empty());
    Some((neg, int_trimmed.to_string(), frac_trimmed.to_string()))
}

/// Expand scientific notation (`1.5e2`, `5e-2`) into unsigned integer and fractional digit strings.
/// Refuses huge exponents whose expansion would exceed 256 digits.
fn parts_scientific(negative: bool, rest: &str) -> Option<(bool, String, String)> {
    let (mantissa, exp_str) = rest.split_once('e').or_else(|| rest.split_once('E'))?;
    let exp: i32 = exp_str.parse().ok()?;
    if !(-200_i32..=200_i32).contains(&exp) {
        return None;
    }
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((i, f)) => (i, f),
        None => (mantissa, ""),
    };
    let mut digits = String::with_capacity(int_part.len().checked_add(frac_part.len())?);
    digits.push_str(int_part);
    digits.push_str(frac_part);
    if digits.bytes().all(|b| b == b'0') {
        return Some((false, String::new(), String::new()));
    }
    let int_len = i32::try_from(int_part.len()).ok()?;
    let point = int_len.checked_add(exp)?;
    let (int_out, frac_out) = if point <= 0_i32 {
        let zeros = usize::try_from(point.checked_neg()?).ok()?;
        let mut frac = String::with_capacity(zeros.checked_add(digits.len())?);
        for _ in 0_usize..zeros {
            frac.push('0');
        }
        frac.push_str(&digits);
        (String::new(), frac)
    } else {
        let p = usize::try_from(point).ok()?;
        if p >= digits.len() {
            let zeros = p.checked_sub(digits.len())?;
            let mut int_s = digits;
            for _ in 0_usize..zeros {
                int_s.push('0');
            }
            (int_s, String::new())
        } else {
            let int_s = digits.get(..p)?.to_string();
            let frac_s = digits.get(p..)?.to_string();
            (int_s, frac_s)
        }
    };
    let int_trimmed = int_out.trim_start_matches('0');
    let frac_trimmed = frac_out.trim_end_matches('0');
    let neg = negative && !(int_trimmed.is_empty() && frac_trimmed.is_empty());
    Some((neg, int_trimmed.to_string(), frac_trimmed.to_string()))
}

/// Whether `s` is a valid RFC 8259 JSON number spelling (no whitespace, no `+`, no leading zero
/// before another digit, finite).
fn is_valid_json_number(s: &str) -> bool {
    let rest = s.strip_prefix('-').unwrap_or(s);
    if rest.is_empty() {
        return false;
    }
    let (mantissa, exp) = match rest.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (rest, None),
    };
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (mantissa, None),
    };
    if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if int_part.len() > 1_usize && int_part.starts_with('0') {
        return false;
    }
    if let Some(f) = frac_part
        && (f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    if let Some(e) = exp {
        let e = e
            .strip_prefix('+')
            .or_else(|| e.strip_prefix('-'))
            .unwrap_or(e);
        if e.is_empty() || !e.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
    }
    // Confirm serde_json accepts it as a JSON number.
    serde_json::Number::from_str(s).is_ok()
}

/// Compare two normalised unsigned `(integer_digits, frac_digits)` pairs.
fn cmp_magnitude(a_int: &str, a_frac: &str, b_int: &str, b_frac: &str) -> Ordering {
    a_int
        .len()
        .cmp(&b_int.len())
        .then_with(|| a_int.cmp(b_int))
        .then_with(|| a_frac.cmp(b_frac))
}

impl Decimal {
    /// Parse a JSON decimal string, keeping its exact lexical spelling (trailing zeros included).
    ///
    /// # Errors
    ///
    /// A message when `raw` is not a valid finite JSON number.
    pub fn parse(raw: &str) -> Result<Self, String> {
        if !is_valid_json_number(raw) {
            return Err("not a valid decimal number".to_string());
        }
        Ok(Self {
            raw: raw.to_string(),
        })
    }

    /// Construct from a finite `f64` using `serde_json`'s `float_roundtrip` shortest round-trip
    /// spelling. Returns `None` for `NaN` or infinity.
    #[must_use]
    pub fn from_f64(value: f64) -> Option<Self> {
        let number = serde_json::Number::from_f64(value)?;
        Some(Self {
            raw: number.to_string(),
        })
    }

    /// The exact recorded spelling (for example `"5.10"` or `"0.50"`).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// The value as `f64`, or `None` if it overflows `f64` to infinity.
    #[must_use]
    pub fn to_f64(&self) -> Option<f64> {
        self.raw.parse::<f64>().ok().filter(|v| v.is_finite())
    }

    /// Whether this decimal represents zero (`0`, `0.00`, `-0.0`, etc.).
    #[must_use]
    pub fn is_zero(&self) -> bool {
        parts(&self.raw).is_some_and(|(_, i, f)| i.is_empty() && f.is_empty())
    }

    /// Whether this decimal has no non-zero fractional digits.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        parts(&self.raw).is_some_and(|(_, _, f)| f.is_empty())
    }

    /// The exact integer value when this decimal is a whole number within `i64` bounds.
    /// Never rounds and never passes through `f64`.
    #[must_use]
    pub fn to_i64_exact(&self) -> Option<i64> {
        let (neg, int_digits, frac_digits) = parts(&self.raw)?;
        if !frac_digits.is_empty() {
            return None;
        }
        if int_digits.is_empty() {
            return Some(0_i64);
        }
        let text = if neg {
            format!("-{int_digits}")
        } else {
            int_digits
        };
        text.parse::<i64>().ok()
    }

    /// Exact numeric comparison between two decimals without passing through `f64`.
    /// Returns `None` only when an extreme scientific exponent cannot be expanded.
    #[must_use]
    pub fn cmp_numeric(&self, other: &Self) -> Option<Ordering> {
        let (a_neg, a_int, a_frac) = parts(&self.raw)?;
        let (b_neg, b_int, b_frac) = parts(&other.raw)?;
        Some(match (a_neg, b_neg) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => cmp_magnitude(&a_int, &a_frac, &b_int, &b_frac),
            (true, true) => cmp_magnitude(&b_int, &b_frac, &a_int, &a_frac),
        })
    }

    /// This decimal as a `serde_json::Number`, keeping its exact lexical spelling under
    /// `arbitrary_precision`.
    #[must_use]
    pub fn to_json_number(&self) -> Option<serde_json::Number> {
        serde_json::Number::from_str(&self.raw).ok()
    }

    /// Scaled exact integer `(mantissa, scale)` where `value == mantissa * 10^(-scale)`, or `None`
    /// if it does not fit in `i128`.
    fn to_scaled_i128(&self) -> Option<(i128, u32)> {
        let (neg, int_digits, frac_digits) = parts(&self.raw)?;
        if int_digits.is_empty() && frac_digits.is_empty() {
            return Some((0_i128, 0_u32));
        }
        let scale = u32::try_from(frac_digits.len()).ok()?;
        let mut combined = String::with_capacity(
            int_digits
                .len()
                .checked_add(frac_digits.len())?
                .checked_add(usize::from(neg))?,
        );
        if neg {
            combined.push('-');
        }
        if int_digits.is_empty() {
            combined.push('0');
        } else {
            combined.push_str(&int_digits);
        }
        combined.push_str(&frac_digits);
        let value = combined.parse::<i128>().ok()?;
        Some((value, scale))
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

impl FromStr for Decimal {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl From<i64> for Decimal {
    fn from(value: i64) -> Self {
        Self {
            raw: value.to_string(),
        }
    }
}

impl Serialize for Decimal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let number = serde_json::Number::from_str(&self.raw).map_err(serde::ser::Error::custom)?;
        number.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Decimal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let number = serde_json::Number::deserialize(deserializer)?;
        let raw = number.to_string();
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// A range whose ends keep their recorded decimal precision. Either end may be absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecimalRange {
    /// Lower end, inclusive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low: Option<Decimal>,
    /// Upper end, inclusive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub high: Option<Decimal>,
}

impl DecimalRange {
    /// Convert to an `f64` [`crate::observations::Range`] for rule validation and flagging.
    /// Any bound that overflows `f64` becomes `f64::INFINITY` so validation refuses it.
    #[must_use]
    pub fn to_observation_range(&self) -> crate::observations::Range {
        crate::observations::Range {
            low: self
                .low
                .as_ref()
                .map(|d| d.to_f64().unwrap_or(f64::INFINITY)),
            high: self
                .high
                .as_ref()
                .map(|d| d.to_f64().unwrap_or(f64::INFINITY)),
        }
    }

    /// `r`, unless it has neither bound: a range with no bounds is no range (AG-2).
    #[must_use]
    pub fn bounded(r: Option<Self>) -> Option<Self> {
        r.filter(|x| x.low.is_some() || x.high.is_some())
    }
}

/// An exact ratio (`numerator / denominator`) that keeps both recorded decimals and never passes
/// through `f64`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ratio {
    /// The numerator, with its recorded precision.
    pub numerator: Decimal,
    /// The denominator, with its recorded precision; never zero.
    pub denominator: Decimal,
}

impl<'de> Deserialize<'de> for Ratio {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct RawRatio {
            numerator: Decimal,
            denominator: Decimal,
        }
        let raw = RawRatio::deserialize(deserializer)?;
        Self::new(raw.numerator, raw.denominator).map_err(serde::de::Error::custom)
    }
}

impl Ratio {
    /// Construct an exact ratio, refusing a zero denominator.
    ///
    /// # Errors
    ///
    /// A message when `denominator` is zero.
    pub fn new(numerator: Decimal, denominator: Decimal) -> Result<Self, String> {
        if denominator.is_zero() {
            return Err("a ratio denominator cannot be zero".to_string());
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// Compare two ratios exactly by integer cross-multiplication, without passing through `f64`.
    /// Returns `None` if an intermediate value overflows `i128`.
    #[must_use]
    pub fn cmp_numeric(&self, other: &Self) -> Option<Ordering> {
        let (a_num, a_ns) = self.numerator.to_scaled_i128()?;
        let (a_den, a_ds) = self.denominator.to_scaled_i128()?;
        let (b_num, b_ns) = other.numerator.to_scaled_i128()?;
        let (b_den, b_ds) = other.denominator.to_scaled_i128()?;
        // Normalise denominators to be positive so cross-multiplication preserves order.
        let (a_num, a_den) = if a_den < 0_i128 {
            (a_num.checked_neg()?, a_den.checked_neg()?)
        } else {
            (a_num, a_den)
        };
        let (b_num, b_den) = if b_den < 0_i128 {
            (b_num.checked_neg()?, b_den.checked_neg()?)
        } else {
            (b_num, b_den)
        };
        // Compare (a_num * 10^-a_ns) / (a_den * 10^-a_ds) vs (b_num * 10^-b_ns) / (b_den * 10^-b_ds)
        // <=> a_num * b_den * 10^(a_ds + b_ns) vs b_num * a_den * 10^(b_ds + a_ns).
        let lhs_exp = a_ds.checked_add(b_ns)?;
        let rhs_exp = b_ds.checked_add(a_ns)?;
        let mut lhs = a_num.checked_mul(b_den)?;
        let mut rhs = b_num.checked_mul(a_den)?;
        match lhs_exp.cmp(&rhs_exp) {
            Ordering::Greater => {
                let diff = lhs_exp.checked_sub(rhs_exp)?;
                lhs = lhs.checked_mul(10_i128.checked_pow(diff)?)?;
            }
            Ordering::Less => {
                let diff = rhs_exp.checked_sub(lhs_exp)?;
                rhs = rhs.checked_mul(10_i128.checked_pow(diff)?)?;
            }
            Ordering::Equal => {}
        }
        Some(lhs.cmp(&rhs))
    }
}

/// Split a recorded dose or quantity string such as `"0.50 mL"` or `"0.50"` into its exact
/// [`Decimal`] amount and optional unit text, without passing through `f64`.
/// Returns `None` when the text does not start with a non-negative plain decimal (for example
/// `"half a vial"` or `"0.50-1.00 mL"`), and when what follows the amount is not one word that could be a unit:
/// a second word, a number, a sign or a range word (`"1 000 IU"`, `"1 of 2"`, `"0.5 - 1.0 mL"`) would otherwise
/// be read as a smaller, exact and wrong quantity. A unit of two words is refused too; the caller keeps the text.
#[must_use]
pub fn parse_quantity_text(text: &str) -> Option<(Decimal, Option<&str>)> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return None;
    }
    let (num_str, unit) = match trimmed.find(char::is_whitespace) {
        Some(idx) => {
            let n = trimmed.get(..idx)?;
            let u = trimmed.get(idx..)?.trim();
            if !u.is_empty() && !is_one_unit(u) {
                return None;
            }
            (n, (!u.is_empty()).then_some(u))
        }
        None => (trimmed, None),
    };
    if num_str.contains(['e', 'E']) {
        return None;
    }
    let amount = Decimal::parse(num_str).ok()?;
    Some((amount, unit))
}

/// One word that starts like a unit (a letter, `%` or `[`), holds no space, sign or range word, and has a digit only
/// straight after a letter (`m2`).
fn is_one_unit(word: &str) -> bool {
    let mut before = None;
    for c in word.chars() {
        let ok = match before {
            None => c.is_alphabetic() || matches!(c, '%' | '['),
            Some(b) if c.is_ascii_digit() => char::is_alphabetic(b) || b.is_ascii_digit(),
            Some(_) => {
                c.is_alphabetic() || matches!(c, '%' | '/' | '.' | '\u{b7}' | '^' | '*' | '[' | ']')
            }
        };
        if !ok {
            return false;
        }
        before = Some(c);
    }
    !["x", "to", "of", "or", "and"]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_keeps_trailing_zeros_through_json_round_trip() {
        let parsed: Decimal = serde_json::from_str("5.10").unwrap();
        assert_eq!(parsed.as_str(), "5.10");
        assert_eq!(serde_json::to_string(&parsed).unwrap(), "5.10");

        let dose: Decimal = serde_json::from_str("0.50").unwrap();
        assert_eq!(dose.as_str(), "0.50");
        assert_eq!(serde_json::to_string(&dose).unwrap(), "0.50");
    }

    #[test]
    fn decimal_compares_and_checks_wholeness_without_f64() {
        let a = Decimal::parse("5.10").unwrap();
        let b = Decimal::parse("5.1").unwrap();
        assert_ne!(a, b, "lexical precision differs");
        assert_eq!(a.cmp_numeric(&b), Some(Ordering::Equal));
        assert!(!a.is_whole());
        assert_eq!(a.to_i64_exact(), None);

        let whole = Decimal::parse("7.00").unwrap();
        assert!(whole.is_whole());
        assert_eq!(whole.to_i64_exact(), Some(7));

        let big_a = Decimal::parse("9007199254740992").unwrap();
        let big_b = Decimal::parse("9007199254740993").unwrap();
        assert_eq!(
            big_a.cmp_numeric(&big_b),
            Some(Ordering::Less),
            "f64 cannot distinguish 2^53 and 2^53+1, exact decimal comparison does"
        );
    }

    #[test]
    fn ratio_keeps_precision_and_compares_without_f64() {
        let r = Ratio::new(
            Decimal::parse("0.50").unwrap(),
            Decimal::parse("1.00").unwrap(),
        )
        .unwrap();
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("\"numerator\":0.50"), "{json}");
        assert!(json.contains("\"denominator\":1.00"), "{json}");
        let back: Ratio = serde_json::from_str(&json).unwrap();
        assert_eq!(back, r);

        // Two ratios that collapse to the same f64 (`1/3` vs `33333333333333333/100000000000000000`)
        // remain distinct under exact integer cross-multiplication.
        let one_third =
            Ratio::new(Decimal::parse("1").unwrap(), Decimal::parse("3").unwrap()).unwrap();
        let approx = Ratio::new(
            Decimal::parse("33333333333333333").unwrap(),
            Decimal::parse("100000000000000000").unwrap(),
        )
        .unwrap();
        assert_eq!(
            one_third.cmp_numeric(&approx),
            Some(Ordering::Greater),
            "exact cross-multiplication never loses precision to f64"
        );
        assert!(
            Ratio::new(
                Decimal::parse("1").unwrap(),
                Decimal::parse("0.00").unwrap()
            )
            .is_err()
        );
    }

    #[test]
    fn parse_quantity_text_keeps_dose_trailing_zeros_and_rejects_prose() {
        let (d, u) = parse_quantity_text("0.50 mL").unwrap();
        assert_eq!(d.as_str(), "0.50");
        assert_eq!(u, Some("mL"));

        let (bare, none) = parse_quantity_text("0.50").unwrap();
        assert_eq!(bare.as_str(), "0.50");
        assert_eq!(none, None);

        assert_eq!(parse_quantity_text("half a vial"), None);
        assert_eq!(parse_quantity_text("0.50-1.00 mL"), None);
        assert_eq!(parse_quantity_text("-0.50 mL"), None);
    }

    #[test]
    fn parse_quantity_text_refuses_a_unit_that_holds_a_number_a_sign_or_a_range_word() {
        for text in [
            "1 000 IU",
            "0.5 - 1.0 mL",
            "1 of 2",
            "1 / 2 vial",
            "0.5 to 1.0 mL",
            "0.5 mL-1.0mL",
            "0.5 mL x2",
            "1 \u{bd} mL",
            "2 or",
            "1 /2",
            "0.5 mL IM",
        ] {
            assert_eq!(parse_quantity_text(text), None, "{text}");
        }
        for unit in ["mL", "IU", "mg/m2", "%", "\u{b5}g", "vial", "[IU]"] {
            assert_eq!(
                parse_quantity_text(&format!("2 {unit}")).and_then(|q| q.1),
                Some(unit),
                "{unit}"
            );
        }
    }
}
