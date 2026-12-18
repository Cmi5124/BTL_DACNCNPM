import { defineConfig } from '@playwright/test';
const run = new Date().toISOString().replace(/[:.]/g, '-');
export default defineConfig({
  testDir: './tests', testMatch: 'agent_conversation.spec.ts', timeout: 120000, workers: 1, retries: 0,
  use: { baseURL: 'http://127.0.0.1:5173', viewport: { width: 1440, height: 940 }, trace: 'off', screenshot: 'only-on-failure' },
  reporter: [['list'], ['json', { outputFile: '../../artifacts/conversation-ui-' + run + '.json' }]],
  webServer: { command: 'npm run dev', url: 'http://127.0.0.1:5173', reuseExistingServer: false, env: { VITE_API_URL: 'http://127.0.0.1:18084' } },
  outputDir: '../../artifacts/conversation-ui-' + run,
});
