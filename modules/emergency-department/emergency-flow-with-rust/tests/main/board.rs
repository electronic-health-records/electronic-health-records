use emergency_flow::board::{Patient, order};

fn p(id: &str, arrived: i64, priority: Option<u8>) -> Patient {
    Patient {
        id: id.into(),
        arrived,
        priority,
    }
}

#[test]
fn the_untriaged_come_first_longest_waiting_first() {
    let board = [p("a", 100, Some(1)), p("b", 300, None), p("c", 200, None)];
    assert_eq!(order(&board), vec!["c", "b", "a"]);
}

#[test]
fn then_the_most_urgent_then_the_longest_waiting() {
    let board = [
        p("a", 100, Some(3)),
        p("b", 300, Some(1)),
        p("c", 200, Some(1)),
        p("d", 50, Some(2)),
    ];
    assert_eq!(order(&board), vec!["c", "b", "d", "a"]);
}

#[test]
fn the_order_does_not_depend_on_the_input_order() {
    let mut board = vec![
        p("a", 100, Some(2)),
        p("b", 100, Some(2)),
        p("c", 100, None),
    ];
    let one = order(&board);
    board.reverse();
    assert_eq!(one, order(&board));
}

#[test]
fn an_empty_board_is_empty() {
    assert!(order(&[]).is_empty());
}
