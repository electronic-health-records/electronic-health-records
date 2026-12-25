use super::support::*;
use revenue_cycle_management::*;

const TODAY: &str = "2026-03-10";

fn check(
    claim: &Claim,
    rules: &Rules,
    cover: &Coverage,
    agreed: &[Authorization],
) -> Vec<(Option<String>, FindingKind)> {
    let context = ScrubContext {
        coverage: cover,
        authorizations: agreed,
        on: day(TODAY),
    };
    let report = scrub(claim, rules, &context).unwrap();
    report
        .findings
        .into_iter()
        .map(|f| (f.line_id, f.kind))
        .collect()
}

fn on(line: &str, kind: FindingKind) -> (Option<String>, FindingKind) {
    (Some(line.into()), kind)
}

fn agreed(units: u32) -> Authorization {
    Authorization {
        reference: "auth-1".into(),
        coverage_id: "cover-1".into(),
        code: code("scan"),
        units,
        valid_from: day("2026-03-01"),
        valid_to: Some(day("2026-03-31")),
    }
}

#[test]
fn a_good_claim_has_no_findings() {
    assert_eq!(
        check(
            &claim(vec![line("1", "visit", 100)]),
            &Rules::default(),
            &insured(),
            &[]
        ),
        []
    );
}

#[test]
fn the_cover_must_be_this_claims_and_this_patients() {
    let other = Coverage {
        id: "cover-2".into(),
        patient: "patient-2".into(),
        ..insured()
    };
    assert_eq!(
        check(&claim(vec![]), &Rules::default(), &other, &[]),
        [
            (None, FindingKind::NoLines),
            (None, FindingKind::OtherCoverage),
            (None, FindingKind::OtherPatient)
        ]
    );
}

#[test]
fn unknown_eligibility_blocks_a_claim() {
    let cover = Coverage {
        status: None,
        ..insured()
    };
    let mut draft = claim(vec![line("1", "visit", 100)]);
    let context = ScrubContext {
        coverage: &cover,
        authorizations: &[],
        on: day(TODAY),
    };
    let report = draft.mark_ready(&Rules::default(), &context).unwrap();
    assert_eq!(
        report.findings[0].kind,
        FindingKind::EligibilityUnknown(vec![MissingEvidence::Status])
    );
    assert!(!report.is_clean());
    assert_eq!(draft.status(), ClaimStatus::Draft);
    assert!(draft.history().is_empty());
}

#[test]
fn each_payer_rule_is_found_on_its_line() {
    let rules = Rules {
        diagnosis_required: true,
        modifiers: vec![ModifierRule {
            code: code("limb"),
            one_of: vec!["left".into(), "right".into()],
        }],
        filing_limit_days: Some(8),
        ..Rules::default()
    };
    let mut bare = line("1", "limb", 100);
    bare.diagnoses.clear();
    let mut fine = line("2", "limb", 100);
    fine.modifiers.push("left".into());
    let mut late = line("3", "visit", 100);
    late.date = day("2026-03-01");
    let mut future = line("4", "visit", 100);
    future.date = day("2026-03-11");
    assert_eq!(
        check(
            &claim(vec![bare, fine, late, future]),
            &rules,
            &insured(),
            &[]
        ),
        [
            on("1", FindingKind::MissingDiagnosis),
            on("1", FindingKind::MissingModifier),
            on("3", FindingKind::FiledLate),
            on("4", FindingKind::FutureService),
        ]
    );
}

#[test]
fn a_component_is_found_on_the_same_day_only_and_a_modifier_lifts_it() {
    let rules = Rules {
        bundled: vec![BundledPair {
            comprehensive: code("operation"),
            component: code("dressing"),
            unless_modifiers: vec!["separate".into()],
        }],
        ..Rules::default()
    };
    let mut separate = line("3", "dressing", 10);
    separate.modifiers.push("separate".into());
    let mut next_day = line("4", "dressing", 10);
    next_day.date = day("2026-03-03");
    let lines = vec![
        line("1", "dressing", 10),
        line("2", "operation", 100),
        separate,
        next_day,
    ];
    assert_eq!(
        check(&claim(lines), &rules, &insured(), &[]),
        [on("1", FindingKind::IncludedIn("2".into()))]
    );
}

