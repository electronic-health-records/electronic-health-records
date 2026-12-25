use paediatrics_safety::select::{AgeRange, Choice, select};

fn ranges() -> Vec<AgeRange> {
    let r = |chart: &str, from_days, to_days| AgeRange {
        chart: chart.into(),
        from_days,
        to_days,
    };
    vec![
        r("young", 0, Some(30)),
        r("middle", 30, Some(365)),
        r("older", 365, None),
    ]
}

#[test]
fn the_boundary_belongs_to_the_upper_chart_only() {
    assert_eq!(select(Some(29), &ranges()), Choice::Chart("young".into()));
    assert_eq!(select(Some(30), &ranges()), Choice::Chart("middle".into()));
    assert_eq!(select(Some(364), &ranges()), Choice::Chart("middle".into()));
    assert_eq!(select(Some(365), &ranges()), Choice::Chart("older".into()));
    assert_eq!(select(Some(0), &ranges()), Choice::Chart("young".into()));
    assert_eq!(
        select(Some(u32::MAX), &ranges()),
        Choice::Chart("older".into())
    );
}

#[test]
fn an_unknown_age_is_no_choice() {
    assert!(matches!(select(None, &ranges()), Choice::None { .. }));
}

#[test]
fn a_gap_is_no_choice_and_nothing_is_guessed() {
    let gap = vec![
        AgeRange {
            chart: "a".into(),
            from_days: 0,
            to_days: Some(10),
        },
        AgeRange {
            chart: "b".into(),
            from_days: 20,
            to_days: None,
        },
    ];
    assert!(matches!(select(Some(15), &gap), Choice::None { .. }));
}

#[test]
fn an_overlap_is_no_choice() {
    let both = vec![
        AgeRange {
            chart: "a".into(),
            from_days: 0,
            to_days: Some(20),
        },
        AgeRange {
            chart: "b".into(),
            from_days: 10,
            to_days: None,
        },
    ];
    assert!(matches!(select(Some(15), &both), Choice::None { .. }));
    assert_eq!(select(Some(5), &both), Choice::Chart("a".into()));
}

#[test]
fn no_charts_is_no_choice() {
    assert!(matches!(select(Some(5), &[]), Choice::None { .. }));
}

#[test]
fn a_gap_and_an_overlap_are_told_apart() {
    let why = |ranges: &[AgeRange]| match select(Some(5), ranges) {
        Choice::None { reason } => reason,
        Choice::Chart(chart) => chart,
    };
    let any = AgeRange {
        chart: "a".into(),
        from_days: 0,
        to_days: None,
    };
    assert_eq!(why(&[]), "no chart covers this age");
    assert_eq!(
        why(&[any.clone(), any]),
        "more than one chart covers this age"
    );
}
