import { defineConfig, devices } from "@playwright/test";
import { e2eReporters, e2eWorkers } from "./playwright.shared.ts";

export default defineConfig({
  testDir: "./e2e",
  globalSetup: "./e2e/global-setup.ts",
  testMatch: ["**/flows/**/*.test.ts", "**/safety/**/*.test.ts"],
  timeout: 60_000,
  expect: { timeout: 30_000 },
  // Every test gets its own temp space dir, free port and server process
  // (e2e/fixtures/core.ts), so tests run in parallel, also within a file.
  // git.test.ts shares one server through beforeAll, but has a single test.
  // On CI "50%" leaves a core per worker for that worker's server process.
  fullyParallel: true,
  workers: e2eWorkers(),
  // Browsers occasionally crash at the process level in CI (notably a chromium
  // renderer SEGV); retry there so a stray crash doesn't fail the whole gate.
  retries: process.env.CI ? 2 : 0,
  reporter: e2eReporters("e2e"),
  use: {
    ...devices["Desktop Chrome"],
    screenshot: "only-on-failure",
    trace: "retain-on-failure",
    video: "retain-on-failure",
  },
  projects: [
    {
      name: "chromium",
      // The embedded-bundle test needs the release binary; it runs as its
      // own `release` project (see `make test-e2e-release`).
      use: {
        ...devices["Desktop Chrome"],
        // CI runners have a small /dev/shm, which crashes the chromium
        // renderer (SEGV); route shared memory to /tmp instead.
        launchOptions: { args: ["--disable-dev-shm-usage"] },
      },
    },
    {
      name: "firefox",
      retries: 2,
      use: {
        ...devices["Desktop Firefox"],
        launchOptions: {
          firefoxUserPrefs: {
            // Headless Linux may report no pointer, selecting touch-only UI.
            "ui.primaryPointerCapabilities": 6,
            "ui.allPointerCapabilities": 6,
          },
        },
      },
    },
    {
      name: "webkit",
      retries: 2,
      use: { ...devices["Desktop Safari"] },
    },
    {
      name: "release",
      testMatch: "**/release/**/*.test.ts",
      use: {
        ...devices["Desktop Chrome"],
        launchOptions: { args: ["--disable-dev-shm-usage"] },
      },
    },
  ],
});
