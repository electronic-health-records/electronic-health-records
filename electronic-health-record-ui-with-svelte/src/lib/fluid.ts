// Fluid entries (EM-4): one amount in or out, or why nobody measured it, and what the entries of a period amount to. The rules
// and every sum are the service's (`fluid.rs`): nothing is added up here. An amount that nobody knows is never zero, a period
// with nothing in it has no balance, and no period is called complete (H-111).
import { siteWhenText } from "./access-log.js";
import { mayWrite, notViewable, read } from "./api.js";
import { ltr, TEXT } from "./i18n.js";
import { withheldText } from "./relative-history.js";
import { count, list, maybe, object, text, word, type Shape } from "./shape.js";
import { parseNumber, siteInput, typedInstant } from "./vitals.js";

export const WAYS_IN = ["mouth", "feeding-tube", "vein", "other-in"] as const;
export const WAYS_OUT = [
  "urine",
  "stool",
  "vomit",
  "drain",
  "stomach",
  "other-out",
] as const;
export const FLUID_HOWS = ["measured", "estimated"] as const;
export const BALANCE_STATES = [
  "not-recorded",
  "partial",
  "as-recorded",
] as const;

export type Route = (typeof WAYS_IN)[number] | (typeof WAYS_OUT)[number];
export type FluidHow = (typeof FLUID_HOWS)[number];

export interface FluidRecord {
  at: string;
  since?: string | null;
  route: Route;
  volume_ml?: number | null;
  how?: FluidHow | null;
  not_measured_because?: string | null;
  note?: string | null;
  status: "recorded" | "entered-in-error";
}

export interface StoredFluid {
  id: string;
  patient_id: string;
  version: number;
  labels?: string[];
  record: FluidRecord;
}

type Completeness = "whole" | "partial" | "unstated";

export interface FluidList {
  entries: StoredFluid[];
  completeness: Completeness;
  withheld?: number;
}

export const FLUID_RECORD = object<FluidRecord>({
  at: text,
  since: maybe(text),
  route: word(...WAYS_IN, ...WAYS_OUT),
  volume_ml: maybe(count),
  how: maybe(word(...FLUID_HOWS)),
  not_measured_because: maybe(text),
  note: maybe(text),
  status: word<FluidRecord["status"]>("recorded", "entered-in-error"),
});

const COMPLETENESS = word<Completeness>("whole", "partial", "unstated");

export const FLUIDS = object<FluidList>({
  entries: list(
    object<StoredFluid>({
      id: text,
      patient_id: text,
      version: count,
      labels: maybe(list(text)),
      record: FLUID_RECORD,
    }),
  ),
  completeness: COMPLETENESS,
  withheld: maybe(count),
});

export interface Side {
  amounts: number;
  estimated: number;
  not_measured: number;
  total_ml: number | null;
}

export interface FluidBalance {
  from: string;
  to: string;
  state: (typeof BALANCE_STATES)[number];
  intake: Side;
  output: Side;
  balance_ml: number | null;
  across_an_end: number;
  not_readable: number;
  completeness: Completeness;
  withheld?: number;
}

const orNull = <T>(shape: Shape<T>) => maybe(shape) as Shape<T | null>;
const SIDE = object<Side>({
  amounts: count,
  estimated: count,
  not_measured: count,
  total_ml: orNull(count),
});

export const BALANCE = object<FluidBalance>({
  from: text,
  to: text,
  state: word(...BALANCE_STATES),
  intake: SIDE,
  output: SIDE,
  balance_ml: orNull(count),
  across_an_end: count,
  not_readable: count,
  completeness: COMPLETENESS,
  withheld: maybe(count),
});

/** The newest first: a chart is read from its end. A time that cannot be read comes first, where it is seen. */
export function newestFirst(entries: StoredFluid[]): StoredFluid[] {
  const when = (e: StoredFluid) => {
    const at = Date.parse(e.record.at);
    return Number.isNaN(at) ? Infinity : at;
  };
  return [...entries].sort((a, b) => {
    const [x, y] = [when(a), when(b)];
    return x === y ? 0 : x < y ? 1 : -1;
  });
}

export async function loadFluids(patientId: string): Promise<{
  status: number;
  data: FluidList | null;
  /** On a 403: the reader may still record. */
  mayWrite: boolean;
  /** On a 403: the record exists and cannot be viewed, for legal reasons. */
  notViewable: boolean;
}> {
  const res = await read(`/api/patients/${patientId}/fluid-entries`, FLUIDS);
  return {
    status: res.status,
    data:
      res.status === 200
        ? { ...res.body, entries: newestFirst(res.body.entries) }
        : null,
    mayWrite: mayWrite(res.status, res.body),
    notViewable: notViewable(res.status, res.body),
  };
}

export const loadBalance = (patientId: string, from: string, to: string) =>
  read(
    `/api/patients/${patientId}/fluid-entries/balance?from=${encodeURIComponent(from)}&to=${encodeURIComponent(to)}`,
    BALANCE,
  );

const isIn = (r: Route) => WAYS_IN.some((w) => w === r);
const ml = (n: number) => ltr(`${n} mL`);

