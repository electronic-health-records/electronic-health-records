// Vaccinations (RC-5): a dose given, one not given, or that somebody established there was none before; and where the person
// stands in the schedule that is switched on. The rules are the service's (`vaccination.rs`) and it decides. "Not given" is
// said before the vaccine, so that no line can be read as a dose that was given (H-109).
import { mayWrite, notViewable, read } from "./api.js";
import { ltr, TEXT } from "./i18n.js";
import {
  count,
  flag,
  list,
  maybe,
  object,
  text,
  word,
  type Shape,
} from "./shape.js";

export const OUTCOMES = ["given", "not-given", "none-before"] as const;
export const EVIDENCE = ["given-here", "seen-in-a-record", "reported"] as const;
export const STATES = [
  "unknown",
  "not-covered",
  "not-yet",
  "due",
  "overdue",
  "past-latest-age",
  "complete",
] as const;
export const WHYS = [
  "nothing-recorded",
  "entries-withheld",
  "birth-date-not-known",
  "vaccine-not-known",
  "day-not-known",
  "days-do-not-fit",
] as const;
export const FINDINGS = [
  "stop",
  "caution",
  "unknown",
  "nothing-found",
] as const;

/**
 * What a vaccine is against. In English in every language, and marked as English, as the schedule's own words and questions
 * are: a disease named wrongly by a translation that nobody has read is a wrong vaccine.
 */
export const DISEASES = {
  cholera: "Cholera",
  "covid-19": "COVID-19",
  diphtheria: "Diphtheria",
  "hepatitis-a": "Hepatitis A",
  "hepatitis-b": "Hepatitis B",
  hib: "Hib (Haemophilus influenzae type b)",
  hpv: "HPV (human papillomavirus)",
  influenza: "Influenza",
  "japanese-encephalitis": "Japanese encephalitis",
  measles: "Measles",
  "meningococcal-acwy": "Meningococcal ACWY",
  "meningococcal-b": "Meningococcal B",
  mpox: "Mpox",
  mumps: "Mumps",
  pertussis: "Pertussis (whooping cough)",
  pneumococcal: "Pneumococcal",
  polio: "Polio",
  rabies: "Rabies",
  rotavirus: "Rotavirus",
  rsv: "RSV (respiratory syncytial virus)",
  rubella: "Rubella",
  shingles: "Shingles",
  tetanus: "Tetanus",
  "tick-borne-encephalitis": "Tick-borne encephalitis",
  tuberculosis: "Tuberculosis (BCG)",
  typhoid: "Typhoid",
  varicella: "Varicella (chickenpox)",
  "yellow-fever": "Yellow fever",
  other: "Other",
  "not-known": "Not known",
} as const;

export type Disease = keyof typeof DISEASES;
export const DISEASE_WORDS = Object.keys(DISEASES) as Disease[];
export type Outcome = (typeof OUTCOMES)[number];
export type Evidence = (typeof EVIDENCE)[number];
export type Answer = "yes" | "no" | "not-sure";

export interface Asked {
  set: string;
  live: boolean;
  answers: Record<string, Answer>;
}

export interface VaccinationRecord {
  outcome: Outcome;
  vaccine?: string | null;
  against?: Disease[];
  on?: string | null;
  on_not_known_because?: string | null;
  evidence: Evidence;
  because?: string | null;
  batch?: string | null;
  batch_not_recorded_because?: string | null;
  expires?: string | null;
  site?: string | null;
  route?: string | null;
  dose?: string | null;
  asked?: Asked | null;
  status: "recorded" | "entered-in-error";
}

export interface StoredVaccination {
  id: string;
  patient_id: string;
  version: number;
  labels?: string[];
  record: VaccinationRecord;
}

export interface VaccinationList {
  entries: StoredVaccination[];
  completeness: "whole" | "partial" | "unstated";
  withheld?: number;
}

const DISEASE = word(...DISEASE_WORDS);

/** The answers before a dose are kept as they came: this page sends them back unread when an entry is changed. */
const ASKED: Shape<Asked> = (v): v is Asked =>
  object<{ set: string; live: boolean }>({ set: text, live: flag })(v) &&
  typeof (v as { answers?: unknown }).answers === "object" &&
  (v as { answers?: unknown }).answers !== null;

export const VACCINATION_RECORD = object<VaccinationRecord>({
  outcome: word(...OUTCOMES),
  vaccine: maybe(text),
  against: maybe(list(DISEASE)),
  on: maybe(text),
  on_not_known_because: maybe(text),
  evidence: word(...EVIDENCE),
  because: maybe(text),
  batch: maybe(text),
  batch_not_recorded_because: maybe(text),
  expires: maybe(text),
  site: maybe(text),
  route: maybe(text),
  dose: maybe(text),
  asked: maybe(ASKED),
  status: word<VaccinationRecord["status"]>("recorded", "entered-in-error"),
});

