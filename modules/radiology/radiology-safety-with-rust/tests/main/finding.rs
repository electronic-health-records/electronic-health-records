use radiology_safety::finding::{Finding, Standing, Told, standing};

fn told(to: &str, at: i64, repeated_back: bool) -> Told {
    Told {
        to: to.into(),
        at_unix: at,
        repeated_back,
    }
}

fn finding(told: Vec<Told>) -> Finding {
    Finding {
        found_unix: 1000,
        within_seconds: 60,
        responsible: "dr-a".into(),
        told,
    }
}

#[test]
fn the_edge_of_the_time() {
    let f = finding(vec![]);
    assert_eq!(standing(&f, 1000), Standing::Open { seconds_left: 60 });
    assert_eq!(standing(&f, 1060), Standing::Open { seconds_left: 0 });
    assert_eq!(standing(&f, 1061), Standing::Overdue);
}

#[test]
fn the_person_responsible_repeating_it_back_closes_it() {
    let f = finding(vec![told(" dr-a ", 1060, true)]);
    assert_eq!(
        standing(&f, 2000),
        Standing::Told {
            at_unix: 1060,
            late: false
        }
    );
    let f = finding(vec![told("dr-a", 1500, true), told("dr-a", 1061, true)]);
    assert_eq!(
        standing(&f, 2000),
        Standing::Told {
            at_unix: 1061,
            late: true
        }
    );
}

#[test]
fn telling_somebody_else_does_not_close_it() {
    for t in [
        told("dr-b", 1010, true),
        told("dr-a", 1010, false),
        told("dr-a", 999, true),
        told("dr-a", 2001, true),
    ] {
        assert_eq!(
            standing(&finding(vec![t.clone()]), 2000),
            Standing::Overdue,
            "{t:?}"
        );
    }
}

#[test]
fn a_finding_with_nobody_responsible_or_no_time_is_unknown() {
    let nobody = Finding {
        responsible: " ".into(),
        ..finding(vec![told(" ", 1010, true)])
    };
    let no_time = Finding {
        within_seconds: 0,
        ..finding(vec![])
    };
    let endless = Finding {
        within_seconds: i64::MAX,
        ..finding(vec![])
    };
    for f in [nobody, no_time, endless] {
        assert!(
            matches!(standing(&f, 2000), Standing::Unknown { .. }),
            "{f:?}"
        );
    }
    assert!(matches!(
        standing(&finding(vec![]), 999),
        Standing::Unknown { .. }
    ));
}

#[test]
fn a_word_for_nobody_is_nobody_responsible() {
    for word in ["unknown", "N/A", "?"] {
        let mut f = finding(vec![told(word, 1010, true)]);
        f.responsible = word.into();
        assert!(
            matches!(standing(&f, 2000), Standing::Unknown { .. }),
            "{word}"
        );
    }
}
