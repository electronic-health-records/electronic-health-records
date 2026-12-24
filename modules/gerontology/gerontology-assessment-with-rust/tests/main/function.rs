use gerontology_assessment::function::{Activity, Change, Decline, change, decline};

fn scale() -> Vec<String> {
    vec!["alone".into(), "with help".into(), "not at all".into()]
}

fn activity(before: Option<&str>, now: Option<&str>) -> Activity {
    Activity {
        name: "walking".into(),
        before: before.map(Into::into),
        now: now.map(Into::into),
    }
}

fn of(before: Option<&str>, now: Option<&str>) -> Change {
    change(&scale(), &activity(before, now))
}

fn is_unknown(c: &Change) -> bool {
    matches!(c, Change::Unknown { .. })
}

#[test]
fn a_change_has_a_direction_and_a_size() {
    assert_eq!(of(Some("alone"), Some("alone")), Change::Same);
    assert_eq!(
        of(Some("alone"), Some("not at all")),
        Change::Worse { levels: 2 }
    );
    assert_eq!(
        of(Some("not at all"), Some("with help")),
        Change::Better { levels: 1 }
    );
}

#[test]
fn no_baseline_is_never_no_change() {
    assert!(is_unknown(&of(None, Some("alone"))));
    assert!(is_unknown(&of(Some("alone"), None)));
    assert!(is_unknown(&of(Some("as usual"), Some("alone"))));
    assert_eq!(
        decline(&scale(), &[activity(None, Some("not at all"))]),
        Decline::NotKnown
    );
}

#[test]
fn a_decline_is_said_when_known_and_ruled_out_only_when_all_is_known() {
    let same = activity(Some("alone"), Some("alone"));
    let worse = activity(Some("alone"), Some("with help"));
    let blank = activity(None, None);
    assert_eq!(decline(&scale(), std::slice::from_ref(&same)), Decline::No);
    assert_eq!(
        decline(&scale(), &[same.clone(), blank.clone()]),
        Decline::NotKnown
    );
    assert_eq!(decline(&scale(), &[same, blank, worse]), Decline::Yes);
    assert_eq!(decline(&scale(), &[]), Decline::NotKnown);
}

#[test]
fn a_scale_with_a_level_twice_compares_nothing() {
    let twice = vec!["alone".to_string(), "alone".to_string()];
    assert!(is_unknown(&change(
        &twice,
        &activity(Some("alone"), Some("alone"))
    )));
}
