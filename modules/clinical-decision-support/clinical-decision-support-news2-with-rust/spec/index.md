# NEWS2 — Specification

Source of truth for this crate's internals. The [entity specification](../../spec/index.md) wins on the contract between
projects.

## 1. Invariants

1. **Pure and total.** No IO, clock, randomness or panic. Any input gives a result.
2. **Unknown is not zero.** A parameter that is missing or unusable has no score and a reason.
3. **Nothing is adjusted.** No unit is converted, no value rounded, no scale assumed.
4. **It carries its source**: `SOURCE_LABEL`, `SOURCE_CITATION`, `SOURCE_URL` and `LIMITS`. No clinician has reviewed it.
5. **It depends on serde alone**, and on no other project here.

## 2. The score

Bands are chart 1 and risks chart 2 of the Royal College of Physicians' report (2017).

| Case | Result |
|---|---|
| Age unknown, or under 16, or pregnant | `not_applicable` with the reason, and nothing else |
| Pregnancy not recorded | scored, with a caution |
| A parameter missing, outside its plausible range, or between two bands | that parameter has no score and a note; `total` and `risk` are absent |
| SpO2 scale not given | saturation is not scored |
| Scale 2, 93 or more, air or oxygen unknown | saturation is not scored |
| Anything not scored | `at_least` is the sum of the rest, `risk_at_least` the risk of that sum, `red` the parameters that score 3 |

Plausible ranges only catch typing errors and are an engineer's choice: respiration 0 to 120, saturation 0 to 100,
systolic pressure 0 to 350, pulse 0 to 400, temperature 20 to 46.
