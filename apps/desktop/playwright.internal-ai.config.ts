import { defineConfig } from '@playwright/test';
const run = new Date().toISOString().replace(/[:.]/g, '-');
export default defineConfig({
  testDir: './tests', testMatch: 'internal_ai.spec.ts', timeout: 150000, workers: 1, retries: 0,
  use: { baseURL: 'http://127.0.0.1:5173', viewport: { width: 1440, height: 940 }, trace: 'off', screenshot: 'only-on-failure' },
  reporter: [['list'], ['json', { outputFile: `../../artifacts/ai-internal-20261205/browser-${run}.json` }]],
  webServer: { command: 'npm run dev', url: 'http://127.0.0.1:5173', reuseExistingServer: false, env: { VITE_API_URL: 'http://127.0.0.1:18082' } },
  outputDir: `../../artifacts/ai-internal-20261205/browser-${run}`,
});
