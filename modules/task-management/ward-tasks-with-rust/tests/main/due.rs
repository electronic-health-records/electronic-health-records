use ward_tasks::due::{Due, due, summarise};

const NOW: i64 = 1_000_000;

#[test]
fn done_is_done_whatever_the_time() {
    assert_eq!(due(true, Some(NOW - 5), NOW, 60), Due::Done);
    assert_eq!(due(true, None, NOW, 60), Due::Done);
}

#[test]
fn no_due_time_is_not_on_time() {
    assert_eq!(due(false, None, NOW, 60), Due::NoDueTime);
}

#[test]
fn the_edge_of_overdue_is_one_second_past_due() {
    assert_eq!(
        due(false, Some(NOW), NOW, 60),
        Due::DueSoon { in_seconds: 0 }
    );
    assert_eq!(
        due(false, Some(NOW - 1), NOW, 60),
        Due::Overdue { by_seconds: 1 }
    );
}

#[test]
fn the_edge_of_due_soon_is_the_window() {
    assert_eq!(
        due(false, Some(NOW + 60), NOW, 60),
        Due::DueSoon { in_seconds: 60 }
    );
    assert_eq!(
        due(false, Some(NOW + 61), NOW, 60),
        Due::OnTime { in_seconds: 61 }
    );
}

#[test]
fn a_negative_window_or_times_that_overflow_are_unknown() {
    assert!(matches!(
        due(false, Some(NOW), NOW, -1),
        Due::Unknown { .. }
    ));
    assert!(matches!(
        due(false, Some(i64::MIN), i64::MAX, 60),
        Due::Unknown { .. }
    ));
    assert!(matches!(
        due(false, Some(i64::MAX), i64::MIN, 60),
        Due::Unknown { .. }
    ));
}

#[test]
fn the_overdue_count_says_how_many_more_could_be() {
    let tasks = [
        (false, Some(NOW - 10)),
        (false, None),
        (false, Some(NOW + 1000)),
        (true, None),
        (false, Some(NOW + 30)),
    ];
    let s = summarise(&tasks, NOW, 60);
    assert_eq!(
        (s.overdue, s.no_due_time, s.on_time, s.due_soon, s.done),
        (1, 1, 1, 1, 1)
    );
    assert_eq!(s.could_also_be_overdue, 1);
}

#[test]
fn nothing_unknown_means_the_overdue_count_is_exact() {
    let s = summarise(&[(false, Some(NOW - 10)), (true, None)], NOW, 60);
    assert_eq!(s.could_also_be_overdue, 0);
    assert_eq!(summarise(&[], NOW, 60).overdue, 0);
}

#[test]
fn a_window_of_nothing_warns_only_when_it_is_due() {
    assert_eq!(
        due(false, Some(NOW), NOW, 0),
        Due::DueSoon { in_seconds: 0 }
    );
    assert_eq!(
        due(false, Some(NOW + 1), NOW, 0),
        Due::OnTime { in_seconds: 1 }
    );
}
