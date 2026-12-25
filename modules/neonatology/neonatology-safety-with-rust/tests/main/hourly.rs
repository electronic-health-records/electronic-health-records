use neonatology_safety::hourly::{Born, Line, Result, Sample, Table, Why, compare};

fn line(from_seconds: i64, to_seconds: i64, limit: f64) -> Line {
    Line {
        from_seconds,
        to_seconds,
        limit,
    }
}

// Invented ages and limits.
fn table() -> Table {
    Table {
        source: "test".into(),
        unit: "u".into(),
        lines: vec![
            line(10, 100, 5.0),
            line(100, 200, 8.0),
            line(200, 300, 12.0),
        ],
    }
}

fn sample(value: f64) -> Sample {
    Sample {
        value,
        unit: " u ".into(),
        taken_unix: 1000,
    }
}

fn of(value: f64, born: Born) -> Result {
    compare(&sample(value), born, &table())
}

fn above(limit: f64) -> Result {
    Result::AtOrAbove { limit }
}

fn below(limit: f64) -> Result {
    Result::Below { limit }
}

fn unknown(why: Why) -> Result {
    Result::Unknown { why }
}

#[test]
fn the_age_at_the_sample_counts() {
    assert_eq!(of(5.0, Born::At(901)), above(5.0));
    assert_eq!(of(4.5, Born::At(901)), below(5.0));
    assert_eq!(of(5.0, Born::At(900)), below(8.0));
    assert_eq!(of(8.0, Born::At(900)), above(8.0));
    assert_eq!(of(0.0, Born::At(701)), below(12.0));
}

#[test]
fn a_birth_known_as_a_range_has_to_pass_every_limit() {
    let range = Born::Between(850, 950);
    assert_eq!(of(4.5, range), below(5.0));
    assert_eq!(of(5.0, range), unknown(Why::HourMatters));
    assert_eq!(of(7.5, range), unknown(Why::HourMatters));
    assert_eq!(of(8.0, range), above(5.0));
    // The lines at both ends of the range hold, and no other.
    assert_eq!(of(6.0, Born::Between(901, 990)), above(5.0));
    assert_eq!(of(6.0, Born::Between(801, 900)), below(8.0));
    assert_eq!(of(9.0, Born::Between(800, 900)), unknown(Why::HourMatters));
}

#[test]
fn an_age_outside_the_table_is_unknown() {
    assert_eq!(of(4.0, Born::At(990)), below(5.0));
    let not_covered = unknown(Why::AgeNotCovered);
    assert_eq!(of(4.0, Born::At(991)), not_covered);
    assert_eq!(of(4.0, Born::At(700)), not_covered);
    assert_eq!(of(4.0, Born::Between(700, 900)), not_covered);
    assert_eq!(of(4.0, Born::Between(900, 991)), not_covered);
    assert_eq!(of(4.0, Born::At(i64::MIN)), not_covered);
}

#[test]
fn what_nobody_knows_or_cannot_be_is_unknown() {
    let birth = unknown(Why::Birth);
    assert_eq!(of(4.0, Born::NotKnown), birth);
    assert_eq!(of(4.0, Born::Between(950, 850)), birth);
    assert_eq!(of(4.0, Born::At(1001)), birth);
    assert_eq!(of(4.0, Born::Between(900, 1001)), birth);
    let from_birth = Table {
        lines: vec![line(0, 100, 5.0)],
        ..table()
    };
    assert_eq!(
        compare(&sample(4.0), Born::At(1000), &from_birth),
        below(5.0)
    );
    for value in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(of(value, Born::At(900)), unknown(Why::Value));
    }
    for unit in ["v", "unknown"] {
        let (mut s, mut t) = (sample(4.0), table());
        s.unit = unit.into();
        assert_eq!(compare(&s, Born::At(900), &t), unknown(Why::Unit));
        t.unit = "unknown".into();
        assert_eq!(compare(&s, Born::At(900), &t), unknown(Why::Unit));
    }
}

#[test]
fn a_table_with_a_gap_is_not_used() {
    let with = |lines: &[Line]| {
        let t = Table {
            lines: lines.to_vec(),
            ..table()
        };
        compare(&sample(4.0), Born::At(950), &t)
    };
    let first = line(10, 100, 5.0);
    assert_eq!(with(&[first]), below(5.0));
    for second in [
        line(101, 200, 8.0),
        line(99, 200, 8.0),
        line(100, 100, 8.0),
        line(100, 200, 0.0),
        line(100, 200, f64::NAN),
    ] {
        assert_eq!(with(&[first, second]), unknown(Why::Table), "{second:?}");
    }
    assert_eq!(with(&[]), unknown(Why::AgeNotCovered));
    let t = Table {
        source: "N/A".into(),
        ..table()
    };
    assert_eq!(
        compare(&sample(4.0), Born::At(950), &t),
        unknown(Why::Table)
    );
}
