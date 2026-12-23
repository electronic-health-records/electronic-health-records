use emergency_flow::clock::{Clock, status};

const ARRIVED: i64 = 1_000;

#[test]
fn running_then_the_target_second_then_breached() {
    // A 1-minute target: the deadline is ARRIVED + 60.
    assert_eq!(
        status(Some(ARRIVED), None, ARRIVED, 1),
        Clock::Running {
            remaining_seconds: 60
        }
    );
    assert_eq!(
        status(Some(ARRIVED), None, ARRIVED + 60, 1),
        Clock::Running {
            remaining_seconds: 0
        }
    );
    assert_eq!(
        status(Some(ARRIVED), None, ARRIVED + 61, 1),
        Clock::Breached { over_seconds: 1 }
    );
}

#[test]
fn treated_at_the_target_is_met_and_one_second_after_is_late() {
    assert_eq!(
        status(Some(ARRIVED), Some(ARRIVED + 60), ARRIVED + 100, 1),
        Clock::Met
    );
    assert_eq!(
        status(Some(ARRIVED), Some(ARRIVED + 61), ARRIVED + 100, 1),
        Clock::MetLate { over_seconds: 1 }
    );
    assert_eq!(status(Some(ARRIVED), Some(ARRIVED), ARRIVED, 1), Clock::Met);
}

#[test]
fn no_arrival_is_unknown_never_met() {
    assert!(matches!(
        status(None, Some(5), 10, 1),
        Clock::Unknown { .. }
    ));
}

#[test]
fn a_target_of_zero_is_unknown() {
    assert!(matches!(
        status(Some(ARRIVED), None, ARRIVED, 0),
        Clock::Unknown { .. }
    ));
}

#[test]
fn times_out_of_order_are_unknown() {
    assert!(matches!(
        status(Some(ARRIVED), Some(ARRIVED - 1), ARRIVED + 5, 1),
        Clock::Unknown { .. }
    ));
    assert!(matches!(
        status(Some(ARRIVED), None, ARRIVED - 1, 1),
        Clock::Unknown { .. }
    ));
}

#[test]
fn times_that_overflow_are_unknown() {
    assert!(matches!(
        status(Some(i64::MAX), None, i64::MAX, 1),
        Clock::Unknown { .. }
    ));
}

#[test]
fn a_treatment_after_the_current_time_is_unknown_never_met() {
    let at = |treated| status(Some(ARRIVED), Some(treated), ARRIVED + 10, 1);
    assert_eq!(at(ARRIVED + 10), Clock::Met);
    assert!(matches!(at(ARRIVED + 11), Clock::Unknown { .. }));
    assert!(matches!(at(ARRIVED + 100), Clock::Unknown { .. }));
}

#[test]
fn times_too_far_apart_to_subtract_are_unknown_and_not_on_time() {
    let too_large =
        |c: Clock| matches!(c, Clock::Unknown { reason } if reason.contains("too large"));
    assert!(too_large(status(Some(i64::MIN), None, i64::MAX, 1)));
    assert!(too_large(status(
        Some(i64::MIN),
        Some(i64::MAX),
        i64::MAX,
        1
    )));
    assert!(too_large(status(Some(i64::MAX), None, i64::MAX, 1)));
}
