use dermatology_safety::site::{Against, Confirming, Patient, Place, Side, Site, confirm};

fn place(body_site: &str, side: Option<Side>) -> Place {
    Place {
        body_site: body_site.into(),
        side,
    }
}

fn how(photograph: Option<&str>, compared_by: Option<&str>, patient: Patient) -> Confirming {
    Confirming {
        photograph: photograph.map(Into::into),
        compared_by: compared_by.map(Into::into),
        patient,
    }
}

fn arm() -> Place {
    place("arm", Some(Side::Left))
}

fn good() -> Confirming {
    how(Some("p1"), Some("ann"), Patient::Agrees)
}

fn not(against: &[Against]) -> Site {
    Site::NotConfirmed {
        against: against.to_vec(),
    }
}

#[test]
fn a_place_is_confirmed_when_all_agree() {
    assert_eq!(confirm(&arm(), &arm(), &good()), Site::Confirmed);
    let here = place(" Arm ", Some(Side::Left));
    let cannot = how(Some("p1"), Some("ann"), Patient::CannotSay);
    assert_eq!(confirm(&arm(), &here, &cannot), Site::Confirmed);
}

#[test]
fn each_thing_against_a_place_is_told() {
    let here = |body_site: &str, side| confirm(&arm(), &place(body_site, side), &good());
    assert_eq!(here("leg", Some(Side::Left)), not(&[Against::BodySite]));
    assert_eq!(here("arm", Some(Side::Right)), not(&[Against::Side]));
    assert_eq!(here("arm", None), not(&[Against::SideNotWritten]));
    let done = |h: &Confirming| confirm(&arm(), &arm(), h);
    let agrees = Patient::Agrees;
    for none in [None, Some("unknown")] {
        assert_eq!(
            done(&how(none, Some("ann"), agrees)),
            not(&[Against::NoPhotograph])
        );
        assert_eq!(
            done(&how(Some("p1"), none, agrees)),
            not(&[Against::NobodyCompared])
        );
    }
    let ask = |p| done(&how(Some("p1"), Some("ann"), p));
    assert_eq!(ask(Patient::Disagrees), not(&[Against::PatientDisagrees]));
    assert_eq!(ask(Patient::NotAsked), not(&[Against::PatientNotAsked]));
}

#[test]
fn every_reason_is_told_not_only_the_first() {
    let nowhere = place("unknown", None);
    assert_eq!(
        confirm(&nowhere, &nowhere, &how(None, None, Patient::Disagrees)),
        not(&[
            Against::BodySite,
            Against::SideNotWritten,
            Against::NoPhotograph,
            Against::PatientDisagrees,
        ])
    );
}
