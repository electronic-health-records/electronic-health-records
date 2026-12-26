use hormone_therapy_safety::sample::{Rule, Sample, sample};

// Invented: 10 to 20 seconds after a dose that has been the same for 100 seconds.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        from_seconds: 10,
        to_seconds: 20,
        settled_seconds: 100,
    }
}

fn of(dose: Option<i64>, same_since: Option<i64>) -> Sample {
    sample(Some(1000), dose, same_since, &rule(), 1000)
}

#[test]
fn a_sample_is_usable_only_at_the_right_time_after_a_dose() {
    for (dose, expected) in [
        (991, Sample::TooSoonAfterDose),
        (990, Sample::Usable),
        (980, Sample::Usable),
        (979, Sample::TooLongAfterDose),
    ] {
        assert_eq!(of(Some(dose), Some(500)), expected, "{dose}");
        // Known to be wrong, whatever else is not known.
        if expected != Sample::Usable {
            assert_eq!(of(Some(dose), None), expected, "{dose}");
        }
    }
}

#[test]
fn a_dose_that_was_just_changed_has_not_settled() {
    assert_eq!(of(Some(985), Some(900)), Sample::Usable);
    assert_eq!(of(Some(985), Some(901)), Sample::NotSettled);
    assert_eq!(of(None, Some(901)), Sample::NotSettled);
}

#[test]
fn a_time_that_nobody_knows_or_that_cannot_be_right_is_unknown() {
    assert_eq!(of(None, Some(500)), Sample::Unknown);
    assert_eq!(of(Some(985), None), Sample::Unknown);
    assert_eq!(of(Some(1001), Some(500)), Sample::Unknown);
    assert_eq!(of(Some(985), Some(1001)), Sample::Unknown);
    assert_eq!(of(Some(i64::MIN), Some(500)), Sample::Unknown);
    assert_eq!(
        sample(None, Some(985), Some(500), &rule(), 1000),
        Sample::Unknown
    );
    assert_eq!(
        sample(Some(1001), Some(985), Some(500), &rule(), 1000),
        Sample::Unknown
    );
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let good = rule();
    for bad in [
        Rule {
            source: "TBC".into(),
            ..good.clone()
        },
        Rule {
            from_seconds: -1,
            ..good.clone()
        },
        Rule {
            from_seconds: 21,
            ..good.clone()
        },
        Rule {
            settled_seconds: -1,
            ..good.clone()
        },
    ] {
        assert_eq!(
            sample(Some(1000), Some(985), Some(500), &bad, 1000),
            Sample::Unknown,
            "{bad:?}"
        );
    }
    let at_once = Rule {
        from_seconds: 0,
        to_seconds: 0,
        settled_seconds: 0,
        ..good
    };
    assert_eq!(
        sample(Some(1000), Some(1000), Some(1000), &at_once, 1000),
        Sample::Usable
    );
}
