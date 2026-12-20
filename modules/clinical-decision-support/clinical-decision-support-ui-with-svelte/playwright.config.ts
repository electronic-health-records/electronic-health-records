import { defineConfig, devices } from "@playwright/test";

// The pages are tested against the real service, so these tests need Rust. Ports can be changed when another project
// holds them.
const PORT = Number(process.env.PW_PORT ?? 4193);
const API_PORT = Number(process.env.PW_API_PORT ?? PORT + 1);

export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: true,
  use: { baseURL: `http://localhost:${PORT}`, trace: "on-first-retry" },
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
      command:
        "cargo run --locked --manifest-path ../clinical-decision-support-service-with-rust/Cargo.toml",
      url: `http://127.0.0.1:${API_PORT}/_health/live`,
      env: { CDS_BIND: `127.0.0.1:${API_PORT}` },
      reuseExistingServer: false,
      timeout: 300_000,
    },
    {
      command: `pnpm run build && pnpm exec vite preview --port ${PORT} --strictPort`,
      url: `http://localhost:${PORT}`,
      env: { CDS_API_URL: `http://127.0.0.1:${API_PORT}` },
      reuseExistingServer: false,
      timeout: 120_000,
    },
  ],
});
