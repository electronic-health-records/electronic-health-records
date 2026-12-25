use histology_tracking::receive::{Against, Containers, against};
use std::collections::BTreeMap;

const ONE: Containers = Containers {
    sent: Some(1),
    received: Some(1),
};

fn label(number: &str, site: &str) -> BTreeMap<String, String> {
    [
        ("number".to_string(), number.to_string()),
        ("site".to_string(), site.to_string()),
    ]
    .into()
}

fn compare() -> Vec<String> {
    vec!["number".into(), "site".into()]
}

#[test]
fn a_container_that_says_the_same_is_accepted() {
    assert!(
        against(
            &compare(),
            &label("1", " left arm "),
            &label("1", "left arm"),
            ONE
        )
        .is_empty()
    );
}

#[test]
fn a_difference_is_named() {
    let found = against(
        &compare(),
        &label("1", "left arm"),
        &label("1", "right arm"),
        ONE,
    );
    assert_eq!(
        found,
        [Against::Differs {
            what: "site".into()
        }]
    );
}

#[test]
fn a_blank_is_not_a_match() {
    let blank = [Against::Blank {
        what: "site".into(),
    }];
    assert_eq!(
        against(&compare(), &label("1", " "), &label("1", " "), ONE),
        blank
    );
    assert_eq!(
        against(&compare(), &label("1", ""), &label("1", "arm"), ONE),
        blank
    );
    let mut none = label("1", "arm");
    none.remove("site");
    assert_eq!(against(&compare(), &label("1", "arm"), &none, ONE), blank);
}

#[test]
fn comparing_nothing_accepts_nothing() {
    assert_eq!(
        against(&[], &label("1", "a"), &label("1", "a"), ONE),
        [Against::NothingCompared]
    );
}

#[test]
fn the_number_of_containers() {
    let with = |sent, received| {
        against(
            &compare(),
            &label("1", "a"),
            &label("1", "a"),
            Containers { sent, received },
        )
    };
    assert!(with(Some(2), Some(2)).is_empty());
    assert_eq!(
        with(Some(2), Some(1)),
        [Against::NumberDiffers {
            sent: 2,
            received: 1
        }]
    );
    assert_eq!(
        with(Some(1), Some(2)),
        [Against::NumberDiffers {
            sent: 1,
            received: 2
        }]
    );
    assert_eq!(
        with(Some(0), Some(0)),
        [Against::NumberDiffers {
            sent: 0,
            received: 0
        }]
    );
    assert_eq!(with(None, Some(1)), [Against::NumberNotKnown]);
    assert_eq!(with(Some(1), None), [Against::NumberNotKnown]);
}

#[test]
fn the_same_word_for_nothing_on_both_is_not_a_match() {
    for word in ["unknown", "N/A", "Not recorded", "-"] {
        let found = against(
            &compare(),
            &label(word, "left arm"),
            &label(word, "left arm"),
            ONE,
        );
        let number = Against::Blank {
            what: "number".into(),
        };
        assert_eq!(found, [number], "{word}");
    }
}
