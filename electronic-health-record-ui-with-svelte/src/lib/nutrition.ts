// Nutrition assessments (EM-3): what somebody weighed, measured, saw and judged on one day, and what the published criteria
// say of each. The rules are the service's (`nutrition.rs`) and it decides. What nobody looked at is said to be not known,
// before anything else about it, and nothing here says "well nourished" or names a diagnosis (H-110).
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
import { parseNumber } from "./vitals.js";

export const HOWS = ["measured", "estimated", "not-recorded"] as const;
export const REFERENCES = ["general", "asia"] as const;
export const MUSCLES = [
  "not-assessed",
  "not-reduced",
  "mild-to-moderate",
  "severe",
] as const;
export const SEEN = ["not-assessed", "no", "yes"] as const;
export const FOUND = ["at-risk", "not-at-risk", "not-known"] as const;
export const OUTCOMES = ["unknown", "not-covered", "not-met", "met"] as const;
export const STAGES = ["moderate", "at-least-moderate", "severe"] as const;
const CHANGES = ["unknown", "check", "changed"] as const;

/**
 * What the report means by each of these, word for word and in English in every language: a definition changed by a
 * translation that nobody has read is another criterion. A test holds them to the service's.
 */
export const DEFINITIONS = {
  muscle:
    "Reduced by validated body composition measuring techniques. When not available or by regional preference, physical examination or standard anthropometric measures like mid-arm muscle or calf circumferences may be used.",
  reduced_intake:
    "≤50% of ER >1 week, or any reduction for >2 weeks, or any chronic GI condition that adversely impacts food assimilation or absorption. (GI = gastro-intestinal, ER = energy requirements)",
  inflammation:
    "Acute disease/injury, or chronic disease-related. Note that transient inflammation of a mild degree does not meet the threshold for this etiologic criterion.",
} as const;

export type How = (typeof HOWS)[number];
export type Muscle = (typeof MUSCLES)[number];
export type Seen = (typeof SEEN)[number];
export type Found = (typeof FOUND)[number];
export type Reference = (typeof REFERENCES)[number];

export interface NutritionRecord {
  assessed_on: string;
  weight_kg?: number | null;
  weight_how?: How | null;
  weight_not_known_because?: string | null;
  height_cm?: number | null;
  height_not_known_because?: string | null;
  earlier?: { kg: number; on: string; how: How } | null;
  reference?: Reference | null;
  muscle: Muscle;
  reduced_intake: Seen;
  inflammation: Seen;
  screening?: { tool: string; result: string; found: Found } | null;
  note?: string | null;
  status: "recorded" | "entered-in-error";
}

export interface StoredNutrition {
  id: string;
  patient_id: string;
  version: number;
  labels?: string[];
  record: NutritionRecord;
}

export interface NutritionList {
  entries: StoredNutrition[];
  completeness: "whole" | "partial" | "unstated";
  withheld?: number;
}

export const NUTRITION_RECORD = object<NutritionRecord>({
  assessed_on: text,
  weight_kg: maybe(count),
  weight_how: maybe(word(...HOWS)),
  weight_not_known_because: maybe(text),
  height_cm: maybe(count),
  height_not_known_because: maybe(text),
  earlier: maybe(
    object<{ kg: number; on: string; how: How }>({
      kg: count,
      on: text,
      how: word(...HOWS),
    }),
  ),
  reference: maybe(word(...REFERENCES)),
  muscle: word(...MUSCLES),
  reduced_intake: word(...SEEN),
  inflammation: word(...SEEN),
  screening: maybe(
    object<{ tool: string; result: string; found: Found }>({
      tool: text,
      result: text,
      found: word(...FOUND),
    }),
  ),
  note: maybe(text),
  status: word<NutritionRecord["status"]>("recorded", "entered-in-error"),
});

export const NUTRITION = object<NutritionList>({
  entries: list(
    object<StoredNutrition>({
      id: text,
      patient_id: text,
      version: count,
      labels: maybe(list(text)),
      record: NUTRITION_RECORD,
    }),
  ),
  completeness: word<NutritionList["completeness"]>(
    "whole",
    "partial",
    "unstated",
  ),
  withheld: maybe(count),
});

export interface Applied {
  id: string;
  version: number;
  bmi: number | null;
  weight_change: {
    state: (typeof CHANGES)[number];
    percent: number | null;
    days: number | null;
    estimated: boolean | null;
  };
  outcome: (typeof OUTCOMES)[number];
  stage: (typeof STAGES)[number] | null;
  missing: string[];
}

export interface Criteria {
  source: {
    title: string;
    url: string;
    read_on: string;
    licence: string;
    reviewed_by: string | null;
  };
  assessments: Applied[];
}

