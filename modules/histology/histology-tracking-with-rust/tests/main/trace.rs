use histology_tracking::trace::{Kind, Origin, Part, origin, problems};

fn part(id: &str, kind: Kind, from: Option<&str>) -> Part {
    Part {
        id: id.into(),
        case_id: "case-1".into(),
        kind,
        made_from: from.map(Into::into),
    }
}

fn whole() -> Vec<Part> {
    vec![
        part("A", Kind::Specimen, None),
        part("A1", Kind::Block, Some("A")),
        part("A1-1", Kind::Slide, Some("A1")),
        part("A-smear", Kind::Slide, Some("A")),
    ]
}

fn from_a() -> Origin {
    Origin::Specimen { id: "A".into() }
}

fn unknown(parts: &[Part], id: &str) -> bool {
    matches!(origin(parts, id), Origin::Unknown { .. })
}

#[test]
fn every_part_leads_back_to_its_specimen() {
    assert!(problems(&whole()).is_empty());
    for id in ["A", "A1", "A1-1", "A-smear"] {
        assert_eq!(origin(&whole(), id), from_a(), "{id}");
    }
    assert!(unknown(&whole(), "B"));
}

#[test]
fn a_part_of_another_case_has_no_origin() {
    let mut parts = whole();
    parts[1].case_id = "case-2".into();
    assert!(unknown(&parts, "A1-1"));
    assert!(unknown(&parts, "A1"));
    assert_eq!(origin(&parts, "A-smear"), from_a());
    assert_eq!(problems(&parts).len(), 2);
}

#[test]
fn an_identifier_used_twice_has_no_origin() {
    let mut parts = whole();
    parts.push(part("A1", Kind::Block, Some("A")));
    assert!(unknown(&parts, "A1"));
    assert!(unknown(&parts, "A1-1"));
    assert_eq!(problems(&parts).len(), 3);
}

#[test]
fn a_missing_or_unnamed_parent_has_no_origin() {
    for from in [None, Some("Z")] {
        for kind in [Kind::Block, Kind::Slide] {
            assert!(unknown(&[part("X", kind, from)], "X"), "{kind:?} {from:?}");
        }
    }
}

#[test]
fn only_the_right_kind_is_a_parent() {
    let mut parts = whole();
    parts.push(part("bad-1", Kind::Block, Some("A1")));
    parts.push(part("bad-2", Kind::Slide, Some("A1-1")));
    parts.push(part("bad-3", Kind::Specimen, Some("A")));
    parts.push(part("bad-4", Kind::Block, Some("bad-4")));
    for id in ["bad-1", "bad-2", "bad-3", "bad-4"] {
        assert!(unknown(&parts, id), "{id}");
    }
    assert_eq!(problems(&parts).len(), 4);
}

#[test]
fn a_blank_identifier_or_case_is_a_problem() {
    let mut nameless = part(" ", Kind::Specimen, None);
    assert!(unknown(&[nameless.clone()], " "));
    nameless.id = "B".into();
    nameless.case_id = String::new();
    assert!(unknown(&[nameless], "B"));
}

#[test]
fn it_round_trips_through_json() {
    let json = serde_json::to_string(&whole()).unwrap();
    assert_eq!(serde_json::from_str::<Vec<Part>>(&json).unwrap(), whole());
}

#[test]
fn a_word_for_no_case_or_no_identifier_has_no_origin() {
    for word in ["unknown", "N/A", "-"] {
        let mut parts = whole();
        for p in &mut parts {
            p.case_id = word.into();
        }
        assert!(unknown(&parts, "A1-1"), "{word}");
        assert!(unknown(&[part(word, Kind::Specimen, None)], word), "{word}");
    }
}
