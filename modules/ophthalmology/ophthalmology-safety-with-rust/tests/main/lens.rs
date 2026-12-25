use ophthalmology_safety::acuity::Eye;
use ophthalmology_safety::lens::{Difference, InHand, Lens, Plan, check};

fn plan() -> Plan {
    Plan {
        patient: "p1".into(),
        eye: Some(Eye::Left),
        model: "M-1".into(),
        power_hundredths: 2150,
        checked_by: "ann".into(),
    }
}

fn hand() -> InHand {
    InHand {
        patient: "p1".into(),
        eye: Some(Eye::Left),
        model: " M-1 ".into(),
        power_hundredths: 2150,
        expires_unix: Some(101),
    }
}

fn stop(differences: &[Difference]) -> Lens {
    Lens::Stop {
        differences: differences.to_vec(),
    }
}

fn with(change: impl Fn(&mut InHand)) -> Lens {
    let mut h = hand();
    change(&mut h);
    check(&plan(), &h, 100)
}

#[test]
fn a_lens_as_planned_is_told() {
    assert_eq!(with(|_| {}), Lens::AsPlanned);
}

#[test]
fn each_difference_is_told() {
    assert_eq!(
        with(|h| h.patient = "p2".into()),
        stop(&[Difference::Patient])
    );
    assert_eq!(with(|h| h.eye = Some(Eye::Right)), stop(&[Difference::Eye]));
    assert_eq!(with(|h| h.eye = None), stop(&[Difference::Eye]));
    assert_eq!(with(|h| h.model = "M-2".into()), stop(&[Difference::Model]));
    assert_eq!(
        with(|h| h.power_hundredths = 2151),
        stop(&[Difference::Power])
    );
    assert_eq!(
        with(|h| h.expires_unix = Some(100)),
        stop(&[Difference::Expired])
    );
    assert_eq!(
        with(|h| h.expires_unix = None),
        stop(&[Difference::Expired])
    );
}

#[test]
fn what_nobody_wrote_is_a_difference_and_every_one_is_told() {
    let p = Plan {
        patient: "unknown".into(),
        eye: None,
        model: "N/A".into(),
        checked_by: "?".into(),
        ..plan()
    };
    let h = InHand {
        patient: "unknown".into(),
        eye: None,
        model: "N/A".into(),
        ..hand()
    };
    assert_eq!(
        check(&p, &h, 100),
        stop(&[
            Difference::Patient,
            Difference::Eye,
            Difference::Model,
            Difference::PlanNotChecked,
        ])
    );
}
