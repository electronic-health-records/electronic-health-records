# Criteria for an acceptable clinical risk (PROPOSED)

**NOT FOR CLINICAL USE. Proposed, approved by nobody.** Written by an AI coding assistant on 2026-12-27 for task UR-2,
for a Clinical Safety Officer to change or replace. Until an officer approves criteria, no risk here has been judged
acceptable (DCB0129 3.2.1, 5.1.1, 6.1.4).

## Where this comes from, and what was not read

The words and the matrix are the example that NHS England's implementation guidance for DCB0129 and DCB0160 gives.
**The guidance itself was not read:** its site refused the request. They are taken from two publications that reproduce
it, read on 2026-12-27, whose matrices agree cell for cell:

- Royal Cornwall Hospitals NHS Trust, *Clinical Risk Management of Health IT Systems Policy* V1.0, September 2019,
  appendix 3 ([copy](https://doclibrary-rcht.cornwall.nhs.uk/GET/d10359420));
- Tristel, *3T Clinical Risk Management Plan* V1.02, appendix
  ([copy](https://tristel.com/wp-content/uploads/2025/07/Tristel-Clinical-Risk-Management-Plan-v1.02.pdf)).

Before anybody relies on them, compare them with the guidance in force, which is under review.

## Severity

The log's `severity`, 1 to 5. Putting the guidance's names against our numbers, in order, is this page's choice.

| `severity` | Name | Harm to one patient | Harm to several |
|---|---|---|---|
| 1 | Minor | Minor injury from which recovery is expected in the short term; minor psychological upset; inconvenience; any negligible consequence | |
| 2 | Significant | Minor injury from which recovery is not expected in the short term; significant psychological trauma | Minor injury from which recovery is expected in the short term; minor psychological upset; inconvenience |
| 3 | Considerable | Severe injury or incapacity from which recovery is expected in the short term; severe psychological trauma | Minor injury from which recovery is not expected in the short term; significant psychological trauma |
| 4 | Major | Death; permanent life-changing incapacity, or a condition with that or death as its prognosis; severe injury or incapacity from which recovery is not expected in the short term | Severe injury or incapacity from which recovery is expected in the short term; severe psychological trauma |
| 5 | Catastrophic | | Death; permanent life-changing incapacity, or a condition with that or death as its prognosis; severe injury or incapacity from which recovery is not expected in the short term |

**One death is 4, not 5.** The ratings in the log were made before these meanings were written down, so some may not fit
them. Rating each hazard again against them is the officer's work, with its author.

## Likelihood

The log's `likelihood`, 1 to 5: of the harm, not of the fault that leads to it.

| `likelihood` | Name | Meaning |
|---|---|---|
| 5 | Very high | Certain or almost certain; highly likely to occur |
| 4 | High | Not certain but very possible; reasonably expected to occur in the majority of cases |
| 3 | Medium | Possible |
| 2 | Low | Could occur, but in the great majority of occasions will not |
| 1 | Very low | Negligible or nearly negligible possibility of occurring |

"Of the harm, not of the fault" is this page's reading, and the officer may say otherwise.

## The level, and what it obliges

The level is read from the matrix. It is **not** the log's `score`, which is severity times likelihood: two hazards with
one score can have different levels. The obligations in the second column are the guidance's words; the third is what
this page proposes they would mean for this project.

| Level | The guidance | Proposed here |
|---|---|---|
| 5 | Unacceptable level of risk | Not released for use until it is lower |
| 4 | Mandatory elimination of hazards or addition of control measures to reduce risk to an acceptable level | A control that lowers it, shown by a test, before release for use |
| 3 | Undesirable level of risk. Attempts should be made to eliminate the hazards or implement control measures. Shall only be acceptable when further risk reduction is impractical | Reduce it, or the officer records why more cannot practically be done |
| 2 | Acceptable where cost of further reduction outweighs benefits gained or where further risk reduction is impractical | The officer records which of the two |
| 1 | Acceptable, no further action required | Nothing more |

Only the Clinical Safety Officer accepts a risk at any level. "Release for use" means putting it into service with real
patients, which this software is not for at all today; publishing source code is not that.

<!-- BEGIN risk-levels (scripts/generate-measures.py) -->

## The matrix

| Likelihood \ severity | 1 Minor | 2 Significant | 3 Considerable | 4 Major | 5 Catastrophic |
|---|---|---|---|---|---|
| 5 Very high | 3 | 4 | 4 | 5 | 5 |
| 4 High | 2 | 3 | 3 | 4 | 5 |
| 3 Medium | 2 | 2 | 3 | 3 | 4 |
| 2 Low | 1 | 2 | 2 | 3 | 4 |
| 1 Very low | 1 | 1 | 2 | 2 | 3 |

## What the log's ratings give

Counted from [the hazard log](hazard-log.csv). **A count, not a verdict.** The log rates each hazard **before** its controls are counted on, and gives what is left no rating, so these are levels of the risk without the controls. The criteria judge what is left, and nobody has rated that.

| Level | Hazards |
|---|---|
| 5 | 0 |
| 4 | 33 |
| 3 | 71 |
| 2 | 8 |
| 1 | 0 |
| All | 112 |

34 are rated severity 5, which by the meanings above takes the death or lasting harm of more than one patient.

<!-- END risk-levels -->

## Not decided

- Who may authorise a release with a level 3 risk still in it, beside the officer (DCB0129 2.2.2).
- Whether harm that is not physical or psychological, such as an unlawful disclosure of a record, is rated on this scale.
  The log rates some such hazards, and the meanings above do not cover them.
