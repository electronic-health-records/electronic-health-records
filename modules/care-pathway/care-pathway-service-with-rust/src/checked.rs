//! Checked arithmetic on the figures this service computes: milliseconds, and counts (spec/rust-checked-arithmetic).
//!
//! **Declared here, tested here.** A figure that does not fit its type is not wrapped and not silently held at an
//! unstated limit: the bound each helper falls to is named below, is the type's own limit, and is reached only by
//! timestamps and sums that no clinical record produces (a span longer than 292 million years). The bound is visible
//! so that a figure at it reads as absurd, never as plausible.

/// Milliseconds from `earlier` to `later`. A span that does not fit in an `i64` is the type's limit on the side it
/// overflows: `i64::MAX` when `later` is far above `earlier`, `i64::MIN` when far below.
#[must_use]
pub fn elapsed_ms(later: i64, earlier: i64) -> i64 {
    later
        .checked_sub(earlier)
        .unwrap_or(if later >= earlier { i64::MAX } else { i64::MIN })
}

/// The sum of two millisecond figures. One that does not fit in an `i64` is the type's limit on the side it overflows.
#[must_use]
pub fn add_ms(a: i64, b: i64) -> i64 {
    a.checked_add(b)
        .unwrap_or(if b >= 0 { i64::MAX } else { i64::MIN })
}

/// `total` less `taken`, as a count. When more is taken than there is, nothing is left: 0 (a count cannot be below
/// zero, and "none left" is the declared meaning of taking more than the whole).
#[must_use]
pub fn count_after(total: usize, taken: usize) -> usize {
    if total >= taken {
        total.abs_diff(taken)
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_that_fits_is_exact() {
        assert_eq!(elapsed_ms(10, 4), 6);
        assert_eq!(elapsed_ms(4, 10), -6);
        assert_eq!(add_ms(2, 3), 5);
        assert_eq!(add_ms(-2, -3), -5);
    }

    #[test]
    fn a_span_that_does_not_fit_is_the_limit_on_its_side() {
        assert_eq!(elapsed_ms(i64::MAX, -1), i64::MAX);
        assert_eq!(elapsed_ms(i64::MIN, 1), i64::MIN);
        assert_eq!(add_ms(i64::MAX, 1), i64::MAX);
        assert_eq!(add_ms(i64::MIN, -1), i64::MIN);
    }

    #[test]
    fn taking_more_than_there_is_leaves_none() {
        assert_eq!(count_after(5, 2), 3);
        assert_eq!(count_after(2, 5), 0);
        assert_eq!(count_after(0, 1), 0);
    }
}
