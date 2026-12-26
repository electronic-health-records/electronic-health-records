//! The character set of an inbound message (FND-27, FR-271).
//!
//! A message is read in the set MSH-18 names, or refused: UTF-8 (also when it names none) or a part of ISO 8859. One that
//! is all ASCII is the same in every set. One that names ISO 8859 and is valid UTF-8 as well could be read two ways, so it
//! is refused. So is one with a byte from `0x80` to `0x9F`, a control code in ISO 8859 and a letter in the sets of DOS and
//! the Mac, but for `0x92` in `8859/1`: Windows' set has all of that part and writes the curly apostrophe of O’Neill so.
//! The electronic health record reads its feed by the same rule: `operations/hl7/character-sets.csv` is tested in both.
//!
//! A byte is never replaced: a name with a replacement character in it is a wrong name. So a message
//! is refused too when it came with one, or when an escape (`\XE2\`) holds bytes that are not UTF-8, because the escape is
//! read as UTF-8 whatever the set is, and the reader would put a replacement character there (FH-13).

use super::ack::{AckCode, Inbound, ack_to};
use super::{Message, SegmentRead, parse_message, unescape_value};
use encoding_rs::Encoding;
use std::borrow::Cow;

/// Why a message that is not in the set it names is refused.
const NOT_IN_ITS_SET: &str = "the text is not in the character set MSH-18 names (UNICODE UTF-8, also when it names none, or 8859/1 to 8859/16)";

/// Why a message that names ISO 8859 and is valid UTF-8 as well is refused.
const TWO_READINGS: &str = "MSH-18 names an ISO 8859 set and the text also reads as UTF-8, so which is meant cannot be told";

/// Windows' curly apostrophe.
const APOSTROPHE: u8 = 0x92;

/// A message whose text cannot be read, with the acknowledgement that says so: an AE, because nothing was stored and the
/// sender can send it again in a set we read.
pub struct Unreadable {
    pub ack: String,
}

/// The text of `bytes`, in the character set the message is in.
pub fn decode(bytes: &[u8]) -> Result<Cow<'_, str>, Unreadable> {
    let utf8 = std::str::from_utf8(bytes);
    if let Ok(text) = utf8
        && text.is_ascii()
    {
        return whole(Cow::Borrowed(text));
    }
    // Only for the header, which is plain letters and digits. A batch has its messages after its own header.
    let rough = String::from_utf8_lossy(bytes);
    let header = rough
        .find("MSH|")
        .and_then(|at| rough.get(at..))
        .and_then(|message| parse_message(message).ok());
    let named = header
        .as_ref()
        .and_then(|m| m.segment("MSH"))
        .map(|msh| msh.raw(18))
        .and_then(|sets| {
            sets.split('~')
                .next()
                .map(|s| s.trim().to_ascii_uppercase())
        })
        .unwrap_or_else(String::new);
    match (utf8, named.as_str()) {
        (Ok(text), "" | "UNICODE UTF-8" | "UNICODE" | "UTF-8" | "UTF8") => {
            whole(Cow::Borrowed(text))
        }
        (Ok(_), name) if part_of_8859(name).is_some() => {
            Err(refused(header.as_ref(), TWO_READINGS))
        }
        (Ok(_), _) => Err(refused(header.as_ref(), NOT_IN_ITS_SET)),
        (Err(_), name) => match in_set(bytes, name) {
            Some(text) => whole(Cow::Owned(text)),
            None => Err(refused(header.as_ref(), NOT_IN_ITS_SET)),
        },
    }
}

/// `text`, unless a character of it was lost on the way here or would be when its escapes are read.
fn whole(text: Cow<'_, str>) -> Result<Cow<'_, str>, Unreadable> {
    // Value by value: an escape never crosses a separator, and the `\` of MSH-2 opens none.
    let lost = text
        .split(['\r', '\n', '|', '^', '~', '&'])
        .filter(|value| value.contains(['\\', char::REPLACEMENT_CHARACTER]))
        .any(|value| unescape_value(value).contains(char::REPLACEMENT_CHARACTER));
    if !lost {
        return Ok(text);
    }
    let header = text
        .find("MSH|")
        .and_then(|at| text.get(at..))
        .and_then(|message| parse_message(message).ok());
    Err(refused(
        header.as_ref(),
        "a character of the text was lost, or is an escape that is not UTF-8: send it whole",
    ))
}

/// The AE that says why, to the message whose header this is.
fn refused(header: Option<&Message>, why: &str) -> Unreadable {
    let inbound = header.map_or_else(Inbound::unknown, Inbound::of);
    Unreadable {
        ack: ack_to(&inbound, AckCode::AppError, Some(why)),
    }
}

/// The ISO 8859 set HL7 table 0211 calls `name`.
fn part_of_8859(name: &str) -> Option<&'static Encoding> {
    let part = name.strip_prefix("8859/")?;
    if part.starts_with('0') || !part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Encoding::for_label(format!("iso-8859-{part}").as_bytes())
}