export const VACCINATIONS = object<VaccinationList>({
  entries: list(
    object<StoredVaccination>({
      id: text,
      patient_id: text,
      version: count,
      labels: maybe(list(text)),
      record: VACCINATION_RECORD,
    }),
  ),
  completeness: word<VaccinationList["completeness"]>(
    "whole",
    "partial",
    "unstated",
  ),
  withheld: maybe(count),
});

export interface Question {
  id: string;
  text: string;
  live_only: boolean;
  source: string;
}

export interface Standing {
  against: Disease;
  state: (typeof STATES)[number];
  day: string | null;
  why: (typeof WHYS)[number] | null;
  counted: string[];
  not_counted: { on: string; why: string }[];
  note: string;
  source: string;
}

export interface Schedule {
  worked_out_on: string;
  schedule: {
    id: string;
    title: string;
    publisher: string;
    read_on: string;
    licence: string;
    reviewed_by: string | null;
    not_covered: string[];
    documents: { title: string; edition: string; url: string }[];
    questions: Question[];
  } | null;
  stopped: "death-recorded" | null;
  standing: Standing[];
  questions_found: { id: string; finding: (typeof FINDINGS)[number] }[];
}

const orNull = maybe(text) as Shape<string | null>;

export const SCHEDULE = object<Schedule>({
  worked_out_on: text,
  schedule: maybe(
    object<NonNullable<Schedule["schedule"]>>({
      id: text,
      title: text,
      publisher: text,
      read_on: text,
      licence: text,
      reviewed_by: orNull,
      not_covered: list(text),
      documents: list(
        object<{ title: string; edition: string; url: string }>({
          title: text,
          edition: text,
          url: text,
        }),
      ),
      questions: list(
        object<Question>({
          id: text,
          text,
          live_only: flag,
          source: text,
        }),
      ),
    }),
  ) as Shape<Schedule["schedule"]>,
  stopped: maybe(word<"death-recorded">("death-recorded")) as Shape<
    Schedule["stopped"]
  >,
  standing: list(
    object<Standing>({
      against: DISEASE,
      state: word(...STATES),
      day: orNull,
      why: maybe(word(...WHYS)) as Shape<Standing["why"]>,
      counted: list(text),
      not_counted: list(
        object<{ on: string; why: string }>({ on: text, why: text }),
      ),
      note: text,
      source: text,
    }),
  ),
  questions_found: list(
    object<Schedule["questions_found"][number]>({
      id: text,
      finding: word(...FINDINGS),
    }),
  ),
});

export async function loadVaccinations(patientId: string): Promise<{
  status: number;
  data: VaccinationList | null;
  /** On a 403: the reader may still record. */
  mayWrite: boolean;
  /** On a 403: the record exists and cannot be viewed, for legal reasons. */
  notViewable: boolean;
}> {
  const res = await read(
    `/api/patients/${patientId}/vaccinations`,
    VACCINATIONS,
  );
  return {
    status: res.status,
    data: res.status === 200 ? res.body : null,
    mayWrite: mayWrite(res.status, res.body),
    notViewable: notViewable(res.status, res.body),
  };
}

export const loadSchedule = (patientId: string) =>
  read(`/api/patients/${patientId}/vaccinations/schedule`, SCHEDULE);

/** Whether the vial had expired on the day. A month alone is good to its end. Null when either is not known. */
export function expiredWhenGiven(r: VaccinationRecord): boolean | null {
  if (r.outcome !== "given" || !r.on || !r.expires) return null;
  return r.on.slice(0, r.expires.length) > r.expires;
}

/** What it was against, in English. */
export const againstText = (r: VaccinationRecord): string =>
  (r.against ?? []).map((d) => DISEASES[d]).join(", ");

/** What happened and when: "Not given 2026-02-01". It comes before the vaccine. */
export const outcomeText = (r: VaccinationRecord): string =>
  [
    TEXT.vxOutcomes[r.outcome],
    r.on
      ? ltr(r.on)
      : `(${TEXT.vxOnNotKnown}: ${r.on_not_known_because ?? "?"})`,
  ].join(" ");

/** The rest of the line, after the vaccine and what it is against. */
export const detailText = (r: VaccinationRecord): string =>
  [
    r.because ?? "",
    TEXT.vxEvidence[r.evidence],
    r.batch ? `${TEXT.vxBatch}: ${ltr(r.batch)}` : "",
    r.batch_not_recorded_because
      ? `${TEXT.vxBatchNotKnown}: ${r.batch_not_recorded_because}`
      : "",
    r.expires ? `${TEXT.vxExpires}: ${ltr(r.expires)}` : "",
    expiredWhenGiven(r) ? TEXT.vxExpired : "",
    r.site ?? "",
    r.route ?? "",
    r.dose ?? "",
    r.status === "entered-in-error" ? TEXT.anEnteredInError : "",
  ]
    .filter(Boolean)
    .join(" · ");

/** One version of an entry, said as the list says it. */
export const vaccinationLine = (r: VaccinationRecord): string =>
  [outcomeText(r), r.vaccine ?? "", againstText(r), detailText(r)]
    .filter(Boolean)
    .join(" · ");

