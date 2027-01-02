# Changelog — Radiotherapy

## 2027-01-02 — A course with a treatment broken off is not complete

- **Fixed:** with as many given as prescribed, one cut short read as complete.\n- **Not done or not verified:** a treatment given later to make it up does not clear this; the crate has no way to record that.

## 2026-12-26 — The module starts

- **Added:** `radiotherapy-safety` (`fraction`: whether the next treatment of a course may be given; `earlier`: the dose to one part of the body added to what it had before). Three hazards, none accepted or closed.
- **Not done or not verified:** any number, dose, gap or limit, making doses of different sizes alike so that they can be added (the caller has to), the plan itself and whether it fits today's scan, which side or place (the radiology module holds sides), making up for treatments that were missed, the machine and its checks, side effects; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
