use endocrinology_safety::steroid::{Course, Depends, Ended, Recorded, Rule, may_depend};

// Invented: 100 of the last 1000 seconds are enough.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        look_back_seconds: 1000,
        enough_seconds: 100,
    }
}

fn course(began: i64, ended: i64) -> Course {
    Course {
        began_unix: Some(began),
        ended: Ended::At(ended),
    }
}

fn of(list: &[Course]) -> Depends {
    may_depend(&Recorded::These(list.to_vec()), &rule(), 5000)
}

fn may(for_seconds: i64) -> Depends {
    Depends::May { for_seconds }
}

#[test]
fn courses_are_added_up() {
    assert_eq!(of(&[course(4500, 4600)]), may(100));
    assert_eq!(of(&[course(4500, 4599)]), Depends::NotByThese);
    assert_eq!(of(&[course(4100, 4150), course(4500, 4560)]), may(110));
    let goes_on = Course {
        began_unix: Some(4900),
        ended: Ended::No,
    };
    assert_eq!(of(&[goes_on]), may(100));
}

#[test]
fn only_the_look_back_counts() {
    assert_eq!(of(&[course(100, 4000)]), Depends::NotByThese);
    assert_eq!(of(&[course(100, 4100)]), may(100));
    assert_eq!(of(&[course(100, 4099)]), Depends::NotByThese);
    // An end that has not come counts up to now.
    assert_eq!(of(&[course(4900, 9000)]), may(100));
}

#[test]
fn what_nobody_knows_is_unknown() {
    let none_by = |by: &str| may_depend(&Recorded::None { by: by.into() }, &rule(), 5000);
    assert_eq!(
        may_depend(&Recorded::NotAsked, &rule(), 5000),
        Depends::Unknown
    );
    assert_eq!(none_by("N/A"), Depends::Unknown);
    assert_eq!(none_by("ann"), Depends::NotByThese);
    assert_eq!(of(&[]), Depends::Unknown);
    let (no_start, no_end) = (
        Course {
            began_unix: None,
            ended: Ended::At(4600),
        },
        Course {
            began_unix: Some(4500),
            ended: Ended::NotKnown,
        },
    );
    assert_eq!(of(&[no_start]), Depends::Unknown);
    assert_eq!(of(&[no_end]), Depends::Unknown);
    assert_eq!(of(&[course(4600, 4500)]), Depends::Unknown);
    // The others are enough by themselves.
    assert_eq!(of(&[no_end, course(4500, 4600)]), may(100));
    // One that ended before the look-back needs no start.
    let long_ago = Course {
        began_unix: None,
        ended: Ended::At(4000),
    };
    assert_eq!(of(&[long_ago]), Depends::NotByThese);
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let list = Recorded::These(vec![course(4000, 5000)]);
    for (source, look_back_seconds, enough_seconds) in
        [("unknown", 1000, 100), ("test", 0, 100), ("test", 1000, 0)]
    {
        let r = Rule {
            source: source.into(),
            look_back_seconds,
            enough_seconds,
        };
        assert_eq!(may_depend(&list, &r, 5000), Depends::Unknown);
    }
    assert_eq!(may_depend(&list, &rule(), i64::MIN), Depends::Unknown);
}

/// END-5: a course that ends before it began is contradictory, however long ago it says it ended.
#[test]
fn a_course_that_ends_before_it_began_is_unknown_also_when_it_ended_long_ago() {
    assert_eq!(of(&[course(4900, 2000)]), Depends::Unknown);
}
