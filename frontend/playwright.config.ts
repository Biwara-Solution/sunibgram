import { defineConfig } from '@playwright/test';

/** Clicks through a running server with demo data and a local mailbox. Settings: see tests/browser/people.ts. */
export default defineConfig({
  testDir: 'tests/browser',
  outputDir: '.svelte-kit/browser-tests',
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  workers: 2,
  reporter: 'list',
  use: {
    baseURL: process.env.SITE_URL ?? 'http://127.0.0.1:8080',
    channel: process.env.BROWSER,
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
  },
});
