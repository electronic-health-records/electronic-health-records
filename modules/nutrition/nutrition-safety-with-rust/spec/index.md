# nutrition-safety — Crate Specification

> Rules for the crate's internals. The module's [spec](../../spec/index.md) rules what it is for and what it does not do.

## Requirements

| Id | Requirement |
|---|---|
| NU-1 | A screening with a question unanswered, or answered in a way the tool does not know, has no score: only the lowest band it can end in is told, with what is missing. A tool that names no source or makes no sense is Unknown. |
| NU-2 | A person with no finished screening is due for one, never at low risk. |
| NU-3 | A missing weight is Unknown, never "no change". A weight outside the caller's range, or a change larger than they allow for, is to be checked. A change built on a weight that was not measured says so. |
| NU-4 | Food is never "may serve" without a diet order, an answer about allergies, a texture, and, when anything is to be left out, its ingredients. Anything that rules it out shows whatever else is missing. A word for nothing, such as "unknown" or "N/A", is not a name. |
| NU-5 | A meal nobody recorded is unrecorded, never nothing eaten. A target is missed only when every meal is recorded. |
| NU-6 | A feeding tube is confirmed only by a named person's check, by an accepted method, after it was placed and after it may last have moved, for as long as the rule says. Everything else is not confirmed. |
| NU-7 | The rules hold no clinical figure. `content` holds what was copied from a published document, which it names with the day it was read, and which no clinician has reviewed. |
| NU-8 | The criteria for malnutrition are met only by one of each kind (seen, and cause). They are "not met" only when every criterion of a kind was looked at; anything else missing is Unknown, and named. A stage that could be worse says "at least". Somebody under 18, or of unknown age, has no answer. It is never called a diagnosis. |

## Design

- Pure: no IO, no clock, no randomness; the only dependency is `serde`. A rule that needs the time or the day takes it as an argument.
- Every answer that can be "I do not know" has a variant for it, with a reason. It is never mapped to a normal, clear or done value.
- A percentage of weight change and a body mass index are worked out from the decimals the numbers are written in, in integers, and divided once, so that a result exactly on a figure is on it.
- Arithmetic is checked: the lints in `src/lib.rs` deny unchecked arithmetic, `unwrap`, `expect`, `panic` and indexing outside tests.
- Tests of the rules use invented numbers. Those of `criteria` test each edge of the published figures.