#[test]
fn authorization_units_are_used_once() {
    let rules = Rules {
        authorization_required: vec![code("scan")],
        ..Rules::default()
    };
    let mut second = line("2", "scan", 100);
    second.date = day("2026-03-03");
    let two = claim(vec![line("1", "scan", 100), second]);
    assert_eq!(check(&two, &rules, &insured(), &[agreed(2)]), []);
    assert_eq!(
        check(&two, &rules, &insured(), &[agreed(1)]),
        [on("2", FindingKind::AuthorizationUsedUp)]
    );
    let one = claim(vec![line("1", "scan", 100)]);
    assert_eq!(
        check(&one, &rules, &insured(), &[]),
        [on("1", FindingKind::MissingAuthorization)]
    );
    let elsewhere = Authorization {
        coverage_id: "cover-2".into(),
        ..agreed(1)
    };
    assert_eq!(
        check(&one, &rules, &insured(), &[elsewhere]),
        [on("1", FindingKind::MissingAuthorization)]
    );
    let own = Coverage {
        payer: Payer::SelfPay,
        ..insured()
    };
    assert_eq!(check(&one, &rules, &own, &[]), []);
}

#[test]
fn like_lines_and_free_lines_warn_and_do_not_block() {
    let mut first = line("1", "visit", 100);
    first.modifiers = vec!["a".into(), "b".into()];
    let mut second = line("2", "visit", 0);
    second.modifiers = vec!["b".into(), "a".into()];
    let mut draft = claim(vec![first, second]);
    let cover = insured();
    let context = ScrubContext {
        coverage: &cover,
        authorizations: &[],
        on: day(TODAY),
    };
    let report = draft.mark_ready(&Rules::default(), &context).unwrap();
    let kinds: Vec<_> = report.findings.iter().map(|f| f.kind.clone()).collect();
    assert_eq!(
        kinds,
        [FindingKind::SameAs("1".into()), FindingKind::NothingCharged]
    );
    assert_eq!(draft.status(), ClaimStatus::Ready);
}

fn ready() -> Claim {
    let mut claim = claim(vec![line("1", "visit", 100)]);
    let cover = insured();
    let context = ScrubContext {
        coverage: &cover,
        authorizations: &[],
        on: day(TODAY),
    };
    claim.mark_ready(&Rules::default(), &context).unwrap();
    claim
}

#[test]
fn a_claim_cannot_be_called_ready_without_its_checks() {
    let mut draft = claim(vec![line("1", "visit", 100)]);
    assert!(matches!(
        draft.advance(ClaimStatus::Ready, day(TODAY), None),
        Err(Error::Transition { .. })
    ));
    assert!(matches!(
        draft.advance(ClaimStatus::Submitted, day(TODAY), None),
        Err(Error::Transition { .. })
    ));
}

#[test]
fn a_rejected_claim_is_corrected_and_checked_again() {
    let mut claim = ready();
    assert!(claim.replace_lines(vec![]).is_err(), "only a draft changes");
    for to in [
        ClaimStatus::Submitted,
        ClaimStatus::Rejected,
        ClaimStatus::Draft,
    ] {
        claim.advance(to, day("2026-03-11"), None).unwrap();
    }
    claim.replace_lines(vec![line("1", "visit", 90)]).unwrap();
    assert!(
        claim
            .advance(ClaimStatus::Submitted, day("2026-03-11"), None)
            .is_err()
    );
    assert_eq!(claim.total(), Ok(gbp(90)));
    assert_eq!(claim.history().len(), 4);
}

#[test]
fn a_step_cannot_be_dated_before_the_last_one() {
    let mut claim = ready();
    assert!(matches!(
        claim.advance(ClaimStatus::Submitted, day("2026-03-09"), None),
        Err(Error::Invalid {
            field: "claim_event.on",
            ..
        })
    ));
    assert_eq!(claim.status(), ClaimStatus::Ready);
}

#[test]
fn every_status_can_reach_an_end() {
    fn ends(status: ClaimStatus, seen: &mut Vec<ClaimStatus>) -> bool {
        if status.next().is_empty() {
            return true;
        }
        if seen.contains(&status) {
            return false;
        }
        seen.push(status);
        status.next().iter().any(|next| ends(*next, seen))
    }
    use ClaimStatus::*;
    for status in [
        Draft, Ready, Submitted, Rejected, Accepted, Denied, PartlyPaid, Paid, Appealed, Closed,
        Void,
    ] {
        assert!(ends(status, &mut vec![]), "{status:?}");
    }
}

#[test]
fn a_stored_claim_reads_back_and_an_impossible_one_does_not() {
    let claim = ready();
    let text = serde_json::to_string(&claim).unwrap();
    assert_eq!(serde_json::from_str::<Claim>(&text).unwrap(), claim);
    let forged = text.replace("\"to\":\"ready\"", "\"to\":\"paid\"");
    assert_ne!(forged, text);
    assert!(serde_json::from_str::<Claim>(&forged).is_err());
}