/// `bytes` in the set HL7 table 0211 calls `name`, when that is an ISO 8859 set and every byte has a meaning in it.
fn in_set(bytes: &[u8], name: &str) -> Option<String> {
    let set = part_of_8859(name)?;
    // The library's `8859/1` is Windows' set, whose other characters in this range are refused: see the top.
    let control = |b: &u8| {
        (0x80..=0x9f).contains(b) && !(*b == APOSTROPHE && set == encoding_rs::WINDOWS_1252)
    };
    if bytes.iter().any(control) {
        return None;
    }
    set.decode_without_bom_handling_and_without_replacement(bytes)
        .map(Cow::into_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(set: &str, name: &[u8]) -> Vec<u8> {
        let mut m =
            format!("MSH|^~\\&|EMR|W|PAS|H|20260105||ADT^A28|M-1|P|2.5||||||{set}\rPID|1||9||")
                .into_bytes();
        m.extend_from_slice(name);
        m.push(b'\r');
        m
    }

    #[test]
    fn the_messages_both_feeds_are_tested_with_are_read_as_the_table_says() {
        // OQ-FH1: `hl7_charset.rs` of the electronic health record has this test too.
        let table = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../operations/hl7/character-sets.csv"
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
            match decode(&message(set, &bytes)) {
                Ok(text) => assert_eq!(text.trim_end().rsplit('|').next(), Some(name), "{line}"),
                Err(no) => {
                    assert_eq!(name, "refused", "{line}: {}", no.ack);
                    assert!(no.ack.contains("MSA|AE|M-1"), "{line}: {}", no.ack);
                }
            }
            seen += 1;
        }
        assert!(seen > 20, "{seen}");
    }

    #[test]
    fn what_could_be_read_two_ways_says_so() {
        // PÓŁTORAK in 8859/2 is valid UTF-8 by chance, and was stored as PӣTORAK.
        for (set, bytes) in [("8859/1", "Siân".as_bytes()), ("8859/2", b"P\xd3\xa3TORAK")] {
            let Err(no) = decode(&message(set, bytes)) else {
                panic!("{set} was read");
            };
            assert!(no.ack.contains("also reads as UTF-8"), "{}", no.ack);
        }
    }

    #[test]
    fn a_character_that_was_lost_is_refused_and_a_whole_escape_is_not() {
        // FH-13: `Si\XE2\n` was accepted, and read with a replacement character in it.
        for (set, name) in [
            ("8859/1", &b"Si\\XE2\\n"[..]),
            ("", b"Si\\XE2\\n"),
            ("", "Si\u{fffd}n".as_bytes()),
            ("8859/1", b"Zo\xeb Si\\XE2\\n"),
        ] {
            let Err(no) = decode(&message(set, name)) else {
                panic!("{set} was read");
            };
            assert!(no.ack.contains("MSA|AE|M-1|a character"), "{}", no.ack);
        }
        for name in [
            "Si\\XC3A2\\n",
            "a\\T\\b",
            "\\.br\\",
            "\\XZZ\\",
            "C:\\XE2",
            "\\XE2^\\",
        ] {
            assert!(decode(&message("", name.as_bytes())).is_ok(), "{name}");
        }
    }

    #[test]
    fn anything_else_is_refused_with_an_answer_to_that_message() {
        for (set, bytes) in [
            ("", &b"Si\xe2n"[..]),
            ("UNICODE UTF-8", b"Si\xe2n"),
            ("ISO IR87", b"Si\xe2n"),
            ("8859/99", b"Si\xe2n"),
            ("8859/x", b"Si\xe2n"),
            ("8859/1", b"Si\x81n"),
        ] {
            let Err(no) = decode(&message(set, bytes)) else {
                panic!("{set} was read");
            };
            assert!(no.ack.contains("MSA|AE|M-1"), "{set}: {}", no.ack);
        }
        assert!(decode(b"\xff\xfe").is_err_and(|no| no.ack.contains("MSA|AE")));
    }
}
