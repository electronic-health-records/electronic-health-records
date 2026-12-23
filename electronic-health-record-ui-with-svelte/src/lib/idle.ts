// The idle-session warning (CQ-8). The BFF ends a session after `EHR_SESSION_IDLE_SECONDS` without
// activity; background looks (the patient page's minute poll) do not count. The page keeps its own
// note of the last request that did count. It can only be older than the server's (the server also
// counts page loads and other tabs), so the warning comes early, never late.

/** How long before the idle limit the warning shows. */
export const WARN_SECONDS = 120;

let lastActivity = Date.now();

/** Record that a request which counts as activity was just made. */
export function noteActivity(now = Date.now()): void {
  lastActivity = now;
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
