# Normalisation — care-pathway-matcher

All in `src/normalize.rs`. Pure, deterministic, diacritic-preserving.

## `fold(s)`

Trim → Unicode NFKC → lowercase. The base for name, keyword,
intervention, and condition-code comparison. Diacritics are **kept**.

## `pathway_code(s)`

NFKC, then keep only letters and digits, of any script and with their
marks, uppercased. Drops whitespace, hyphens, and punctuation, so
`"STROKE-01"` and `"stroke 01"` both key to `"STROKE01"`. A code left
empty is no code. Used for the provider-scoped pathway-code component and
the R-1 short-circuit.

## `is_placeholder(s)`

True for a value that names nothing: blank, no letter or digit (`"-"`), or a
word for "no value" (`"N/A"`, `"unknown"`; the list is in the spec, §8).
Every identity rule (R-0, R-1, R-2), the contradictions and the
relationships pass one over, and the service's bulk import does not take
one as a key.

## Condition-code pairs

Built in `matcher.rs` (not a public normalize fn): each `ConditionCode`
becomes a pair of folded system and folded code (`Icd10`→`icd10`,
`Snomed`→`snomed`, `Custom(s)`→`fold(s)`), never joined into one text, and
one whose code `is_placeholder` is dropped. The pairs are compared by Jaccard.

## `fold_set(items)`

`fold` each, drop empties, sort, dedupe. Used for the keywords
and interventions Jaccards.

## Rule of thumb

New normalisation behaviour lives **here**, documented, with a unit
test — never inlined into `matcher.rs` (the condition-pair helper is the
one documented exception, kept local to the scorer).
