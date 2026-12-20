## 5. Domain Model

- **Knowledge**: something the project can say, with a version and a `Source` (label, citation, address, limits,
  `reviewed_by`). It is code (NEWS2, allergy) or data (a rule).
- **Evidence**: what is known about the patient now: a value, its unit and its age. Any of them may be missing.
- **Evaluation**: knowledge applied to evidence: true, false or unknown, with every step.
- **Card**: an evaluation worded for a person, with an urgency and a UUID.
- **Feedback**: what became of a card.

NEWS2's `Observations` and `News2`, and the engine's `Facts` and `Evaluation`, are also the native API's types, with no adapter.
