use respiratory_therapy_safety::cylinder::{Cylinder, Lasts, lasts};

fn of(litres: f64, flow: f64, journey: f64, spare: f64) -> Lasts {
    let cylinder = Cylinder {
        litres: Some(litres),
        litres_a_minute: Some(flow),
    };
    lasts(&cylinder, journey, spare)
}

// Invented: 100 litres at 4 a minute last 25 minutes.
#[test]
fn it_has_to_last_the_journey_and_the_time_to_spare() {
    assert_eq!(
        of(100.0, 4.0, 20.0, 5.0),
        Lasts::LongEnough { minutes: 25.0 }
    );
    assert_eq!(of(100.0, 4.0, 20.0, 5.1), Lasts::TooShort { minutes: 25.0 });
    assert_eq!(
        of(100.0, 4.0, 25.0, 0.0),
        Lasts::LongEnough { minutes: 25.0 }
    );
    assert_eq!(of(0.0, 4.0, 1.0, 0.0), Lasts::TooShort { minutes: 0.0 });
}

#[test]
fn a_gauge_or_a_flow_that_nobody_read_is_unknown() {
    for cylinder in [
        Cylinder {
            litres: None,
            litres_a_minute: Some(4.0),
        },
        Cylinder {
            litres: Some(100.0),
            litres_a_minute: None,
        },
    ] {
        assert_eq!(lasts(&cylinder, 1.0, 0.0), Lasts::Unknown);
    }
}

#[test]
fn a_number_that_cannot_be_right_is_unknown() {
    for (litres, flow, journey, spare) in [
        (-1.0, 4.0, 1.0, 0.0),
        (f64::NAN, 4.0, 1.0, 0.0),
        (f64::INFINITY, 4.0, 1.0, 0.0),
        (100.0, 0.0, 1.0, 0.0),
        (100.0, -4.0, 1.0, 0.0),
        (100.0, f64::NAN, 1.0, 0.0),
        (100.0, 4.0, 0.0, 0.0),
        (100.0, 4.0, 1.0, -0.5),
        (100.0, 4.0, f64::INFINITY, 0.0),
        (100.0, 4.0, 1.0, f64::NAN),
        (100.0, f64::MIN_POSITIVE / 4.0, 1.0, 0.0),
    ] {
        assert_eq!(
            of(litres, flow, journey, spare),
            Lasts::Unknown,
            "{litres} {flow} {journey} {spare}"
        );
    }
}