/** Where the person stands against one disease, in words. */
export const standingText = (s: Standing): string =>
  [
    TEXT.vxStates[s.state].replace("{day}", ltr(s.day ?? "?")),
    s.why ? TEXT.vxWhy[s.why] : "",
    TEXT.vxCounted.replace("{n}", String(s.counted.length)),
    s.not_counted.length > 0
      ? TEXT.vxNotCounted.replace("{n}", String(s.not_counted.length))
      : "",
  ]
    .filter(Boolean)
    .join(" · ");

export interface VaccinationForm {
  outcome: Outcome | "";
  vaccine: string;
  against: Disease[];
  dayKnown: boolean;
  on: string;
  onNotKnown: string;
  evidence: Evidence | "";
  because: string;
  batchKnown: boolean;
  batch: string;
  batchNotKnown: string;
  expires: string;
  site: string;
  asking: boolean;
  live: "" | "yes" | "no";
  answers: Record<string, Answer | "">;
}

export const emptyVaccination = (): VaccinationForm => ({
  outcome: "",
  vaccine: "",
  against: [],
  dayKnown: true,
  on: "",
  onNotKnown: "",
  evidence: "",
  because: "",
  batchKnown: true,
  batch: "",
  batchNotKnown: "",
  expires: "",
  site: "",
  asking: false,
  live: "",
  answers: {},
});

export const vaccinationFormOf = (r: VaccinationRecord): VaccinationForm => ({
  ...emptyVaccination(),
  outcome: r.outcome,
  vaccine: r.vaccine ?? "",
  against: [...(r.against ?? [])],
  dayKnown: !r.on_not_known_because,
  on: r.on ?? "",
  onNotKnown: r.on_not_known_because ?? "",
  evidence: r.evidence,
  because: r.because ?? "",
  batchKnown: !r.batch_not_recorded_because,
  batch: r.batch ?? "",
  batchNotKnown: r.batch_not_recorded_because ?? "",
  expires: r.expires ?? "",
  site: r.site ?? "",
});

/**
 * The record to send, or which questions have no answer. What does not arise for this outcome is not sent, whatever was
 * typed before. `was` is the version being changed: what the form does not ask then (route, dose, the questions before the
 * dose) is sent back as it was, because the service takes the record whole.
 */
export function buildVaccination(
  f: VaccinationForm,
  schedule: Schedule["schedule"] | null,
  was?: VaccinationRecord,
): { record: VaccinationRecord } | { problem: string } {
  const given = f.outcome === "given";
  const named = f.outcome !== "none-before";
  const here = given && f.evidence === "given-here";
  const dayKnown = f.dayKnown || !given;
  const day = dayKnown ? f.on : f.onNotKnown.trim();
  const batch = f.batchKnown ? f.batch.trim() : f.batchNotKnown.trim();
  const asking = named && f.asking && schedule !== null && !was;
  const unanswered = [
    [f.outcome, TEXT.vxOutcome],
    [named ? f.vaccine.trim() : "set", TEXT.vxVaccine],
    [named && f.against.length === 0 ? "" : "set", TEXT.vxAgainst],
    [day, dayKnown ? TEXT.vxOn : TEXT.vxOnNotKnown],
    [f.evidence, TEXT.implantSource],
    [given ? "set" : f.because.trim(), TEXT.vxBecause],
    [here ? batch : "set", f.batchKnown ? TEXT.vxBatch : TEXT.vxBatchNotKnown],
    [asking ? f.live : "set", TEXT.vxLive],
  ]
    .filter(([answer]) => answer === "")
    .map(([, label]) => label);
  if (unanswered.length > 0)
    return {
      problem: TEXT.rfUnanswered.replace("{fields}", unanswered.join(", ")),
    };
  const answers: Record<string, Answer> = {};
  if (asking)
    for (const q of schedule.questions) {
      const answer = f.answers[q.id];
      if (answer && (f.live === "yes" || !q.live_only)) answers[q.id] = answer;
    }
  return {
    record: {
      outcome: f.outcome as Outcome,
      ...(named ? { vaccine: f.vaccine.trim(), against: f.against } : {}),
      ...(dayKnown ? { on: day } : { on_not_known_because: day }),
      evidence: f.evidence as Evidence,
      ...(given ? {} : { because: f.because.trim() }),
      ...(given && batch
        ? f.batchKnown
          ? { batch }
          : { batch_not_recorded_because: batch }
        : {}),
      ...(given && f.expires.trim() ? { expires: f.expires.trim() } : {}),
      ...(given && f.site.trim() ? { site: f.site.trim() } : {}),
      ...(given && was?.route ? { route: was.route } : {}),
      ...(given && was?.dose ? { dose: was.dose } : {}),
      ...(asking
        ? { asked: { set: schedule.id, live: f.live === "yes", answers } }
        : named && was?.asked
          ? { asked: was.asked }
          : {}),
      status: "recorded",
    },
  };
}
