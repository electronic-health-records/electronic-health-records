use vaccination_safety::schedule::{
    Entry, Evidence, History, Next, NotCounted, Outcome, Schedule, Standing, Step, Why, standing,
};

/// Everyone here is born on day 1000. The numbers are invented.
const BORN: i64 = 1000;

fn step(earliest: i64, overdue: i64, latest: Option<i64>, interval: i64) -> Step {
    Step {
        earliest_age_days: earliest,
        offered_age_days: earliest,
        overdue_age_days: Some(overdue),
        latest_age_days: latest,
        skip_if_late: false,
        min_interval_days: interval,
        offered_interval_days: interval,
    }
}

fn two_doses() -> Schedule {
    Schedule {
        course: "alpha".into(),
        steps: vec![step(100, 150, None, 20), step(200, 250, Some(500), 30)],
        count_reported: false,
        source: "test".into(),
    }
}

fn entry(day: Option<i64>, evidence: Evidence) -> Entry {
    Entry {
        courses: vec!["Alpha ".into(), "beta".into()],
        day,
        outcome: Outcome::Given,
        evidence,
    }
}

fn doses(days: &[i64]) -> History {
    History::Entries(
        days.iter()
            .map(|d| entry(Some(*d), Evidence::Recorded))
            .collect(),
    )
}

fn at(history: &History, today: i64) -> Standing {
    standing(Some(BORN), history, &two_doses(), today)
}

fn unknown(s: &Standing) -> bool {
    matches!(&s.next, Next::Unknown { reason } if !reason.is_empty()) && s.counted.is_empty()
}

fn whys(s: &Standing) -> Vec<Why> {
    s.not_counted.iter().map(|n| n.why).collect()
}

#[test]
fn a_history_nobody_looked_at_is_unknown_and_never_due_or_complete() {
    assert!(unknown(&at(&History::NotLooked, 1120)));
    assert!(unknown(&at(&History::Entries(vec![]), 1120)));
}

#[test]
fn none_given_is_not_yet_then_due_then_overdue_at_each_edge() {
    let next = |today| at(&History::NoneGiven, today).next;
    assert_eq!(next(1099), Next::NotYet { from_day: 1100 });
    assert_eq!(next(1100), Next::Due { since_day: 1100 });
    assert_eq!(next(1150), Next::Due { since_day: 1100 });
    assert_eq!(next(1151), Next::Overdue { since_day: 1150 });
}

#[test]
fn every_dose_given_is_complete_and_one_is_not() {
    assert_eq!(
        at(&doses(&[1100]), 1150).next,
        Next::NotYet { from_day: 1200 }
    );
    let s = at(&doses(&[1200, 1100]), 1300);
    assert_eq!(s.counted, vec![1100, 1200]);
    assert_eq!(s.next, Next::Complete);
}

#[test]
fn a_dose_with_no_date_makes_it_unknown_and_so_does_one_with_no_course() {
    let undated = History::Entries(vec![entry(None, Evidence::Recorded)]);
    assert!(unknown(&at(&undated, 1300)));
    for courses in [
        vec![],
        vec!["alpha".to_string(), " ".to_string()],
        vec!["Unknown".to_string()],
    ] {
        let mut e = entry(Some(1100), Evidence::Recorded);
        e.courses = courses;
        assert!(unknown(&at(&History::Entries(vec![e]), 1300)));
    }
}

#[test]
fn a_dose_before_birth_or_after_today_makes_it_unknown() {
    assert!(unknown(&at(&doses(&[999]), 1300)));
    assert!(unknown(&at(&doses(&[1301]), 1300)));
}

#[test]
fn a_dose_not_given_is_never_counted_and_is_reported() {
    let mut e = entry(Some(1100), Evidence::Recorded);
    e.outcome = Outcome::NotGiven {
        reason: "refused".into(),
    };
    let s = at(&History::Entries(vec![e]), 1120);
    assert_eq!(s.not_given, 1);
    assert!(s.counted.is_empty());
    assert_eq!(s.next, Next::Due { since_day: 1100 });
}

#[test]
fn a_dose_of_another_course_does_not_count() {
    let mut e = entry(None, Evidence::Recorded);
    e.courses = vec!["beta".into()];
    let s = at(&History::Entries(vec![e]), 1120);
    assert!(s.counted.is_empty() && s.not_counted.is_empty());
    assert_eq!(s.next, Next::Due { since_day: 1100 });
}

#[test]
fn a_dose_too_young_does_not_count_and_the_next_is_spaced_from_it() {
    let s = at(&doses(&[1099]), 1105);
    assert_eq!(
        s.not_counted,
        vec![NotCounted {
            day: 1099,
            why: Why::TooYoung
        }]
    );
    assert_eq!(s.next, Next::NotYet { from_day: 1119 });
}

#[test]
fn a_dose_too_soon_does_not_count_at_the_edge() {
    // The first at 1180; the second needs 30 days.
    let s = at(&doses(&[1180, 1209]), 1300);
    assert_eq!(whys(&s), vec![Why::TooSoon]);
    assert_eq!(s.counted, vec![1180]);
    assert_eq!(at(&doses(&[1180, 1210]), 1300).next, Next::Complete);
}

