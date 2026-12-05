import { test, expect } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
const root = fileURLToPath(new URL('../../../', import.meta.url));
const artifact = (name: string) => join(root, 'artifacts/v020/analytics', name);

test('HA27–29: historical SQL/API/UI, all buckets, actual zoom and drill-down', async ({ page }, testInfo) => {
  test.skip(!testInfo.config.configFile?.includes('historical'), 'Runs only against the explicitly selected historical stack');
  const env = Object.fromEntries(readFileSync(join(root, '.env.historical'), 'utf8').split(/\r?\n/).filter(line => line.includes('=')).map(line => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]));
  expect(env.POSTGRES_DB).toBe('ai_ims_demo_v3');
  await page.goto('/');
  await page.getByLabel('Tên đăng nhập', { exact: true }).fill('admin');
  await page.getByLabel('Mật khẩu', { exact: true }).fill(env.SEED_PASSWORD);
  await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
  await expect(page.getByTestId('kpi-current_quantity')).toBeVisible();
  await page.getByRole('button', { name: 'Báo cáo nhập – xuất', exact: true }).click();
  const fullResponse = page.waitForResponse(response => response.url().includes('/reports?') && response.url().includes('start=2023-12-01') && response.url().includes('granularity=month'));
  await page.getByLabel('Khoảng thời gian', { exact: true }).selectOption('historical');
  const full = await (await fullResponse).json();
  expect(full.timeline).toHaveLength(36);
  const sql = JSON.parse(execFileSync('docker', ['exec', 'ai-ims-history-postgres-1', 'psql', '-U', 'ai_ims_migrator', '-d', 'ai_ims_demo_v3', '-At', '-c', "SELECT json_build_object('inbound',sum(greatest(quantity_delta,0)) FILTER(WHERE occurred_at>='2023-12-01T00:00:00+07'),'outbound',sum(greatest(-quantity_delta,0)) FILTER(WHERE occurred_at>='2023-12-01T00:00:00+07'),'closing_stock',sum(quantity_delta)) FROM stock_movements WHERE occurred_at<'2026-12-01T00:00:00+07'"], { encoding: 'utf8' }));
  for (const field of ['inbound', 'outbound', 'closing_stock']) {
    expect(full.metrics[field]).toBe(sql[field]);
    await expect(page.getByTestId(`kpi-${field}`)).toHaveText(new Intl.NumberFormat('vi-VN').format(sql[field]));
  }
  const option = async (label: string) => page.evaluate(async label => {
    // Resolve the exact module path Vite served to the running chart component.
    const source = await (await fetch('/src/Chart.tsx')).text();
    const path = source.match(/from\s+["']([^"']*echarts_core[^"']*)["']/)?.[1];
    if (!path) throw new Error('Chart module URL was not found in served source');
    const charts = await import(/* @vite-ignore */ path);
    const element = Array.from(document.querySelectorAll('.chart')).find(element => element.getAttribute('aria-label') === label);
    const chart = element && charts.getInstanceByDom(element);
    if (!chart) throw new Error('Actual rendered chart instance not found');
    const state = chart.getOption();
    return { labels: state.xAxis[0].data, inbound: state.series[0].data, outbound: state.series[1].data, zoom: state.dataZoom.map((row: { start: number; end: number }) => ({ start: row.start, end: row.end })) };
  }, label);
  const month = await option('Biểu đồ nhập xuất theo tháng');
  expect(month.labels).toHaveLength(36);
  expect(month.inbound).toEqual(full.timeline.map((row: { inbound: number }) => row.inbound));
  expect(month.zoom[0]).toEqual({ start: 0, end: 100 });
  const dailyResponse = page.waitForResponse(response => response.url().includes('/reports?') && response.url().includes('granularity=day'));
  await page.getByLabel('Nhóm theo', { exact: true }).selectOption('day');
  const daily = await (await dailyResponse).json();
  const chart = page.getByRole('img', { name: 'Biểu đồ nhập xuất theo ngày', exact: true });
  await expect(chart.locator('canvas')).toBeVisible();
  const before = await option('Biểu đồ nhập xuất theo ngày');
  expect(before.labels).toHaveLength(1096);
  expect(before.inbound).toEqual(daily.timeline.map((row: { inbound: number }) => row.inbound));
  expect(before.outbound.at(-1)).toBe(daily.timeline.at(-1).outbound);
  expect(before.zoom[0]).toEqual({ start: 0, end: 100 });
  await chart.scrollIntoViewIfNeeded();
  const bounds = (await chart.boundingBox())!;
  await page.mouse.move(bounds.x + bounds.width - 20, bounds.y + bounds.height - 13);
  await page.mouse.down();
  await page.mouse.move(bounds.x + bounds.width * .6, bounds.y + bounds.height - 13, { steps: 12 });
  await page.mouse.up();
  await expect.poll(async () => (await option('Biểu đồ nhập xuất theo ngày')).zoom[0].end).toBeLessThan(99);
  const zoomed = await option('Biểu đồ nhập xuất theo ngày');
  expect(zoomed.inbound).toHaveLength(1096); // Zoom changes the viewport, never deletes late records.
  await page.screenshot({ path: testInfo.outputPath('historical-zoom.png'), fullPage: true });
  const monthResponse = page.waitForResponse(response => response.url().includes('/reports?') && response.url().includes('granularity=month'));
  await page.getByLabel('Nhóm theo', { exact: true }).selectOption('month');
  await monthResponse;
  await page.getByLabel('Chọn kỳ để xem chi tiết', { exact: true }).selectOption('2024-02-01');
  const drillResponse = page.waitForResponse(response => response.url().includes('/reports?') && response.url().includes('start=2024-02-01') && response.url().includes('end=2024-02-29') && response.url().includes('granularity=day'));
  await page.getByRole('button', { name: 'Xem ngày trong kỳ', exact: true }).click();
  const drilled = await (await drillResponse).json();
  expect(drilled.timeline).toHaveLength(29);
  await expect(page.getByLabel('Từ ngày', { exact: true })).toHaveValue('2024-02-01');
  await expect(page.getByLabel('Đến ngày', { exact: true })).toHaveValue('2024-02-29');
  await expect(page.getByLabel('Nhóm theo', { exact: true })).toHaveValue('day');
  await page.getByLabel('Lọc theo SKU', { exact: true }).selectOption('SP001');
  await expect(page.getByRole('img', { name: 'Lịch sử giá nhập theo SKU', exact: true })).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('historical-drill.png'), fullPage: true });
  writeFileSync(artifact('browser-proof.json'), JSON.stringify({
    status: 'PASS', anchors: ['HA27', 'HA28', 'HA29'], sql, api: full.metrics,
    fullMonthBuckets: month.labels.length, fullDayBuckets: before.labels.length,
    zoomBefore: before.zoom, zoomAfter: zoomed.zoom, drilledPeriod: drilled.period,
    drilledBuckets: drilled.timeline.length, mockedRoutes: 0, businessMutations: 0,
  }, null, 2));
});
