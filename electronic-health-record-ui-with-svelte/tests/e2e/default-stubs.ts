// What the API answers for a chart with nothing on it. A page reads more lists than the one a test is about: each of
// those reads is answered here, beneath the test's own `page.route`, which wins. Only reads are answered, and only the
// reads listed: a write, or a read not listed, fails the test (fixtures.ts). Before this, they went through to whatever
// listened on port 1241, and each list quietly showed that it had failed.
import type { Json } from "./json";

const EMPTY_PAST = {
  basis: "reconstruction-of-stored-versions",
  left_out: [],
  as_at: "2026-12-01T10:00:00.000000Z",
  read_at: "2026-12-18T10:00:00.000000Z",
};
const PATIENT = "patients/[^/]+/";

/** What is read, as a pattern over the path after `/api/proxy/api/`, and the answer's status and body. */
const DEFAULTS: [RegExp, number, unknown][] = (
  [
    // The counts in the navigation: a reader with no such list, so no number is shown.
    [
      "(death-reports|referrals/worklist|referral-queue|feed/refusals)/count",
      403,
      { error: "forbidden" },
    ],
    ["feed/health", 200, { feeds: [] }],
    [PATIENT + "adjustments", 200, { adjustments: [] }],
    [
      PATIENT + "death",
      200,
      { answer: "not-known-to-have-died", holds_contact: false },
    ],
    [PATIENT + "death/assertions", 200, { assertions: [] }],
    [PATIENT + "disclosures", 200, { disclosures: [] }],
    [PATIENT + "amendments", 200, { amendments: [] }],
    [
      PATIENT + "implants",
      200,
      {
        implants: [],
        summary: {
          state: "none-recorded",
          in_place: [],
          mri_unsafe_in_place: [],
          mri_not_known_in_place: [],
        },
      },
    ],
    [
      PATIENT + "problems",
      200,
      {
        entries: [],
        completeness: "whole",
        summary: { state: "not-recorded" },
      },
    ],
    [
      PATIENT + "treatment-refusals",
      200,
      { refusals: [], summary: { state: "none-recorded" } },
    ],
    [PATIENT + "fluid-entries", 200, { entries: [], completeness: "whole" }],
    [PATIENT + "vaccinations", 200, { entries: [], completeness: "whole" }],
    [
      PATIENT + "nutrition-assessments",
      200,
      { entries: [], completeness: "whole" },
    ],
    [
      PATIENT + "speakers",
      200,
      {
        speakers: [],
        summary: {
          powers_seen: [],
          claimed_not_seen: [],
          without_power: [],
          nobody_recorded: false,
          contradicts: false,
          powers_disagree: [],
        },
      },
    ],
    [PATIENT + "watch-list", 200, { entries: [] }],
    [PATIENT + "results", 200, { results: [] }],
    [PATIENT + "decision-ability", 200, { judgements: [], disputed: [] }],
    [PATIENT + "observations", 200, { observations: [] }],
    [PATIENT + "assessments", 200, { forms: [], assessments: [] }],
    [PATIENT + "asking-now", 200, { records: [], left_against_advice: 0 }],
    [PATIENT + "referrals", 200, { referrals: [] }],
    [
      PATIENT + "referrals/[^/]+/suspicion",
      200,
      {
        current: null,
        open: false,
        carried_forward: false,
        outcomes_in_error: [],
      },
    ],
    [
      PATIENT + "allergies",
      200,
      { allergies: [], statement: null, summary: { state: "not-recorded" } },
    ],
    [PATIENT + "consents", 200, { consents: [] }],
    [PATIENT + "relationships", 200, { relationships: [] }],
    // A patient with no photo.
    [PATIENT + "photo", 404, { error: "not found" }],
    [PATIENT + "adjustments/as-at", 200, { ...EMPTY_PAST, adjustments: [] }],
    [
      PATIENT + "allergies/as-at",
      200,
      {
        ...EMPTY_PAST,
        allergies: [],
        statement: null,
        summary: { state: "not-recorded" },
      },
    ],
    [
      PATIENT + "implants/as-at",
      200,
      {
        ...EMPTY_PAST,
        implants: [],
        summary: {
          state: "none-recorded",
          in_place: [],
          mri_unsafe_in_place: [],
          mri_not_known_in_place: [],
        },
      },
    ],
    [
      PATIENT + "problems/as-at",
      200,
      {
        ...EMPTY_PAST,
        entries: [],
        completeness: "whole",
        summary: { state: "not-recorded" },
      },
    ],
    [PATIENT + "observations/as-at", 200, { ...EMPTY_PAST, observations: [] }],
    [PATIENT + "referrals/as-at", 200, { ...EMPTY_PAST, referrals: [] }],
  ] satisfies [string, number, unknown][]
).map(([path, status, body]) => [new RegExp(`^${path}$`), status, body]);

export function defaultAnswer(
  method: string,
  pathname: string,
): { status: number; json: Json } | null {
  if (method !== "GET") return null;
  const path = pathname.replace(/^\/api\/proxy\/api\//, "");
  const found = DEFAULTS.find(([pattern]) => pattern.test(path));
  return found ? { status: found[1], json: found[2] as Json } : null;
}
