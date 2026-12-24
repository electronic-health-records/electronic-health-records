use gerontology_assessment::deficits::{Share, share};

#[test]
fn a_list_answered_in_full_has_no_range() {
    let s = share(&[Some(1.0), Some(0.0), Some(0.5), Some(0.5)], 4).unwrap();
    assert_eq!(
        s,
        Share {
            share: 0.5,
            lowest: 0.5,
            highest: 0.5,
            answered: 4,
            items: 4
        }
    );
}

#[test]
fn a_blank_is_not_a_zero() {
    let s = share(&[Some(1.0), Some(0.0), None, None], 1).unwrap();
    assert_eq!(
        s,
        Share {
            share: 0.5,
            lowest: 0.25,
            highest: 0.75,
            answered: 2,
            items: 4
        }
    );
}

#[test]
fn too_few_answers_give_no_share() {
    let answers = [Some(0.0), Some(0.0), None];
    assert!(share(&answers, 2).is_ok());
    assert!(share(&answers, 3).is_err());
    assert!(share(&[None, None], 0).is_err());
    assert!(share(&[], 0).is_err());
}

#[test]
fn an_answer_out_of_range_gives_no_share() {
    for bad in [-0.01, 1.01, f64::NAN, f64::INFINITY] {
        assert!(share(&[Some(bad), Some(0.0)], 1).is_err(), "{bad}");
    }
}

#[test]
fn it_round_trips_through_json() {
    let s = share(&[Some(1.0), None], 1).unwrap();
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<Share>(&json).unwrap(), s);
}