#[test]
fn one_dose_written_twice_is_one_dose() {
    let s = at(&doses(&[1100, 1100]), 1150);
    assert_eq!(s.counted, vec![1100]);
    assert_eq!(whys(&s), vec![Why::SameDay]);
    // Recorded and reported on one day: the recorded one counts, in either order.
    for order in [
        [Evidence::Recorded, Evidence::Reported],
        [Evidence::Reported, Evidence::Recorded],
    ] {
        let h = History::Entries(order.map(|e| entry(Some(1100), e)).to_vec());
        assert_eq!(at(&h, 1150).counted, vec![1100]);
    }
}

#[test]
fn a_reported_dose_counts_only_when_the_schedule_says_so() {
    let h = History::Entries(vec![entry(Some(1100), Evidence::Reported)]);
    let s = at(&h, 1110);
    assert_eq!(whys(&s), vec![Why::Reported]);
    // It may have been given, so the next is spaced from it.
    assert_eq!(s.next, Next::NotYet { from_day: 1120 });
    let mut schedule = two_doses();
    schedule.count_reported = true;
    assert_eq!(
        standing(Some(BORN), &h, &schedule, 1110).counted,
        vec![1100]
    );
}

#[test]
fn a_dose_past_the_latest_age_is_not_offered_and_does_not_count() {
    let one = doses(&[1100]);
    assert_eq!(at(&one, 1500).next, Next::Overdue { since_day: 1250 });
    assert_eq!(at(&one, 1501).next, Next::PastLatestAge);
    let s = at(&doses(&[1100, 1501]), 1600);
    assert_eq!(whys(&s), vec![Why::TooOld]);
    assert_eq!(s.next, Next::PastLatestAge);
    // The interval alone would carry it past the latest age.
    assert_eq!(at(&doses(&[1480]), 1490).next, Next::PastLatestAge);
}

#[test]
fn a_late_first_dose_does_not_make_the_second_overdue_before_it_can_be_given() {
    let one = doses(&[1290]);
    assert_eq!(at(&one, 1319).next, Next::NotYet { from_day: 1320 });
    assert_eq!(at(&one, 1320).next, Next::Due { since_day: 1320 });
    assert_eq!(at(&one, 1321).next, Next::Overdue { since_day: 1320 });
}

#[test]
fn a_dose_after_the_last_is_extra_and_listed() {
    let s = at(&doses(&[1100, 1200, 1300]), 1400);
    assert_eq!(whys(&s), vec![Why::Extra]);
    assert_eq!(s.next, Next::Complete);
}

#[test]
fn an_unknown_or_future_birth_is_unknown() {
    assert!(unknown(&standing(
        None,
        &History::NoneGiven,
        &two_doses(),
        1120
    )));
    assert!(unknown(&at(&History::NoneGiven, 999)));
}

#[test]
fn a_schedule_that_makes_no_sense_is_unknown_never_complete() {
    let with = |change: &dyn Fn(&mut Schedule)| {
        let mut s = two_doses();
        change(&mut s);
        standing(Some(BORN), &History::NoneGiven, &s, 1120)
    };
    assert!(unknown(&with(&|s| s.steps.clear())));
    assert!(unknown(&with(&|s| s.course = " ".into())));
    assert!(unknown(&with(&|s| s.source = String::new())));
    for bad in [
        step(-1, 150, None, 0),
        step(100, 99, None, 0),
        step(100, 150, Some(99), 0),
        step(100, 150, None, -1),
        // Offered before it counts, spaced closer than it counts, and left out with no age to leave it out at.
        Step {
            offered_age_days: 99,
            ..step(100, 150, None, 0)
        },
        Step {
            offered_interval_days: 1,
            ..step(100, 150, None, 2)
        },
        Step {
            skip_if_late: true,
            ..step(100, 150, None, 0)
        },
        // The last dose of a course may not be left out: the course would be complete without it.
        Step {
            skip_if_late: true,
            ..step(100, 150, Some(200), 0)
        },
    ] {
        assert!(unknown(&with(&|s| s.steps = vec![bad.clone()])));
    }
}

#[test]
fn days_too_large_to_add_are_unknown() {
    let huge = |s: Step, born: i64, h: &History, today: i64| {
        let schedule = Schedule {
            steps: vec![s],
            ..two_doses()
        };
        standing(Some(born), h, &schedule, today)
    };
    let none = History::NoneGiven;
    let max = i64::MAX;
    assert!(unknown(&huge(step(max, max, None, 0), 1, &none, 5)));
    assert!(unknown(&huge(step(0, max, None, 0), 1, &none, 5)));
    assert!(unknown(&huge(step(0, 0, Some(max), 0), 1, &none, 5)));
    assert!(unknown(&huge(step(4, 4, None, max), 1, &doses(&[3]), 5)));
    assert!(unknown(&huge(
        step(0, 0, None, 0),
        i64::MIN,
        &doses(&[max]),
        max
    )));
    // Two doses further apart than a number can hold, with ages that fit neither.
    assert!(unknown(&huge(
        step(0, 0, None, 0),
        i64::MIN,
        &doses(&[i64::MIN, max]),
        max
    )));
}

