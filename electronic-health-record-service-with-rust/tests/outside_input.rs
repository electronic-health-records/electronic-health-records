//! EH-23: what comes from outside is refused, never a crash, however deeply it nests and whatever characters it holds.
//! Every case runs on a thread with the 2 MiB stack a server worker has; an overflow aborts the test program.

use electronic_health_record::interop::fhir_patient::{MAX_JSON_DEPTH, from_fhir_json};
use electronic_health_record::interop::hl7_adt::patient_from_adt;
use electronic_health_record::interop::hl7_charset;
use electronic_health_record_domain::{
    assessments, disclosure_rules, metric_registry, missed, pathways, refusal_rules, task_rules,
};

fn on_a_worker_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(f)
        .expect("a thread")
        .join()
        .expect("no panic")
}

/// A Patient holding `levels` resources, each inside the last.
fn contained(levels: usize) -> String {
    let mut p = r#"{"resourceType":"Patient"}"#.to_string();
    for _ in 0..levels {
        p = format!(r#"{{"resourceType":"Patient","contained":[{p}]}}"#);
    }
    p
}

/// A Patient with an extension `levels` extensions deep.
fn extended(levels: usize) -> String {
    let mut e = r#"{"url":"urn:x","valueCoding":{"code":"é"}}"#.to_string();
    for _ in 0..levels {
        e = format!(r#"{{"url":"urn:x","extension":[{e}]}}"#);
    }
    format!(r#"{{"resourceType":"Patient","extension":[{e}]}}"#)
}

fn refused(text: String) -> Option<String> {
    on_a_worker_stack(move || from_fhir_json(&text).err().map(|e| e.0.join("; ")))
}

#[test]
fn a_deeply_nested_fhir_patient_is_refused_before_the_typed_model_reads_it() {
    let too_deep = format!("nested more than {MAX_JSON_DEPTH} deep");
    // 63 levels of resources is the most the JSON reader lets through, and it took the whole stack.
    for text in [contained(63), contained(40), extended(61), extended(20)] {
        let why = refused(text).expect("refused");
        assert!(why.contains(&too_deep), "{why}");
    }
    // Past the JSON reader's own limit, and far past it.
    for levels in [100, 100_000] {
        assert!(refused(extended(levels)).is_some(), "{levels}");
    }
}

#[test]
fn a_fhir_patient_nested_as_deep_as_the_limit_is_still_read() {
    // The resource and its list, 14 extensions of one object and one list each, the last one and its coding: 32.
    assert_eq!(MAX_JSON_DEPTH, 32);
    assert_eq!(refused(extended(14)), None);
    assert!(refused(extended(15)).is_some());
}

/// Characters of two, three and four bytes, a combining mark, a byte order mark and a right-to-left mark.
const AWKWARD: [&str; 6] = ["é", "中", "𝄞", "\u{301}", "\u{feff}", "\u{200f}"];

#[test]
fn multi_byte_text_anywhere_in_a_fhir_patient_never_crashes_the_reader() {
    let whole = r#"{"resourceType":"Patient","name":[{"family":"Jones","given":["Ann"]}],"birthDate":"1980-03-14","gender":"female","identifier":[{"system":"urn:x","value":"1"}],"telecom":[{"system":"phone","value":"029"}],"address":[{"postalCode":"CF10"}],"deceasedDateTime":"2026-01-02"}"#;
    on_a_worker_stack(move || {
        for (at, _) in whole.char_indices() {
            for c in AWKWARD {
                let mut text = whole.to_string();
                text.insert_str(at, c);
                let _ = from_fhir_json(&text);
            }
            let _ = from_fhir_json(whole.split_at(at).0);
        }
    });
}

const ADT: &str = "MSH|^~\\&|REG|CLINIC|EHR|HOSP|20261021090000||ADT^A28^ADT_A05|MSG1|P|2.5\r\
PID|1||9434765919^^^NHS^NH~H1^^^HOSP^MR||Jones^Ann^Mary~Smith^Ann||19800314|F|||1 High St^^Cardiff^^CF10 1AA||029 2000 0000~^^^ann@example.org\r\
PV1|1|O\r";

#[test]
fn multi_byte_and_cut_off_hl7_messages_never_crash_the_reader() {
    on_a_worker_stack(|| {
        let read = patient_from_adt(ADT)
            .map(|_| ())
            .map_err(|e| format!("{e:?}"));
        assert_eq!(read, Ok(()), "the sample itself is read");
        for (at, _) in ADT.char_indices() {
            for c in AWKWARD {
                let mut text = ADT.to_string();
                text.insert_str(at, c);
                let _ = patient_from_adt(&text);
            }
            let _ = patient_from_adt(ADT.split_at(at).0);
        }
        for at in 0..=ADT.len() {
            for bad in [&[0xff_u8][..], &[0xc3], &[0xf0, 0x9d], &[0x1b]] {
                let mut bytes = ADT.as_bytes().to_vec();
                bytes.splice(at..at, bad.iter().copied());
                if let Ok(decoded) = hl7_charset::decode(&bytes) {
                    let _ = patient_from_adt(&decoded.text);
                }
            }
        }
        for separator in ["|", "^", "~", "&", "\\", "\r"] {
            let _ = patient_from_adt(&format!("{ADT}{}", separator.repeat(100_000)));
        }
    });
}

/// Awkward characters dropped into a good file, and the file cut off there: read or refused, never a crash.
#[test]
fn multi_byte_and_cut_off_rules_files_never_crash_their_readers() {
    const DISCLOSURE: &str = "[pack]\nid = \"t\"\nplace = \"Tŷ Coch\"\nlaw_as_of = \"2026-11-27\"\n\
        [[rule]]\nkey = \"strength\"\nvalue = \"considered\"\nsource = \"test\"\n";
    type Reader = fn(&str) -> bool;
    let files: [(&str, Reader); 6] = [
        (
            include_str!("../electronic-health-record-domain/src/task_rules.toml"),
            |t| task_rules::parse(t, "f").is_ok(),
        ),
        (DISCLOSURE, |t| disclosure_rules::parse(t, "f").is_ok()),
        (
            include_str!("../electronic-health-record-domain/src/refusal_rules_england_wales.toml"),
            |t| refusal_rules::parse(t, "f").is_ok(),
        ),
        (
            include_str!("../electronic-health-record-domain/src/missed_reasons.toml"),
            |t| missed::parse(t, "f").is_ok(),
        ),
        (
            include_str!("../electronic-health-record-domain/src/assessment_forms.toml"),
            |t| assessments::parse(t).is_ok(),
        ),
        (
            include_str!("../electronic-health-record-domain/src/suspicion_pathways.toml"),
            |t| pathways::parse(t).is_ok(),
        ),
    ];
    on_a_worker_stack(move || {
        for (good, read) in files {
            let first = good.lines().find(|l| !l.starts_with('#')).unwrap_or("");
            assert!(read(good), "the good file starting {first:?} is read");
            // Every position in a short file; some hundreds spread over a long one.
            let step = (good.len() / 700).max(1);
            for (at, _) in good.char_indices().step_by(step) {
                for c in AWKWARD {
                    let mut text = good.to_string();
                    text.insert_str(at, c);
                    let _ = read(&text);
                }
                let _ = read(good.split_at(at).0);
            }
        }
    });
}

/// Files a site supplies: nesting of each kind TOML has.
#[test]
fn a_hostile_rules_file_is_refused_never_a_crash() {
    let deep = 100_000;
    let bombs = [
        format!("x = {}{}", "[".repeat(deep), "]".repeat(deep)),
        format!("x = {}", "{a = ".repeat(deep)),
        format!("{} = 1", vec!["a"; deep].join(".")),
        format!("[{}]", vec!["a"; deep].join(".")),
        format!("[[{}]]", vec!["a"; deep].join(".")),
        "x = \"é".to_string(),
        "é = 中".to_string(),
        "\u{feff}[[rule]]\nid = \"𝄞".to_string(),
    ];
    on_a_worker_stack(move || {
        for text in &bombs {
            let name = text.chars().take(12).collect::<String>();
            assert!(task_rules::parse(text, "f").is_err(), "task rules: {name}");
            assert!(
                disclosure_rules::parse(text, "f").is_err(),
                "disclosure: {name}"
            );
            assert!(refusal_rules::parse(text, "f").is_err(), "refusal: {name}");
            assert!(missed::parse(text, "f").is_err(), "missed reasons: {name}");
            assert!(assessments::parse(text).is_err(), "assessments: {name}");
            assert!(pathways::parse(text).is_err(), "pathways: {name}");
            assert!(metric_registry::parse(text).is_err(), "metrics: {name}");
        }
    });
}
