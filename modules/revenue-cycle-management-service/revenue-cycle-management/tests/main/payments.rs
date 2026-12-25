use super::support::*;
use revenue_cycle_management::*;

fn notice(line_id: &str, paid: i64, adjusted: i64, patient_owes: i64) -> RemittanceLine {
    RemittanceLine {
        line_id: line_id.into(),
        paid: gbp(paid),
        adjusted: gbp(adjusted),
        patient_owes: gbp(patient_owes),
        denial: None,
    }
}

fn refused(line_id: &str) -> RemittanceLine {
    let denial = Denial {
        category: DenialCategory::Coding,
        payer_code: Some("X1".into()),
    };
    RemittanceLine {
        denial: Some(denial),
        ..notice(line_id, 0, 0, 0)
    }
}

fn remittance(id: &str, on: &str, lines: Vec<RemittanceLine>) -> Remittance {
    Remittance {
        id: id.into(),
        claim_id: "claim-1".into(),
        on: day(on),
        lines,
    }
}

fn account() -> Account {
    Account::open(&claim(vec![
        line("1", "visit", 1_000),
        line("2", "scan", 5_000),
    ]))
}

fn assert_balanced(account: &Account) {
    assert_eq!(account.lines().len(), 2, "no line is no balance");
    for l in account.lines() {
        assert_eq!(
            l.charged.minor(),
            l.paid.minor() + l.adjusted.minor() + l.patient_owes.minor() + l.outstanding.minor()
        );
    }
}

#[test]
fn each_line_always_adds_up_to_its_charge() {
    let mut account = account();
    assert_eq!(account.outstanding(), Ok(gbp(6_000)));
    account
        .post(&remittance(
            "r1",
            "2026-04-01",
            vec![notice("1", 700, 200, 100)],
        ))
        .unwrap();
    assert_balanced(&account);
    assert_eq!(
        account.outstanding(),
        Ok(gbp(5_000)),
        "line 2 is undecided, not settled"
    );
    account
        .post(&remittance(
            "r2",
            "2026-04-02",
            vec![notice("2", 5_500, 0, 0)],
        ))
        .unwrap();
    assert_balanced(&account);
    let over: Vec<_> = account
        .overpaid()
        .map(|l| (l.line_id.as_str(), l.outstanding))
        .collect();
    assert_eq!(over, [("2", gbp(-500))]);
}

#[test]
fn a_notice_is_posted_once_and_wholly_or_not_at_all() {
    let mut account = account();
    let good = remittance("r1", "2026-04-01", vec![notice("1", 700, 0, 0)]);
    account.post(&good).unwrap();
    let before = account.clone();
    assert!(account.post(&good).is_err(), "posted twice");
    let mut foreign = notice("2", 1, 0, 0);
    foreign.paid = usd(1);
    for lines in [
        vec![notice("2", 1, 0, 0), notice("9", 1, 0, 0)],
        vec![notice("2", 1, 0, 0), notice("2", 1, 0, 0)],
        vec![notice("1", 1, 0, 0), notice("2", -1, 0, 0)],
        vec![notice("1", 1, 0, 0), foreign],
        vec![notice("1", 1, 0, 0), notice("2", i64::MAX, i64::MAX, 0)],
    ] {
        assert!(
            account
                .post(&remittance("r2", "2026-04-02", lines))
                .is_err()
        );
        assert_eq!(account, before);
    }
    let other = Remittance {
        claim_id: "claim-2".into(),
        ..remittance("r3", "2026-04-02", vec![])
    };
    assert!(account.post(&other).is_err());
    assert_eq!(account, before);
}

#[test]
fn the_patient_owes_only_what_was_passed_to_them() {
    let mut account = account();
    assert_eq!(account.patient_balance(), Ok(gbp(0)));
    account
        .post(&remittance(
            "r1",
            "2026-04-01",
            vec![notice("1", 700, 200, 100)],
        ))
        .unwrap();
    account.post_patient_payment("p1", gbp(60)).unwrap();
    assert!(account.post_patient_payment("p1", gbp(60)).is_err());
    assert!(account.post_patient_payment("p2", gbp(-1)).is_err());
    assert_eq!(account.patient_balance(), Ok(gbp(40)));
    account.post_patient_payment("p2", gbp(50)).unwrap();
    assert_eq!(account.patient_balance(), Ok(gbp(-10)));
}

#[test]
fn a_refusal_stays_until_the_payer_pays() {
    let mut account = account();
    account
        .post(&remittance(
            "r1",
            "2026-04-01",
            vec![refused("1"), refused("2")],
        ))
        .unwrap();
    assert_eq!(account.denied().len(), 2);
    account
        .post(&remittance(
            "r2",
            "2026-05-01",
            vec![notice("2", 5_000, 0, 0)],
        ))
        .unwrap();
    let left = account.denied();
    assert_eq!(left.len(), 1);
    assert_eq!(
        (left[0].line_id.as_str(), left[0].outstanding),
        ("1", gbp(1_000))
    );
    assert_eq!(left[0].days_left(30, day("2026-04-21")), Ok(10));
    assert_eq!(left[0].days_left(30, day("2026-05-02")), Ok(-1));
}

