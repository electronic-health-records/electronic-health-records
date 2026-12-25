//! Does a text say anything? People type "unknown" or "N/A" where a form will not take a blank.

/// Words typed when there is nothing to write, in letters and digits only. English only.
const NOTHING: [&str; 15] = [
    "NA",
    "NIL",
    "NONE",
    "NOTAPPLICABLE",
    "NOTAVAILABLE",
    "NOTKNOWN",
    "NOTRECORDED",
    "NOTSTATED",
    "NOTSURE",
    "NULL",
    "TBA",
    "TBC",
    "TBD",
    "UNK",
    "UNKNOWN",
];

/// True when a text is empty, holds only signs, or is a word for nothing, whatever its case, spaces and signs.
///
/// The pharmacy, nutrition, histology, haematology and vaccinations modules each hold a copy: they share no crate.
pub(crate) fn says_nothing(text: &str) -> bool {
    let said: String = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect();
    said.is_empty() || NOTHING.contains(&said.as_str())
}
