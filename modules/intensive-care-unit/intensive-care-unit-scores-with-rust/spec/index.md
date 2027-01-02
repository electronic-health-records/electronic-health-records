# Spec: intensive-care-unit-scores

Normative for this crate. The module's [specification](../../spec/index.md) rules the contract between the crate and everything that will call it; where they disagree, that one wins.

## Requirements

Each is built unless it says otherwise, and cites the test that proves it (`tests/main/`).

### SOFA (`sofa.rs`)

- **ICU-S1** The table is the original SOFA (Vincent 1996; Singer 2016). Its name is a public constant and is not SOFA-2. *Test:* `sofa.rs::the_table_is_named_and_is_not_sofa_2`.
- **ICU-S2** An input that is missing or impossible (not finite, negative, a GCS outside 3 to 15, a PaO2/FiO2 of zero or less) gives its organ no score, and then the total is absent; a missing value never counts as normal. *Tests:* `a_missing_value_gives_no_total_and_never_counts_as_zero`, `an_impossible_number_is_not_scored`.
- **ICU-S3** The answer carries a floor, `at_least`: each organ's score, or the lowest it could be where it has none. One impossible input does not lower what another, usable one proves. *Tests:* `an_impossible_input_does_not_lower_what_another_input_proves`, `the_floor_holds_what_is_known_when_something_is_missing`, `urine_alone_gives_the_renal_floor_when_creatinine_is_missing`, `unknown_catecholamines_with_a_low_pressure_give_a_floor_not_a_score`.
- **ICU-S4** Respiration scores 3 or 4 only with respiratory support; below 200 without it scores 2; support not known gives no score and a floor of 2. *Tests:* `respiration_bands_have_both_edges`, `below_200_without_support_scores_2_and_unknown_support_gives_no_score`.
- **ICU-S5** Coagulation, liver, nervous system and renal bands have both edges tested. *Tests:* `platelet_bands_have_both_edges`, `bilirubin_bands_have_both_edges`, `glasgow_coma_scale_bands_and_the_impossible`, `creatinine_bands_have_both_edges`.
- **ICU-S6** Urine output can raise the renal score (below 500 a day 3, below 200 a day 4) and never lowers it. *Test:* `a_low_urine_output_raises_the_renal_score_and_never_lowers_it`.
- **ICU-S7** Catecholamines decide the cardiovascular score before the pressure does; the pressure decides only between 0 and 1. *Tests:* `cardiovascular_drugs_decide_before_the_pressure`, `no_catecholamine_and_a_missing_pressure_is_not_normal`.
- **ICU-S8** Bands begin at the first whole number of each published SI range. A bilirubin of 204.5 is in the band that starts at 102 (ICU-OQ-2). *Test:* `bilirubin_bands_have_both_edges`.
- **ICU-S9** Pure: the same input gives the same answer, and the answer round-trips through JSON. *Tests:* `the_same_input_always_gives_the_same_answer`, `the_answer_round_trips_through_json`, `the_worst_patient_scores_24`.
- **ICU-S10** Deserialisation rejects unknown fields in both `SofaInput` and `Vasopressors`. Optional inputs may still be absent or null. *Test:* `sofa_input_rejects_unknown_fields_but_allows_missing_values`.

### CAM-ICU (`cam_icu.rs`)

- **ICU-C1** Positive when feature 1 and feature 2 are present and either feature 3 (a RASS other than 0) or feature 4 is. *Tests:* `features_1_and_2_with_an_altered_level_of_consciousness_are_positive`, `features_1_and_2_with_disorganised_thinking_at_rass_0_are_positive`.
- **ICU-C2** A known absent feature 1 or 2 is negative whatever else is missing; RASS 0 with feature 4 absent is negative. *Tests:* `a_known_absent_feature_1_or_2_is_negative_whatever_is_missing`, `rass_0_with_no_disorganised_thinking_is_negative`.
- **ICU-C3** RASS -4 or -5 is Unassessable, never Negative. *Test:* `a_patient_who_cannot_be_roused_is_unassessable_and_never_negative`.
- **ICU-C4** A missing answer gives Incomplete and names what is missing; feature 4 is asked for only when feature 3 is absent; a RASS outside -5 to +4 is Invalid. *Tests:* `a_missing_answer_is_incomplete_and_names_what_is_missing`, `feature_4_is_not_asked_for_when_the_level_of_consciousness_is_already_altered`, `no_rass_is_incomplete_and_an_impossible_rass_is_invalid`.

### ICU Liberation bundle (`bundle.rs`)

- **ICU-B1** An element nobody recorded is Unrecorded, never done. *Test:* `an_element_nobody_recorded_is_unrecorded_and_never_done`.
- **ICU-B2** Not done and not applicable need a reason, including when the status arrives through serde and skips the constructors: a blank reason counts as unrecorded. *Tests:* `a_reason_is_required_to_say_not_done_or_not_applicable`, `a_blank_reason_that_arrives_through_serde_counts_as_unrecorded`. A reason that says nothing (a dash, `N/A`, `unknown`) is a blank one. *Test:* `a_reason_that_says_nothing_is_no_reason`.
- **ICU-B3** A day is complete only when nothing is not done and nothing is unrecorded. *Tests:* `a_day_is_complete_only_when_every_element_is_done_or_not_applicable`, `one_unrecorded_element_makes_the_day_incomplete`.

### Flowsheet (`flowsheet.rs`)

- **ICU-F1** A raw device reading is never charted; a validated one needs a named person. *Tests:* `a_raw_device_reading_is_never_charted`, `a_validation_with_no_name_does_not_count`. A dash, `N/A` or `unknown` names nobody. *Test:* `a_validation_by_a_word_for_nobody_does_not_count`.
- **ICU-F2** One value per hour, the latest validated; an hour with none is absent; a value that is not a number is not charted. *Tests:* `a_validated_reading_is_charted_and_the_latest_in_the_hour_wins`, `an_hour_with_nothing_validated_is_absent_not_filled_in`, `a_value_that_is_not_a_number_is_not_charted`.
- **ICU-F3** Hours start on the hour, including before the epoch. *Test:* `hours_start_on_the_hour_including_before_the_epoch`.

## Not built

SOFA-2, APACHE, paediatric scores, plausible-range checks per unit, any storage, any HTTP, any alert. See the module's [tasks](../../tasks.md).
