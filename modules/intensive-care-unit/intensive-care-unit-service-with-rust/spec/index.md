# Spec: intensive-care-unit (service)

Normative for the service. The rules themselves are the [scores crate's](../../intensive-care-unit-scores-with-rust/spec/index.md); this file is only what the HTTP layer adds. **NOT FOR CLINICAL USE.**

## Requirements

Each is built and cites its test (`tests/main.rs`).

- **ICU-V1** Every answer is `Cache-Control: no-store`, including axa's own refusals. *Test:* every test sends through `send`, which asserts it.
- **ICU-V2** A path that is not there is a problem document, not a page. *Test:* `a_path_that_is_not_there_is_a_problem_not_a_page`.
- **ICU-V3** Liveness and readiness answer. *Test:* `health_answers`.
- **ICU-V4** The site names its Clinical Safety Officer, or null. Naming one accepts no hazard. *Test:* `the_site_names_the_safety_officer_or_null`.
- **ICU-V5** The tables endpoint names the SOFA table (the original, not SOFA-2) and lists what is not built. *Test:* `the_tables_say_which_sofa_and_what_is_not_built`.
- **ICU-V6** SOFA with nothing known has no total; with some known it gives a floor; with everything known it gives the total; an impossible number is not scored and is not an error. *Tests:* `sofa_with_nothing_known_has_no_total_and_a_zero_floor`, `sofa_scores_what_it_is_given_and_keeps_a_floor_for_the_rest`, `sofa_gives_a_total_when_everything_is_known`, `an_impossible_sofa_value_is_not_scored_and_not_an_error`.
- **ICU-V7** A body of the wrong shape is a client error. An unknown field in a SOFA request, including one inside `vasopressors`, gives a 422 problem without a score or the submitted value. *Tests:* `a_body_that_is_not_json_for_the_endpoint_is_refused`, `unknown_sofa_fields_return_422_without_a_score`.
- **ICU-V8** CAM-ICU: RASS -4 is `"Unassessable"`; features 1 and 2 with a RASS other than 0 are positive; a missing answer is incomplete and names it. *Tests:* `cam_icu_unassessable_is_not_negative`, `cam_icu_positive_and_incomplete`.
- **ICU-V9** An empty bundle is six unrecorded and not complete; a blank reason that arrives in the body counts as unrecorded. *Test:* `the_bundle_counts_a_blank_as_unrecorded_and_a_blank_reason_too`.
- **ICU-V10** The flowsheet charts only validated readings, one an hour; more than 10,000 readings is refused with 413. *Tests:* `the_flowsheet_charts_only_validated_readings`, `too_many_readings_are_refused`.
- **ICU-V11** The address must be on this machine, and the officer's name one short line. *Tests:* `the_address_must_be_on_this_machine`, `the_safety_officer_is_one_short_line`.

## Not built

Sign-in, storage, any write route, SOFA-2, APACHE, device integration, alerts, an OpenAPI document, a container image, a metrics endpoint.
