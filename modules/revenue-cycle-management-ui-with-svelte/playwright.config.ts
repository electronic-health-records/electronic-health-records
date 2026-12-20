import { defineConfig, devices } from "@playwright/test";

// Nothing is stubbed: the tests start the real service and the production build. PW_PORT is the UI's port, and the
// port after it is the service's.
const PORT = Number(process.env.PW_PORT ?? 4273);
const API = `http://127.0.0.1:${PORT + 1}`;

export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: true,
  use: { baseURL: `http://localhost:${PORT}`, trace: "on-first-retry" },
  // Both of Lily's themes the UI uses: the device's setting chooses.
  projects: [
    {
      name: "light",
      use: { ...devices["Desktop Chrome"], colorScheme: "light" },
    },
    {
      name: "dark",
      use: { ...devices["Desktop Chrome"], colorScheme: "dark" },
    },
  ],
  webServer: [
    {
      command: "cargo run --locked -- start",
      cwd: "../revenue-cycle-management-service/revenue-cycle-management-service-with-rust",
      url: `${API}/_health/live`,
      env: { PORT: String(PORT + 1) },
      reuseExistingServer: false,
      timeout: 900_000,
    },
    {
      command: `pnpm run build && pnpm exec vite preview --port ${PORT} --strictPort`,
      url: `http://localhost:${PORT}`,
      env: { RCM_API_URL: API },
      reuseExistingServer: false,
      timeout: 120_000,
    },
  ],
});
