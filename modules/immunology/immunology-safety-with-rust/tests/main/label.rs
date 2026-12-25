use immunology_safety::label::{Label, Reaction, Removal, Standing, standing};

fn label(reactions: &[Option<i64>], removal: Option<Removal>) -> Label {
    Label {
        substance: "alpha".into(),
        reactions: reactions
            .iter()
            .map(|at_unix| Reaction {
                at_unix: *at_unix,
                what: "rash".into(),
            })
            .collect(),
        removal,
    }
}

fn removal(at_unix: i64, by: &str, grounds: &str) -> Option<Removal> {
    Some(Removal {
        at_unix,
        by: by.into(),
        grounds: grounds.into(),
    })
}

#[test]
fn a_label_stands_until_a_named_person_removes_it_with_grounds() {
    let of = |removal| standing(&label(&[Some(100)], removal), 300);
    assert_eq!(of(None), Standing::Stands);
    assert_eq!(of(removal(300, "ann", "test")), Standing::Removed);
    for bad in [
        removal(301, "ann", "test"),
        removal(200, "unknown", "test"),
        removal(200, "ann", "N/A"),
        removal(200, "ann", " "),
    ] {
        assert_eq!(of(bad), Standing::StandsRemovalNotUsable);
    }
}

#[test]
fn a_reaction_since_brings_the_label_back() {
    let of =
        |reactions: &[Option<i64>]| standing(&label(reactions, removal(200, "ann", "test")), 300);
    assert_eq!(of(&[]), Standing::Removed);
    assert_eq!(of(&[Some(100), Some(199)]), Standing::Removed);
    assert_eq!(of(&[Some(100), Some(200)]), Standing::StandsAfterReaction);
    assert_eq!(of(&[Some(250), Some(100)]), Standing::StandsAfterReaction);
    assert_eq!(of(&[Some(100), None]), Standing::StandsAfterReaction);
}