#[test]
fn the_oldest_refusal_is_worked_first() {
    let denied = |claim_id: &str, on: &str| DeniedLine {
        claim_id: claim_id.into(),
        line_id: "1".into(),
        denial: Denial {
            category: DenialCategory::Other,
            payer_code: None,
        },
        outstanding: gbp(1),
        denied_on: day(on),
    };
    let mut lines = [
        denied("b", "2026-02-01"),
        denied("c", "2026-01-01"),
        denied("a", "2026-02-01"),
    ];
    worklist(&mut lines);
    let order: Vec<_> = lines.iter().map(|l| l.claim_id.as_str()).collect();
    assert_eq!(order, ["c", "a", "b"]);
}

#[test]
fn an_underpayment_is_found_and_a_line_without_a_contract_is_not_judged() {
    let mut account = account();
    account
        .post(&remittance(
            "r1",
            "2026-04-01",
            vec![notice("1", 700, 200, 100), notice("2", 5_000, 0, 0)],
        ))
        .unwrap();
    let expect = |line_id: &str, minor| ExpectedPayment {
        line_id: line_id.into(),
        amount: gbp(minor),
    };
    let review = account.review(&[expect("1", 850)]).unwrap();
    assert_eq!(review.not_judged, ["2"]);
    assert_eq!(review.underpaid.len(), 1);
    assert_eq!(
        (review.underpaid[0].allowed, review.underpaid[0].shortfall),
        (gbp(800), gbp(50))
    );
    assert!(
        account
            .review(&[expect("1", 800), expect("2", 1)])
            .unwrap()
            .underpaid
            .is_empty()
    );
    assert!(account.review(&[expect("9", 1)]).is_err());
    assert!(account.review(&[expect("1", 1), expect("1", 2)]).is_err());
}

#[test]
fn balances_fall_in_one_band_and_credits_stay_apart() {
    let today = day("2026-06-30");
    let owed = |minor, since: &str| Receivable {
        id: "x".into(),
        balance: gbp(minor),
        since: day(since),
    };
    let aging = age(
        &[
            owed(1, "2026-06-30"),
            owed(2, "2026-05-31"),
            owed(4, "2026-05-30"),
            owed(8, "2026-05-01"),
            owed(16, "2026-04-30"),
            owed(32, "2026-04-01"),
            owed(64, "2026-03-31"),
            owed(128, "2026-03-02"),
            owed(256, "2026-03-01"),
            owed(-512, "2026-03-01"),
        ],
        gbp(0).currency(),
        today,
    )
    .unwrap();
    assert_eq!(
        aging,
        Aging {
            days_0_to_30: gbp(3),
            days_31_to_60: gbp(12),
            days_61_to_90: gbp(48),
            days_91_to_120: gbp(192),
            over_120_days: gbp(256),
            credits: gbp(-512),
        }
    );
    assert!(age(&[owed(1, "2026-07-01")], gbp(0).currency(), today).is_err());
    assert!(age(&[owed(1, "2026-06-01")], usd(0).currency(), today).is_err());
}

#[test]
fn a_rate_of_nothing_is_not_zero() {
    assert_eq!(clean_claim_rate(0, 0), Ok(None));
    assert_eq!(clean_claim_rate(0, 4), Ok(Some(0)));
    assert_eq!(clean_claim_rate(19, 20), Ok(Some(9_500)));
    assert_eq!(clean_claim_rate(2, 3), Ok(Some(6_667)));
    assert_eq!(clean_claim_rate(u32::MAX, u32::MAX), Ok(Some(10_000)));
    assert!(clean_claim_rate(2, 1).is_err());
    assert_eq!(days_in_receivables(gbp(100), gbp(0), 90), Ok(None));
    assert_eq!(
        days_in_receivables(gbp(4_250), gbp(9_000), 90),
        Ok(Some(425))
    );
    assert_eq!(
        days_in_receivables(gbp(i64::MAX), gbp(i64::MAX), 90),
        Ok(Some(900))
    );
    assert!(days_in_receivables(gbp(-1), gbp(1), 90).is_err());
    assert!(days_in_receivables(gbp(1), gbp(1), 0).is_err());
    assert!(days_in_receivables(usd(1), gbp(1), 90).is_err());
}

#[test]
fn instalments_add_up_to_the_balance() {
    for minor in [12, 100, 101, 9_999, 10_007, i64::MAX] {
        for count in [1, 2, 3, 7, 12] {
            let plan = PaymentPlan::monthly(gbp(minor), count, day("2026-01-31")).unwrap();
            let amounts: Vec<i64> = plan
                .instalments()
                .iter()
                .map(|i| i.amount.minor())
                .collect();
            assert_eq!(amounts.len(), usize::try_from(count).unwrap());
            assert_eq!(
                amounts.iter().fold(0, |sum, a| sum + i128::from(*a)),
                i128::from(minor)
            );
            assert!(amounts.iter().max().unwrap() - amounts.iter().min().unwrap() <= 1);
        }
    }
    let plan = PaymentPlan::monthly(gbp(100), 3, day("2026-01-31")).unwrap();
    let due: Vec<_> = plan
        .instalments()
        .iter()
        .map(|i| (i.due.to_string(), i.amount.minor()))
        .collect();
    assert_eq!(
        due,
        [
            ("2026-01-31".into(), 34),
            ("2026-02-28".into(), 33),
            ("2026-03-31".to_string(), 33)
        ]
    );
    for (minor, count) in [(100, 0), (100, 601), (2, 3), (0, 1), (-5, 1)] {
        assert!(PaymentPlan::monthly(gbp(minor), count, day("2026-01-31")).is_err());
    }
}
