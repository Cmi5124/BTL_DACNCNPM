import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir:'./consumer-tests', timeout:45000, workers:1, retries:0,
  use:{ baseURL:'http://127.0.0.1:5174',viewport:{width:1440,height:1000},trace:'off',screenshot:'off' },
  outputDir:'../../artifacts/test-results/consumer-browser',
  reporter:[['list'],['json',{outputFile:'../../artifacts/consumer-47-qa/browser.json'}]]
});
