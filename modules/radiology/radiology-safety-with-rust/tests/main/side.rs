use radiology_safety::side::{Agreement, Side, compare};

const LEFT: Option<Side> = Some(Side::Left);
const RIGHT: Option<Side> = Some(Side::Right);

#[test]
fn three_of_one_side_agree() {
    for side in [Side::Left, Side::Right, Side::Both, Side::NoSide] {
        assert_eq!(
            compare(Some(side), Some(side), Some(side)),
            Agreement::Agree(side)
        );
    }
}

#[test]
fn a_difference_is_told() {
    for (a, b, c) in [
        (LEFT, RIGHT, LEFT),
        (LEFT, LEFT, RIGHT),
        (RIGHT, LEFT, LEFT),
        (LEFT, None, RIGHT),
        (LEFT, Some(Side::Both), LEFT),
    ] {
        assert_eq!(compare(a, b, c), Agreement::Differ);
    }
}

#[test]
fn a_side_that_is_missing_does_not_agree() {
    for (a, b, c) in [
        (None, LEFT, LEFT),
        (LEFT, None, LEFT),
        (LEFT, LEFT, None),
        (None, None, None),
    ] {
        assert_eq!(compare(a, b, c), Agreement::NotKnown);
    }
}
