use geriatrics_safety::burden::{Burden, Points, Table, Taken, burden};

fn points(medicine: &str, points: u32) -> Points {
    Points {
        medicine: medicine.into(),
        points,
    }
}

// Invented: somebody should look from 3 points.
fn table() -> Table {
    Table {
        source: "test".into(),
        medicines: vec![points("alpha", 1), points("beta", 2), points("nought", 0)],
        many_from: 3,
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

fn of(list: &[&str]) -> Burden {
    burden(&Taken::These(names(list)), &table())
}

fn many(at_least: u64, not_in_table: &[&str]) -> Burden {
    Burden::Many {
        at_least,
        not_in_table: names(not_in_table),
    }
}

fn unknown(at_least: Option<u64>, not_in_table: &[&str]) -> Burden {
    Burden::Unknown {
        at_least,
        not_in_table: names(not_in_table),
    }
}

#[test]
fn points_are_added_up() {
    assert_eq!(of(&["alpha", "nought"]), Burden::Fewer { points: 1 });
    assert_eq!(of(&["beta"]), Burden::Fewer { points: 2 });
    assert_eq!(of(&[" Alpha ", "beta"]), many(3, &[]));
}

#[test]
fn a_medicine_that_the_table_does_not_hold_is_never_nought() {
    assert_eq!(of(&["alpha", "gamma"]), unknown(Some(1), &["gamma"]));
    assert_eq!(of(&["alpha", "beta", "gamma"]), many(3, &["gamma"]));
    for word in ["", "unknown"] {
        assert_eq!(of(&["alpha", word]), unknown(Some(1), &[word]));
    }
    // Nor does a word for nothing in the table match one in the list.
    let t = Table {
        medicines: vec![points("unknown", 1)],
        ..table()
    };
    let taken = Taken::These(names(&["unknown"]));
    assert_eq!(burden(&taken, &t), unknown(Some(0), &["unknown"]));
}

#[test]
fn a_medicine_counts_once_and_with_its_higher_points() {
    assert_eq!(of(&["beta", "Beta"]), Burden::Fewer { points: 2 });
    let t = Table {
        medicines: vec![points("alpha", 1), points("Alpha", 3), points("alpha", 2)],
        ..table()
    };
    assert_eq!(burden(&Taken::These(names(&["alpha"])), &t), many(3, &[]));
}

#[test]
fn what_nobody_asked_is_unknown() {
    let none = |by: &str| burden(&Taken::NoMedicine { by: by.into() }, &table());
    assert_eq!(burden(&Taken::NotAsked, &table()), unknown(None, &[]));
    assert_eq!(of(&[]), unknown(None, &[]));
    assert_eq!(none("N/A"), unknown(None, &[]));
    assert_eq!(none("ann"), Burden::Fewer { points: 0 });
}

#[test]
fn a_table_that_makes_no_sense_is_unknown() {
    let taken = Taken::These(names(&["alpha"]));
    let good = table();
    for bad in [
        Table {
            source: "unknown".into(),
            ..good.clone()
        },
        Table {
            medicines: vec![],
            ..good.clone()
        },
        Table {
            many_from: 0,
            ..good
        },
    ] {
        assert_eq!(burden(&taken, &bad), unknown(None, &[]), "{bad:?}");
    }
}
