use urology_safety::device::{Device, Removed, Standing, standing, still_in};

fn device(id: &str, put_in: Option<i64>, out_by: Option<i64>) -> Device {
    Device {
        id: id.into(),
        what: "stent, left".into(),
        put_in_unix: put_in,
        out_by_unix: out_by,
        removed: None,
    }
}

fn removed(at: i64, by: &str) -> Device {
    Device {
        removed: Some(Removed {
            at_unix: at,
            by: by.into(),
        }),
        ..device("a", Some(100), Some(200))
    }
}

#[test]
fn the_edge_of_the_time() {
    let d = device("a", Some(100), Some(200));
    assert_eq!(standing(&d, 200), Standing::InTime { out_by_unix: 200 });
    assert_eq!(standing(&d, 201), Standing::Overdue { since_unix: 200 });
    assert_eq!(standing(&d, 100), Standing::InTime { out_by_unix: 200 });
}

#[test]
fn a_device_with_no_plan_is_not_in_time() {
    for (put_in, out_by) in [
        (Some(100), None),
        (None, Some(200)),
        (None, None),
        (Some(151), Some(200)),
        (Some(200), Some(200)),
        (Some(150), Some(150)),
    ] {
        assert_eq!(
            standing(&device("a", put_in, out_by), 150),
            Standing::NotPlanned,
            "{put_in:?} {out_by:?}"
        );
    }
    assert_eq!(
        standing(&device("a", None, Some(200)), 201),
        Standing::Overdue { since_unix: 200 }
    );
}

#[test]
fn a_device_is_out_only_when_somebody_recorded_it() {
    assert_eq!(standing(&removed(100, "ann"), 300), Standing::Out);
    assert_eq!(standing(&removed(300, "ann"), 300), Standing::Out);
    for d in [removed(150, " "), removed(99, "ann"), removed(301, "ann")] {
        assert_eq!(
            standing(&d, 300),
            Standing::Overdue { since_unix: 200 },
            "{d:?}"
        );
    }
    let unknown_start = Device {
        put_in_unix: None,
        ..removed(50, "ann")
    };
    assert_eq!(standing(&unknown_start, 300), Standing::Out);
}

#[test]
fn the_list_puts_the_most_pressing_first() {
    let devices = [
        device("in-time-later", Some(100), Some(900)),
        removed(150, "ann"),
        device("in-time", Some(100), Some(800)),
        device("no-plan-b", Some(100), None),
        device("no-plan-a", Some(100), None),
        device("overdue", Some(100), Some(250)),
        device("overdue-longer", Some(100), Some(200)),
    ];
    let ids: Vec<&str> = still_in(&devices, 300)
        .iter()
        .map(|(_, d)| d.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "overdue-longer",
            "overdue",
            "no-plan-a",
            "no-plan-b",
            "in-time",
            "in-time-later"
        ]
    );
}

#[test]
fn it_round_trips_through_json() {
    let d = removed(150, "ann");
    let json = serde_json::to_string(&d).unwrap();
    assert_eq!(serde_json::from_str::<Device>(&json).unwrap(), d);
}

#[test]
fn a_word_for_nothing_took_no_device_out() {
    assert_eq!(
        standing(&removed(150, "unknown"), 300),
        Standing::Overdue { since_unix: 200 }
    );
}
