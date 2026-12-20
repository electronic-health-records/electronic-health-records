// Form text to request bodies, pure so it can be unit-tested. Every rule about billing is the service's; these only
// read what was typed, and say which field could not be read.

export type Money = { minor: number; currency: string };
export type Read =
  | { ok: true; body: Record<string, unknown> }
  | { ok: false; errors: Record<string, string> };

/** Currencies with two decimal places, so an amount typed as `12.50` is 1,250 minor units. */
export const CURRENCIES = ["GBP", "EUR", "USD"] as const;

export const SERVICE_CODES: [value: string, label: string][] = [
  ["opcs4", "OPCS-4"],
  ["cpt", "CPT"],
  ["hcpcs", "HCPCS Level II"],
  ["snomed-ct", "SNOMED CT"],
  ["other", "Local code"],
];

export const COVER_STATUSES: [value: string, label: string][] = [
  ["", "Not known"],
  ["active", "Active"],
  ["suspended", "Suspended"],
  ["cancelled", "Cancelled"],
];

/** Line slots on the claim form. A blank slot is left out. */
export const LINES = [1, 2, 3] as const;

/** The text of every field, to fill the form again. */
export function values(form: FormData): Record<string, string> {
  const out: Record<string, string> = {};
  for (const [name, value] of form)
    if (typeof value === "string") out[name] = value;
  return out;
}

/** `12.5` to 1250, with no floating point; null when it is not an amount. */
export function minorUnits(text: string): number | null {
  const match = /^(\d{1,12})(?:\.(\d{1,2}))?$/.exec(text.trim());
  if (!match) return null;
  return Number(`${match[1]}${(match[2] ?? "").padEnd(2, "0")}`);
}

export function money({ minor, currency }: Money): string {
  const digits = String(Math.abs(minor)).padStart(3, "0");
  const text = `${minor < 0 ? "-" : ""}${digits.slice(0, -2)}.${digits.slice(-2)}`;
  return new Intl.NumberFormat("en-GB", {
    style: "currency",
    currency,
  }).format(text as Intl.StringNumericLiteral);
}

class Reader {
  readonly errors: Record<string, string> = {};
  constructor(private readonly form: Record<string, string>) {}

  text(name: string): string {
    return (this.form[name] ?? "").trim();
  }
  required(name: string, message: string): string {
    const text = this.text(name);
    if (!text) this.errors[name] = message;
    return text;
  }
  whole(name: string, message: string): number {
    const text = this.text(name);
    if (!/^\d{1,9}$/.test(text)) this.errors[name] = message;
    return Number(text);
  }
  amount(name: string, message: string): Money {
    const minor = minorUnits(this.text(name));
    if (minor === null) this.errors[name] = message;
    return { minor: minor ?? 0, currency: this.currency() };
  }
  currency(): string {
    const text = this.text("currency");
    if (!(CURRENCIES as readonly string[]).includes(text))
      this.errors.currency = "Choose a currency";
    return text;
  }
  result(body: Record<string, unknown>): Read {
    return Object.keys(this.errors).length > 0
      ? { ok: false, errors: this.errors }
      : { ok: true, body };
  }
}

const AMOUNT = "Enter an amount, such as 125.50";
const WHOLE = "Enter a whole number";

