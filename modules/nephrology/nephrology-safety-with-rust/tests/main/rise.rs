use nephrology_safety::rise::{Reading, Rise, Rule, Stage, rise};

fn stage(name: &str, times_usual: f64) -> Stage {
    Stage {
        name: name.into(),
        times_usual,
    }
}

// Invented: a rise to 4 and to 8 times the usual value.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        unit: "u".into(),
        look_back_seconds: 100,
        latest_within_seconds: 10,
        stages: vec![stage("low", 4.0), stage("high", 8.0)],
    }
}

fn at(at_unix: i64, value: f64) -> Reading {
    Reading {
        at_unix,
        value,
        unit: " u ".into(),
    }
}

fn of(readings: &[Reading]) -> Rise {
    rise(readings, &rule(), 1000)
}

fn reached(stage: &str, usual: f64, latest: f64) -> Rise {
    Rise::Reached {
        stage: stage.into(),
        usual,
        latest,
    }
}

fn unknown(r: &Rise) -> bool {
    matches!(r, Rise::Unknown { .. })
}

#[test]
fn the_highest_stage_reached_is_told() {
    let with = |latest| of(&[at(950, 1.0), at(1000, latest)]);
    let not = |latest| Rise::NotReached { usual: 1.0, latest };
    assert_eq!(with(3.5), not(3.5));
    assert_eq!(with(0.5), not(0.5));
    assert_eq!(with(4.0), reached("low", 1.0, 4.0));
    assert_eq!(with(7.5), reached("low", 1.0, 7.5));
    assert_eq!(with(8.0), reached("high", 1.0, 8.0));
}

#[test]
fn the_usual_value_is_the_lowest_before_the_latest_in_the_time_allowed() {
    let list = [at(1000, 8.0), at(899, 0.5), at(900, 2.0), at(990, 6.0)];
    assert_eq!(of(&list), reached("low", 2.0, 8.0));
    // Of two results of one moment the higher is the latest, and the other is not an earlier one.
    let twice = [at(1000, 8.0), at(1000, 1.0), at(950, 2.0)];
    assert_eq!(of(&twice), reached("low", 2.0, 8.0));
}

#[test]
fn with_no_earlier_result_it_is_unknown_never_no_rise() {
    assert!(unknown(&of(&[])));
    assert!(unknown(&of(&[at(1000, 1.0)])));
    assert!(unknown(&of(&[at(899, 1.0), at(1000, 1.0)])));
}

#[test]
fn an_old_latest_result_says_nothing_of_now() {
    let list = [at(950, 1.0), at(990, 1.0)];
    assert!(!unknown(&rise(&list, &rule(), 1000)));
    assert!(unknown(&rise(&list, &rule(), 1001)));
}

#[test]
fn a_result_that_cannot_be_used_makes_it_unknown() {
    let other_unit = Reading {
        unit: "v".into(),
        ..at(950, 1.0)
    };
    for bad in [other_unit, at(1001, 1.0), at(950, 0.0), at(950, f64::NAN)] {
        assert!(unknown(&of(&[bad, at(960, 1.0), at(1000, 9.0)])));
    }
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let with = |change: &dyn Fn(&mut Rule)| {
        let mut r = rule();
        change(&mut r);
        unknown(&rise(&[at(950, 1.0), at(1000, 9.0)], &r, 1000))
    };
    assert!(!with(&|_| {}));
    assert!(with(&|r| r.source = "unknown".into()));
    assert!(with(&|r| r.unit = " ".into()));
    assert!(with(&|r| r.look_back_seconds = 0));
    assert!(with(&|r| r.latest_within_seconds = 0));
    assert!(with(&|r| r.stages.clear()));
    assert!(with(&|r| r.stages.reverse()));
    assert!(with(&|r| r.stages = vec![stage("a", 4.0), stage("b", 4.0)]));
    assert!(with(&|r| r.stages = vec![stage("a", 1.0)]));
    assert!(with(&|r| r.stages = vec![stage("a", f64::INFINITY)]));
    assert!(with(&|r| r.stages = vec![stage("N/A", 4.0)]));
}
