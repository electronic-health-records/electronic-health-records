/** The forms, as the service takes them (the scores crate's `SofaInput`, `CamIcuInput` and `Day`). */

/** A plain non-negative decimal: Number() alone would read "0x10" and "1e3" too. */
const DECIMAL = /^\d+(\.\d+)?$/;

/** The number a field holds, or null. Four hundred digits are a plain decimal and no number. */
function decimal(text: string): number | null {
  const value = DECIMAL.test(text) ? Number(text) : Number.NaN;
  return Number.isFinite(value) ? value : null;
}

export const SOFA_NUMBERS = [
  "pao2_fio2_mmhg",
  "platelets_10e9_per_l",
  "bilirubin_umol_per_l",
  "mean_arterial_pressure_mmhg",
  "creatinine_umol_per_l",
  "urine_ml_per_day",
] as const;
export const RATES = [
  "dopamine",
  "dobutamine",
  "epinephrine",
  "norepinephrine",
] as const;
export type SofaNumber = (typeof SOFA_NUMBERS)[number];
export type Rate = (typeof RATES)[number];
export type SofaField =
  | SofaNumber
  | Rate
  | "glasgow_coma_scale"
  | "respiratory_support"
  | "catecholamines";

export interface Organ {
  score: number | null;
  at_least: number;
  note: string;
}
export interface Sofa {
  respiration: Organ;
  coagulation: Organ;
  liver: Organ;
  cardiovascular: Organ;
  central_nervous_system: Organ;
  renal: Organ;
  total: number | null;
  at_least: number;
}
export const ORGANS = [
  "respiration",
  "coagulation",
  "liver",
  "cardiovascular",
  "central_nervous_system",
  "renal",
] as const;

export interface Parsed<F extends string> {
  /** What was typed, to fill the form again. */
  values: Partial<Record<F, string>>;
  /** What the service is sent. An empty field is left out, never sent as 0 or false. */
  body: Record<string, unknown>;
  /** Fields that do not hold what they should. */
  invalid: F[];
}

function reader<F extends string>(data: FormData, parsed: Parsed<F>) {
  return (field: F): string => {
    const raw = data.get(field);
    const text = typeof raw === "string" ? raw.trim() : "";
    if (text !== "") parsed.values[field] = text;
    return text;
  };
}

export function parseSofa(data: FormData): Parsed<SofaField> {
  const parsed: Parsed<SofaField> = { values: {}, body: {}, invalid: [] };
  const typed = reader(data, parsed);
  for (const field of SOFA_NUMBERS) {
    const text = typed(field);
    if (text === "") continue;
    const value = decimal(text);
    if (value === null) parsed.invalid.push(field);
    else parsed.body[field] = value;
  }
  const gcs = typed("glasgow_coma_scale");
  if (gcs !== "") {
    if (/^\d{1,2}$/.test(gcs)) parsed.body.glasgow_coma_scale = Number(gcs);
    else parsed.invalid.push("glasgow_coma_scale");
  }
  const support = typed("respiratory_support");
  if (support === "true" || support === "false")
    parsed.body.respiratory_support = support === "true";
  // The rates are asked for only when a catecholamine is given, and then every one is: a drug not running is typed as 0,
  // so that a blank is never read as "not running".
  const catecholamines = typed("catecholamines");
  // Every rate is read whatever was chosen: one typed beside "none running" or "not recorded" contradicts the choice,
  // and dropping it would score a patient on a catecholamine as on none.
  const rates: Partial<Record<Rate, number>> = {};
  for (const rate of RATES) {
    const text = typed(rate);
    const value = decimal(text);
    if (catecholamines === "given") {
      if (value === null) parsed.invalid.push(rate);
      else rates[rate] = value;
    } else if (text !== "" && value !== 0) parsed.invalid.push(rate);
  }
  if (catecholamines === "none") {
    if (!RATES.some((r) => parsed.invalid.includes(r)))
      parsed.body.vasopressors = Object.fromEntries(RATES.map((r) => [r, 0]));
  } else if (catecholamines === "given" && RATES.every((r) => r in rates)) {
    // "Running" beside four zeroes contradicts itself, and scoring it would be scoring none.
    if (RATES.every((r) => rates[r] === 0)) parsed.invalid.push(...RATES);
    else parsed.body.vasopressors = rates;
  }
  return parsed;
}

export type CamIcu =
  | "Positive"
  | "Negative"
  | "Unassessable"
  | "Invalid"
  | { Incomplete: { missing: string[] } };

export const CAM_BOOLEANS = [
  "acute_change_or_fluctuation",
  "inattention",
  "disorganised_thinking",
] as const;
export type CamField = "rass" | (typeof CAM_BOOLEANS)[number];

export function parseCamIcu(data: FormData): Parsed<CamField> {
  const parsed: Parsed<CamField> = { values: {}, body: {}, invalid: [] };
  const typed = reader(data, parsed);
  const rass = typed("rass");
  if (rass !== "") {
    // -5 to +4 only: the digit pattern alone would let +5 through.
    if (/^(-[1-5]|[0-4])$/.test(rass)) parsed.body.rass = Number(rass);
    else parsed.invalid.push("rass");
  }
  for (const field of CAM_BOOLEANS) {
    const text = typed(field);
    if (text === "true" || text === "false")
      parsed.body[field] = text === "true";
  }
  return parsed;
}

export const ELEMENTS = [
  "a_pain",
  "b_awakening_and_breathing",
  "c_sedation_choice",
  "d_delirium",
  "e_mobility",
  "f_family",
] as const;
export type Element = (typeof ELEMENTS)[number];
export type BundleField = Element | `${Element}_reason`;

export interface Summary {
  done: number;
  not_done: number;
  not_applicable: number;
  unrecorded: number;
  complete: boolean;
}

export function parseBundle(data: FormData): Parsed<BundleField> {
  const parsed: Parsed<BundleField> = { values: {}, body: {}, invalid: [] };
  const typed = reader(data, parsed);
  for (const element of ELEMENTS) {
    const status = typed(element);
    const reason = typed(`${element}_reason`);
    if (status === "done") parsed.body[element] = "Done";
    else if (status === "not_done" || status === "not_applicable") {
      // Not done and not applicable each need a reason: the service counts a blank one as unrecorded.
      if (reason === "") parsed.invalid.push(`${element}_reason`);
      else
        parsed.body[element] =
          status === "not_done"
            ? { NotDone: { reason } }
            : { NotApplicable: { reason } };
    }
  }
  return parsed;
}

export interface Tables {
  sofa: string;
  cam_icu: string;
  not_built: string[];
}
