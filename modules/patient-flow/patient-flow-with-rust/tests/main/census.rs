use std::sync::atomic::{AtomicUsize, Ordering};

use patient_flow::bed::{Bed, Status};
use patient_flow::census::{census, shortfall};

const NOW: i64 = 1_000_000;

/// A bed with an id of its own.
fn bed(status: Status, updated: Option<i64>) -> Bed {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    Bed {
        id: format!("b{}", NEXT.fetch_add(1, Ordering::Relaxed)),
        status,
        updated_unix: updated,
    }
}

fn sample() -> Vec<Bed> {
    vec![
        bed(Status::Occupied, Some(NOW)),
        bed(Status::Occupied, Some(NOW)),
        bed(Status::Free, Some(NOW)),
        bed(Status::Cleaning, Some(NOW)),
        bed(Status::Unknown, None),
        bed(Status::Free, Some(NOW - 10_000)),
    ]
}

#[test]
fn counts_and_a_range_when_some_are_unknown() {
    let c = census(&sample(), NOW, 600);
    assert_eq!(
        (c.total, c.available, c.occupied, c.out_of_use, c.unknown),
        (6, 1, 2, 1, 2)
    );
    assert_eq!(c.occupancy_bp_low, Some(3333));
    assert_eq!(c.occupancy_bp_high, Some(6666));
}

#[test]
fn nothing_unknown_gives_one_number_as_a_range_of_one() {
    let c = census(
        &[bed(Status::Occupied, None), bed(Status::Free, Some(NOW))],
        NOW,
        600,
    );
    assert_eq!(c.occupancy_bp_low, Some(5000));
    assert_eq!(c.occupancy_bp_high, Some(5000));
}

#[test]
fn no_beds_gives_no_occupancy_never_zero() {
    let c = census(&[], NOW, 600);
    assert_eq!((c.occupancy_bp_low, c.occupancy_bp_high), (None, None));
}

#[test]
fn full_is_ten_thousand() {
    let c = census(&[bed(Status::Occupied, None)], NOW, 600);
    assert_eq!(c.occupancy_bp_low, Some(10_000));
}

#[test]
fn the_shortfall_is_a_range_and_an_unknown_bed_is_never_counted_as_free_in_the_worst_case() {
    let c = census(&sample(), NOW, 600);
    let s = shortfall(4, &c);
    assert_eq!((s.best_case, s.worst_case), (1, 3));
}

#[test]
fn no_shortfall_when_there_are_enough_beds() {
    let c = census(&sample(), NOW, 600);
    let s = shortfall(1, &c);
    assert_eq!((s.best_case, s.worst_case), (0, 0));
    assert_eq!(shortfall(0, &c).worst_case, 0);
}

#[test]
fn a_bed_listed_twice_is_one_bed_and_rows_that_differ_make_it_unknown() {
    let named = |status| Bed {
        id: "7".into(),
        ..bed(status, Some(NOW))
    };
    let twice = [named(Status::Free), named(Status::Free)];
    let c = census(&twice, NOW, 600);
    assert_eq!((c.total, c.available), (1, 1));
    let conflict = [named(Status::Free), named(Status::Occupied)];
    let c = census(&conflict, NOW, 600);
    assert_eq!((c.total, c.available, c.occupied, c.unknown), (1, 0, 0, 1));
    assert_eq!(shortfall(1, &c).worst_case, 1);
}

/// PF-4 is about a bed listed twice by its id. A bed with no id is not the same bed as another with none.
#[test]
fn beds_with_no_id_are_not_merged() {
    let nameless = |status| Bed {
        id: " ".into(),
        status,
        updated_unix: Some(NOW),
    };
    let beds = [
        nameless(Status::Occupied),
        nameless(Status::Occupied),
        nameless(Status::Free),
    ];
    let c = census(&beds, NOW, 600);
    assert_eq!((c.total, c.occupied, c.available, c.unknown), (3, 2, 1, 0));
}
