use pathology_reports::versions::{Behind, Current, Reading, Version, behind, current};

fn version(id: &str, replaces: Option<&str>, at: i64) -> Version {
    Version {
        id: id.into(),
        replaces: replaces.map(Into::into),
        issued_unix: at,
        withdraws: false,
    }
}

fn three() -> Vec<Version> {
    vec![
        version("1", None, 10),
        version("3", Some("2"), 30),
        version("2", Some("1"), 20),
    ]
}

fn read(version: &str, by: &str) -> Reading {
    Reading {
        version: version.into(),
        by: by.into(),
    }
}

fn unknown(versions: &[Version]) -> bool {
    matches!(current(versions), Current::Unknown { .. })
        && behind(versions, &[read("1", "a")]).is_err()
}

#[test]
fn the_version_that_nothing_replaces_counts() {
    assert_eq!(
        current(&three()),
        Current::Is {
            id: "3".into(),
            withdrawn: false
        }
    );
    let mut gone = three();
    gone[1].withdraws = true;
    assert_eq!(
        current(&gone),
        Current::Is {
            id: "3".into(),
            withdrawn: true
        }
    );
}

#[test]
fn a_line_that_forks_breaks_or_loops_is_unknown() {
    let bad = [
        vec![],
        vec![version("1", None, 1), version("2", None, 2)],
        vec![
            version("1", None, 1),
            version("2", Some("1"), 2),
            version("3", Some("1"), 3),
        ],
        vec![version("1", None, 1), version("3", Some("2"), 3)],
        vec![version("1", None, 5), version("2", Some("1"), 4)],
        vec![version("1", None, 1), version("1", Some("1"), 2)],
        vec![
            version("1", None, 1),
            version("2", Some("3"), 2),
            version("3", Some("2"), 3),
        ],
        vec![version(" ", None, 1)],
    ];
    for versions in bad {
        assert!(unknown(&versions), "{versions:?}");
    }
}

#[test]
fn two_versions_of_one_moment_are_in_order() {
    let same = [version("1", None, 5), version("2", Some("1"), 5)];
    assert_eq!(
        current(&same),
        Current::Is {
            id: "2".into(),
            withdrawn: false
        }
    );
}

#[test]
fn whoever_read_only_an_older_version_is_named() {
    let readings = [
        read("2", "ann"),
        read("1", " ann "),
        read("1", "bo"),
        read("3", "bo"),
        read("1", "cy"),
    ];
    let named = behind(&three(), &readings).unwrap();
    assert_eq!(
        named,
        [
            Behind {
                by: "ann".into(),
                read: "2".into()
            },
            Behind {
                by: "cy".into(),
                read: "1".into()
            }
        ]
    );
    assert!(behind(&three(), &[]).unwrap().is_empty());
}

#[test]
fn a_reading_nobody_can_place_is_not_left_out_in_silence() {
    assert!(behind(&three(), &[read("9", "ann")]).is_err());
    assert!(behind(&three(), &[read("1", " ")]).is_err());
}

#[test]
fn it_round_trips_through_json() {
    let json = serde_json::to_string(&three()).unwrap();
    assert_eq!(
        serde_json::from_str::<Vec<Version>>(&json).unwrap(),
        three()
    );
}

#[test]
fn a_word_for_nothing_read_nothing() {
    assert!(behind(&three(), &[read("3", "unknown")]).is_err());
}
