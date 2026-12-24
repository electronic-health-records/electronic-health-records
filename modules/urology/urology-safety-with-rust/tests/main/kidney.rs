use urology_safety::kidney::{Before, Kidney, Side, before};

const LEFT: Option<Side> = Some(Side::Left);
const RIGHT: Option<Side> = Some(Side::Right);

#[test]
fn the_other_kidney_is_the_one_on_the_other_side() {
    assert_eq!(
        before(LEFT, Kidney::DoesNotWork, Kidney::Works),
        Before::OtherWorks
    );
    assert_eq!(
        before(RIGHT, Kidney::DoesNotWork, Kidney::Works),
        Before::OnlyKidney
    );
    assert_eq!(
        before(RIGHT, Kidney::Works, Kidney::DoesNotWork),
        Before::OtherWorks
    );
    assert_eq!(
        before(LEFT, Kidney::Works, Kidney::Absent),
        Before::OnlyKidney
    );
}

#[test]
fn a_kidney_nobody_looked_at_is_not_known() {
    assert_eq!(
        before(LEFT, Kidney::Works, Kidney::NotKnown),
        Before::OtherNotKnown
    );
    assert_eq!(
        before(RIGHT, Kidney::NotKnown, Kidney::NotKnown),
        Before::OtherNotKnown
    );
}

#[test]
fn nothing_there_is_told() {
    assert_eq!(
        before(LEFT, Kidney::Absent, Kidney::Works),
        Before::NothingThere
    );
    assert_eq!(
        before(RIGHT, Kidney::NotKnown, Kidney::Absent),
        Before::NothingThere
    );
}

#[test]
fn a_side_nobody_named_is_told() {
    assert_eq!(
        before(None, Kidney::Works, Kidney::Works),
        Before::SideNotSaid
    );
}
