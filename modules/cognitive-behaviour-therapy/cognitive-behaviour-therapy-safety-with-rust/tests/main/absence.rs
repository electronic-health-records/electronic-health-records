use cognitive_behaviour_therapy_safety::absence::{Absence, Appointment, Came, Rule, absence};

// Invented: two in a row.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        missed_in_a_row: 2,
    }
}

// The appointments are at 10, 20, 30 and so on.
fn list(came: &[Came]) -> Vec<Appointment> {
    (1..)
        .zip(came)
        .map(|(n, came)| Appointment {
            at_unix: n * 10,
            came: *came,
        })
        .collect()
}

fn of(came: &[Came]) -> Absence {
    absence(&list(came), None, &rule(), 100)
}

const CONTACT: Absence = Absence::Contact { missed: 2 };

#[test]
fn enough_missed_in_a_row_need_contact() {
    use Came::{No, ServiceCancelled, Yes};
    assert_eq!(of(&[No, No]), CONTACT);
    assert_eq!(of(&[Yes, No, No]), CONTACT);
    assert_eq!(of(&[No, No, No]), Absence::Contact { missed: 3 });
    assert_eq!(of(&[No, Yes, No]), Absence::Fewer);
    assert_eq!(of(&[No, No, Yes]), Absence::Fewer);
    assert_eq!(of(&[]), Absence::Fewer);
    // Whatever order they come in.
    let mut turned = list(&[Yes, No, No]);
    turned.reverse();
    assert_eq!(absence(&turned, None, &rule(), 100), CONTACT);
    // One that the service cancelled neither counts nor breaks the row.
    assert_eq!(of(&[No, ServiceCancelled, No]), CONTACT);
    assert_eq!(of(&[ServiceCancelled, No]), Absence::Fewer);
}

#[test]
fn an_appointment_that_nobody_wrote_up_may_be_missed() {
    use Came::{No, NotKnown, Yes};
    assert_eq!(of(&[No, NotKnown]), Absence::Unknown);
    assert_eq!(of(&[NotKnown, No]), Absence::Unknown);
    assert_eq!(of(&[No, NotKnown, No]), Absence::Unknown);
    assert_eq!(of(&[Yes, NotKnown]), Absence::Fewer);
    assert_eq!(of(&[NotKnown, No, No]), CONTACT);
}

#[test]
fn speaking_to_them_starts_the_count_again() {
    let missed = list(&[Came::No, Came::No]);
    let of = |spoken| absence(&missed, spoken, &rule(), 100);
    assert_eq!(of(Some(9)), CONTACT);
    assert_eq!(of(Some(10)), Absence::Fewer);
    // One in the future has not happened.
    assert_eq!(of(Some(101)), CONTACT);
}

#[test]
fn a_later_appointment_or_a_rule_without_a_source_does_not_count() {
    let missed = list(&[Came::No, Came::No]);
    assert_eq!(absence(&missed, None, &rule(), 20), CONTACT);
    assert_eq!(absence(&missed, None, &rule(), 19), Absence::Fewer);
    for bad in [
        Rule {
            source: "tbc".into(),
            ..rule()
        },
        Rule {
            missed_in_a_row: 0,
            ..rule()
        },
    ] {
        assert_eq!(absence(&missed, None, &bad, 100), Absence::Unknown);
    }
}

/// Two outcomes written for one time cannot both be right, and the answer must not depend on which comes first.
#[test]
fn two_outcomes_at_one_time_are_not_known_whatever_their_order() {
    let at = |came| Appointment { at_unix: 20, came };
    let one = Rule {
        missed_in_a_row: 1,
        ..rule()
    };
    for pair in [[at(Came::No), at(Came::Yes)], [at(Came::Yes), at(Came::No)]] {
        assert_eq!(
            absence(&pair, None, &one, 100),
            Absence::Unknown,
            "{pair:?}"
        );
    }
    // One written twice alike is one appointment.
    assert_eq!(
        absence(&[at(Came::No), at(Came::No)], None, &rule(), 100),
        Absence::Fewer
    );
}