export function claimBody(form: Record<string, string>): Read {
  const read = new Reader(form);
  const patient = read.required("patient", "Enter a patient reference");
  const currency = read.currency();
  const lines = LINES.filter((n) =>
    ["date", "code", "amount", "diagnosis"].some((f) => read.text(`${f}_${n}`)),
  ).map((n) => {
    const system = read.text(`system_${n}`);
    const diagnosis = read.text(`diagnosis_${n}`);
    return {
      id: String(n),
      date: read.required(`date_${n}`, "Enter the date of the service"),
      code: {
        system: system === "other" ? { other: "local" } : system,
        code: read.required(`code_${n}`, "Enter the code of the service"),
      },
      quantity: read.whole(`quantity_${n}`, WHOLE),
      amount: read.amount(`amount_${n}`, AMOUNT),
      diagnoses: diagnosis ? [{ system: "icd10", code: diagnosis }] : [],
    };
  });
  return read.result({
    claim: {
      id: read.required("claim", "Enter a claim reference"),
      patient,
      coverage_id: "cover",
      currency,
      lines,
    },
    coverage: {
      id: "cover",
      patient,
      payer: { insurer: read.required("insurer", "Enter who pays") },
      // Blank is "not known", which the service answers as unknown. It is never sent as active.
      status: read.text("cover_status") || null,
      valid_from: read.text("valid_from") || null,
      valid_to: read.text("valid_to") || null,
    },
    rules: {
      diagnosis_required: read.text("diagnosis_required") === "yes",
      modifiers: [],
      bundled: [],
      authorization_required: [],
      filing_limit_days: read.text("filing_limit")
        ? read.whole("filing_limit", WHOLE)
        : null,
    },
    on: read.required("on", "Enter the date to check on"),
  });
}

export function planBody(form: Record<string, string>): Read {
  const read = new Reader(form);
  return read.result({
    balance: read.amount("balance", AMOUNT),
    count: read.whole("count", WHOLE),
    first_due: read.required("first_due", "Enter the first date"),
  });
}

export function measuresBody(form: Record<string, string>): Read {
  const read = new Reader(form);
  return read.result({
    accepted_first_time: read.whole("accepted_first_time", WHOLE),
    sent: read.whole("sent", WHOLE),
    owed: read.amount("owed", AMOUNT),
    charged: read.amount("charged", AMOUNT),
    period_days: read.whole("period_days", WHOLE),
  });
}

/** A figure the service sends in hundredths or tenths, as text with its decimals. */
export function scaled(value: number, decimals: number): string {
  const digits = String(value).padStart(decimals + 1, "0");
  return `${digits.slice(0, -decimals)}.${digits.slice(-decimals)}`;
}

export type FindingKind = string | Record<string, string | string[]>;

const FINDINGS: Record<string, string> = {
  "no-lines": "The claim has no lines.",
  "other-coverage": "The claim names another cover.",
  "other-patient": "The cover is another person's.",
  "not-eligible": "The person was not covered on this day:",
  "eligibility-unknown":
    "Whether the person was covered is not known. Missing:",
  "future-service": "The service is dated after the day of the check.",
  "filed-late": "The payer's time limit has passed.",
  "missing-diagnosis": "The payer needs a diagnosis.",
  "missing-modifier": "The payer needs a modifier.",
  "included-in": "This service is included in line",
  "missing-authorization": "The payer needs to agree in advance.",
  "authorization-used-up": "Too few agreed units are left.",
  "same-as": "The same service and day as line",
  "nothing-charged": "Nothing is charged for this line.",
};

const DETAILS: Record<string, string> = {
  status: "the cover's status",
  "valid-from": "the cover's first day",
  suspended: "the cover is suspended",
  cancelled: "the cover is cancelled",
  "not-started": "the cover had not started",
  ended: "the cover had ended",
};

/** Findings that do not stop a claim (the library's `Severity::Warns`). */
const WARNS = ["same-as", "nothing-charged"];

/** A finding in words. One this page does not know is shown by its name, never hidden. */
export function finding(kind: FindingKind): { text: string; warns: boolean } {
  const [name, detail] =
    typeof kind === "string"
      ? [kind, []]
      : (Object.entries(kind)[0] ?? ["unknown", []]);
  const details = [detail].flat().map((d) => DETAILS[d] ?? d);
  const text = [FINDINGS[name] ?? name, details.join(" and ")]
    .filter(Boolean)
    .join(" ");
  return {
    text: details.length > 0 ? `${text}.` : text,
    warns: WARNS.includes(name),
  };
}
