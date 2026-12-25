# Engine — Specification

Source of truth for this crate's internals. The [entity specification](../../spec/index.md) wins on the contract between
projects.

## 1. Invariants

1. **Pure and total.** No IO, clock, randomness or panic. Any input gives a result.
2. **Unknown is not false.** Evidence that is missing or unusable is reported as such, with a reason.
3. **Nothing is adjusted.** No unit is converted, no value rounded, no scale assumed.
4. **Everything carries a `Source`**: label, citation, address, limits, and who reviewed it (so far nobody).

## 2. NEWS2 (`news2`)

The score is its own crate, with [its own specification](../../clinical-decision-support-news2-with-rust/spec/index.md). This
module re-exports it and adds its `Source`.

## 3. Allergy (`allergy`)

`check` compares system and code exactly. Outcomes: `SameCode`; `NoExactMatch`, which counts the allergies that had no code;
and `Unknown`, when the order has no code or no allergy status is recorded. There is no "safe".

A code counts only when it can name a substance (`Coding::is_comparable`): it has a system and a code, neither blank, and the
system is not one of HL7's for why a value is absent (NullFlavor and data-absent-reason, at their present and earlier
addresses). "Unknown" on the order and on the allergy is not the same substance.

## 4. Rules (`rule`)

A rule is JSON: identity, version, status, indicator, summary (under 140 characters), detail, source and a condition. An
unknown field is an error. Conditions are `all`, `any`, `not`, `compare` and `flag`, in Kleene's three-valued logic. A
comparison names its unit and the greatest age of its evidence; evidence in another unit, older, or of unknown age is
unknown. Every leaf is evaluated and listed. A rule fires only when it is `active` and its condition is true.
