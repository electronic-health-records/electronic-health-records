# Clinical risk management plan

**Status: a draft written by an AI agent. Not signed, not reviewed by a clinician, and no claim of compliance with DCB0129 or any
other standard.** **Each site names its own Clinical Safety Officer** (OQ-1): in
`CDS_CLINICAL_SAFETY_OFFICER`, which the service reports, and in its copy of `reviewers.txt`, which lets that person
sign off hazards. The setting alone accepts nothing. None is named here, so nothing here can be accepted or closed.

1. **Identify.** A hazard is any way that a message, or its absence, could hurt someone. Add it to
   [`hazard-log.csv`](hazard-log.csv).
2. **Rate.** Severity and likelihood, 1 to 5, before the controls. The ratings are the author's and not validated.
3. **Control.** Name the control and the test that proves it (`path::test_name`). A control with no evidence is not one.
4. **Residual.** Say what is left. Never empty.
5. **Review.** Only the Clinical Safety Officer sets `accepted` or `closed`, and only when listed in `reviewers.txt`.
   `scripts/check-hazard-log.py` holds this.

Not done: a risk workshop, outside review, a safety case, a way to learn of incidents.
