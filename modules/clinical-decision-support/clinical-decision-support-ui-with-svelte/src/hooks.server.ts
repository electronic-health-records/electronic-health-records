import type { Handle } from "@sveltejs/kit/hooks";

// The content security policy is in vite.config.ts, because SvelteKit adds its own hashes and nonces to it.
export const handle: Handle = async ({ event, resolve }) => {
  const response = await resolve(event);
  response.headers.set("X-Content-Type-Options", "nosniff");
  // Not "no-referrer": browsers then post forms with "Origin: null", which SvelteKit refuses as cross-site.
  response.headers.set("Referrer-Policy", "same-origin");
  response.headers.set("Cross-Origin-Opener-Policy", "same-origin");
  // A page may show what somebody typed about a patient.
  response.headers.set("Cache-Control", "no-store");
  return response;
};
