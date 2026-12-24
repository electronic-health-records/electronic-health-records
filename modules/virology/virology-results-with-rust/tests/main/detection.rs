use virology_results::detection::{Contact, Meaning, Reported, Test, meaning};

fn test(reported: Reported, taken: i64) -> Test {
    Test {
        reported,
        control_passed: Some(true),
        taken_unix: taken,
    }
}

fn negative(taken: i64, contact: Contact) -> Meaning {
    meaning(&test(Reported::NotDetected, taken), contact, 100)
}

fn is_unknown(m: &Meaning) -> bool {
    matches!(m, Meaning::Unknown { .. })
}

#[test]
fn a_negative_too_soon_rules_nothing_out() {
    let contact = Contact::LastAt(1000);
    assert_eq!(
        negative(1099, contact),
        Meaning::TooSoon {
            again_from_unix: Some(1100)
        }
    );
    assert_eq!(negative(1100, contact), Meaning::NotFound);
    assert_eq!(
        negative(999, contact),
        Meaning::TooSoon {
            again_from_unix: Some(1100)
        }
    );
    assert_eq!(
        negative(5000, Contact::GoesOn),
        Meaning::TooSoon {
            again_from_unix: None
        }
    );
}

#[test]
fn contact_nobody_asked_about_is_unknown() {
    assert!(is_unknown(&negative(5000, Contact::NotKnown)));
    assert_eq!(negative(5000, Contact::None), Meaning::NotFound);
}

#[test]
fn a_positive_is_a_positive_at_any_time() {
    for contact in [
        Contact::None,
        Contact::LastAt(1000),
        Contact::GoesOn,
        Contact::NotKnown,
    ] {
        assert_eq!(
            meaning(&test(Reported::Detected, 1001), contact, 100),
            Meaning::Found
        );
    }
}

#[test]
fn a_control_that_did_not_pass_says_nothing() {
    for reported in [Reported::Detected, Reported::NotDetected] {
        for control_passed in [Some(false), None] {
            let t = Test {
                control_passed,
                ..test(reported, 5000)
            };
            assert!(is_unknown(&meaning(&t, Contact::None, 100)), "{t:?}");
        }
    }
}

#[test]
fn an_unclear_or_missing_result_is_unknown() {
    for reported in [Reported::Unclear, Reported::NoResult] {
        assert!(is_unknown(&meaning(
            &test(reported, 5000),
            Contact::None,
            100
        )));
    }
}

#[test]
fn a_window_or_a_time_that_cannot_be_used_is_unknown() {
    assert!(is_unknown(&meaning(
        &test(Reported::NotDetected, 5000),
        Contact::None,
        0
    )));
    assert!(is_unknown(&negative(5000, Contact::LastAt(i64::MAX))));
}

#[test]
fn it_round_trips_through_json() {
    let m = negative(1099, Contact::LastAt(1000));
    let json = serde_json::to_string(&m).unwrap();
    assert_eq!(serde_json::from_str::<Meaning>(&json).unwrap(), m);
}
