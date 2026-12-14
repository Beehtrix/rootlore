import { defineConfig, devices } from "@playwright/test";
import { e2eReporters } from "./playwright.shared.ts";

export default defineConfig({
  testDir: "./e2e/oidc",
  timeout: 60_000,
  expect: { timeout: 15_000 },
  // Kept serial: every test starts its own Docker identity provider
  // (e2e/oidc/compose.yaml) on top of a browser and a server, which is heavy
  // for a small machine, and parallel runs of this suite are not verified.
  // E2E_WORKERS does not apply here.
  workers: 1,
  fullyParallel: false,
  retries: 0,
  reporter: e2eReporters("oidc"),
  outputDir: "test-results/oidc",
  use: {
    ...devices["Desktop Chrome"],
    screenshot: "only-on-failure",
    trace: "retain-on-failure",
  },
});
