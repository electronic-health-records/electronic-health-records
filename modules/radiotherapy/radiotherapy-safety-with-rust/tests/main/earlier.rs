use radiotherapy_safety::earlier::{Course, Earlier, Limit, Total, total};

// Invented: no more than 50 to the "left arm".
fn limit() -> Limit {
    Limit {
        source: "test".into(),
        part: "left arm".into(),
        most: 50.0,
    }
}

fn course(part: &str, dose: Option<f64>) -> Course {
    Course {
        part: part.into(),
        dose,
    }
}

fn of(courses: &[Course], new_dose: f64) -> Total {
    total(&Earlier::These(courses.to_vec()), new_dose, &limit())
}

fn within(total: f64, others: &[&str]) -> Total {
    Total::Within {
        total,
        other_parts: others.iter().map(|s| (*s).to_string()).collect(),
    }
}

#[test]
fn earlier_doses_to_the_same_part_are_added() {
    let first = course("Left arm ", Some(20.0));
    let one = [first.clone()];
    assert_eq!(of(&one, 30.0), within(50.0, &[]));
    assert_eq!(of(&one, 30.5), Total::Over { at_least: 50.5 });
    assert_eq!(
        of(&[first.clone(), first], 20.0),
        Total::Over { at_least: 60.0 }
    );
    let never = Earlier::Never { by: "A".into() };
    assert_eq!(total(&never, 30.0, &limit()), within(30.0, &[]));
}

#[test]
fn other_parts_are_named_and_not_added() {
    let courses = [course("left hand", Some(40.0)), course("chest", None)];
    assert_eq!(of(&courses, 30.0), within(30.0, &["left hand", "chest"]));
}

#[test]
fn a_dose_or_a_past_that_nobody_knows_is_unknown() {
    let least = |at_least: f64| Total::Unknown {
        at_least: Some(at_least),
    };
    for earlier in [
        Earlier::NotAsked,
        Earlier::Never { by: "nil".into() },
        Earlier::These(vec![]),
    ] {
        assert_eq!(total(&earlier, 30.0, &limit()), least(30.0), "{earlier:?}");
    }
    let known = course("left arm", Some(10.0));
    for bad in [
        None,
        Some(0.0),
        Some(-5.0),
        Some(f64::NAN),
        Some(f64::INFINITY),
    ] {
        assert_eq!(
            of(&[course("left arm", bad), known.clone()], 30.0),
            least(40.0),
            "{bad:?}"
        );
        // What is known can be too much already.
        assert_eq!(
            of(&[course("left arm", bad), known.clone()], 45.0),
            Total::Over { at_least: 55.0 }
        );
    }
    assert_eq!(of(&[course("unknown", Some(10.0))], 30.0), least(30.0));
}

#[test]
fn a_limit_or_a_dose_that_makes_no_sense_is_unknown() {
    let never = Earlier::Never { by: "A".into() };
    let nothing = Total::Unknown { at_least: None };
    for bad in [
        Limit {
            source: "tbc".into(),
            ..limit()
        },
        Limit {
            part: String::new(),
            ..limit()
        },
        Limit {
            most: 0.0,
            ..limit()
        },
        Limit {
            most: f64::NAN,
            ..limit()
        },
    ] {
        assert_eq!(total(&never, 30.0, &bad), nothing, "{bad:?}");
    }
    for dose in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(total(&never, dose, &limit()), nothing, "{dose}");
    }
    assert_eq!(of(&[course("left arm", Some(f64::MAX))], f64::MAX), nothing);
}

#[test]
fn it_round_trips_through_json() {
    let answer = of(&[course("left arm", None)], 30.0);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Total>(&json).unwrap(), answer);
}

#[test]
fn a_total_exactly_on_the_limit_in_decimals_is_within() {
    let limit = Limit {
        most: 50.4,
        ..limit()
    };
    let add = |new| {
        total(
            &Earlier::These(vec![course("left arm", Some(30.6))]),
            new,
            &limit,
        )
    };
    assert_eq!(add(19.8), within(50.4, &[]));
    assert_eq!(add(19.9), Total::Over { at_least: 50.5 });
}
