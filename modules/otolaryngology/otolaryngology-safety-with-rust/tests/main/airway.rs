use otolaryngology_safety::airway::{Breathes, Entry, Way, breathes};

fn entry(at_unix: i64, by: &str, way: Way) -> Entry {
    Entry {
        at_unix,
        by: by.into(),
        way,
    }
}

const ONLY: Breathes = Breathes::OnlyNeck { conflict: false };
const CONFLICT: Breathes = Breathes::OnlyNeck { conflict: true };

#[test]
fn the_latest_entry_counts() {
    let (none, both) = (
        entry(100, "ann", Way::NoOpening),
        entry(200, "ann", Way::NeckAndMouth),
    );
    assert_eq!(
        breathes(std::slice::from_ref(&none)),
        Breathes::MouthAndNose
    );
    assert_eq!(
        breathes(&[both.clone(), none.clone()]),
        Breathes::NeckAndMouth
    );
    let closed = entry(300, "bob", Way::NoOpening);
    assert_eq!(breathes(&[none, both, closed]), Breathes::MouthAndNose);
}

#[test]
fn the_only_way_is_told_whatever_is_recorded_later() {
    let only = entry(200, "ann", Way::OnlyNeck);
    let with = |at, way| breathes(&[only.clone(), entry(at, "bob", way)]);
    assert_eq!(with(300, Way::OnlyNeck), ONLY);
    assert_eq!(with(199, Way::NoOpening), ONLY);
    assert_eq!(with(200, Way::NoOpening), CONFLICT);
    assert_eq!(with(300, Way::NeckAndMouth), CONFLICT);
    // Somebody looked, and recorded it again.
    let again = [
        only,
        entry(300, "bob", Way::NoOpening),
        entry(400, "cat", Way::OnlyNeck),
    ];
    assert_eq!(breathes(&again), ONLY);
}

#[test]
fn what_nobody_recorded_is_unknown() {
    assert_eq!(breathes(&[]), Breathes::Unknown);
    assert_eq!(
        breathes(&[entry(100, "unknown", Way::NoOpening)]),
        Breathes::Unknown
    );
    let differ = [
        entry(100, "ann", Way::NoOpening),
        entry(100, "bob", Way::NeckAndMouth),
    ];
    assert_eq!(breathes(&differ), Breathes::Unknown);
}

/// OTO-1: an "only way" that nobody put a name to is not enough to tell, and too much to read past.
#[test]
fn an_unnamed_only_way_is_never_read_past() {
    let unnamed = entry(200, "unknown", Way::OnlyNeck);
    for later in [Way::NoOpening, Way::NeckAndMouth] {
        for at in [100, 300] {
            let list = [unnamed.clone(), entry(at, "ann", later)];
            assert_eq!(breathes(&list), Breathes::Unknown, "{later:?} {at}");
        }
    }
    // A named person who recorded the same makes it told.
    assert_eq!(breathes(&[unnamed, entry(100, "ann", Way::OnlyNeck)]), ONLY);
}
