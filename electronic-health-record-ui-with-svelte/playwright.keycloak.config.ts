import { defineConfig, devices } from "@playwright/test";

// End-to-end sign-in against a real Keycloak and a real API (task SE-9). Not part
// of the default run: it needs containers. See operations/keycloak/README.md.
//   EHR_E2E_API_URL=http://127.0.0.1:5190  EHR_E2E_USERNAME=dev.clinician  EHR_E2E_PASSWORD=…
//   pnpm exec playwright test -c playwright.keycloak.config.ts
// The port must be one the `ehr-web` client allows (see operations/keycloak/ehr-realm.json).
const PORT = Number(process.env.PW_KC_PORT ?? 4310);
// A UI already running (scripts/try-it-browser.sh, NA-3): test it, start none. Vite allows one preview per project.
const RUNNING = process.env.EHR_E2E_UI_URL;
const ORIGIN = RUNNING ?? `http://127.0.0.1:${PORT}`;
const ISSUER = process.env.EHR_E2E_ISSUER ?? "http://127.0.0.1:8081/realms/ehr";

export default defineConfig({
  testDir: "tests/e2e-keycloak",
  timeout: 60_000,
  workers: 1,
  use: { baseURL: ORIGIN, trace: "on-first-retry" },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: RUNNING
    ? undefined
    : {
        command: `pnpm run build && pnpm exec vite preview --host 127.0.0.1 --port ${PORT} --strictPort`,
        url: ORIGIN,
        reuseExistingServer: false,
        timeout: 120_000,
        env: {
          EHR_API_URL: process.env.EHR_E2E_API_URL ?? "http://127.0.0.1:1241",
          EHR_OIDC_ISSUER: ISSUER,
          EHR_OIDC_CLIENT_ID: "ehr-web",
          EHR_PUBLIC_URL: ORIGIN,
          // The test server is plain http on loopback: the explicit opt-in (CQ-40).
          EHR_ENVIRONMENT: "local",
          EHR_ALLOW_INSECURE_COOKIE: "1",
          EHR_SESSION_IDLE_SECONDS: process.env.EHR_E2E_IDLE_SECONDS ?? "900",
        },
      },
});
