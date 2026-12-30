//! The data checks (`operations/data-checks/*.sql`) for identity, allergy and death defects, against Postgres: the AC-11
//! checks for what AC-1, AC-2 and AC-5 may have left before 2026-12-18, and those added since. Each lists the shape its
//! defect left and not the near misses beside it.

use serde_json::{Value, json};
use sqlx::{PgPool, Row};

const SHARED: &str = include_str!("../../operations/data-checks/ac-11-shared-identifiers.sql");
const REPEATS: &str =
    include_str!("../../operations/data-checks/ac-11-same-name-and-birth-date.sql");
const ERASED: &str = include_str!("../../operations/data-checks/ac-11-erased-given-names.sql");
const WORDS: &str = include_str!("../../operations/data-checks/h-021-words-for-numbers.sql");
const SAY_NONE: &str =
    include_str!("../../operations/data-checks/ad-61-allergies-that-say-none.sql");
const LOST: &str = include_str!("../../operations/data-checks/fh-11-lost-characters.sql");
const ZEROS: &str = include_str!("../../operations/data-checks/er-12-deaths-from-zeros.sql");
const UNNUMBERED: &str =
    include_str!("../../operations/data-checks/ad-49-feed-without-numbers.sql");
const SHOWN: &str = include_str!("../../operations/data-checks/ad-49-feed-shown-names.sql");
const NATIONAL: &str = "https://fhir.nhs.uk/Id/nhs-number";
const FEED: &str = "HL7 ADT A31 sha256:0";
const PERSON: &str = "corrected at the desk";

async fn db() -> PgPool {
    let url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let db = PgPool::connect(&url).await.expect("connect");
    electronic_health_record::MIGRATOR
        .run(&db)
        .await
        .expect("migrate");
    db
}

async fn uuid(db: &PgPool) -> String {
    sqlx::query_scalar("SELECT gen_random_uuid()::text")
        .fetch_one(db)
        .await
        .expect("uuid")
}

/// A patient with these versions (why, body) in order; its id.
async fn patient(db: &PgPool, drill: bool, versions: &[(&str, Value)]) -> String {
    let id = uuid(db).await;
    for (n, (reason, body)) in (1_i32..).zip(versions) {
        sqlx::query(
            "INSERT INTO patient_versions (patient_id, version, author, reason, body, drill) \
             VALUES ($1::uuid, $2, 'data-check-test', $3, $4, $5)",
        )
        .bind(&id)
        .bind(n)
        .bind(reason)
        .bind(body)
        .bind(drill)
        .execute(db)
        .await
        .expect("insert a version");
    }
    id
}

/// Merge `source` into `target`, and take it back when `reversed`.
async fn merge(db: &PgPool, source: &str, target: &str, reversed: bool) {
    let link = uuid(db).await;
    let statuses: &[&str] = if reversed {
        &["active", "reversed"]
    } else {
        &["active"]
    };
    for (n, status) in (1_i32..).zip(statuses) {
        sqlx::query(
            "INSERT INTO patient_link_versions (link_id, version, author, reason, source_patient_id, \
             target_patient_id, status) VALUES ($1::uuid, $2, 'data-check-test', 'test', $3::uuid, $4::uuid, $5)",
        )
        .bind(&link)
        .bind(n)
        .bind(source)
        .bind(target)
        .bind(status)
        .execute(db)
        .await
        .expect("insert a link");
    }
}

