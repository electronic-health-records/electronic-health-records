//! The character set of an HL7 v2 message (FH-11, H-012).
//!
//! MSH-18 names the set the bytes are in (HL7 table 0211). A message is read in that set or not at all: no byte is
//! ever replaced, because a name with a replacement character in it is a wrong name.
//!
//! | MSH-18 | The bytes are read as |
//! | --- | --- |
//! | empty | UTF-8. HL7 says ASCII, which is part of it |
//! | `UNICODE UTF-8`, `UNICODE`, `UTF-8`, `UTF8` | UTF-8 |
//! | `ASCII` | ASCII |
//! | `8859/1` to `8859/16` (there is no 12) | that part of ISO 8859; in `8859/1`, `0x92` is the curly apostrophe |
//! | anything else | refused, unless every byte is ASCII |
//!
//! Two messages that name ISO 8859 are refused as well. One holds a byte from `0x80` to `0x9F`, which is a control code
//! in every part. Only `0x92` in `8859/1` is taken: Windows' set has all of that part and writes its curly apostrophe so,
//! in a name such as O’Neill (OQ-FH1). The other bytes are letters in the sets of DOS and the Mac, so they could be read
//! two ways. The other message is also valid UTF-8, so either the name of the set or the text is wrong, and nothing here
//! can tell which.
//!
//! Patient administration reads its feed by the same rule: `operations/hl7/character-sets.csv` is tested in both.
//!
//! Only the first set is used when MSH-18 repeats. The others are for text that switches set by an escape (`\C..\`,
//! `\M..\`), which is not read.

use encoding_rs::{Encoding, WINDOWS_1252};
use std::borrow::Cow;

/// Why a message that names no character set, and is not UTF-8, is refused (EAD-11). Every reason here is a sentence
/// with no value from the message in it.
pub const NOT_UTF8: &str = "the message is not UTF-8 and names no other character set in MSH-18: the sender must correct it";

/// Why a message is refused when it names UTF-8 or ASCII and is not in it.
pub const NOT_AS_DECLARED: &str =
    "the message is not in the character set MSH-18 names: the sender must correct it";

/// Why a message in a part of ISO 8859 is refused when one of its bytes is not a character there.
pub const NOT_A_CHARACTER: &str = "a byte of the message is no character in the set MSH-18 names (it may be a Windows set): the sender must correct it";

/// Why a message that names ISO 8859 and is valid UTF-8 as well is refused.
pub const TWO_READINGS: &str = "MSH-18 names an ISO 8859 set and the text also reads as UTF-8, so which is meant cannot be told: the sender must correct it";

/// Why a message in some other set is refused.
pub const SET_NOT_READ: &str = "MSH-18 names a character set this feed does not read (it reads UTF-8, ASCII and 8859/1 to 8859/16): the sender must correct it";

/// A message's text, and what to answer it in.
#[derive(Debug, PartialEq, Eq)]
pub struct Decoded<'a> {
    /// The text.
    pub text: Cow<'a, str>,
    /// The set the sender reads its answer in.
    pub set: Set,
}

/// The set an answer is written in: the one the message came in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Set {
    /// UTF-8, or ASCII, which is part of it.
    Utf8,
    /// A part of ISO 8859, and its name in table 0211.
    Iso8859(&'static Encoding, String),
}

/// A message that could not be read.
#[derive(Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// The message as near to what was sent as text can be, for a person to read: a replacement character stands for each
    /// part that is not a character. Never to be applied.
    pub shown: String,
    /// Why, with no value in it.
    pub why: &'static str,
}

