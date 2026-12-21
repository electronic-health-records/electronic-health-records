use theatre_safety::count::{Count, Result, all_correct, reconcile};

fn c(start: u32, added: u32, close: Option<u32>) -> Count {
    Count {
        item: "swab".into(),
        start,
        added,
        counted_at_close: close,
    }
}

#[test]
fn both_edges_of_correct() {
    assert_eq!(reconcile(&c(10, 2, Some(12))), Result::Correct);
    assert_eq!(reconcile(&c(10, 2, Some(11))), Result::Missing { by: 1 });
    assert_eq!(reconcile(&c(10, 2, Some(13))), Result::Surplus { by: 1 });
}

#[test]
fn zero_items_counted_as_zero_is_correct() {
    assert_eq!(reconcile(&c(0, 0, Some(0))), Result::Correct);
}

#[test]
fn a_close_not_counted_is_not_counted_never_correct() {
    assert_eq!(reconcile(&c(10, 0, None)), Result::NotCounted);
}

#[test]
fn numbers_that_overflow_are_invalid() {
    assert_eq!(reconcile(&c(u32::MAX, 1, Some(0))), Result::Invalid);
}

#[test]
fn all_correct_needs_every_count_correct_and_at_least_one() {
    assert!(all_correct(&[c(5, 0, Some(5)), c(3, 1, Some(4))]));
    assert!(!all_correct(&[c(5, 0, Some(5)), c(3, 1, Some(3))]));
    assert!(!all_correct(&[c(5, 0, Some(5)), c(3, 1, None)]));
    assert!(!all_correct(&[]));
}