/** One entry in one line: when, in or out and which way, then the amount or why there is none. */
export const fluidLine = (r: FluidRecord, zone?: string): string =>
  [
    r.since
      ? `${siteWhenText(r.since, zone)} – ${siteWhenText(r.at, zone)}`
      : siteWhenText(r.at, zone),
    `${isIn(r.route) ? TEXT.fbIn : TEXT.fbOut}: ${TEXT.fbRoutes[r.route]}`,
    typeof r.volume_ml === "number"
      ? `${ml(r.volume_ml)} (${TEXT.nuHows[r.how ?? "not-recorded"]})`
      : `${TEXT.fbNoAmount}: ${r.not_measured_because ?? "?"}`,
    r.note ?? "",
    r.status === "entered-in-error" ? TEXT.anEnteredInError : "",
  ]
    .filter(Boolean)
    .join(" · ");

const counted = (words: string, n: number) =>
  n > 0 ? words.replace("{n}", String(n)) : "";

function sideText(name: string, s: Side): string {
  const gaps = [
    counted(TEXT.fbEstimated, s.estimated),
    counted(TEXT.fbGaps, s.not_measured),
  ]
    .filter(Boolean)
    .join(", ");
  const total = s.total_ml === null ? TEXT.fbNoAmount : ml(s.total_ml);
  return `${name}: ${total}${gaps ? ` (${gaps})` : ""}`;
}

/**
 * What a period amounts to, line by line: first how far it can be read and what is known to be missing, then the numbers.
 * With nothing recorded there are no numbers, and least of all a zero.
 */
export function balanceLines(b: FluidBalance): string[] {
  return [
    TEXT.fbStates[b.state],
    withheldText(b) ?? "",
    counted(TEXT.fbAcross, b.across_an_end),
    counted(TEXT.fbUnread, b.not_readable),
    ...(b.state === "not-recorded"
      ? []
      : [
          sideText(TEXT.fbIn, b.intake),
          sideText(TEXT.fbOut, b.output),
          b.balance_ml === null
            ? ""
            : TEXT.fbBalance.replace("{n}", ml(b.balance_ml)),
        ]),
  ].filter(Boolean);
}

/** A time in a form. `was` is the instant that a stored entry has: it is sent back exactly unless the time is edited. */
export interface FormTime {
  wall: string;
  instant: string;
  now: boolean;
  was: string | null;
}

export const noTime = (): FormTime => ({
  wall: "",
  instant: "",
  now: false,
  was: null,
});

const timeOf = (at: string, zone: string | undefined): FormTime => ({
  ...noTime(),
  wall: siteInput(at, zone),
  was: at,
});

/** The instant that a form's time names, or what to fix. `now` is the moment to send for "Now". */
export function instantOf(
  t: FormTime,
  zone: string | undefined,
  now: string,
): { at: string } | { problem: string } {
  if (t.now) return { at: now };
  if (t.was !== null && t.wall === siteInput(t.was, zone)) return { at: t.was };
  return typedInstant(t.wall, zone, t.instant);
}

export interface FluidForm {
  route: Route | "";
  at: FormTime;
  over: boolean;
  since: FormTime;
  known: boolean;
  volume: string;
  how: FluidHow | "";
  why: string;
  note: string;
}

export const emptyFluid = (): FluidForm => ({
  route: "",
  at: noTime(),
  over: false,
  since: noTime(),
  known: true,
  volume: "",
  how: "",
  why: "",
  note: "",
});

export const fluidFormOf = (
  r: FluidRecord,
  zone: string | undefined,
): FluidForm => ({
  route: r.route,
  at: timeOf(r.at, zone),
  over: !!r.since,
  since: r.since ? timeOf(r.since, zone) : noTime(),
  known: !r.not_measured_because,
  volume: String(r.volume_ml ?? ""),
  how: r.how ?? "",
  why: r.not_measured_because ?? "",
  note: r.note ?? "",
});

/** The record to send, or which questions have no answer. An amount left empty is asked for, and is never sent as zero. */
export function buildFluid(
  f: FluidForm,
  zone: string | undefined,
  now: string,
): { record: FluidRecord } | { problem: string } {
  // Millilitres have one decimal at most, so three figures after a dot or comma are a thousands separator (H-111).
  // Read as a decimal it would save a litre as 1 mL: it is asked for again instead.
  const volume = /[.,]\d{3}/.test(f.volume) ? null : parseNumber(f.volume);
  const why = f.why.trim();
  const note = f.note.trim();
  const other = f.route === "other-in" || f.route === "other-out";
  const unanswered = [
    [f.route, TEXT.fbRoute],
    ...(f.known
      ? [
          [volume, TEXT.fbAmount],
          [f.how, TEXT.fbHow],
        ]
      : [[why, TEXT.fbWhy]]),
    ...(other ? [[note, TEXT.fbNote]] : []),
  ]
    .filter(([answer]) => answer === "" || answer === null)
    .map(([, label]) => label);
  if (unanswered.length > 0)
    return {
      problem: TEXT.rfUnanswered.replace("{fields}", unanswered.join(", ")),
    };
  const at = instantOf(f.at, zone, now);
  if ("problem" in at) return { problem: `${TEXT.fbAt}: ${at.problem}` };
  const since = f.over ? instantOf(f.since, zone, now) : null;
  if (since && "problem" in since)
    return { problem: `${TEXT.fbSince}: ${since.problem}` };
  return {
    record: {
      at: at.at,
      ...(since ? { since: since.at } : {}),
      route: f.route as Route,
      ...(f.known
        ? { volume_ml: volume, how: f.how as FluidHow }
        : { not_measured_because: why }),
      ...(note ? { note } : {}),
      status: "recorded",
    },
  };
}