#[test]
fn a_claim_refuses_bad_lines() {
    let try_lines = |lines| Claim::new("c", "p", "v", gbp(0).currency(), lines);
    assert!(try_lines(vec![line("1", "a", 1), line("1", "b", 1)]).is_err());
    assert!(try_lines(vec![line(" ", "a", 1)]).is_err());
    assert!(try_lines(vec![line("1", "a", -1)]).is_err());
    let mut none = line("1", "a", 1);
    none.quantity = 0;
    assert!(try_lines(vec![none]).is_err());
    let mut foreign = line("1", "a", 1);
    foreign.amount = usd(1);
    assert!(matches!(
        try_lines(vec![foreign]),
        Err(Error::CurrencyMismatch { .. })
    ));
}

#[test]
fn another_patients_activity_is_refused_wherever_a_claim_is_made() {
    let charged = |id: &str, patient: &str| {
        ClaimLine::from(Charge {
            activity: Activity {
                id: id.into(),
                patient: patient.into(),
                date: day("2026-03-02"),
                code: code("visit"),
                modifiers: vec![],
                quantity: 1,
                diagnoses: vec![],
            },
            amount: gbp(100),
        })
    };
    let refused = Error::Invalid {
        field: "claim_line.patient",
        reason: "must be the claim's patient",
    };
    let (own, other) = (charged("1", "patient-1"), charged("2", "patient-2"));
    let build = |lines| Claim::new("claim-1", "patient-1", "cover-1", gbp(0).currency(), lines);

    assert_eq!(
        build(vec![own.clone(), other.clone()]),
        Err(refused.clone())
    );

    let mut draft = build(vec![own.clone()]).unwrap();
    assert_eq!(draft.replace_lines(vec![other]), Err(refused));
    assert_eq!(draft.lines(), [own], "a refused change changes nothing");

    let stored = serde_json::to_string(&draft).unwrap();
    assert_eq!(serde_json::from_str::<Claim>(&stored).unwrap(), draft);
    let swapped = stored.replacen("patient-1", "patient-2", 1);
    let error = serde_json::from_str::<Claim>(&swapped).unwrap_err();
    assert!(error.to_string().contains("claim_line.patient"), "{error}");
}

#[test]
fn a_line_that_names_nobody_reads_back_as_it_was_written() {
    let stored = serde_json::to_value(claim(vec![line("1", "visit", 100)])).unwrap();
    assert_eq!(stored["lines"][0].get("patient"), None);
    assert!(serde_json::from_value::<Claim>(stored).is_ok());
}

#[test]
fn a_line_outside_the_cover_is_found_on_that_line_with_the_reason() {
    let cover = Coverage {
        valid_to: Some(day("2026-03-02")),
        ..insured()
    };
    let mut after = line("2", "visit", 100);
    after.date = day("2026-03-03");
    assert_eq!(
        check(
            &claim(vec![line("1", "visit", 100), after]),
            &Rules::default(),
            &cover,
            &[]
        ),
        [on("2", FindingKind::NotEligible(IneligibleReason::Ended))]
    );
}

#[test]
fn a_service_of_today_is_not_in_the_future() {
    let mut today = line("1", "visit", 100);
    today.date = day(TODAY);
    assert_eq!(
        check(&claim(vec![today]), &Rules::default(), &insured(), &[]),
        []
    );
}

/// Only the same modifiers, in any order, make two lines the same.
#[test]
fn lines_with_different_modifiers_are_not_the_same() {
    let found = |a: &[&str], b: &[&str]| {
        let with = |id: &str, modifiers: &[&str]| ClaimLine {
            modifiers: modifiers.iter().map(|m| (*m).to_string()).collect(),
            ..line(id, "scan", 100)
        };
        let lines = vec![with("1", a), with("2", b)];
        check(&claim(lines), &Rules::default(), &insured(), &[])
    };
    for (a, b) in [
        (&["LT"][..], &["RT"][..]),
        (&["LT"], &[]),
        (&[], &["LT"]),
        (&["LT", "XS"], &["LT"]),
        (&["LT", "XS"], &["LT", "LT"]),
        (&["LT", "LT"], &["LT", "XS"]),
    ] {
        assert_eq!(found(a, b), [], "{a:?} {b:?}");
    }
    assert_eq!(
        found(&["LT", "XS"], &["XS", "LT"]),
        [on("2", FindingKind::SameAs("1".into()))]
    );
}
