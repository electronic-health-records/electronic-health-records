// The idle-session warning (CQ-8). The BFF ends a session after `EHR_SESSION_IDLE_SECONDS` without
// activity; background looks (the patient page's minute poll) do not count. The page keeps its own
// note of the last request that did count, and the other tabs of this browser, which share the session, tell it of
// theirs (ERV-2). It can only be older than the server's, so the warning comes early, never late.

/** How long before the idle limit the warning shows. */
export const WARN_SECONDS = 120;

let lastActivity = Date.now();
let tell: ((at: number) => void) | null = null;
let bye: (() => void) | null = null;

/** Record that a request which counts as activity was just made. */
export function noteActivity(now = Date.now()): void {
  lastActivity = now;
  tell?.(now);
}

/** What the tabs tell each other: when somebody worked and who is signed in, or that they signed out. */
export type Told = { at: number; who: string } | { out: true };

/** What a tab needs to hear the others and be heard: a `BroadcastChannel`. Nothing is kept. */
export interface ActivityChannel {
  postMessage(told: Told): void;
  onmessage: ((event: MessageEvent) => void) | null;
  close(): void;
}

/** Tell the other tabs that the session they share is being ended from this one. */
export function tellSignOut(): void {
  bye?.();
}

/**
 * Share activity with the other tabs until the returned function is called. `who` is the subject signed in here. `gone`
 * is called when another tab signs out, or shows that somebody else is signed in: the tabs share one cookie, so what
 * this one shows is no longer for whoever is at the keyboard, and what it saves would be saved under the other name
 * (H-025). Once `ended` says that this tab has closed its page, another tab's activity does not open it again.
 */
export function shareActivity(
  channel: ActivityChannel,
  ended: () => boolean,
  who: string,
  gone: () => void,
): () => void {
  const post = (at: number) => channel.postMessage({ at, who });
  const out = () => channel.postMessage({ out: true });
  tell = post;
  bye = out;
  channel.onmessage = ({ data }: MessageEvent) => {
    const told = data as { at?: unknown; who?: unknown; out?: unknown } | null;
    if (told?.out === true) return gone();
    if (typeof told?.who !== "string") return;
    if (told.who !== who) return gone();
    const at = told.at;
    if (typeof at !== "number" || !(at > lastActivity)) return;
    if (at <= Date.now() && !ended()) lastActivity = at;
  };
  // The page was just loaded, which the server counts.
  post(lastActivity);
  return () => {
    if (tell === post) tell = null;
    if (bye === out) bye = null;
    channel.close();
  };
}

/** `kept`: the session goes on. `ended`: the server says there is none. `failed`: nobody could say. */
export type StayAnswer = "kept" | "ended" | "failed";

/** Longer than the server takes to look a session up, short enough to press again before the limit. */
const STAY_TIMEOUT_MS = 10_000;

/**
 * Asks the server to keep the session. Only a 401 means that it is over: a network fault, a timeout or any
 * other answer says nothing about it, so the page must not be taken away for one (AD-18, H-025).
 */
export async function askToStay(
  fetchFn: typeof fetch = fetch,
): Promise<StayAnswer> {
  try {
    const res = await fetchFn("/auth/keepalive", {
      method: "POST",
      signal: AbortSignal.timeout(STAY_TIMEOUT_MS),
    });
    if (res.ok) return "kept";
    return res.status === 401 ? "ended" : "failed";
  } catch {
    return "failed";
  }
}

export function lastActivityAt(): number {
  return lastActivity;
}

/**
 * Whole minutes left before the session ends for inactivity (at least 1 while any time is left,
 * 0 once it is up), or null when no warning is due or sign-in is off.
 */
export function idleWarning(
  nowMs: number,
  lastMs: number,
  idleSeconds: number | null,
): number | null {
  if (idleSeconds === null) return null;
  const left = idleSeconds - (nowMs - lastMs) / 1000;
  if (left > WARN_SECONDS) return null;
  if (left <= 0) return 0;
  return Math.max(1, Math.ceil(left / 60));
}
