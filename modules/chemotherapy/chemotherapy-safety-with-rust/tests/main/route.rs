use chemotherapy_safety::route::{Route, Row, Table, route};

fn row(medicine: &str, ways: &[&str]) -> Row {
    Row {
        medicine: medicine.into(),
        ways: ways.iter().map(|w| (*w).to_string()).collect(),
    }
}

fn table(rows: &[Row]) -> Table {
    Table {
        source: "test".into(),
        rows: rows.to_vec(),
    }
}

fn never(ways: &[&str]) -> Route {
    Route::Never {
        listed: ways.iter().map(|w| (*w).to_string()).collect(),
    }
}

#[test]
fn a_way_that_the_table_does_not_list_is_never() {
    let t = table(&[row("alpha", &["vein"]), row("beta", &["spine", "vein"])]);
    assert_eq!(route("Alpha", " VEIN ", &t), Route::Listed);
    assert_eq!(route("alpha", "spine", &t), never(&["vein"]));
    assert_eq!(route("beta", "spine", &t), Route::Listed);
    assert_eq!(route("beta", "mouth", &t), never(&["spine", "vein"]));
}

#[test]
fn two_rows_that_differ_allow_only_what_both_list() {
    let t = table(&[
        row("alpha", &["vein", "Mouth", "mouth"]),
        row("ALPHA", &["mouth", "skin"]),
    ]);
    assert_eq!(route("alpha", "mouth", &t), Route::Listed);
    assert_eq!(route("alpha", "vein", &t), never(&["Mouth"]));
    let none = table(&[row("alpha", &["vein"]), row("alpha", &["mouth"])]);
    assert_eq!(route("alpha", "vein", &none), never(&[]));
}

#[test]
fn a_medicine_that_the_table_does_not_hold_is_unknown() {
    let t = table(&[
        row("alpha", &["vein"]),
        row("empty", &[]),
        row("poor", &["vein", "?"]),
    ]);
    for (medicine, way) in [
        ("beta", "vein"),
        ("", "vein"),
        ("alpha", "unknown"),
        ("empty", "vein"),
        ("poor", "vein"),
    ] {
        assert_eq!(route(medicine, way, &t), Route::Unknown, "{medicine} {way}");
    }
    let no_source = Table {
        source: "tbd".into(),
        ..t
    };
    assert_eq!(route("alpha", "vein", &no_source), Route::Unknown);
}

#[test]
fn it_round_trips_through_json() {
    let answer = route("alpha", "spine", &table(&[row("alpha", &["vein"])]));
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Route>(&json).unwrap(), answer);
}