/// The message in `bytes`, in the character set it says it is in.
///
/// # Errors
/// [`Unreadable`] when it is not in that set, or the set is not one this reads.
pub fn decode(bytes: &[u8]) -> Result<Decoded<'_>, Unreadable> {
    let utf8 = std::str::from_utf8(bytes);
    let lossy = || String::from_utf8_lossy(bytes).into_owned();
    let refuse = |shown: String, why| Err(Unreadable { shown, why });
    // MSH is found, and MSH-18 read, before the set is known: both are plain ASCII, as is every set that is read here.
    let declared = declared(&String::from_utf8_lossy(bytes));

    if let Some(encoding) = iso_8859(&declared) {
        let set = Set::Iso8859(encoding, declared);
        return match utf8 {
            Ok(text) if text.is_ascii() => Ok(Decoded {
                text: Cow::Borrowed(text),
                set,
            }),
            Ok(text) => refuse(text.to_string(), TWO_READINGS),
            Err(_) => match characters(encoding, bytes) {
                Some(text) => Ok(Decoded {
                    text: Cow::Owned(text),
                    set,
                }),
                None => refuse(shown_in(encoding, bytes), NOT_A_CHARACTER),
            },
        };
    }
    let any_utf8 = matches!(
        declared.as_str(),
        "" | "UNICODE UTF-8" | "UNICODE" | "UTF-8" | "UTF8"
    );
    match utf8 {
        Ok(text) if any_utf8 || text.is_ascii() => Ok(Decoded {
            text: Cow::Borrowed(text),
            set: Set::Utf8,
        }),
        _ if declared.is_empty() => refuse(lossy(), NOT_UTF8),
        _ if any_utf8 || declared == "ASCII" => refuse(lossy(), NOT_AS_DECLARED),
        _ => refuse(lossy(), SET_NOT_READ),
    }
}

/// An answer as bytes in `set`. One that is all ASCII is the same bytes in every set and is left as it is; any other, in
/// a part of ISO 8859, says so in its own MSH-18.
#[must_use]
pub fn encode(answer: &str, set: &Set) -> Vec<u8> {
    if let Set::Iso8859(encoding, name) = set
        && !answer.is_ascii()
        && let Some(named) = with_set_named(answer, name)
    {
        let (bytes, _, lost) = encoding.encode(&named);
        // What is not ASCII in an answer is what it echoes from the message, so the set has it. If not, UTF-8 is whole.
        if !lost {
            return bytes.into_owned();
        }
    }
    answer.as_bytes().to_vec()
}

/// The first set MSH-18 names, in capitals and without spaces around it; empty when there is none.
fn declared(text: &str) -> String {
    let msh = text.split(['\r', '\n']).next().unwrap_or("");
    let field = msh
        .strip_prefix("MSH")
        .and_then(|rest| rest.chars().next())
        .and_then(|separator| msh.split(separator).nth(17))
        .unwrap_or("");
    let repeats = msh.chars().nth(5).unwrap_or('~');
    field
        .split(repeats)
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase()
}

/// The part of ISO 8859 that `8859/n` names.
///
/// The library's sets are those of the web, which differ from ISO 8859 in two ways that do not reach here: parts 1, 9 and
/// 11 have Windows characters from `0x80` to `0x9F`, which [`characters`] refuses.
fn iso_8859(name: &str) -> Option<&'static Encoding> {
    let part = name.strip_prefix("8859/")?;
    if part.starts_with('0') || !part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Encoding::for_label(format!("iso-8859-{part}").as_bytes())
}

/// Windows' curly apostrophe.
const APOSTROPHE: u8 = 0x92;

/// A byte that is a control code in every part of ISO 8859, but for the apostrophe that Windows puts in part 1 (which is
/// `WINDOWS_1252` in the library).
fn is_control(encoding: &'static Encoding, byte: u8) -> bool {
    (0x80..=0x9f).contains(&byte) && !(byte == APOSTROPHE && encoding == WINDOWS_1252)
}

/// `bytes` as text when every one is a character in the set.
fn characters(encoding: &'static Encoding, bytes: &[u8]) -> Option<String> {
    if bytes.iter().any(|b| is_control(encoding, *b)) {
        return None;
    }
    encoding
        .decode_without_bom_handling_and_without_replacement(bytes)
        .map(Cow::into_owned)
}

