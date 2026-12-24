use neurology_safety::window::{Began, From, Window, window};

fn began(seen: Option<i64>, well: Option<i64>, found: Option<i64>) -> Began {
    Began {
        seen_unix: seen,
        last_well_unix: well,
        found_unix: found,
    }
}

fn unknown(b: &Began, now: i64) -> bool {
    matches!(window(b, 100, now), Window::Unknown { .. })
}

#[test]
fn the_edge_of_the_window() {
    let seen = began(Some(1000), None, None);
    assert_eq!(
        window(&seen, 100, 1000),
        Window::Open {
            seconds_left: 100,
            from: From::Seen
        }
    );
    assert_eq!(
        window(&seen, 100, 1099),
        Window::Open {
            seconds_left: 1,
            from: From::Seen
        }
    );
    assert_eq!(
        window(&seen, 100, 1100),
        Window::Closed { from: From::Seen }
    );
}

#[test]
fn the_time_found_never_starts_the_window() {
    assert!(unknown(&began(None, None, Some(1000)), 1010));
    let woke = began(None, Some(500), Some(1000));
    assert_eq!(
        window(&woke, 100, 1010),
        Window::Closed {
            from: From::LastWell
        }
    );
    assert_eq!(
        window(&woke, 600, 1010),
        Window::Open {
            seconds_left: 90,
            from: From::LastWell
        }
    );
}

#[test]
fn a_time_that_was_seen_comes_first() {
    let both = began(Some(1000), Some(900), Some(1005));
    assert_eq!(
        window(&both, 100, 1010),
        Window::Open {
            seconds_left: 90,
            from: From::Seen
        }
    );
}

#[test]
fn times_that_are_the_same_fit() {
    let same = began(Some(1000), Some(1000), Some(1000));
    assert_eq!(
        window(&same, 100, 1010),
        Window::Open {
            seconds_left: 90,
            from: From::Seen
        }
    );
}

#[test]
fn times_that_do_not_fit_are_unknown() {
    assert!(unknown(&began(None, None, None), 1000));
    assert!(unknown(&began(Some(1000), Some(1001), None), 1010));
    assert!(unknown(&began(Some(1000), None, Some(999)), 1010));
    assert!(unknown(&began(Some(1011), None, None), 1010));
    assert!(unknown(&began(Some(i64::MIN), None, None), 1010));
    assert!(matches!(
        window(&began(Some(1000), None, None), 0, 1000),
        Window::Unknown { .. }
    ));
}

#[test]
fn it_round_trips_through_json() {
    let b = began(Some(1), None, Some(2));
    let json = serde_json::to_string(&b).unwrap();
    assert_eq!(serde_json::from_str::<Began>(&json).unwrap(), b);
}
