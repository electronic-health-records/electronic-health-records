use cardiology_safety::stent::{Line, Medicine, Recorded, Stent, medicine};

fn line(kind: &str, go_on_seconds: i64, source: &str) -> Line {
    Line {
        kind: kind.into(),
        go_on_seconds,
        source: source.into(),
    }
}

// Invented kinds and times.
fn table() -> Vec<Line> {
    vec![
        line("Alpha", 100, "test"),
        line("beta", 500, "test"),
        line("at-once", 0, "test"),
        line("no-source", 1, "unknown"),
        line("two-lines", 1, "test"),
        line("two-lines", 1, "test"),
        line("backwards", -1, "test"),
        line("endless", i64::MAX, "test"),
        line("unknown", 1, "test"),
    ]
}

fn stent(id: &str, kind: &str, put_in_unix: Option<i64>) -> Stent {
    Stent {
        id: id.into(),
        kind: kind.into(),
        put_in_unix,
    }
}

fn of(list: &[Stent]) -> Medicine {
    medicine(&Recorded::These(list.to_vec()), &table(), 1000)
}

fn go_on(ids: &[&str], until_unix: Option<i64>) -> Medicine {
    Medicine::GoOn {
        stents: ids.iter().map(ToString::to_string).collect(),
        until_unix,
    }
}

fn unknown(m: &Medicine) -> bool {
    matches!(m, Medicine::Unknown { .. })
}

#[test]
fn a_stent_that_is_too_new_is_told() {
    assert_eq!(
        of(&[stent("s1", " alpha ", Some(901))]),
        go_on(&["s1"], Some(1001))
    );
    assert_eq!(of(&[stent("s1", "alpha", Some(900))]), Medicine::TimePassed);
    assert_eq!(
        of(&[stent("s1", "at-once", Some(1000))]),
        Medicine::TimePassed
    );
}

#[test]
fn every_stent_has_to_be_past_its_time() {
    let old = stent("s1", "alpha", Some(100));
    let new = stent("s2", "alpha", Some(950));
    let newer = stent("s3", "beta", Some(900));
    assert_eq!(of(&[old.clone(), new.clone()]), go_on(&["s2"], Some(1050)));
    assert_eq!(
        of(&[new.clone(), newer.clone()]),
        go_on(&["s2", "s3"], Some(1400))
    );
    assert_eq!(of(&[newer, new.clone()]), go_on(&["s3", "s2"], Some(1400)));
    // One with no date may need it for longer.
    let undated = stent("s4", "alpha", None);
    assert_eq!(of(&[new, undated.clone()]), go_on(&["s2"], None));
    assert!(unknown(&of(&[old, undated])));
}

#[test]
fn what_nobody_knows_is_unknown() {
    let none_by = |by: &str| medicine(&Recorded::None { by: by.into() }, &table(), 1000);
    assert!(unknown(&medicine(&Recorded::NotAsked, &table(), 1000)));
    assert!(unknown(&none_by("N/A")));
    assert_eq!(none_by("ann"), Medicine::TimePassed);
    assert!(unknown(&of(&[])));
    assert!(unknown(&of(&[stent("s1", "at-once", Some(1001))])));
    for kind in [
        "gamma",
        "no-source",
        "two-lines",
        "backwards",
        "endless",
        "unknown",
        "",
    ] {
        assert!(unknown(&of(&[stent("s1", kind, Some(100))])), "{kind}");
    }
}