/// Counts from day 60 of life, offered from day 80; the second counts after 21 days and is offered after 28.
fn offered_later() -> Schedule {
    let first = Step {
        earliest_age_days: 60,
        offered_age_days: 80,
        overdue_age_days: None,
        latest_age_days: None,
        skip_if_late: false,
        min_interval_days: 0,
        offered_interval_days: 0,
    };
    let second = Step {
        min_interval_days: 21,
        offered_interval_days: 28,
        ..first.clone()
    };
    Schedule {
        steps: vec![first, second],
        ..two_doses()
    }
}

#[test]
fn a_dose_counts_before_the_age_and_the_interval_at_which_it_is_offered() {
    let at = |days: &[i64], today| standing(Some(BORN), &doses(days), &offered_later(), today);
    assert_eq!(whys(&at(&[1059], 1070)), vec![Why::TooYoung]);
    let early = at(&[1060], 1070);
    assert_eq!(early.counted, vec![1060]);
    assert_eq!(early.next, Next::NotYet { from_day: 1088 });
    assert_eq!(whys(&at(&[1060, 1080], 1081)), vec![Why::TooSoon]);
    assert_eq!(at(&[1060, 1081], 1081).next, Next::Complete);
}

#[test]
fn a_dose_with_no_overdue_age_is_due_and_never_overdue() {
    let s = standing(Some(BORN), &History::NoneGiven, &offered_later(), 99_999);
    assert_eq!(s.next, Next::Due { since_day: 1080 });
}

#[test]
fn a_dose_that_may_be_left_out_is_only_past_its_age() {
    let mut schedule = two_doses();
    schedule.steps[0].latest_age_days = Some(180);
    schedule.steps[0].skip_if_late = true;
    let at = |h: &History, today| standing(Some(BORN), h, &schedule, today);
    // On the last day of the first dose it is still the first that is due; the day after, the second is next.
    assert_eq!(
        at(&History::NoneGiven, 1180).next,
        Next::Overdue { since_day: 1150 }
    );
    assert_eq!(
        at(&History::NoneGiven, 1181).next,
        Next::NotYet { from_day: 1200 }
    );
    // A dose given after that age is the second, and the course is complete.
    let one = at(&doses(&[1200]), 1210);
    assert_eq!((one.counted, one.next), (vec![1200], Next::Complete));
    // A first dose in time leaves both to give.
    assert_eq!(
        at(&doses(&[1100]), 1210).next,
        Next::Due { since_day: 1200 }
    );
}

#[test]
fn a_dose_on_the_day_of_birth_and_a_person_born_today_are_not_mistakes() {
    // Too young for this course, and still a dose that was given.
    assert_eq!(whys(&at(&doses(&[BORN]), 1120)), vec![Why::TooYoung]);
    assert_eq!(
        at(&History::NoneGiven, BORN).next,
        Next::NotYet { from_day: 1100 }
    );
}

#[test]
fn the_latest_age_itself_is_not_too_late() {
    let s = at(&doses(&[1100, 1500]), 1600);
    assert_eq!((s.counted, s.next), (vec![1100, 1500], Next::Complete));
    assert_eq!(whys(&at(&doses(&[1100, 1501]), 1600)), vec![Why::TooOld]);
    // The interval ends on the last day the dose may be given, then one day after it.
    assert_eq!(
        at(&doses(&[1470]), 1480).next,
        Next::NotYet { from_day: 1500 }
    );
    assert_eq!(at(&doses(&[1471]), 1480).next, Next::PastLatestAge);
}

#[test]
fn only_a_dose_of_this_course_that_was_not_given_is_reported_so() {
    assert_eq!(at(&doses(&[1100]), 1120).not_given, 0);
    let mut other = entry(Some(1100), Evidence::Recorded);
    other.courses = vec!["beta".into()];
    other.outcome = Outcome::NotGiven {
        reason: "refused".into(),
    };
    assert_eq!(at(&History::Entries(vec![other]), 1120).not_given, 0);
}

#[test]
fn a_dose_that_may_be_left_out_and_cannot_be_offered_in_its_age_does_not_end_the_course() {
    let mut schedule = two_doses();
    schedule.steps = vec![
        step(0, 50, None, 0),
        Step {
            skip_if_late: true,
            ..step(60, 60, Some(100), 56)
        },
        step(200, 250, None, 0),
    ];
    // Given on day 60, so the next is spaced to day 116, past the second dose's latest age of 100.
    let s = standing(Some(BORN), &doses(&[1060]), &schedule, 1070);
    assert_eq!(s.next, Next::NotYet { from_day: 1200 });
}

#[test]
fn a_word_for_nothing_is_no_source_for_a_schedule() {
    let unsourced = Schedule {
        source: "N/A".into(),
        ..two_doses()
    };
    let got = standing(Some(BORN), &doses(&[1100]), &unsourced, 1120);
    assert!(unknown(&got), "{got:?}");
}