/// `bytes` as text for a person, with a replacement character for each that is no character in the set.
fn shown_in(encoding: &'static Encoding, bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| characters(encoding, &[*b]).unwrap_or_else(|| '\u{fffd}'.to_string()))
        .collect()
}

/// `answer` with `name` in its MSH-18.
fn with_set_named(answer: &str, name: &str) -> Option<String> {
    let (msh, rest) = answer.split_once('\r')?;
    let separator = msh.strip_prefix("MSH")?.chars().next()?;
    let mut fields: Vec<&str> = msh.split(separator).collect();
    if fields.len() < 18 {
        fields.resize(18, "");
    }
    *fields.get_mut(17)? = name;
    Some(format!("{}\r{rest}", fields.join(&separator.to_string())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(set: &str, name: &[u8]) -> Vec<u8> {
        let mut m =
            format!("MSH|^~\\&|REG|C|EHR|H|20260105||ADT^A28|M-1|P|2.5||||||{set}\rPID|1||9||")
                .into_bytes();
        m.extend_from_slice(name);
        m.push(b'\r');
        m
    }

    fn read(set: &str, name: &[u8]) -> Result<String, &'static str> {
        decode(&message(set, name))
            .map(|d| {
                let text = d.text.trim_end().to_string();
                text.rsplit('|').next().unwrap().to_string()
            })
            .map_err(|e| e.why)
    }

    #[test]
    fn a_name_is_read_in_the_set_that_is_declared() {
        for (set, bytes, name) in [
            ("", "Siân".as_bytes(), "Siân"),
            ("UNICODE UTF-8", "Siân".as_bytes(), "Siân"),
            ("unicode utf-8 ", "Siân".as_bytes(), "Siân"),
            ("UTF-8", "Siân".as_bytes(), "Siân"),
            ("ASCII", b"Sian", "Sian"),
            ("8859/1", b"Si\xe2n", "Siân"),
            ("8859/1", b"Sian", "Sian"),
            ("8859/1~ISO IR87", b"Si\xe2n", "Siân"),
            ("8859/2", b"\xa3uk", "Łuk"),
            ("8859/5", b"\xb8\xd2\xd0\xdd", "Иван"),
            ("8859/7", b"\xc3\xe9\xdc\xed\xed\xe7\xf2", "Γιάννης"),
            ("8859/9", b"I\xfe\xfdk", "Işık"),
            ("8859/14", b"Hyw\xf0n", "Hywŵn"),
            ("8859/15", b"B\xbduf", "Bœuf"),
            // Every byte is ASCII, so the set does not matter.
            ("ISO IR87", b"Sian", "Sian"),
        ] {
            assert_eq!(read(set, bytes).as_deref(), Ok(name), "{set}");
        }
    }

    #[test]
    fn a_message_that_is_not_in_its_set_is_refused_and_no_byte_is_replaced() {
        for (set, bytes, why) in [
            ("", &b"Si\xe2n"[..], NOT_UTF8),
            ("UNICODE UTF-8", b"Si\xe2n", NOT_AS_DECLARED),
            ("ASCII", b"Si\xe2n", NOT_AS_DECLARED),
            ("ASCII", "Siân".as_bytes(), NOT_AS_DECLARED),
            // DOS's ü and ö, the two ends of the control codes, Windows' apostrophe where the other letters of its set
            // would differ, and places that parts 3 and 7 leave empty.
            ("8859/1", b"M\x81ller", NOT_A_CHARACTER),
            ("8859/1", b"J\x94rg", NOT_A_CHARACTER),
            ("8859/2", b"O\x92Neill", NOT_A_CHARACTER),
            ("8859/9", b"a\x80", NOT_A_CHARACTER),
            ("8859/2", b"a\x9f", NOT_A_CHARACTER),
            ("8859/3", b"a\xa5", NOT_A_CHARACTER),
            ("8859/7", b"a\xff", NOT_A_CHARACTER),
            // Named wrongly by a sender that writes UTF-8; and a Polish name in capitals that happens to be UTF-8.
            ("8859/1", "Siân".as_bytes(), TWO_READINGS),
            ("8859/2", b"P\xd3\xa3TORAK", TWO_READINGS),
            ("ISO IR87", b"Si\xe2n", SET_NOT_READ),
            ("ISO IR87", "Siân".as_bytes(), SET_NOT_READ),
            ("8859/12", b"Si\xe2n", SET_NOT_READ),
            ("8859/99", b"Si\xe2n", SET_NOT_READ),
            ("8859/01", b"Si\xe2n", SET_NOT_READ),
            ("8859/", b"Si\xe2n", SET_NOT_READ),
        ] {
            assert_eq!(read(set, bytes), Err(why), "{set}");
        }
        let shown = decode(&message("8859/1", b"M\xfcller O\x92Neill J\x94rg"))
            .unwrap_err()
            .shown;
        assert!(
            shown.contains("Müller O\u{2019}Neill J\u{fffd}rg"),
            "{shown}"
        );
        // No header, so no set: as when none is named.
        assert_eq!(decode(b"\xff\xfe").unwrap_err().why, NOT_UTF8);
        assert!(decode(b"").is_ok() && decode(b"MSH").is_ok());
    }

    #[test]
    fn the_messages_both_feeds_are_tested_with_are_read_as_the_table_says() {
        // OQ-FH1: `charset.rs` of patient administration has this test too.
        let table = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../operations/hl7/character-sets.csv"
        ))
        .unwrap();
        let mut seen = 0;
        for line in table.lines().skip(1) {
            let [set, bytes, name] = line.split(',').collect::<Vec<_>>()[..] else {
                panic!("{line}");
            };
            let bytes: Vec<u8> = bytes
                .split(' ')
                .map(|b| u8::from_str_radix(b, 16).unwrap())
                .collect();
            let read = read(set, &bytes).ok();
            assert_eq!(
                read.as_deref(),
                (name != "refused").then_some(name),
                "{line}"
            );
            seen += 1;
        }
        assert!(seen > 20, "{seen}");
    }

    #[test]
    fn a_reason_fits_in_an_acknowledgement_with_the_words_before_it() {
        for why in [
            NOT_UTF8,
            NOT_AS_DECLARED,
            NOT_A_CHARACTER,
            TWO_READINGS,
            SET_NOT_READ,
        ] {
            let room = super::super::hl7_adt::MSA_TEXT_MAX - crate::adt_feed::KEPT_NOTE.len() - 2;
            assert!(why.len() <= room, "{} over {room}: {why}", why.len());
        }
    }

    #[test]
    fn an_answer_is_in_the_senders_set_and_says_so_only_when_that_matters() {
        let latin = decode(&message("8859/1", b"Si\xe2n")).unwrap().set;
        let plain = "MSH|^~\\&|EHR|H|REG|C|1||ACK|A|P|2.5\rMSA|AA|M-1\r";
        assert_eq!(encode(plain, &latin), plain.as_bytes());
        let accent = plain.replace("REG", "RÉG");
        assert_eq!(encode(&accent, &Set::Utf8), accent.as_bytes());
        assert_eq!(
            encode(&accent, &latin),
            b"MSH|^~\\&|EHR|H|R\xc9G|C|1||ACK|A|P|2.5||||||8859/1\rMSA|AA|M-1\r"
        );
        // Longer headers keep their other fields; a character the set lacks sends the whole answer in UTF-8.
        let long = accent.replace("|2.5\r", "|2.5||||||X|en\r");
        assert!(
            encode(&long, &latin)
                .windows(11)
                .any(|w| w == b"|8859/1|en\r")
        );
        let beyond = plain.replace("REG", "Ł");
        assert_eq!(encode(&beyond, &latin), beyond.as_bytes());
        // Nothing to put it in.
        assert_eq!(encode("é", &latin), "é".as_bytes());
    }
}
