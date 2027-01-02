use cardiology_safety::serial::{Rule, Sample, Serial, Value, Why, compare};

// Invented: a change of 10 counts, 100 seconds apart, 500 seconds after the start.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_change: 10.0,
        apart_seconds: 100,
        after_start_seconds: 500,
    }
}

fn sample(taken_unix: i64, value: Value) -> Sample {
    Sample {
        test: "Alpha".into(),
        unit: "u".into(),
        method: "m".into(),
        taken_unix,
        value,
    }
}

fn of(first: Value, second: Value) -> Serial {
    let (a, b) = (sample(1000, first), sample(1100, second));
    compare(&a, &b, Some(600), &rule())
}

fn with(change: impl Fn(&mut Sample)) -> Serial {
    let mut b = sample(1100, Value::Is(5.0));
    change(&mut b);
    compare(&sample(1000, Value::Is(5.0)), &b, Some(600), &rule())
}

#[test]
fn a_change_up_or_down_is_told() {
    assert_eq!(of(Value::Is(5.0), Value::Is(15.0)), Serial::Rose);
    assert_eq!(of(Value::Is(15.0), Value::Is(5.0)), Serial::Fell);
    assert_eq!(of(Value::Is(5.0), Value::Is(14.0)), Serial::Steady);
    assert_eq!(of(Value::Is(14.0), Value::Is(5.0)), Serial::Steady);
}

#[test]
fn a_result_too_low_to_measure_is_a_range() {
    let below = Value::Below;
    assert_eq!(of(below(4.0), Value::Is(14.0)), Serial::Rose);
    assert_eq!(of(Value::Is(14.0), below(4.0)), Serial::Fell);
    let cannot = Serial::Unknown(Why::TooLowToTell);
    assert_eq!(of(below(4.0), Value::Is(13.0)), cannot);
    assert_eq!(of(Value::Is(13.0), below(4.0)), cannot);
    assert_eq!(of(below(4.0), Value::Is(10.0)), cannot);
    assert_eq!(of(Value::Is(10.0), below(4.0)), cannot);
    assert_eq!(of(below(4.0), Value::Is(9.0)), Serial::Steady);
    assert_eq!(of(below(4.0), below(4.0)), Serial::Steady);
    assert_eq!(of(below(20.0), below(20.0)), cannot);
}

#[test]
fn steady_too_early_is_unknown() {
    let (a, b) = (sample(1000, Value::Is(5.0)), sample(1100, Value::Is(5.0)));
    let from = |start| compare(&a, &b, start, &rule());
    assert_eq!(from(Some(600)), Serial::Steady);
    assert_eq!(from(Some(601)), Serial::Unknown(Why::TooEarly));
    assert_eq!(from(None), Serial::Unknown(Why::StartNotKnown));
    assert_eq!(from(Some(i64::MIN)), Serial::Unknown(Why::TooEarly));
    // A change is told however early it is.
    let rose = sample(1100, Value::Is(50.0));
    assert_eq!(compare(&a, &rose, None, &rule()), Serial::Rose);
    assert_eq!(compare(&a, &rose, Some(1090), &rule()), Serial::Rose);
}

#[test]
fn only_like_is_compared_with_like() {
    assert_eq!(with(|s| s.test = " alpha ".into()), Serial::Steady);
    let not_alike = Serial::Unknown(Why::NotAlike);
    assert_eq!(with(|s| s.test = "beta".into()), not_alike);
    assert_eq!(with(|s| s.unit = "v".into()), not_alike);
    assert_eq!(with(|s| s.method = "n".into()), not_alike);
    assert_eq!(
        with(|s| s.taken_unix = 1099),
        Serial::Unknown(Why::TooClose)
    );
    let mut a = sample(1000, Value::Is(5.0));
    a.method = "unknown".into();
    let b = Sample {
        taken_unix: 1100,
        ..a.clone()
    };
    assert_eq!(compare(&a, &b, Some(600), &rule()), not_alike);
}

#[test]
fn what_is_missing_or_makes_no_sense_is_unknown() {
    let none = Serial::Unknown(Why::NoResult);
    for bad in [
        Value::NotBack,
        Value::Is(-1.0),
        Value::Is(f64::NAN),
        Value::Below(f64::INFINITY),
    ] {
        assert_eq!(of(bad, Value::Is(5.0)), none);
        assert_eq!(of(Value::Is(5.0), bad), none);
    }
    assert_eq!(of(Value::Is(0.0), Value::Is(0.0)), Serial::Steady);
    let (a, b) = (sample(1000, Value::Is(5.0)), sample(1100, Value::Is(50.0)));
    for (source, least_change, apart_seconds) in [
        ("N/A", 10.0, 100),
        ("test", 0.0, 100),
        ("test", f64::NAN, 100),
        ("test", 10.0, 0),
    ] {
        let r = Rule {
            source: source.into(),
            least_change,
            apart_seconds,
            ..rule()
        };
        assert_eq!(compare(&a, &b, Some(600), &r), Serial::Unknown(Why::Rule));
    }
}

#[test]
fn decimal_changes_count_at_the_limit_in_both_directions() {
    let rule = Rule {
        least_change: 0.1,
        ..rule()
    };
    let classify = |a, b| compare(&sample(1000, a), &sample(1100, b), Some(600), &rule);
    for n in 0..=36 {
        let low = f64::from(n) / 10.0;
        let high = f64::from(n + 1) / 10.0;
        let a = Value::Is(low);
        let b = Value::Is(high);
        let just_short = Value::Is(high.next_down());
        assert_eq!(classify(a, b), Serial::Rose, "{low} to {high}");
        assert_eq!(classify(b, a), Serial::Fell);
        assert_eq!(classify(a, just_short), Serial::Steady);
        assert_eq!(classify(just_short, a), Serial::Steady);
        assert_eq!(classify(Value::Below(low), b), Serial::Rose);
        assert_eq!(classify(b, Value::Below(low)), Serial::Fell);
    }
    assert_eq!(
        classify(Value::Below(0.2), Value::Is(0.3_f64.next_down())),
        Serial::Unknown(Why::TooLowToTell)
    );
}

#[test]
fn a_change_that_cannot_be_aligned_is_unknown() {
    assert_eq!(
        of(Value::Is(f64::MIN_POSITIVE), Value::Is(f64::MAX)),
        Serial::Unknown(Why::NoResult)
    );
    let rule = Rule {
        least_change: 1e-200,
        ..rule()
    };
    assert_eq!(
        compare(
            &sample(1000, Value::Is(0.0)),
            &sample(1100, Value::Is(1e-200)),
            None,
            &rule
        ),
        Serial::Rose
    );
}

#[test]
fn a_time_after_the_start_below_zero_is_no_rule() {
    let bad = Rule {
        after_start_seconds: -1,
        ..rule()
    };
    let (a, b) = (sample(1000, Value::Is(5.0)), sample(1100, Value::Is(5.0)));
    assert_eq!(compare(&a, &b, Some(600), &bad), Serial::Unknown(Why::Rule));
}
