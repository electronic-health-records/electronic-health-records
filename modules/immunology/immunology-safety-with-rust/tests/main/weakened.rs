use immunology_safety::weakened::{Effect, Ended, Line, Recorded, Treatment, Weakened, weakened};

fn line(name: &str, effect: Effect, source: &str) -> Line {
    Line {
        name: name.into(),
        effect,
        source: source.into(),
    }
}

// Invented treatments and times.
fn table() -> Vec<Line> {
    vec![
        line("Alpha", Effect::WeakensAndForSecondsAfter(100), "test"),
        line("beta", Effect::WeakensAndForSecondsAfter(500), "test"),
        line("water", Effect::None, "test"),
        line("no-source", Effect::None, "unknown"),
        line("two-lines", Effect::None, "test"),
        line("two-lines", Effect::WeakensAndForSecondsAfter(1), "test"),
        line("backwards", Effect::WeakensAndForSecondsAfter(-1), "test"),
        line("at-once", Effect::WeakensAndForSecondsAfter(0), "test"),
        line("unknown", Effect::WeakensAndForSecondsAfter(0), "test"),
    ]
}

fn of(list: &[(&str, Ended)]) -> Weakened {
    let list = list
        .iter()
        .map(|(name, ended)| Treatment {
            name: (*name).into(),
            ended: *ended,
        })
        .collect();
    weakened(&Recorded::These(list), &table(), 1000)
}

fn by(names: &[&str], until_unix: Option<i64>) -> Weakened {
    Weakened::By {
        treatments: names.iter().map(ToString::to_string).collect(),
        until_unix,
    }
}

fn unknown(w: &Weakened) -> bool {
    matches!(w, Weakened::Unknown { .. })
}

#[test]
fn a_treatment_counts_for_as_long_as_the_table_says() {
    assert_eq!(of(&[(" alpha ", Ended::No)]), by(&["alpha"], None));
    assert_eq!(of(&[("alpha", Ended::At(901))]), by(&["alpha"], Some(1001)));
    assert_eq!(of(&[("alpha", Ended::At(900))]), Weakened::NotByTreatment);
    assert_eq!(
        of(&[("alpha", Ended::At(1000))]),
        by(&["alpha"], Some(1100))
    );
    // An end that has not come is not an end.
    assert_eq!(of(&[("alpha", Ended::At(1001))]), by(&["alpha"], None));
    assert_eq!(of(&[("at-once", Ended::No)]), by(&["at-once"], None));
    assert_eq!(
        of(&[("at-once", Ended::At(1000))]),
        Weakened::NotByTreatment
    );
}

#[test]
fn the_last_of_several_counts() {
    let (a, b) = (("alpha", Ended::At(950)), ("beta", Ended::At(900)));
    assert_eq!(of(&[a, b]), by(&["alpha", "beta"], Some(1400)));
    assert_eq!(of(&[b, a]), by(&["beta", "alpha"], Some(1400)));
    assert_eq!(of(&[a, ("beta", Ended::No)]), by(&["alpha", "beta"], None));
    assert_eq!(of(&[("beta", Ended::No), a]), by(&["beta", "alpha"], None));
    assert_eq!(of(&[("water", Ended::No)]), Weakened::NotByTreatment);
}

#[test]
fn what_nobody_knows_is_unknown() {
    let none_by = |by: &str| Recorded::NoneTaken { by: by.into() };
    assert!(unknown(&weakened(&Recorded::NotAsked, &table(), 1000)));
    assert!(unknown(&weakened(&none_by("N/A"), &table(), 1000)));
    let asked = weakened(&none_by("ann"), &table(), 1000);
    assert_eq!(asked, Weakened::NotByTreatment);
    assert!(unknown(&of(&[])));
    for name in [
        "gamma",
        "no-source",
        "two-lines",
        "backwards",
        "unknown",
        "",
    ] {
        assert!(unknown(&of(&[(name, Ended::No)])), "{name}");
    }
    assert!(unknown(&of(&[("alpha", Ended::NotKnown)])));
    // What is known to weaken is told, and its end is not, because another may last longer.
    let a = ("alpha", Ended::At(950));
    assert_eq!(of(&[("gamma", Ended::No), a]), by(&["alpha"], None));
    assert_eq!(of(&[a, ("beta", Ended::NotKnown)]), by(&["alpha"], None));
    // A time too large to hold has no end.
    let endless = [line(
        "alpha",
        Effect::WeakensAndForSecondsAfter(i64::MAX),
        "test",
    )];
    let list = Recorded::These(vec![Treatment {
        name: "alpha".into(),
        ended: Ended::At(950),
    }]);
    assert_eq!(weakened(&list, &endless, 1000), by(&["alpha"], None));
}