/// The check's rows about these patients, with `columns` read from each.
async fn rows(
    db: &PgPool,
    check: &str,
    columns: &str,
    id_column: &str,
    ours: &[&String],
) -> Vec<sqlx::postgres::PgRow> {
    let sql = format!(
        "SELECT {columns} FROM (\n{}\n) found WHERE {id_column}::text = ANY($1)",
        check.trim_end().trim_end_matches(';')
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(ours.iter().map(|s| s.as_str()).collect::<Vec<_>>())
        .fetch_all(db)
        .await
        .expect("the check runs")
}

fn numbers(list: &[(&str, &str)]) -> Value {
    let identifiers: Vec<Value> = list
        .iter()
        .map(|(system, value)| json!({ "system": system, "value": value }))
        .collect();
    json!({ "names": [{ "family": "Datacheck", "given": ["Ac"] }], "identifiers": identifiers })
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn an_identifier_on_two_current_patients_is_listed_with_the_version_that_added_it() {
    let db = db().await;
    let t = uuid(&db).await;
    let mrn = |name: &str| format!("{name}-{t}");
    let (a, b, gone, undone, trained, left) = (
        mrn("a"),
        mrn("b"),
        mrn("gone"),
        mrn("undone"),
        mrn("trained"),
        mrn("left"),
    );
    let one = |value: &str| numbers(&[("urn:mrn", value)]);
    // AC-1's shape: the feed added A's number to B, whose own number only B holds.
    let first = patient(&db, false, &[(PERSON, one(&a))]).await;
    let second = patient(
        &db,
        false,
        &[
            (PERSON, one(&b)),
            (FEED, numbers(&[("urn:mrn", &b), ("urn:mrn", &a)])),
            (PERSON, numbers(&[("urn:mrn", &b), ("urn:mrn", &a)])),
        ],
    )
    .await;
    // A national number is one number however it was typed. Not a valid one, so that no other test shares it.
    let digits = format!("{t}00");
    let spaced = format!("{} {}", &digits[..4], &digits[4..]);
    let typed = patient(&db, false, &[(PERSON, numbers(&[(NATIONAL, &digits)]))]).await;
    let retyped = patient(&db, false, &[(PERSON, numbers(&[(NATIONAL, &spaced)]))]).await;
    // Merged and taken apart again: two current patients.
    let apart = patient(&db, false, &[(PERSON, one(&undone))]).await;
    let again = patient(&db, false, &[(PERSON, one(&undone))]).await;
    merge(&db, &again, &apart, true).await;
    // Not listed: merged away, a drill record, a number since given up, and one value in two systems.
    let kept = patient(&db, false, &[(PERSON, one(&gone))]).await;
    let away = patient(&db, false, &[(PERSON, one(&gone))]).await;
    merge(&db, &away, &kept, false).await;
    let real = patient(&db, false, &[(PERSON, one(&trained))]).await;
    let drill = patient(&db, true, &[(PERSON, one(&trained))]).await;
    let holds = patient(&db, false, &[(PERSON, one(&left))]).await;
    let held = patient(&db, false, &[(FEED, one(&left)), (PERSON, numbers(&[]))]).await;
    let elsewhere = patient(&db, false, &[(PERSON, numbers(&[("urn:other", &left)]))]).await;

    let ours = [
        &first, &second, &typed, &retyped, &apart, &again, &kept, &away, &real, &drill, &holds,
        &held, &elsewhere,
    ];
    let mut found: Vec<(String, i64, i32, bool)> = rows(
        &db,
        SHARED,
        "patient_id::text AS id, patients, added_in_version, by_feed",
        "patient_id",
        &ours,
    )
    .await
    .iter()
    .map(|r| {
        (
            r.get("id"),
            r.get("patients"),
            r.get("added_in_version"),
            r.get("by_feed"),
        )
    })
    .collect();
    found.sort();
    let mut want = vec![
        (first.clone(), 2, 1, false),
        (second.clone(), 2, 2, true),
        (typed.clone(), 2, 1, false),
        (retyped.clone(), 2, 1, false),
        (apart.clone(), 2, 1, false),
        (again.clone(), 2, 1, false),
    ];
    want.sort();
    assert_eq!(found, want);
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn two_current_patients_with_one_name_and_birth_date_are_listed_once() {
    let db = db().await;
    let family = format!("Zz{}", uuid(&db).await.replace('-', ""));
    let who = |family: &str, given: &str, birth: Option<&str>| {
        (
            PERSON,
            json!({ "names": [{ "family": family, "given": [given] }], "birth_date": birth }),
        )
    };
    let born = Some("1950-02-01");
    let first = patient(&db, false, &[who(&family, "Zoë", born)]).await;
    let repeat = patient(&db, false, &[who(&family.to_uppercase(), "zoe", born)]).await;
    // Not listed: a twin, another birth date, none, a drill record, and a repeat already merged.
    let twin = patient(&db, false, &[who(&family, "Mary", born)]).await;
    let other = patient(&db, false, &[who(&family, "Zoe", Some("1950-01-02"))]).await;
    let unknown = patient(&db, false, &[who(&family, "Zoe", None)]).await;
    let unknown_too = patient(&db, false, &[who(&family, "Zoe", None)]).await;
    let drill = patient(&db, true, &[who(&family, "Zoe", born)]).await;
    let merged = patient(&db, false, &[who(&family, "Zoe", born)]).await;
    merge(&db, &merged, &first, false).await;

    let ours = [
        &first,
        &repeat,
        &twin,
        &other,
        &unknown,
        &unknown_too,
        &drill,
        &merged,
    ];
    let found: Vec<(String, String, bool)> = rows(
        &db,
        REPEATS,
        "first_patient_id::text AS a, second_patient_id::text AS b, share_an_identifier AS shared",
        "first_patient_id",
        &ours,
    )
    .await
    .iter()
    .map(|r| (r.get("a"), r.get("b"), r.get("shared")))
    .collect();
    assert_eq!(found, [(first.clone(), repeat.clone(), false)]);
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn given_names_a_feed_message_took_off_are_listed_with_what_is_held_now() {
    let db = db().await;
    let named = |given: &[&str]| json!({ "names": [{ "family": "Datacheck", "given": given }] });
    let all = patient(
        &db,
        false,
        &[(PERSON, named(&["Ann", "Marie"])), (FEED, named(&[]))],
    )
    .await;
    let middle = patient(
        &db,
        false,
        &[(PERSON, named(&["Ann", "Marie"])), (FEED, named(&["Ann"]))],
    )
    .await;
    let mended = patient(
        &db,
        false,
        &[
            (PERSON, named(&["Ann"])),
            (FEED, named(&[])),
            (PERSON, named(&["Ann"])),
        ],
    )
    .await;
    // GN-5's shape: the middle name alone, in the sender's own letters, and one name of a longer middle name.
    let first = patient(
        &db,
        false,
        &[
            (PERSON, named(&["James", "Robert"])),
            (FEED, named(&["ROBERT"])),
        ],
    )
    .await;
    let part = patient(
        &db,
        false,
        &[
            (PERSON, named(&["Ann", "Marie Lee"])),
            (FEED, named(&["Ann", "Lee"])),
        ],
    )
    .await;
    let initial = patient(
        &db,
        false,
        &[
            (PERSON, named(&["James", "Robert"])),
            (FEED, named(&["JAMES", "R."])),
        ],
    )
    .await;
    let different = patient(
        &db,
        false,
        &[
            (PERSON, named(&["James", "Robert"])),
            (FEED, named(&["JAMES", "T"])),
        ],
    )
    .await;
    let mut known = named(&["Mary Ann", "Lee"]);
    known["names"][0]["goes_by"] = json!("Mary Ann");
    let regrouped = patient(
        &db,
        false,
        &[(PERSON, known), (FEED, named(&["Mary", "Ann", "Lee"]))],
    )
    .await;
    // Not listed: a person's edit, a name corrected in full, one gained, one split in two, two in another order, and a
    // record with no name.
    let split = patient(
        &db,
        false,
        &[
            (PERSON, named(&["ANN", "MARIE LEE"])),
            (FEED, named(&["ANN", "MARIE", "LEE"])),
        ],
    )
    .await;
    let turned = patient(
        &db,
        false,
        &[
            (PERSON, named(&["James", "Robert"])),
            (FEED, named(&["Robert", "James"])),
        ],
    )
    .await;
    let person = patient(
        &db,
        false,
        &[(FEED, named(&["Ann", "Marie"])), (PERSON, named(&["Ann"]))],
    )
    .await;
    let corrected = patient(
        &db,
        false,
        &[(PERSON, named(&["Ann", "Marie"])), (FEED, named(&["Zoe"]))],
    )
    .await;
    let gained = patient(
        &db,
        false,
        &[(PERSON, named(&["Ann"])), (FEED, named(&["Ann", "Marie"]))],
    )
    .await;
    let nameless = patient(
        &db,
        false,
        &[(PERSON, json!({})), (FEED, json!({ "names": [] }))],
    )
    .await;

    let ours = [
        &all, &middle, &mended, &first, &part, &initial, &different, &regrouped, &split, &turned,
        &person, &corrected, &gained, &nameless,
    ];
    let mut found: Vec<(String, i32, Vec<String>, Vec<String>)> = rows(
        &db,
        ERASED,
        "patient_id::text AS id, version, given_before, given_now",
        "patient_id",
        &ours,
    )
    .await
    .iter()
    .map(|r| {
        (
            r.get("id"),
            r.get("version"),
            r.get("given_before"),
            r.get("given_now"),
        )
    })
    .collect();
    found.sort();
    let list = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
    let mut want = vec![
        (
            initial.clone(),
            2,
            list(&["James", "Robert"]),
            list(&["JAMES", "R."]),
        ),
        (
            regrouped.clone(),
            2,
            list(&["Mary Ann", "Lee"]),
            list(&["Mary", "Ann", "Lee"]),
        ),
        (all.clone(), 2, list(&["Ann", "Marie"]), list(&[])),
        (middle.clone(), 2, list(&["Ann", "Marie"]), list(&["Ann"])),
        (mended.clone(), 2, list(&["Ann"]), list(&["Ann"])),
        (
            first.clone(),
            2,
            list(&["James", "Robert"]),
            list(&["ROBERT"]),
        ),
        (
            part.clone(),
            2,
            list(&["Ann", "Marie Lee"]),
            list(&["Ann", "Lee"]),
        ),
    ];
    want.sort();
    assert_eq!(found, want);
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_patient_with_a_word_for_a_number_is_listed_with_the_names_the_record_has_had() {
    let db = db().await;
    let named = |family: &str, value: &str| {
        json!({ "names": [{ "family": family }],
                "identifiers": [{ "system": "urn:hl7v2:WARDS", "value": value }] })
    };
    // Two people whom the feed wrote over each other; one person changed twice under one name; zeros; a real number.
    let mixed = patient(
        &db,
        false,
        &[
            (FEED, named("Ash", "Unknown")),
            (FEED, named("Birch", "Unknown")),
        ],
    )
    .await;
    let alone = patient(
        &db,
        false,
        &[
            (FEED, named("Cedar", "N/A")),
            (PERSON, named("CEDAR", "N/A")),
        ],
    )
    .await;
    let zeros = patient(&db, false, &[(PERSON, named("Elm", "000-0"))]).await;
    let real = patient(&db, false, &[(FEED, named("Fir", "NA-1"))]).await;
    let drill = patient(&db, true, &[(FEED, named("Gum", "UNKNOWN"))]).await;
    let merged = patient(&db, false, &[(FEED, named("Holly", "UNKNOWN"))]).await;
    merge(&db, &merged, &real, false).await;
    let ours = [&mixed, &alone, &zeros, &real, &drill, &merged];
    let found: Vec<(String, String, i64, i64)> = rows(
        &db,
        WORDS,
        "identifier, patient_id::text AS id, family_names, versions_by_feed",
        "patient_id",
        &ours,
    )
    .await
    .iter()
    .map(|r| {
        (
            r.get("identifier"),
            r.get("id"),
            r.get("family_names"),
            r.get("versions_by_feed"),
        )
    })
    .collect();
    assert_eq!(found.len(), 3, "{found:?}");
    for (word, id, names, by_feed) in [
        ("Unknown", mixed, 2, 2),
        ("N/A", alone, 1, 1),
        ("000-0", zeros, 1, 0),
    ] {
        assert!(
            found.contains(&(format!("urn:hl7v2:WARDS|{word}"), id, names, by_feed)),
            "{word}: {found:?}"
        );
    }
}

/// AD-61: an active allergy that says there is none, or whose code names no substance.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_patient_with_a_character_that_was_lost_is_listed_with_the_names_before() {
    let db = db().await;
    let named = |family: &str| json!({ "names": [{ "family": family, "given": ["Ann"] }] });
    let (whole, lost) = (named("Müller"), named("M\u{fffd}ller"));
    let over = patient(
        &db,
        false,
        &[
            (PERSON, whole.clone()),
            (FEED, lost.clone()),
            (PERSON, lost.clone()),
        ],
    )
    .await;
    // Put right once, and lost again: the later loss.
    let again = patient(
        &db,
        false,
        &[
            (FEED, lost.clone()),
            (PERSON, whole.clone()),
            (FEED, lost.clone()),
        ],
    )
    .await;
    let first = patient(&db, false, &[(FEED, lost.clone())]).await;
    // Not listed: whole, put right since, and a drill record.
    let fine = patient(&db, false, &[(FEED, whole.clone())]).await;
    let righted = patient(&db, false, &[(FEED, lost.clone()), (PERSON, whole.clone())]).await;
    let drill = patient(&db, true, &[(FEED, lost.clone())]).await;

    let mut found: Vec<(String, i32, i32, Option<String>)> = rows(
        &db,
        LOST,
        "patient_id::text AS id, version_now, lost_in_version, names_before -> 0 ->> 'family' AS before",
        "patient_id",
        &[&over, &again, &first, &fine, &righted, &drill],
    )
    .await
    .iter()
    .map(|r| {
        (
            r.get("id"),
            r.get("version_now"),
            r.get("lost_in_version"),
            r.get("before"),
        )
    })
    .collect();
    found.sort();
    let mut want = vec![
        (over, 3, 2, Some("Müller".to_string())),
        (again, 3, 3, Some("Müller".to_string())),
        (first, 1, 1, None),
    ];
    want.sort();
    assert_eq!(found, want);
}

/// ER-12, H-046: zeros for a date of death reported one for a living patient. The words are the feed's own, so the check
/// cannot drift from what the feed writes.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_death_a_feed_reported_with_an_unreadable_date_is_listed_until_it_is_withdrawn() {
    use electronic_health_record::death::{Actor, Assertion, Occurred, Source, Status, Step};
    use electronic_health_record::death_store;
    use electronic_health_record::interop::hl7_adt::{
        FUTURE_DEATH_DATE, PLACEHOLDER_DEATH_DATE, UNREADABLE_DEATH_DATE,
    };

    let db = db().await;
    let feed = || Actor::Feed("mllp:data-check".into());
    let person = || Actor::Person("data-check-test".into());
    let not_known = |reason: &str| Occurred::NotKnown {
        reason: reason.into(),
    };
    let reported = async |drill: bool, by: Actor, occurred: Occurred| {
        let id = patient(&db, drill, &[(PERSON, numbers(&[]))]).await;
        let assertion = Assertion {
            source: Source::OtherSystem,
            reported_by: by,
            occurred,
            status: Status::Reported,
            reason: "data-check-test".into(),
        };
        let stored = death_store::report(&db, &id, &assertion).await.unwrap();
        (id, stored)
    };
    let step = async |id: &str, stored: &death_store::StoredAssertion, to: Status| {
        let step = Step {
            to,
            by: person(),
            reason: "data-check-test".into(),
        };
        death_store::advance(&db, id, &stored.id, stored.version, &step)
            .await
            .unwrap();
    };

    let (waits, _) = reported(false, feed(), not_known(UNREADABLE_DEATH_DATE)).await;
    let (confirmed, stored) = reported(false, feed(), not_known(UNREADABLE_DEATH_DATE)).await;
    step(&confirmed, &stored, Status::Verified).await;
    // Not listed: withdrawn, a person's report, a date that was read, another reason for having none, and a drill record.
    let (withdrawn, stored) = reported(false, feed(), not_known(UNREADABLE_DEATH_DATE)).await;
    step(&withdrawn, &stored, Status::WithdrawnInError).await;
    let (by_hand, _) = reported(false, person(), not_known(UNREADABLE_DEATH_DATE)).await;
    let known = Occurred::Known {
        at: "2026-11-04".into(),
    };
    let (dated, _) = reported(false, feed(), known).await;
    let (future, _) = reported(false, feed(), not_known(FUTURE_DEATH_DATE)).await;
    let (said_dead, _) = reported(false, feed(), not_known(PLACEHOLDER_DEATH_DATE)).await;
    let (drill, _) = reported(true, feed(), not_known(UNREADABLE_DEATH_DATE)).await;

    let ours = [
        &waits, &confirmed, &withdrawn, &by_hand, &dated, &future, &said_dead, &drill,
    ];
    let columns = "patient_id::text AS id, status_now, confirmed_by_a_person, reported_by";
    let found: Vec<(String, String, bool, String)> = rows(&db, ZEROS, columns, "patient_id", &ours)
        .await
        .iter()
        .map(|r| {
            (
                r.get("id"),
                r.get("status_now"),
                r.get("confirmed_by_a_person"),
                r.get("reported_by"),
            )
        })
        .collect();
    let by = "mllp:data-check".to_string();
    // The confirmed one first: it has locked the patient out.
    assert_eq!(
        found,
        [
            (confirmed, "verified".to_string(), true, by.clone()),
            (waits, "reported".to_string(), false, by),
        ]
    );
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn an_active_allergy_that_says_there_is_none_is_listed() {
    let db = db().await;
    let ours = patient(&db, false, &[(PERSON, numbers(&[]))]).await;
    let drill = patient(&db, true, &[(PERSON, numbers(&[]))]).await;
    let null_flavor = "http://terminology.hl7.org/CodeSystem/v3-NullFlavor";
    let plain = |substance: &str| json!({ "substance": substance });
    let coded = |system: &str, code: &str| json!({ "substance": "Latex", "coding": { "system": system, "code": code } });
    let mut want = Vec::new();
    for (patient, statuses, body, listed) in [
        (&ours, &["active"][..], plain("N.K.D.A."), true),
        (&ours, &["active"], plain("nil known"), true),
        (&ours, &["active"], plain("--"), true),
        (&ours, &["active"], coded(null_flavor, "UNK"), true),
        (
            &ours,
            &["active"],
            coded("http://snomed.info/sct", "716186003"),
            true,
        ),
        (&ours, &["active"], plain("No known food allergy"), true),
        (&ours, &["active"], plain("Nil-known drug allergies"), true),
        (&ours, &["active"], plain("Nothing found (NKDA)"), true),
        (&ours, &["active"], plain("Denies allergies"), true),
        (
            &ours,
            &["active"],
            coded("http://snomed.info/sct", "409137002"),
            true,
        ),
        (&ours, &["active"], plain("Nilstat"), false),
        (&ours, &["active"], plain("Unknown antibiotic"), false),
        (
            &ours,
            &["active"],
            coded("http://snomed.info/sct", "111088007"),
            false,
        ),
        (&ours, &["active", "entered-in-error"], plain("NKDA"), false),
        (&drill, &["active"], plain("NKDA"), false),
    ] {
        let id = uuid(&db).await;
        for (n, status) in (1_i32..).zip(statuses) {
            sqlx::query(
                "INSERT INTO allergy_versions (allergy_id, version, patient_id, author, status, body) \
                 VALUES ($1::uuid, $2, $3::uuid, 'data-check-test', $4, $5)",
            )
            .bind(&id)
            .bind(n)
            .bind(patient)
            .bind(status)
            .bind(&body)
            .execute(&db)
            .await
            .expect("insert an allergy");
        }
        if listed {
            want.push(id);
        }
    }
    let columns = "allergy_id::text AS id";
    let mut found: Vec<String> = rows(&db, SAY_NONE, columns, "patient_id", &[&ours, &drill])
        .await
        .iter()
        .map(|r| r.get("id"))
        .collect();
    found.sort();
    want.sort();
    assert_eq!(found, want);
}

/// AD-49 for AD-44: a patient the feed registered who has no number, then or now.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_patient_the_feed_registered_with_no_number_is_listed_while_they_have_none() {
    let db = db().await;
    let none = || numbers(&[]);
    let one = || numbers(&[("urn:mrn", "7")]);
    let bare = patient(&db, false, &[(FEED, none()), (PERSON, none())]).await;
    // A record with no list of numbers at all says the same.
    let absent = patient(
        &db,
        false,
        &[(FEED, json!({ "names": [{ "family": "Datacheck" }] }))],
    )
    .await;
    let numbered = patient(&db, false, &[(FEED, one())]).await;
    let since = patient(&db, false, &[(FEED, none()), (FEED, one())]).await;
    let by_hand = patient(&db, false, &[(PERSON, none())]).await;
    let drill = patient(&db, true, &[(FEED, none())]).await;
    let merged = patient(&db, false, &[(FEED, none())]).await;
    merge(&db, &merged, &numbered, false).await;
    let ours = [&bare, &absent, &numbered, &since, &by_hand, &drill, &merged];
    let found: Vec<(String, i32)> = rows(
        &db,
        UNNUMBERED,
        "patient_id::text AS id, version_now",
        "patient_id",
        &ours,
    )
    .await
    .iter()
    .map(|r| (r.get("id"), r.get("version_now")))
    .collect();
    assert_eq!(found, [(bare, 2), (absent, 1)]);
}

/// AD-49 for AD-44: a family name shown because a message put it there, which may be a former one.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_family_name_a_feed_message_put_on_show_is_listed_while_it_is_shown() {
    let db = db().await;
    let named = |families: &[&str]| {
        let names: Vec<Value> = families.iter().map(|f| json!({ "family": f })).collect();
        json!({ "names": names })
    };
    // The defect's two shapes: a message with the old name first, and a registration with more than one.
    let swapped = patient(
        &db,
        false,
        &[
            (PERSON, named(&["Married"])),
            (FEED, named(&["Maiden", "MARRIED"])),
        ],
    )
    .await;
    let alone = patient(
        &db,
        false,
        &[(PERSON, named(&["Before"])), (FEED, named(&["After"]))],
    )
    .await;
    let registered = patient(&db, false, &[(FEED, named(&["Maiden", "Married"]))]).await;
    // Not these: a person's change, one since put right, the same name in capitals, one name twice, drill, merged away.
    let by_hand = patient(
        &db,
        false,
        &[(PERSON, named(&["Old"])), (PERSON, named(&["New", "Old"]))],
    )
    .await;
    let mended = patient(
        &db,
        false,
        &[
            (PERSON, named(&["Right"])),
            (FEED, named(&["Wrong", "Right"])),
            (PERSON, named(&["Right", "Wrong"])),
        ],
    )
    .await;
    let capitals = patient(
        &db,
        false,
        &[(PERSON, named(&["Smith"])), (FEED, named(&["SMITH"]))],
    )
    .await;
    let twice = patient(&db, false, &[(FEED, named(&["Smith", "SMITH"]))]).await;
    let drill = patient(&db, true, &[(FEED, named(&["Maiden", "Married"]))]).await;
    let merged = patient(&db, false, &[(FEED, named(&["Maiden", "Married"]))]).await;
    merge(&db, &merged, &alone, false).await;
    let ours = [
        &swapped,
        &alone,
        &registered,
        &by_hand,
        &mended,
        &capitals,
        &twice,
        &drill,
        &merged,
    ];
    let found: Vec<(String, String, Option<String>, Option<bool>)> = rows(
        &db,
        SHOWN,
        "patient_id::text AS id, how, family_before, earlier_still_held",
        "patient_id",
        &ours,
    )
    .await
    .iter()
    .map(|r| {
        (
            r.get("id"),
            r.get("how"),
            r.get("family_before"),
            r.get("earlier_still_held"),
        )
    })
    .collect();
    let want = |id: String, how: &str, before: Option<&str>, held: bool| {
        (id, how.to_string(), before.map(str::to_string), Some(held))
    };
    assert_eq!(
        found,
        [
            want(swapped, "changed", Some("Married"), true),
            want(alone, "changed", Some("Before"), false),
            want(registered, "registered", None, false),
        ]
    );
}
