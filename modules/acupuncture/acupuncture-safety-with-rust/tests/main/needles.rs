use acupuncture_safety::needles::{Needles, Place, needles};

fn of(places: &[(&str, Option<u32>, Option<u32>)]) -> Needles {
    let list: Vec<Place> = places
        .iter()
        .map(|(name, put_in, taken_out)| Place {
            name: (*name).into(),
            put_in: *put_in,
            taken_out: *taken_out,
        })
        .collect();
    needles(Some(&list))
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn still(places: &[&str], not_known: &[&str]) -> Needles {
    Needles::StillIn {
        places: names(places),
        not_known: names(not_known),
    }
}

fn unknown(list: &[&str]) -> Needles {
    Needles::Unknown {
        not_known: names(list),
    }
}

#[test]
fn all_out_needs_the_same_number_at_every_place() {
    assert_eq!(
        of(&[("hand", Some(2), Some(2)), ("back", Some(5), Some(5))]),
        Needles::AllOut
    );
    assert_eq!(
        of(&[("hand", Some(2), Some(1)), ("back", Some(5), Some(5))]),
        still(&["hand"], &[])
    );
}

#[test]
fn one_too_many_here_does_not_make_up_for_one_too_few_there() {
    let list = [("hand", Some(2), Some(3)), ("back", Some(5), Some(4))];
    assert_eq!(of(&list), still(&["back"], &["hand"]));
    assert_eq!(of(&list[..1]), unknown(&["hand"]));
}

#[test]
fn a_place_that_nobody_counted_is_not_all_out() {
    for (put, out) in [(None, Some(1)), (Some(1), None), (None, None)] {
        assert_eq!(
            of(&[("hand", put, out), ("back", Some(1), Some(1))]),
            unknown(&["hand"])
        );
    }
    assert_eq!(of(&[("?", Some(1), Some(1))]), unknown(&["?"]));
    assert_eq!(of(&[("?", Some(1), Some(0))]), still(&["?"], &[]));
    assert_eq!(of(&[]), unknown(&[]));
    assert_eq!(needles(None), unknown(&[]));
}

#[test]
fn it_round_trips_through_json() {
    let answer = of(&[("hand", Some(2), Some(1)), ("back", None, None)]);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Needles>(&json).unwrap(), answer);
}
