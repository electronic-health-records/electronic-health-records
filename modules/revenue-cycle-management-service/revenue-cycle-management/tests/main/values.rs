use super::support::*;
use revenue_cycle_management::*;

#[test]
fn dates_that_do_not_exist_are_refused() {
    for text in [
        "2026-02-29",
        "2100-02-29",
        "2026-13-01",
        "2026-00-01",
        "2026-01-00",
        "0000-01-01",
        "2026-1-01",
        "2026-01-01T00",
        "+026-01-01",
        "",
        "2026-01",
        "2026-01-01-01",
    ] {
        assert!(Date::parse(text).is_err(), "{text}");
    }
    assert_eq!(day("2024-02-29").to_string(), "2024-02-29");
    assert!(Date::parse("2000-02-29").is_ok());
}

#[test]
fn days_between_dates_count_leap_days() {
    assert_eq!(day("2024-03-01").days_since(day("2024-02-28")), Ok(2));
    assert_eq!(day("2026-03-01").days_since(day("2026-02-28")), Ok(1));
    assert_eq!(day("2026-01-01").days_since(day("2025-01-01")), Ok(365));
    assert_eq!(day("2025-01-01").days_since(day("2026-01-01")), Ok(-365));
    // 1970-01-01 to 2000-01-01 is 10,957 days, the well-known Unix day number.
    assert_eq!(day("2000-01-01").days_since(day("1970-01-01")), Ok(10_957));
}

#[test]
fn every_day_of_four_centuries_follows_the_one_before() {
    let mut last: Option<Date> = None;
    let mut count = 0;
    for year in 2000..2400 {
        for month in 1..=12 {
            for d in 1..=31 {
                let Ok(date) = Date::new(year, month, d) else {
                    continue;
                };
                if let Some(before) = last {
                    assert!(before < date);
                    assert_eq!(date.days_since(before), Ok(1), "{date}");
                }
                last = Some(date);
                count += 1;
            }
        }
    }
    assert_eq!(count, 146_097);
}

#[test]
fn a_month_later_keeps_the_day_or_takes_the_last_one() {
    assert_eq!(day("2026-01-31").months_later(1), Ok(day("2026-02-28")));
    assert_eq!(day("2026-01-31").months_later(2), Ok(day("2026-03-31")));
    assert_eq!(day("2026-11-15").months_later(2), Ok(day("2027-01-15")));
    assert_eq!(day("2026-12-15").months_later(0), Ok(day("2026-12-15")));
    assert!(day("9999-12-01").months_later(1).is_err());
    assert!(day("2026-12-01").months_later(u32::MAX).is_err());
}

#[test]
fn currencies_never_mix_and_amounts_never_wrap() {
    assert!(matches!(
        gbp(1).add(usd(1), "x"),
        Err(Error::CurrencyMismatch { .. })
    ));
    assert!(matches!(
        gbp(1).subtract(usd(1), "x"),
        Err(Error::CurrencyMismatch { .. })
    ));
    assert!(matches!(
        gbp(i64::MAX).add(gbp(1), "x"),
        Err(Error::OutOfRange { figure: "x", .. })
    ));
    assert!(matches!(
        gbp(i64::MIN).subtract(gbp(1), "x"),
        Err(Error::OutOfRange { .. })
    ));
    assert!(matches!(
        gbp(i64::MAX).times(2, "x"),
        Err(Error::OutOfRange { .. })
    ));
    for text in ["gbp", "GB", "GBPX", "", "G1P", "ÉUR"] {
        assert!(Currency::new(text).is_err(), "{text}");
    }
}

#[test]
fn a_code_has_the_shape_of_its_system() {
    use CodeSystem::*;
    let good = [
        (Icd10, "A00"),
        (Icd10, "A00.1"),
        (Icd10, "I10X"),
        (Icd10, "M45.X5"),
        (Icd10Cm, "S72.001A"),
        (Icd10Cm, "C7A.1"),
        (Icd10Cm, "E119"),
        (Opcs4, "W37.1"),
        (Opcs4, "W371"),
        (Cpt, "12345"),
        (Cpt, "1234F"),
        (Hcpcs, "A1234"),
        (SnomedCt, "123456"),
    ];
    for (system, text) in good {
        assert!(Code::new(system.clone(), text).is_ok(), "{system:?} {text}");
    }
    let bad = [
        (Icd10, ""),
        (Icd10, "A0"),
        (Icd10, "A00."),
        (Icd10, "a00"),
        (Icd10, "A00.123"),
        (Icd10, "A00..1"),
        (Icd10Cm, "S72.001AB"),
        (Opcs4, "W37.X"),
        (Opcs4, "W37.12"),
        (Cpt, "1234"),
        (Cpt, "A2345"),
        (Cpt, "1234é"),
        (Hcpcs, "12345"),
        (SnomedCt, "12345"),
        (SnomedCt, "0123456"),
        (SnomedCt, "12345a"),
        (Other("x".into()), " "),
        (Other(String::new()), "x"),
    ];
    for (system, text) in bad {
        assert!(
            Code::new(system.clone(), text).is_err(),
            "{system:?} {text}"
        );
    }
}

#[test]
fn json_cannot_bring_in_what_the_constructors_refuse() {
    assert!(serde_json::from_str::<Currency>("\"pounds\"").is_err());
    assert!(serde_json::from_str::<Date>("\"2026-02-30\"").is_err());
    assert!(serde_json::from_str::<Code>(r#"{"system":"icd10","code":"nope"}"#).is_err());
    assert!(serde_json::from_str::<Money>(r#"{"minor":1.5,"currency":"GBP"}"#).is_err());
    assert!(serde_json::from_str::<Money>(r#"{"minor":1,"currency":"GBP","x":1}"#).is_err());
    let money: Money = serde_json::from_str(r#"{"minor":1250,"currency":"GBP"}"#).unwrap();
    assert_eq!(money, gbp(1250));
    assert_eq!(
        serde_json::to_string(&money).unwrap(),
        r#"{"minor":1250,"currency":"GBP"}"#
    );
}

#[test]
fn a_code_is_kept_as_written() {
    assert_eq!(code("visit").as_str(), "visit");
}
