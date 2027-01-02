import { RCM_API_URL } from "$app/env/private";

/** The service's answer, or what to tell the reader. */
export type Answer<T> = { ok: true; data: T } | { ok: false; message: string };

const DOWN = "The billing service did not answer. Nothing was worked out.";
const FAILED = "The billing service could not do this. Nothing was worked out.";

/**
 * Where the service says the fault is, in words, or nothing. It names a field, never what was in it. A claim line is
 * named by its number on the form, which is its id, not by its place among the lines sent.
 */
function where(body: unknown, answer: { errors?: unknown }): string {
  const first = Array.isArray(answer.errors) ? answer.errors[0] : undefined;
  const pointer: unknown = first?.pointer;
  if (typeof pointer !== "string") return "";
  const path = pointer.replace(/^#?\//, "").split("/");
  const [claim, lines, index, part] = path;
  if (claim === "claim" && lines === "lines" && index !== undefined) {
    const sent = (body as { claim?: { lines?: { id?: string }[] } }).claim;
    const id = sent?.lines?.[Number(index)]?.id;
    if (id) return ` (line ${id}${part ? `, ${part}` : ""})`;
  }
  return ` (${path.join(", ").replaceAll("_", " ")})`;
}

/**
 * Posts to the service. Only this server calls it; the browser never does. It uses the platform's `fetch`, not
 * SvelteKit's: that one passes on the browser's `Origin`, and the service refuses a request from another site.
 */
export async function post<T>(path: string, body: unknown): Promise<Answer<T>> {
  try {
    const response = await fetch(`${RCM_API_URL}${path}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(10_000),
    });
    const answer = await response.json();
    if (response.ok) return { ok: true, data: answer as T };
    // A refusal (422) explains itself and quotes no value.
    if (response.status === 422 && typeof answer?.detail === "string")
      return {
        ok: false,
        message: `The billing service refused this: ${answer.detail}${where(body, answer)}.`,
      };
    return { ok: false, message: FAILED };
  } catch {
    return { ok: false, message: DOWN };
  }
}
