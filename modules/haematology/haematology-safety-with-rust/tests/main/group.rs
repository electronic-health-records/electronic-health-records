use haematology_safety::group::{Apart, Group, Sample, group};

const RULE: Apart = Apart {
    least_seconds: 60,
    by_two_people: true,
};

fn sample(id: &str, by: &str, at: i64, found: &str) -> Sample {
    Sample {
        id: id.into(),
        patient_id: "p1".into(),
        taken_by: by.into(),
        taken_unix: at,
        group: Some(found.into()),
    }
}

fn of(samples: &[Sample]) -> Group {
    group("p1", samples, RULE)
}

fn confirmed() -> Group {
    Group::Confirmed { group: "X".into() }
}

fn not_confirmed() -> Group {
    Group::NotConfirmed { group: "X".into() }
}

#[test]
fn two_samples_taken_apart_confirm() {
    assert_eq!(
        of(&[sample("1", "ann", 0, "X"), sample("2", "bo", 60, " X ")]),
        confirmed()
    );
    assert_eq!(
        of(&[sample("2", "bo", 60, "X"), sample("1", "ann", 0, "X")]),
        confirmed()
    );
}

#[test]
fn one_sample_confirms_nothing() {
    assert_eq!(of(&[sample("1", "ann", 0, "X")]), not_confirmed());
    let one = sample("1", "ann", 0, "X");
    assert_eq!(of(&[one, sample("1", "bo", 60, "X")]), not_confirmed());
}

#[test]
fn samples_taken_together_confirm_nothing() {
    assert_eq!(
        of(&[sample("1", "ann", 0, "X"), sample("2", "bo", 59, "X")]),
        not_confirmed()
    );
    for by in ["ann", " "] {
        let pair = [sample("1", "ann", 0, "X"), sample("2", by, 60, "X")];
        assert_eq!(of(&pair), not_confirmed());
        let one_person = Apart {
            by_two_people: false,
            ..RULE
        };
        assert_eq!(group("p1", &pair, one_person), confirmed());
    }
    assert_eq!(
        of(&[sample("1", " ", 0, "X"), sample("2", "bo", 60, "X")]),
        not_confirmed()
    );
}

#[test]
fn one_difference_is_a_conflict() {
    let samples = [
        sample("1", "ann", 0, "X"),
        sample("2", "bo", 60, "X"),
        sample("3", "cy", 120, "Y"),
    ];
    assert_eq!(of(&samples), Group::Conflict);
}

#[test]
fn what_cannot_be_used_is_unknown() {
    let is_unknown = |g: Group| matches!(g, Group::Unknown { .. });
    assert!(is_unknown(of(&[])));
    assert!(is_unknown(of(&[sample("1", "ann", 0, " ")])));
    assert!(is_unknown(of(&[Sample {
        group: None,
        ..sample("1", "ann", 0, "X")
    }])));
    let other = Sample {
        patient_id: "p2".into(),
        ..sample("2", "bo", 60, "X")
    };
    assert!(is_unknown(of(&[sample("1", "ann", 0, "X"), other])));
    assert!(is_unknown(of(&[sample(" ", "ann", 0, "X")])));
    assert!(is_unknown(group(" ", &[], RULE)));
    let no_time = Apart {
        least_seconds: 0,
        ..RULE
    };
    assert!(is_unknown(group(
        "p1",
        &[sample("1", "ann", 0, "X")],
        no_time
    )));
}

#[test]
fn it_round_trips_through_json() {
    let json = serde_json::to_string(&confirmed()).unwrap();
    assert_eq!(serde_json::from_str::<Group>(&json).unwrap(), confirmed());
}

#[test]
fn a_word_for_nobody_or_nothing_confirms_nothing() {
    for word in ["unknown", "N/A", "Not known", "?"] {
        // Two people whom nobody has identified are not one patient.
        let of_nobody = |id, by, at| Sample {
            patient_id: word.into(),
            ..sample(id, by, at, "X")
        };
        let two = [of_nobody("1", "ann", 0), of_nobody("2", "bo", 60)];
        assert!(
            matches!(group(word, &two, RULE), Group::Unknown { .. }),
            "{word}"
        );
        let no_id = [sample("1", "ann", 0, "X"), sample(word, "bo", 60, "X")];
        assert!(matches!(of(&no_id), Group::Unknown { .. }), "{word}");
        let not_said = [sample("1", "ann", 0, "X"), sample("2", word, 60, "X")];
        assert_eq!(of(&not_said), not_confirmed(), "{word}");
        let no_group = [sample("1", "ann", 0, word), sample("2", "bo", 60, word)];
        assert!(matches!(of(&no_group), Group::Unknown { .. }), "{word}");
    }
}

#[test]
fn capitals_and_spaces_do_not_make_one_person_two_or_one_sample_two() {
    let one_person = [
        sample("1", "Ann Lee", 0, "X"),
        sample("2", "ann  lee", 60, "X"),
    ];
    assert_eq!(of(&one_person), not_confirmed());
    let one_sample = [sample("s1", "ann", 0, "X"), sample("S1", "bo", 60, "X")];
    assert_eq!(of(&one_sample), not_confirmed());
}
