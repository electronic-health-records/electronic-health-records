use intensive_care_unit_scores::flowsheet::{Provenance, Reading, charted_by_hour, hour_of};

fn raw(t: i64, v: f64) -> Reading {
    Reading {
        unix_seconds: t,
        value: v,
        provenance: Provenance::RawDevice,
    }
}

fn validated(t: i64, v: f64, by: &str) -> Reading {
    Reading {
        unix_seconds: t,
        value: v,
        provenance: Provenance::Validated { by: by.to_string() },
    }
}

#[test]
fn a_raw_device_reading_is_never_charted() {
    assert!(charted_by_hour(&[raw(0, 120.0), raw(60, 121.0)]).is_empty());
}

#[test]
fn a_validated_reading_is_charted_and_the_latest_in_the_hour_wins() {
    let m = charted_by_hour(&[
        validated(100, 80.0, "RN A"),
        validated(900, 82.0, "RN A"),
        raw(1000, 200.0),
    ]);
    assert_eq!(m.len(), 1);
    assert!((m[&0].value - 82.0).abs() < f64::EPSILON);
}

#[test]
fn an_hour_with_nothing_validated_is_absent_not_filled_in() {
    let m = charted_by_hour(&[validated(100, 80.0, "RN A"), raw(3700, 90.0)]);
    assert!(m.contains_key(&0));
    assert!(!m.contains_key(&1));
}

#[test]
fn a_validation_with_no_name_does_not_count() {
    assert!(charted_by_hour(&[validated(0, 80.0, ""), validated(10, 81.0, "   ")]).is_empty());
}

#[test]
fn a_value_that_is_not_a_number_is_not_charted() {
    assert!(charted_by_hour(&[validated(0, f64::NAN, "RN A")]).is_empty());
}

#[test]
fn hours_start_on_the_hour_including_before_the_epoch() {
    assert_eq!(hour_of(0), Some(0));
    assert_eq!(hour_of(3599), Some(0));
    assert_eq!(hour_of(3600), Some(1));
    assert_eq!(hour_of(-1), Some(-1));
}

#[test]
fn an_earlier_reading_that_comes_later_does_not_replace_the_latest() {
    let m = charted_by_hour(&[validated(900, 82.0, "RN A"), validated(100, 80.0, "RN A")]);
    assert!((m[&0].value - 82.0).abs() < f64::EPSILON);
}

#[test]
fn a_validation_by_a_word_for_nobody_does_not_count() {
    for word in ["-", "N/A", "unknown", "\u{200B}"] {
        assert!(
            charted_by_hour(&[validated(0, 80.0, word)]).is_empty(),
            "{word:?}"
        );
    }
}
