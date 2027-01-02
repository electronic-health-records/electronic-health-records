use vaccination_safety::vial::{ColdChain, Opened, Use, Vial, check, cold_chain};

const NOW: i64 = 1_000_000;

fn vial() -> Vial {
    Vial {
        batch: Some("B1".into()),
        expires_unix: Some(NOW + 1),
        cold_chain: ColdChain::Kept,
        opened: Opened::At(NOW - 99),
        use_within_seconds: Some(100),
    }
}

fn withdrawn() -> Vec<String> {
    vec!["B9".into()]
}

fn with(change: impl Fn(&mut Vial)) -> Use {
    let mut v = vial();
    change(&mut v);
    check(&v, Some(&withdrawn()), NOW)
}

fn refused(u: &Use) -> bool {
    matches!(u, Use::DoNotUse { reasons } if reasons.len() == 1)
}

fn unknown(u: &Use) -> bool {
    matches!(u, Use::Unknown { reasons } if reasons.len() == 1)
}

#[test]
fn a_vial_with_everything_recorded_and_nothing_wrong_is_usable() {
    assert_eq!(with(|_| {}), Use::Usable);
    // Unopened, how long it lasts once opened does not matter.
    let closed = with(|v| {
        v.opened = Opened::No;
        v.use_within_seconds = None;
    });
    assert_eq!(closed, Use::Usable);
    assert_eq!(check(&vial(), Some(&[]), NOW), Use::Usable);
}

#[test]
fn an_expired_vial_is_refused_from_the_moment_it_expires() {
    assert!(refused(&with(|v| v.expires_unix = Some(NOW))));
    assert!(refused(&with(|v| v.expires_unix = Some(NOW - 1))));
}

#[test]
fn a_vial_open_too_long_is_refused_at_the_edge() {
    assert!(refused(&with(|v| v.opened = Opened::At(NOW - 100))));
    assert!(refused(&with(|v| v.opened = Opened::At(i64::MIN))));
}

#[test]
fn a_broken_cold_chain_is_refused() {
    assert!(refused(&with(|v| v.cold_chain = ColdChain::Broken)));
}

#[test]
fn what_is_not_recorded_is_unknown_and_never_usable() {
    assert!(unknown(&with(|v| v.expires_unix = None)));
    assert!(unknown(&with(|v| v.cold_chain = ColdChain::NotRecorded)));
    assert!(unknown(&with(|v| v.opened = Opened::NotRecorded)));
    assert!(unknown(&with(|v| v.opened = Opened::At(NOW + 1))));
    assert!(unknown(&with(|v| v.use_within_seconds = None)));
    assert!(unknown(&with(|v| v.use_within_seconds = Some(0))));
    assert!(unknown(&with(|v| v.batch = None)));
    assert!(unknown(&with(|v| v.batch = Some("  ".into()))));
}

#[test]
fn a_withdrawn_batch_is_refused_whatever_its_case_and_an_unchecked_one_is_unknown() {
    assert!(refused(&with(|v| v.batch = Some(" b9 ".into()))));
    assert!(unknown(&check(&vial(), None, NOW)));
    assert!(unknown(&check(&vial(), Some(&[" ".into()]), NOW)));
}

#[test]
fn a_reason_to_refuse_shows_whatever_is_missing() {
    let u = with(|v| {
        v.cold_chain = ColdChain::Broken;
        v.expires_unix = None;
    });
    assert!(refused(&u));
}

#[test]
fn temperatures_inside_the_range_keep_the_cold_chain_and_none_recorded_is_not_kept() {
    let at = |r| cold_chain(r, 10.0, 20.0);
    assert_eq!(at(Some((10.0, 20.0))), ColdChain::Kept);
    assert_eq!(at(Some((9.9, 15.0))), ColdChain::Broken);
    assert_eq!(at(Some((15.0, 20.1))), ColdChain::Broken);
    assert_eq!(at(None), ColdChain::NotRecorded);
    assert_eq!(at(Some((f64::NAN, 15.0))), ColdChain::NotRecorded);
    assert_eq!(at(Some((16.0, 15.0))), ColdChain::NotRecorded);
    assert_eq!(
        cold_chain(Some((15.0, 15.0)), 20.0, 10.0),
        ColdChain::NotRecorded
    );
}

#[test]
fn a_vial_opened_this_moment_is_usable() {
    assert_eq!(with(|v| v.opened = Opened::At(NOW)), Use::Usable);
}

#[test]
fn a_word_for_no_batch_is_unknown_and_never_usable() {
    for word in ["unknown", "N/A", "Not recorded", "-"] {
        assert!(unknown(&with(|v| v.batch = Some(word.into()))), "{word}");
        assert!(
            unknown(&check(&vial(), Some(&[word.into()]), NOW)),
            "{word}"
        );
    }
}

/// VX-5: a withdrawn batch is withdrawn however its number is punctuated.
#[test]
fn a_withdrawn_batch_written_with_other_punctuation_is_refused() {
    for written in ["B 9", "b-9", "B.9"] {
        assert!(
            refused(&with(|v| v.batch = Some(written.into()))),
            "{written}"
        );
    }
}
