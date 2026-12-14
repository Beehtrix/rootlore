import { defineConfig, devices } from "@playwright/test";
import { e2eReporters, e2eWorkers } from "./playwright.shared.ts";

export default defineConfig({
  testDir: "./browser-tests",
  timeout: 30_000,
  expect: { timeout: 5_000 },
  // Each test mocks the server with page.route on its own page.
  fullyParallel: true,
  workers: e2eWorkers(),
  retries: 0,
  outputDir: "test-results/browser",
  reporter: e2eReporters("browser"),
  use: {
    ...devices["Desktop Chrome"],
    serviceWorkers: "block",
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
});
