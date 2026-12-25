use gastroenterology_safety::examination::{Examination, Missing, Reached, Reading, View, read};

fn of(reached: Reached, view: View, found: Option<&[&str]>) -> Reading {
    read(&Examination {
        reached,
        view,
        found: found.map(|f| f.iter().map(ToString::to_string).collect()),
    })
}

fn part() -> Reached {
    Reached::PartWay { to: "bend".into() }
}

fn seen(missing: &[Missing]) -> Reading {
    Reading::NothingInWhatWasSeen {
        missing: missing.to_vec(),
    }
}

#[test]
fn nothing_found_needs_the_whole_and_a_clear_view() {
    let nothing = |reached, view| of(reached, view, Some(&[]));
    assert_eq!(nothing(Reached::Whole, View::Clear), Reading::NothingFound);
    assert_eq!(
        nothing(part(), View::Clear),
        seen(&[Missing::StoppedPartWay])
    );
    assert_eq!(
        nothing(Reached::NotWritten, View::Clear),
        seen(&[Missing::ReachNotWritten])
    );
    assert_eq!(
        nothing(Reached::Whole, View::Poor),
        seen(&[Missing::PoorView])
    );
    assert_eq!(
        nothing(part(), View::NotWritten),
        seen(&[Missing::StoppedPartWay, Missing::ViewNotWritten])
    );
}

#[test]
fn what_was_found_is_told_with_what_was_missing() {
    let found = |missing: &[Missing]| Reading::Found {
        what: vec!["polyp".into()],
        missing: missing.to_vec(),
    };
    assert_eq!(
        of(Reached::Whole, View::Clear, Some(&["polyp"])),
        found(&[])
    );
    assert_eq!(
        of(Reached::Whole, View::Poor, Some(&["polyp"])),
        found(&[Missing::PoorView])
    );
}

#[test]
fn findings_that_nobody_wrote_are_unknown() {
    assert_eq!(of(Reached::Whole, View::Clear, None), Reading::Unknown);
    let words = of(Reached::Whole, View::Clear, Some(&["unknown", " "]));
    assert_eq!(words, Reading::Unknown);
}
