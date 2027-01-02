use psychology_measures::change::{Change, Reading, Taken, change};

fn taken(total: u32, at: i64) -> Taken {
    Taken {
        name: "test".into(),
        version: "1".into(),
        total,
        at_unix: at,
    }
}

fn reading() -> Reading {
    Reading {
        higher_is_worse: true,
        least_change: 5,
        source: "invented for this test".into(),
    }
}

fn none(c: &Change) -> bool {
    matches!(c, Change::NotComparable { .. })
}

#[test]
fn the_edge_of_the_least_change() {
    let to = |total| change(&taken(10, 1), &taken(total, 2), &reading());
    assert_eq!(to(14), Change::TooSmallToTell(4));
    assert_eq!(to(15), Change::Worse(5));
    assert_eq!(to(6), Change::TooSmallToTell(4));
    assert_eq!(to(5), Change::Better(5));
    assert_eq!(to(10), Change::TooSmallToTell(0));
}

#[test]
fn the_direction_is_the_questionnaires() {
    let up = Reading {
        higher_is_worse: false,
        ..reading()
    };
    assert_eq!(change(&taken(10, 1), &taken(15, 2), &up), Change::Better(5));
    assert_eq!(change(&taken(10, 1), &taken(5, 2), &up), Change::Worse(5));
}

#[test]
fn another_questionnaire_or_version_is_not_compared() {
    let name = Taken {
        name: "other".into(),
        ..taken(20, 2)
    };
    let version = Taken {
        version: "2".into(),
        ..taken(20, 2)
    };
    let blank = Taken {
        name: " ".into(),
        ..taken(10, 1)
    };
    assert!(none(&change(&taken(10, 1), &name, &reading())));
    assert!(none(&change(&taken(10, 1), &version, &reading())));
    assert!(none(&change(&blank, &blank, &reading())));
}

#[test]
fn the_first_must_be_before_the_second() {
    assert!(none(&change(&taken(10, 2), &taken(20, 2), &reading())));
    assert!(none(&change(&taken(10, 3), &taken(20, 2), &reading())));
}

#[test]
fn a_reading_that_cannot_be_used_compares_nothing() {
    let zero = Reading {
        least_change: 0,
        ..reading()
    };
    let nowhere = Reading {
        source: " ".into(),
        ..reading()
    };
    assert!(none(&change(&taken(10, 1), &taken(20, 2), &zero)));
    assert!(none(&change(&taken(10, 1), &taken(20, 2), &nowhere)));
}

#[test]
fn a_word_for_nothing_is_no_source_for_a_least_change() {
    let unsourced = Reading {
        source: "N/A".into(),
        ..reading()
    };
    assert!(none(&change(&taken(10, 1), &taken(20, 2), &unsourced)));
}

/// PSY-4: the same questionnaire and version. A word for nothing names neither, so two of them are not known to match.
#[test]
fn an_unnamed_version_or_questionnaire_is_not_compared() {
    for nothing in ["", "unknown", "N/A"] {
        let mut first = taken(10, 1);
        let mut second = taken(20, 2);
        first.version = nothing.into();
        second.version = nothing.into();
        assert!(none(&change(&first, &second, &reading())), "{nothing:?}");
        let mut first = taken(10, 1);
        let mut second = taken(20, 2);
        first.name = nothing.into();
        second.name = nothing.into();
        assert!(none(&change(&first, &second, &reading())), "{nothing:?}");
    }
}
