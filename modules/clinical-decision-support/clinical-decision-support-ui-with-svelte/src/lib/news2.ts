/** The NEWS2 form, as the service takes it (`Observations` in the NEWS2 crate). */
export const NUMBERS = [
  "age_years",
  "respiration_rate",
  "spo2",
  "systolic_bp",
  "pulse",
  "temperature",
] as const;
export const BOOLEANS = ["pregnant", "supplemental_oxygen"] as const;
export const CODES = ["spo2_scale", "consciousness"] as const;

export type NumberField = (typeof NUMBERS)[number];
export type Field = NumberField | (typeof BOOLEANS | typeof CODES)[number];
export type Risk = "low" | "low-medium" | "medium" | "high";

export interface News2 {
  total: number | null;
  at_least: number | null;
  risk: Risk | null;
  risk_at_least: Risk | null;
  red: string[];
  parameters: {
    parameter: string;
    score: number | null;
    note: string | null;
  }[];
  not_applicable: string | null;
  cautions: string[];
}

export interface Parsed {
  /** What was typed, to fill the form again. */
  values: Partial<Record<Field, string>>;
  /** What the service is sent. An empty field is left out, never sent as 0. */
  observations: Partial<Record<Field, number | boolean | string>>;
  /** Number fields that do not hold a number. */
  invalid: NumberField[];
}

export function parseForm(data: FormData): Parsed {
  const parsed: Parsed = { values: {}, observations: {}, invalid: [] };
  const typed = (field: Field): string => {
    const raw = data.get(field);
    const text = typeof raw === "string" ? raw.trim() : "";
    if (text !== "") parsed.values[field] = text;
    return text;
  };
  for (const field of NUMBERS) {
    const text = typed(field);
    if (text === "") continue;
    // Plain decimals only: Number() alone would read "0x10" and "1e3" too.
    if (
      /^\d+(\.\d+)?$/.test(text) &&
      (field !== "age_years" || /^\d{1,3}$/.test(text))
    )
      parsed.observations[field] = Number(text);
    else parsed.invalid.push(field);
  }
  for (const field of BOOLEANS) {
    const text = typed(field);
    if (text === "true" || text === "false")
      parsed.observations[field] = text === "true";
  }
  for (const field of CODES) {
    const text = typed(field);
    if (text !== "") parsed.observations[field] = text;
  }
  return parsed;
}
