import { defineEnvVars } from "@sveltejs/kit/env";

export const variables = defineEnvVars({
  // Base URL of the service, read server-side by the BFF proxy.
  EHR_API_URL: { schema: (input) => input ?? "" },
  // Sign-in (all optional; unset EHR_OIDC_ISSUER leaves sign-in off). The issuer is the
  // Keycloak realm URL; the public URL is where the browser reaches this UI.
  EHR_OIDC_ISSUER: { schema: (input) => input ?? "" },
  EHR_OIDC_CLIENT_ID: { schema: (input) => input ?? "" },
  EHR_PUBLIC_URL: { schema: (input) => input ?? "" },
  // "1" or "true" when this UI sits behind a proxy that sets X-Forwarded-Proto itself; otherwise the
  // header is ignored, because a client could send it to get Secure cookies or HSTS decided for it.
  EHR_TRUST_FORWARDED_PROTO: { schema: (input) => input ?? "" },
  // A session cookie travels over plain http:// only with both of these (CQ-40): EHR_ENVIRONMENT=local
  // and EHR_ALLOW_INSECURE_COOKIE=1|true. Never inferred from the host or a header.
  EHR_ENVIRONMENT: { schema: (input) => input ?? "" },
  EHR_ALLOW_INSECURE_COOKIE: { schema: (input) => input ?? "" },
  // "1" or "true" keeps the theme a person chooses in the `ehr-theme` cookie (CQ-41). Off otherwise, so that a
  // deployment's report of the cookies it sets holds only what it turned on.
  EHR_THEME_COOKIE: { schema: (input) => input ?? "" },
  // Share sign-ins between UI replicas (OS-8). Both or neither: sessions are encrypted with the key
  // (32 bytes, base64) before they are written to Redis. Unset = sessions live in this process.
  EHR_SESSION_REDIS_URL: { schema: (input) => input ?? "" },
  EHR_SESSION_ENCRYPTION_KEY: { schema: (input) => input ?? "" },
  EHR_SESSION_IDLE_SECONDS: { schema: (input) => input ?? "" },
  EHR_SESSION_ABSOLUTE_SECONDS: { schema: (input) => input ?? "" },
});
