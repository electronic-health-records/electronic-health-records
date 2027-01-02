# Changelog — Nutrition

## 2027-01-02 — A converted height keeps its index, and the lowest band counts what a missing question must score

- **Fixed (clinical, H-001, H-008):** A height such as 66 in × 2.54 gave no body mass index, so a severely low one read as unknown. An unfinished screening could name a lowest band no answer could end in.
- **Not done or not verified:** A figure is read to nine decimal places. The window of time a weight loss is judged over is unchanged: one unchanged pair a day apart still answers "no", which needs a clinician's decision. No clinician has reviewed the change.

## 2027-01-02 — A word for nothing is no name and no source

- **Fixed:** a tube check by `unknown` confirmed the tube; `N/A` passed as the source of a tube rule, weight limits, a screening tool and criteria; a body mass index of zero or less graded as severe.\n- **Not done or not verified:** the published crate is unchanged. No clinician has reviewed it.

## 2026-12-25 - The word "unknown" is not an answer

- **Fixed (clinical):** food was "may serve" for a patient whose allergy list says "unknown", or when an ingredient or the texture says so. It is Unknown (H-003).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 2026-12-24 — The record uses this module

- **Added:** in `content`, what the GLIM report means by reduced muscle mass, reduced intake and inflammation, word for word from table 3 and its notes a and e (CC BY 4.0), for whoever has to answer.
- **Changed:** the record's service takes the crate as a library (EM-3): it stores nutrition assessments and asks `criteria` and `weight` about each. No rule and no figure changed.
- **Not done or not verified:** no clinician has reviewed it. The record does not use `screening`, `diet`, `intake` or `tube`.

## 2026-12-24 — Criteria for malnutrition

- **Added:** `criteria`, which holds what was recorded about an adult against published criteria for malnutrition, and `content` with the GLIM criteria of 2019, copied from tables 3 and 4 of the report (CC BY 4.0). One more hazard (H-007).
- **Not done or not verified:** no clinician has checked the figures. No screening tool, texture scale or tube check is built in: MUST needs its owner's permission, and the specification says why for each. Not for clinical use.

## 2026-12-24 — The module starts

- **Added:** the safety crate: `screening` (a score by a tool, and when the next is due), `weight` (change between two weights), `diet` (may this food be served), `intake` (what was eaten against a target) and `tube` (was a feeding tube checked). Six hazards, none accepted or closed.
- **Not done or not verified:** any screening tool, band, target, texture scale or accepted method (the caller supplies each with its source), body mass index, energy or fluid needs, refeeding risk, feed rates and prescriptions, parenteral nutrition, fluid balance, menus, a dietitian's assessment or care plan, a service, a UI. The record itself has no nutrition assessment (EM-3 in the root backlog). No clinician has reviewed anything. Not for clinical use.
