// The screen tests: the interface in a real browser, talking to the real
// shell through the development bridge. Run with `npm run test:screens`.
import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests/screens',
  outputDir: './tests/screens/.results',
  globalSetup: './tests/screens/build-bridge.js',
  fullyParallel: true,
  workers: 4,
  timeout: 60_000,
  expect: { timeout: 10_000 },
  reporter: [['list']],
  use: { browserName: 'chromium', headless: true, trace: 'retain-on-failure' },
});
