// The process-wide sign-in singleton, built from the environment. Sign-in is
// off (null) when EHR_OIDC_ISSUER is unset; a bad value throws at startup.
import * as env from "$app/env/private";
import type { Cookies } from "@sveltejs/kit";
import { Auth } from "./auth.js";
import { DEFAULT_LOCALE, normalizeLocale, type Locale } from "./locales.js";
import { loadOidcConfig } from "./oidc.js";
import { createClient } from "redis";
import {
  MemoryBackend,
  RedisBackend,
  type SessionBackend,
} from "./session-backends.js";
import { parseKey } from "./session-crypto.js";
import { SessionStore, type Session } from "./session.js";

let instance: Auth | null | undefined;

// Redis runs a script as one step, so nothing can write between the comparison and the change.
const COMPARE_AND_SET = `if redis.call('GET', KEYS[1]) == ARGV[1] then
  redis.call('SET', KEYS[1], ARGV[2], 'EX', ARGV[3])
  return 1
end
return 0`;
const COMPARE_AND_DELETE = `if redis.call('GET', KEYS[1]) == ARGV[1] then
  return redis.call('DEL', KEYS[1])
end
return 0`;

/**
 * Memory unless `EHR_SESSION_REDIS_URL` is set. Redis needs `EHR_SESSION_ENCRYPTION_KEY` too (32
 * bytes, base64): tokens are encrypted before they leave this process. Half a setting stops startup.
 */
export function backendFrom(
  redisUrl: string,
  encryptionKey: string,
): SessionBackend {
  if (!redisUrl) {
    if (encryptionKey)
      throw new Error(
        "EHR_SESSION_ENCRYPTION_KEY is set without EHR_SESSION_REDIS_URL",
      );
    return new MemoryBackend();
  }
  if (!encryptionKey)
    throw new Error("EHR_SESSION_REDIS_URL needs EHR_SESSION_ENCRYPTION_KEY");
  const key = parseKey(encryptionKey);
  const client = createClient({ url: redisUrl });
  client.on("error", (e) => console.error("session store (Redis):", e.message));
  let connecting: Promise<unknown> | null = null;
  const ready = async () => {
    if (!connecting) {
      connecting = client.connect().catch((err) => {
        connecting = null;
        throw err;
      });
    }
    await connecting;
  };
  return new RedisBackend(
    {
      get: async (k) => (await ready(), client.get(k)),
      set: async (k, v, o) => (await ready(), client.set(k, v, o)),
      getDel: async (k) => (await ready(), client.getDel(k)),
      compareAndSet: async (k, expected, v, { EX }) => {
        await ready();
        const set = await client.eval(COMPARE_AND_SET, {
          keys: [k],
          arguments: [expected, v, String(EX)],
        });
        return set === 1;
      },
      compareAndDelete: async (k, expected) => {
        await ready();
        await client.eval(COMPARE_AND_DELETE, {
          keys: [k],
          arguments: [expected],
        });
      },
    },
    key,
  );
}

export function getAuth(): Auth | null {
  if (instance === undefined) {
    const config = loadOidcConfig({
      issuer: env.EHR_OIDC_ISSUER,
      clientId: env.EHR_OIDC_CLIENT_ID,
      publicUrl: env.EHR_PUBLIC_URL,
      idleSeconds: env.EHR_SESSION_IDLE_SECONDS,
      absoluteSeconds: env.EHR_SESSION_ABSOLUTE_SECONDS,
    });
    instance = config
      ? new Auth(
          config,
          new SessionStore(
            config.idleSeconds,
            config.absoluteSeconds,
            undefined,
            backendFrom(
              env.EHR_SESSION_REDIS_URL,
              env.EHR_SESSION_ENCRYPTION_KEY,
            ),
          ),
        )
      : null;
  }
  return instance;
}

/** `__Host-` pins a cookie to this host, path `/` and HTTPS; it needs `Secure`, so only on HTTPS. */
export function cookieName(base: string, secure: boolean): string {
  return secure ? `__Host-${base}` : base;
}

export const SESSION_COOKIE = "ehr_session";
export const LOGIN_COOKIE = "ehr_login";

export async function sessionFrom(
  auth: Auth | null,
  cookies: Cookies,
  secure: boolean,
  options: { activity?: boolean } = {},
): Promise<Session | null | "unavailable"> {
  if (!auth) return null;
  try {
    return await auth.store.get(
      cookies.get(cookieName(SESSION_COOKIE, secure)),
      options,
    );
  } catch (e) {
    // The shared store is unreachable: delete nothing, and do not say that the session is over.
    console.error("session lookup failed:", e instanceof Error ? e.message : e);
    return "unavailable";
  }
}

/**
 * State-changing requests must come from this site. SvelteKit already checks
 * form posts; this also covers the JSON proxy and the sign-out form.
 */
export function sameOrigin(request: Request, expectedOrigin: string): boolean {
  return request.headers.get("origin") === expectedOrigin;
}

/** The reader's remembered locale, for redirects from the unlocalized `/auth` routes. */
export function localeFrom(cookies: Cookies): Locale {
  return normalizeLocale(cookies.get("locale")) ?? DEFAULT_LOCALE;
}