const orNull = <T>(shape: Shape<T>) => maybe(shape) as Shape<T | null>;

export const CRITERIA = object<Criteria>({
  source: object<Criteria["source"]>({
    title: text,
    url: text,
    read_on: text,
    licence: text,
    reviewed_by: orNull(text),
  }),
  assessments: list(
    object<Applied>({
      id: text,
      version: count,
      bmi: orNull(count),
      weight_change: object<Applied["weight_change"]>({
        state: word(...CHANGES),
        percent: orNull(count),
        days: orNull(count),
        estimated: orNull(flag),
      }),
      outcome: word(...OUTCOMES),
      stage: orNull(word(...STAGES)),
      missing: list(text),
    }),
  ),
});

export async function loadNutrition(patientId: string): Promise<{
  status: number;
  data: NutritionList | null;
  /** On a 403: the reader may still record. */
  mayWrite: boolean;
  /** On a 403: the record exists and cannot be viewed, for legal reasons. */
  notViewable: boolean;
}> {
  const res = await read(
    `/api/patients/${patientId}/nutrition-assessments`,
    NUTRITION,
  );
  return {
    status: res.status,
    data: res.status === 200 ? res.body : null,
    mayWrite: mayWrite(res.status, res.body),
    notViewable: notViewable(res.status, res.body),
  };
}

export const loadCriteria = (patientId: string) =>
  read(`/api/patients/${patientId}/nutrition-assessments/criteria`, CRITERIA);

/** What a screening result means, by the tool that was used. */
export const foundText = (f: Found): string =>
  f === "not-known" ? TEXT.anKnown["not-known"] : TEXT.nuFounds[f];

/** Looked at, or not. "Not assessed" is never "no". */
export const seenText = (s: Seen): string =>
  s === "not-assessed" ? TEXT.nuMuscles["not-assessed"] : TEXT.anKnown[s];

const weighed = (kg: number, how: How) =>
  `${ltr(`${kg} kg`)} (${TEXT.nuHows[how]})`;

/** One assessment in one line, the day first. */
export const nutritionLine = (r: NutritionRecord): string =>
  [
    ltr(r.assessed_on),
    typeof r.weight_kg === "number"
      ? weighed(r.weight_kg, r.weight_how ?? "not-recorded")
      : `${TEXT.nuWeightWhy}: ${r.weight_not_known_because ?? "?"}`,
    typeof r.height_cm === "number"
      ? ltr(`${r.height_cm} cm`)
      : `${TEXT.nuHeightWhy}: ${r.height_not_known_because ?? "?"}`,
    r.earlier
      ? `${TEXT.nuEarlierOn} ${ltr(r.earlier.on)}: ${weighed(r.earlier.kg, r.earlier.how)}`
      : "",
    `${TEXT.nuMuscle}: ${TEXT.nuMuscles[r.muscle]}`,
    `${TEXT.nuIntake}: ${seenText(r.reduced_intake)}`,
    `${TEXT.nuInflammation}: ${seenText(r.inflammation)}`,
    r.reference ? `${TEXT.nuReference}: ${TEXT.nuReferences[r.reference]}` : "",
    r.screening
      ? `${r.screening.tool}: ${r.screening.result} (${foundText(r.screening.found)})`
      : "",
    r.note ?? "",
    r.status === "entered-in-error" ? TEXT.anEnteredInError : "",
  ]
    .filter(Boolean)
    .join(" · ");

/** A criterion that nobody could judge, in words; a word this does not know is shown as it came. */
function missingText(m: string): string {
  const words: Record<string, string> = {
    age: TEXT.bannerAge,
    "weight-loss": TEXT.nuWeightLoss,
    "low-bmi": TEXT.nuLowBmi,
    "reduced-muscle": TEXT.nuMuscle,
    "reduced-intake": TEXT.nuIntake,
    inflammation: TEXT.nuInflammation,
  };
  return words[m] ?? m;
}

/** What the criteria say of one assessment: the answer first, then what it could not tell, then the numbers. */
export function appliedText(a: Applied): string {
  const c = a.weight_change;
  return [
    TEXT.nuOutcomes[a.outcome],
    a.stage ? TEXT.nuStages[a.stage] : "",
    a.missing.length > 0
      ? TEXT.nuMissing.replace("{what}", a.missing.map(missingText).join(", "))
      : "",
    a.bmi === null ? "" : TEXT.nuBmi.replace("{n}", ltr(String(a.bmi))),
    c.state === "check" ? TEXT.nuCheck : "",
    c.state === "changed"
      ? TEXT.nuChange
          .replace("{n}", ltr(`${c.percent ?? "?"}%`))
          .replace("{days}", String(c.days ?? "?"))
      : "",
    c.estimated ? TEXT.nuEstimated : "",
  ]
    .filter(Boolean)
    .join(" · ");
}

