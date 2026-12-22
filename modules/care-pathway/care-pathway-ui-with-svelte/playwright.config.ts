import { defineConfig, devices } from "@playwright/test";

// The tests run against the production build served by `vite preview`. The backend is
// stubbed per test via `page.route`, so no running Rust service is required.
// `PW_PORT` (default 4173) moves the server when another project holds the port.
const port = Number(process.env.PW_PORT ?? 4173);
const origin = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: "tests/e2e",
  timeout: 30_000,
  fullyParallel: true,
  use: {
    baseURL: origin,
    trace: "on-first-retry",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  // Test the production build via `vite preview`: it serves static,
  // correctly-typed ES modules, avoiding the `vite dev` cold-start
  // dependency-optimisation race that flakes module loading.
  webServer: {
    command: `pnpm run build && pnpm run preview --host 127.0.0.1 --port ${port} --strictPort`,
    url: origin,
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
});
