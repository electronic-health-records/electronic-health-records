# Changelog — Haematology

## 2027-01-02 — One person in two spellings is one person

- **Fixed:** `Ann Lee` and `ann lee` counted as two people, so a group was confirmed by one.\n- **Not done or not verified:** the same person under a nickname or a login is still two. No clinician has reviewed it.

## 2026-12-25 - The word "unknown" is not an answer

- **Fixed (clinical):** two samples of patients called "unknown" confirmed a blood group, and a wristband and a unit that both say "unknown" had nothing against them. A person who took a sample and is "unknown" counted as a second person. None of these is a match (H-001, H-002).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 2026-12-24 — The module starts

- **Added:** `haematology-safety` (`group`: whether a blood group is confirmed by samples taken apart; `unit`: everything against giving one unit to one patient now). Four hazards, none accepted or closed.
- **Not done or not verified:** any table of which groups may be given to whom, crossmatching, antibodies, clotting and its medicines, counts and films, stock, haemovigilance reports, laboratory interfaces; storage, a service and a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
