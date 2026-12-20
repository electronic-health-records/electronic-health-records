import type { Handle } from "@sveltejs/kit/hooks";

// The Content-Security-Policy is in vite.config.ts, because SvelteKit adds its own nonces to it.
const HEADERS = {
  "X-Content-Type-Options": "nosniff",
  "X-Frame-Options": "DENY",
  "Referrer-Policy": "same-origin",
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Resource-Policy": "same-origin",
};

export const handle: Handle = async ({ event, resolve }) => {
  const response = await resolve(event);
  for (const [name, value] of Object.entries(HEADERS))
    response.headers.set(name, value);
  // A page can hold what a person typed about a claim.
  if (response.headers.get("content-type")?.startsWith("text/html"))
    response.headers.set("Cache-Control", "no-store");
  return response;
};