export interface NutritionForm {
  on: string;
  weightKnown: boolean;
  weight: string;
  weightHow: How | "";
  weightWhy: string;
  heightKnown: boolean;
  height: string;
  heightWhy: string;
  earlier: string;
  earlierOn: string;
  earlierHow: How | "";
  reference: Reference | "";
  muscle: Muscle | "";
  intake: Seen | "";
  inflammation: Seen | "";
  tool: string;
  result: string;
  found: Found | "";
  note: string;
}

export const emptyNutrition = (): NutritionForm => ({
  on: "",
  weightKnown: true,
  weight: "",
  weightHow: "",
  weightWhy: "",
  heightKnown: true,
  height: "",
  heightWhy: "",
  earlier: "",
  earlierOn: "",
  earlierHow: "",
  reference: "",
  muscle: "",
  intake: "",
  inflammation: "",
  tool: "",
  result: "",
  found: "",
  note: "",
});

export const nutritionFormOf = (r: NutritionRecord): NutritionForm => ({
  on: r.assessed_on,
  weightKnown: !r.weight_not_known_because,
  weight: String(r.weight_kg ?? ""),
  weightHow: r.weight_how ?? "",
  weightWhy: r.weight_not_known_because ?? "",
  heightKnown: !r.height_not_known_because,
  height: String(r.height_cm ?? ""),
  heightWhy: r.height_not_known_because ?? "",
  earlier: String(r.earlier?.kg ?? ""),
  earlierOn: r.earlier?.on ?? "",
  earlierHow: r.earlier?.how ?? "",
  reference: r.reference ?? "",
  muscle: r.muscle,
  intake: r.reduced_intake,
  inflammation: r.inflammation,
  tool: r.screening?.tool ?? "",
  result: r.screening?.result ?? "",
  found: r.screening?.found ?? "",
  note: r.note ?? "",
});

/**
 * The record to send, or which questions have no answer. A number that is not plainly one is no answer, and an earlier
 * weight or a screening result begun is finished or not sent at all: nothing typed is dropped without a word.
 */
export function buildNutrition(
  f: NutritionForm,
): { record: NutritionRecord } | { problem: string } {
  const weight = parseNumber(f.weight);
  const height = parseNumber(f.height);
  const earlier = parseNumber(f.earlier);
  const tool = f.tool.trim();
  const result = f.result.trim();
  const note = f.note.trim();
  const before = f.earlier.trim() || f.earlierOn || f.earlierHow;
  const screened = tool || result || f.found;
  const unanswered = [
    [f.on, TEXT.nuOn],
    ...(f.weightKnown
      ? [
          [weight, TEXT.nuWeight],
          [f.weightHow, TEXT.nuHow],
        ]
      : [[f.weightWhy.trim(), TEXT.nuWeightWhy]]),
    f.heightKnown
      ? [height, TEXT.nuHeight]
      : [f.heightWhy.trim(), TEXT.nuHeightWhy],
    ...(before
      ? [
          [earlier, TEXT.nuEarlier],
          [f.earlierOn, TEXT.nuEarlierOn],
          [f.earlierHow, TEXT.nuEarlierHow],
        ]
      : []),
    [f.muscle, TEXT.nuMuscle],
    [f.intake, TEXT.nuIntake],
    [f.inflammation, TEXT.nuInflammation],
    ...(screened
      ? [
          [tool, TEXT.nuTool],
          [result, TEXT.nuResult],
          [f.found, TEXT.nuFound],
        ]
      : []),
  ]
    .filter(([answer]) => answer === "" || answer === null)
    .map(([, label]) => label);
  if (unanswered.length > 0)
    return {
      problem: TEXT.rfUnanswered.replace("{fields}", unanswered.join(", ")),
    };
  return {
    record: {
      assessed_on: f.on,
      ...(f.weightKnown
        ? { weight_kg: weight, weight_how: f.weightHow as How }
        : { weight_not_known_because: f.weightWhy.trim() }),
      ...(f.heightKnown
        ? { height_cm: height }
        : { height_not_known_because: f.heightWhy.trim() }),
      ...(before && earlier !== null
        ? {
            earlier: {
              kg: earlier,
              on: f.earlierOn,
              how: f.earlierHow as How,
            },
          }
        : {}),
      ...(f.reference ? { reference: f.reference } : {}),
      muscle: f.muscle as Muscle,
      reduced_intake: f.intake as Seen,
      inflammation: f.inflammation as Seen,
      ...(screened
        ? { screening: { tool, result, found: f.found as Found } }
        : {}),
      ...(note ? { note } : {}),
      status: "recorded",
    },
  };
}
