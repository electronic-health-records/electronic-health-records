use patient_flow::bed::{Availability, Bed, Status, availability};

const NOW: i64 = 1_000_000;

fn bed(status: Status, updated: Option<i64>) -> Bed {
    Bed {
        id: "b1".into(),
        status,
        updated_unix: updated,
    }
}

#[test]
fn a_recent_free_bed_is_available_and_the_age_edge_is_the_limit() {
    assert_eq!(
        availability(&bed(Status::Free, Some(NOW)), NOW, 600),
        Availability::Available
    );
    assert_eq!(
        availability(&bed(Status::Free, Some(NOW - 600)), NOW, 600),
        Availability::Available
    );
    assert!(matches!(
        availability(&bed(Status::Free, Some(NOW - 601)), NOW, 600),
        Availability::Unknown { .. }
    ));
}

#[test]
fn a_free_bed_with_no_time_or_a_future_time_is_unknown_never_available() {
    assert!(matches!(
        availability(&bed(Status::Free, None), NOW, 600),
        Availability::Unknown { .. }
    ));
    assert!(matches!(
        availability(&bed(Status::Free, Some(NOW + 1)), NOW, 600),
        Availability::Unknown { .. }
    ));
}

#[test]
fn an_unknown_status_is_unknown() {
    assert!(matches!(
        availability(&bed(Status::Unknown, Some(NOW)), NOW, 600),
        Availability::Unknown { .. }
    ));
}

#[test]
fn occupied_cleaning_and_blocked_are_not_available_even_with_a_blank_reason() {
    for s in [
        Status::Occupied,
        Status::Cleaning,
        Status::Blocked { reason: "".into() },
        Status::Blocked {
            reason: "leak".into(),
        },
    ] {
        assert_eq!(
            availability(&bed(s, None), NOW, 600),
            Availability::NotAvailable
        );
    }
}

#[test]
fn a_negative_age_limit_or_times_that_overflow_are_unknown() {
    let current = bed(Status::Free, Some(NOW));
    let invalid = availability(&current, NOW, -1);
    assert!(matches!(invalid, Availability::Unknown { .. }));
    let stale = availability(&current, NOW + 1, 0);
    assert!(matches!(stale, Availability::Unknown { .. }));
    assert_ne!(
        invalid, stale,
        "distinguish configuration from an old observation"
    );
    assert!(matches!(
        availability(&bed(Status::Free, Some(i64::MIN)), i64::MAX, 600),
        Availability::Unknown { .. }
    ));
}

#[test]
fn an_age_limit_of_nothing_takes_only_a_bed_confirmed_now() {
    assert_eq!(
        availability(&bed(Status::Free, Some(NOW)), NOW, 0),
        Availability::Available
    );
    assert!(matches!(
        availability(&bed(Status::Free, Some(NOW - 1)), NOW, 0),
        Availability::Unknown { .. }
    ));
}
