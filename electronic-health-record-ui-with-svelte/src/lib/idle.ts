// The idle-session warning (CQ-8). The BFF ends a session after `EHR_SESSION_IDLE_SECONDS` without
// activity; background looks (the patient page's minute poll) do not count. The page keeps its own
// note of the last request that did count, and the other tabs of this browser, which share the session, tell it of
// theirs (ERV-2). It can only be older than the server's, so the warning comes early, never late.

/** How long before the idle limit the warning shows. */
export const WARN_SECONDS = 120;

let lastActivity = Date.now();
let tell: ((at: number) => void) | null = null;

/** Record that a request which counts as activity was just made. */
export function noteActivity(now = Date.now()): void {
  lastActivity = now;
  tell?.(now);
}

/** What a tab needs to hear the others and be heard: a `BroadcastChannel`. Only a time is sent, and nothing is kept. */
export interface ActivityChannel {
  postMessage(at: number): void;
  onmessage: ((event: MessageEvent) => void) | null;
  close(): void;
}

/**
 * Share activity with the other tabs until the returned function is called. Once `ended` says that this tab has closed
 * its page, another tab's activity does not open it again: somebody else may have signed in there.
 */
export function shareActivity(
  channel: ActivityChannel,
  ended: () => boolean,
): () => void {
  const post = (at: number) => channel.postMessage(at);
  tell = post;
  channel.onmessage = ({ data }: MessageEvent) => {
    if (typeof data !== "number" || !(data > lastActivity)) return;
    if (data <= Date.now() && !ended()) lastActivity = data;
  };
  // The page was just loaded, which the server counts.
  post(lastActivity);
  return () => {
    if (tell === post) tell = null;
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
