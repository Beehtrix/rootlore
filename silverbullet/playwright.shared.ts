import type { ReporterDescription } from "@playwright/test";

// Settings shared by the Playwright configs (e2e, browser-tests, OIDC).

/**
 * Worker count for the e2e and browser-tests suites (the OIDC suite stays at
 * 1, see playwright.oidc.config.ts). E2E_WORKERS overrides it ("4" or "50%").
 * CI keeps "50%" of the runner's cores. Locally the default is 2: every
 * worker runs its own browser and, in e2e, its own server process, and 2
 * stays stable on an 8 GB machine that is also running other jobs.
 */
export function e2eWorkers(): number | string {
  const requested = process.env.E2E_WORKERS?.trim();
  if (requested) {
    const percent = requested.endsWith("%");
    const count = Number(percent ? requested.slice(0, -1) : requested);
    if (Number.isInteger(count) && count > 0)
      return percent ? requested : count;
    throw new Error(
      `E2E_WORKERS must be a positive integer or a percentage, got "${requested}"`,
    );
  }
  return process.env.CI ? "50%" : 2;
}

/**
 * Reporters: progress in the terminal, a JSON summary, and an HTML report
 * (with the traces and screenshots of failed tests) that never opens by
 * itself. `npx playwright show-report playwright-report/<suite>` opens it.
 */
export function e2eReporters(suite: string): ReporterDescription[] {
  return [
    ["list"],
    ["json", { outputFile: `test-results/${suite}-results.json` }],
    ["html", { outputFolder: `playwright-report/${suite}`, open: "never" }],
  ];
}
