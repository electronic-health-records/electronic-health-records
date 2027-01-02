# Changelog — Physical therapy

## 2027-01-02 — A "yes" from a clock that runs ahead still stops treatment

- **Fixed (clinical, H-002):** It was dropped, and the answer could be that no warning sign was found.
- **Not done or not verified:** A "no" or "could not say" stamped after now is still ignored. No clinician has reviewed the change.

## 2027-01-02 — A later could not say is heeded

- **Fixed:** an earlier "no" hid a later "could not say", and read as no warning sign.\n- **Not done or not verified:** no clinician has reviewed it.

## 2026-12-26 — The module starts

- **Added:** `physical-therapy-safety` (`warning`: whether the warning signs were asked about before treatment starts; `moving`: whether the people and the equipment that somebody needs to be moved are there). Three hazards, none accepted or closed.
- **Not done or not verified:** any list of warning signs, how long an answer or an assessment lasts, how to assess what help somebody needs, exercises and their doses, walking aids, the movement of a joint and what is restricted (the kinesiology module holds them); storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
