import { defineConfig, devices } from "@playwright/test";

// No running Rust service is needed: a test answers the calls it needs with `page.route`, and a call that no test
// answers fails the test (tests/e2e/fixtures.ts). The servers' own proxy is pointed at a closed port, so that nothing
// which gets past the browser's stubs reaches a service running on this machine. The production build is served by `vite preview`. Another project's
// server may already hold 4173 on a shared machine: run with PW_PORT=4183.
const PORT = Number(process.env.PW_PORT ?? 4173);
/** The discard port, which `fetch` refuses to open: left unset, the proxy would call a service on port 1241. */
const NO_API = "http://127.0.0.1:9";
/** The same build with the theme cookie turned on (CQ-41); the other server has it off, as a deployment does by default. */
export const THEME_COOKIE_URL = `http://localhost:${PORT + 1}`;

export default defineConfig({
  testDir: "tests/e2e",
  timeout: 30_000,
  fullyParallel: true,
  // A fixed zone, so a time the page prints in the reader's zone is the same on every machine.
  use: {
    baseURL: `http://localhost:${PORT}`,
    trace: "on-first-retry",
    timezoneId: "UTC",
  },
  // Every test runs twice: with the device in light mode and in dark mode, so axe checks every page in both
  // passing themes (TH-1, spec/index.md "Themes").
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"], colorScheme: "light" },
    },
    {
      name: "chromium-dark",
      use: { ...devices["Desktop Chrome"], colorScheme: "dark" },
    },
  ],
  // Started in order: the first builds, the second serves the same build. Vite allows one preview server per project
  // unless told otherwise; two are meant here, and both only read the build.
  webServer: [
    {
      command: `pnpm run build && pnpm exec vite preview --port ${PORT} --strictPort`,
      url: `http://localhost:${PORT}`,
      env: { EHR_THEME_COOKIE: "", EHR_API_URL: NO_API },
      reuseExistingServer: !process.env.CI,
      timeout: 120_000,
    },
    {
      command: `pnpm exec vite preview --port ${PORT + 1} --strictPort --bypass-lock`,
      url: THEME_COOKIE_URL,
      env: { EHR_THEME_COOKIE: "true", EHR_API_URL: NO_API },
      reuseExistingServer: !process.env.CI,
      timeout: 120_000,
    },
  ],
});
