/** Calls to the decision support service, made on the server: the browser never reaches it. */
export interface Knowledge {
  id: string;
  title: string;
  version: string;
  service: string | null;
  source: {
    label: string;
    citation: string;
    url: string;
    limits: string;
    reviewed_by: string | null;
  };
}

export interface Site {
  /** Null until this site names one (CDS_CLINICAL_SAFETY_OFFICER in the service). */
  clinical_safety_officer: string | null;
}

const TIMEOUT_MS = 10_000;

/** The answer, or null when the service cannot be reached or refuses: the page then says so. */
export async function call<T>(
  base: string,
  path: string,
  body?: unknown,
  fetchFn: typeof fetch = fetch,
): Promise<T | null> {
  try {
    const response = await fetchFn(`${base.replace(/\/+$/, "")}${path}`, {
      method: body === undefined ? "GET" : "POST",
      headers: { "accepts-version": "1", "content-type": "application/json" },
      body: body === undefined ? undefined : JSON.stringify(body),
      redirect: "error",
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    return response.ok ? ((await response.json()) as T) : null;
  } catch {
    return null;
  }
}
