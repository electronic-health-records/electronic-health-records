use obstetrics_safety::due::{Due, Length, Rule, length};

// Invented: 100 days on the due date, and 110 at most.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        full_days: 100,
        greatest_days: 110,
    }
}

fn due(day: i64, by: Option<&str>) -> Due {
    Due {
        day,
        agreed_by: by.map(Into::into),
    }
}

fn on(today: i64) -> Length {
    length(&[due(1000, Some("ann"))], today, &rule())
}

fn known(weeks: i64, days: i64) -> Length {
    Length::Known { weeks, days }
}

fn unknown(l: &Length) -> bool {
    matches!(l, Length::Unknown { .. })
}

#[test]
fn it_is_counted_back_from_the_due_date() {
    assert_eq!(on(1000), known(14, 2));
    assert_eq!(on(1001), known(14, 3));
    assert_eq!(on(998), known(14, 0));
    assert_eq!(on(997), known(13, 6));
}

#[test]
fn a_length_that_cannot_be_is_unknown() {
    assert_eq!(on(900), known(0, 0));
    assert!(unknown(&on(899)));
    assert_eq!(on(1010), known(15, 5));
    assert!(unknown(&on(1011)));
    assert!(unknown(&on(i64::MIN)));
}

#[test]
fn a_date_that_nobody_agreed_is_not_used() {
    let agreed = due(1000, Some("ann"));
    for by in [None, Some("unknown")] {
        let other = due(990, by);
        assert!(unknown(&length(
            std::slice::from_ref(&other),
            1000,
            &rule()
        )));
        assert_eq!(
            length(&[other, agreed.clone()], 1000, &rule()),
            known(14, 2)
        );
    }
    assert!(unknown(&length(&[], 1000, &rule())));
}

#[test]
fn two_agreed_dates_that_differ_are_unknown() {
    let two = |other| [due(1000, Some("ann")), due(other, Some("bob"))];
    assert!(unknown(&length(&two(1001), 1000, &rule())));
    assert_eq!(length(&two(1000), 1000, &rule()), known(14, 2));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let dates = [due(1000, Some("ann"))];
    for (source, full_days, greatest_days) in
        [("N/A", 100, 110), ("test", 0, 110), ("test", 100, 99)]
    {
        let r = Rule {
            source: source.into(),
            full_days,
            greatest_days,
        };
        assert!(unknown(&length(&dates, 1000, &r)), "{r:?}");
    }
    let same = Rule {
        greatest_days: 100,
        ..rule()
    };
    assert_eq!(length(&dates, 1000, &same), known(14, 2));
}
