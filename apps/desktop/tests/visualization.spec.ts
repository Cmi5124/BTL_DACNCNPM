import { test, expect, type Page, type TestInfo } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';

const root = fileURLToPath(new URL('../../../', import.meta.url));
const api = 'http://127.0.0.1:18082';
const names: Record<string, string> = { day: 'ngày', week: 'tuần ISO', month: 'tháng', quarter: 'quý', year: 'năm' };
async function login(page: Page, username = 'admin') {
  const config = Object.fromEntries(readFileSync(join(root, '.env.historical'), 'utf8').split(/\r?\n/).filter(line => line.includes('=')).map(line => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]));
  expect(config.POSTGRES_DB).toBe('ai_ims_demo_v3');
  await page.goto('/');
  await page.getByLabel('Tên đăng nhập', { exact: true }).fill(username);
  await page.getByLabel('Mật khẩu', { exact: true }).fill(config.SEED_PASSWORD);
  const pending = page.waitForResponse(response => response.url().endsWith('/auth/login'));
  await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
  const response = await pending; expect(response.status()).toBe(200);
  const token = (await response.json()).token;
  await expect(page.getByTestId('kpi-current_quantity')).toBeVisible();
  await page.getByRole('button', { name: 'Báo cáo nhập – xuất', exact: true }).click();
  await expect(page.getByTestId('kpi-opening_stock')).toBeVisible();
  return { Authorization: `Bearer ${token}` };
}
async function change(page: Page, parameters: Record<string, string>, action: () => Promise<unknown>) {
  const pending = page.waitForResponse(response => {
    const url = new URL(response.url());
    return url.pathname.endsWith('/reports') && Object.entries(parameters).every(([key, value]) => url.searchParams.get(key) === value);
  }, { timeout: 20000 });
  await action(); const response = await pending; expect(response.status()).toBe(200);
  const data = await response.json();
  await expect(page.getByRole('img', { name: `Biểu đồ nhập xuất theo ${names[data.granularity]}`, exact: true }).locator('canvas')).toBeVisible();
  return data;
}
async function option(page: Page, selector = '.movement-panel .chart') {
  return page.evaluate(async selector => {
    const source = await (await fetch('/src/Chart.tsx')).text();
    const path = source.match(/from\s+["']([^"']*echarts_core[^"']*)["']/)?.[1];
    if (!path) throw new Error('No observed ECharts module path');
    const charts = await import(/* @vite-ignore */ path);
    const chart = charts.getInstanceByDom(document.querySelector(selector));
    if (!chart) throw new Error('Actual chart not mounted');
    const state = chart.getOption();
    const labels = state.xAxis[0].data;
    return { instance: chart.id, labels, series: state.series.map((s: any) => ({ type: s.type, smooth: s.smooth, data: s.data })),
      zoom: (state.dataZoom ?? []).map((z: any) => ({ start: z.start, end: z.end })),
      firstPixel: chart.convertToPixel({ xAxisIndex: 0 }, 0), lastPixel: chart.convertToPixel({ xAxisIndex: 0 }, labels.length - 1),
      firstTooltip: state.tooltip[0].formatter?.([{ dataIndex: 0, seriesIndex: 0 }]), lastTooltip: state.tooltip[0].formatter?.([{ dataIndex: labels.length - 1, seriesIndex: 0 }]) };
  }, selector);
}
function save(info: TestInfo, ids: string[], detail: unknown) {
  writeFileSync(info.outputPath('VIS-evidence.json'), JSON.stringify({ status: 'PASS', ids, detail, mockedRoutes: 0, businessMutations: 0 }, null, 2));
}

test('wheel zoom keeps daily data and KPI, resets viewport and explains product groups', async ({ page }, info) => {
  const errors: string[] = []; page.on('pageerror', error => errors.push(error.message));
  await login(page, 'manager');
  await change(page, { start: '2023-12-01', end: '2026-11-30' }, () => page.getByLabel('Khoảng thời gian', { exact: true }).selectOption('historical'));
  const data = await change(page, { granularity: 'day' }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption('day'));
  const before = await option(page);
  const kpi = await page.getByTestId('kpi-outbound').innerText();
  const panel = page.locator('.movement-panel'); const chart = panel.locator('.chart');
  await chart.scrollIntoViewIfNeeded();
  const bounds = await chart.boundingBox(); expect(bounds).not.toBeNull();
  let requests = 0; page.on('request', request => { if (new URL(request.url()).pathname.endsWith('/reports')) requests++; });
  const scrollBefore = await page.evaluate(() => window.scrollY);
  await page.mouse.move(bounds!.x + bounds!.width * .6, bounds!.y + bounds!.height * .45);
  for (let i = 0; i < 4; i++) await page.mouse.wheel(0, -260);
  await expect.poll(async () => (await option(page)).zoom[0].end - (await option(page)).zoom[0].start).toBeLessThan(85);
  const after = await option(page);
  expect(after.series[0].data).toEqual(data.timeline.map((row: any) => row.inbound));
  expect(after.series[1].data).toEqual(data.timeline.map((row: any) => row.outbound));
  expect(after.labels).toHaveLength(1096); expect(after.instance).toBe(before.instance);
  await expect(page.getByTestId('kpi-outbound')).toHaveText(kpi);
  expect(requests).toBe(0); expect(Math.abs(await page.evaluate(() => window.scrollY) - scrollBefore)).toBeLessThan(3);
  await expect(panel.locator('.chart-viewport')).toContainText('Khung biểu đồ:');
  await page.screenshot({ path: info.outputPath('wheel-daily.png'), fullPage: false });
  await page.getByRole('button', { name: 'Toàn khoảng trên biểu đồ', exact: true }).click();
  await expect.poll(async () => (await option(page)).zoom[0]).toEqual({ start: 0, end: 100 });
  await page.getByRole('button', { name: 'Nhóm sản phẩm', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Nhóm sản phẩm', exact: true })).toBeVisible();
  await expect(page.getByLabel('Lọc theo kho', { exact: true })).toHaveCount(0);
  await expect(page.locator('.page-title')).toContainText('Phân loại sản phẩm thành nhóm');
  await expect(page.getByLabel('Tìm kiếm', { exact: true })).toHaveAttribute('placeholder', 'Tìm mã hoặc tên nhóm');
  await page.getByRole('button', { name: 'Nhập kho', exact: true }).click();
  await page.getByRole('button', { name: 'Lập phiếu', exact: true }).click();
  await expect(page.getByRole('dialog').locator('form')).toHaveAttribute('autocomplete', 'off');
  await expect(page.getByRole('dialog').locator('input[name="notes"]')).toHaveAttribute('autocomplete', 'off');
  await page.getByRole('button', { name: 'Đóng', exact: true }).click();
  expect(errors).toEqual([]);
  save(info, ['FOLLOWUP-WHEEL', 'FOLLOWUP-GROUPS', 'FOLLOWUP-AUTOFILL'], { beforeZoom: before.zoom, afterZoom: after.zoom, reportRequestsDuringWheel: requests, sourcePoints: after.labels.length, kpi, errors });
});
test.beforeEach(async ({}, info) => {
  test.skip(!info.config.configFile?.includes('historical'), 'Explicit historical stack only');
});

test('VIS01–10/14/16: Auto thresholds, manual override and exact full-range chart data', async ({ page }, info) => {
  await login(page);
  await page.getByLabel('Từ ngày', { exact: true }).fill('2024-01-01');
  const thresholds = [];
  for (const [days, group] of [[1, 'day'], [31, 'day'], [32, 'week'], [180, 'week'], [181, 'month'], [365, 'month'], [366, 'month']] as const) {
    const end = new Date(Date.UTC(2024, 0, days)).toISOString().slice(0, 10);
    const data = await change(page, { start: '2024-01-01', end, granularity: group }, () => page.getByLabel('Đến ngày', { exact: true }).fill(end));
    const rendered = await option(page);
    expect(rendered.series.map((s: any) => s.type)).toEqual(group === 'month' ? ['line', 'line'] : ['bar', 'bar']);
    expect(rendered.labels).toHaveLength(data.timeline.length);
    expect(data.timeline[0].range_start).toBe('2024-01-01'); expect(data.timeline.at(-1).range_end).toBe(end);
    await expect(page.getByLabel('Nhóm theo', { exact: true })).toHaveValue('auto');
    thresholds.push({ days, group, buckets: data.timeline.length });
  }
  const full = await change(page, { start: '2023-12-01', end: '2026-11-30', granularity: 'month' }, () => page.getByLabel('Khoảng thời gian', { exact: true }).selectOption('historical'));
  const monthly = await option(page);
  expect(monthly.labels).toHaveLength(36); expect(monthly.labels[0]).toBe('12/2023'); expect(monthly.labels.at(-1)).toBe('11/2026');
  expect(monthly.series[0].smooth).toBe(false); expect(monthly.zoom[0]).toEqual({ start: 0, end: 100 });
  await page.screenshot({ path: info.outputPath('auto-36-months.png'), fullPage: true });
  await change(page, { granularity: 'day' }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption('day'));
  const daily = await option(page); expect(daily.labels).toHaveLength(1096);
  expect(daily.labels[0]).toBe('01/12/2023'); expect(daily.labels.at(-1)).toBe('30/11/2026');
  expect(daily.lastTooltip).toContain('30/11/2026'); expect(daily.lastTooltip).toContain('Đơn vị hàng hóa');
  await expect(page.locator('.chart-density')).toBeVisible();
  const dayOverride = await change(page, { end: '2026-11-29', granularity: 'day' }, () => page.getByLabel('Đến ngày', { exact: true }).fill('2026-11-29'));
  expect(dayOverride.timeline).toHaveLength(1095); await expect(page.getByLabel('Nhóm theo', { exact: true })).toHaveValue('day');
  await change(page, { end: '2026-11-29', granularity: 'month' }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption('auto'));
  await change(page, { end: '2026-11-30', granularity: 'month' }, () => page.getByLabel('Khoảng thời gian', { exact: true }).selectOption('historical'));
  const direct = JSON.parse(execFileSync('docker', ['exec', 'ai-ims-history-postgres-1', 'psql', '-U', 'ai_ims_migrator', '-d', 'ai_ims_demo_v3', '-At', '-c', "SELECT json_build_object('inbound',sum(greatest(quantity_delta,0)),'outbound',sum(greatest(-quantity_delta,0))) FROM stock_movements WHERE occurred_at>='2023-12-01T00:00:00+07' AND occurred_at<'2026-12-01T00:00:00+07'"], { encoding: 'utf8' }));
  const allGroups = [];
  for (const [group, buckets] of [['day', 1096], ['week', 158], ['month', 36], ['quarter', 13], ['year', 4]] as const) {
    const data = await change(page, { granularity: group }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption(group));
    const chart = await option(page); expect(chart.labels).toHaveLength(buckets);
    expect(chart.series[0].data).toEqual(data.timeline.map((r: any) => r.inbound));
    expect(chart.series[1].data).toEqual(data.timeline.map((r: any) => r.outbound));
    for (const [index, field] of [[0, 'inbound'], [1, 'outbound']] as const) expect(chart.series[index].data.reduce((sum: number, n: number) => sum + n, 0)).toBe(direct[field]);
    expect(data.metrics.inbound).toBe(full.metrics.inbound); expect(data.metrics.outbound).toBe(full.metrics.outbound);
    if (group === 'day') expect(chart.series[0].data.filter((n: number, index: number) => n === 0 && chart.series[1].data[index] === 0)).toHaveLength(157);
    if (group === 'week') { expect(chart.firstTooltip).toContain('W48/2023'); expect(chart.firstTooltip).toContain('2023-12-01 → 2023-12-03'); }
    allGroups.push({ group, buckets, first: data.timeline[0], last: data.timeline.at(-1) });
  }
  save(info, ['VIS01', 'VIS02', 'VIS03', 'VIS04', 'VIS05', 'VIS06', 'VIS07', 'VIS08', 'VIS09', 'VIS10', 'VIS14', 'VIS16'], { thresholds, allGroups, direct });
});

test('VIS11–13/15/17/19: authorized drill/back, pointer zoom, refresh and daily MA toggles', async ({ page }, info) => {
  const headers = await login(page, 'manager');
  let requests = 0; page.on('request', request => { if (new URL(request.url()).pathname.endsWith('/reports')) requests++; });
  const warehouses = await (await page.request.get(api + '/api/v1/warehouses', { headers })).json();
  expect(warehouses.items).toHaveLength(1); const wh = warehouses.items[0].id;
  await change(page, { warehouse_id: wh }, () => page.getByLabel('Lọc theo kho', { exact: true }).selectOption(wh));
  const categories = await (await page.request.get(api + '/api/v1/categories', { headers })).json();
  const category = categories.items[0].id;
  await change(page, { category_id: category }, () => page.getByLabel('Lọc theo danh mục', { exact: true }).selectOption(category));
  await change(page, { kind: 'OUT' }, () => page.getByRole('combobox').filter({ has: page.locator('option[value="OUT"]') }).selectOption('OUT'));
  const parent = await change(page, { start: '2023-12-01', granularity: 'month', kind: 'OUT' }, () => page.getByLabel('Khoảng thời gian', { exact: true }).selectOption('historical'));
  expect(parent.warehouse_comparison.map((r: any) => r.id)).toEqual([wh]); expect(parent.metrics.inbound).toBe(0);
  await page.getByLabel('Chọn kỳ để xem chi tiết', { exact: true }).selectOption('2024-02-01');
  const feb = await change(page, { start: '2024-02-01', end: '2024-02-29', granularity: 'day' }, () => page.getByRole('button', { name: 'Xem ngày trong kỳ', exact: true }).click());
  expect(feb.timeline).toHaveLength(29);
  await change(page, { start: '2023-12-01', granularity: 'month' }, () => page.getByRole('button', { name: 'Quay lại kỳ trước', exact: true }).press('Enter'));
  await expect(page.getByLabel('Nhóm theo', { exact: true })).toHaveValue('auto');
  await expect(page.getByLabel('Lọc theo kho', { exact: true })).toHaveValue(wh);
  await expect(page.getByLabel('Lọc theo danh mục', { exact: true })).toHaveValue(category);
  await page.getByLabel('Chọn kỳ để xem chi tiết', { exact: true }).selectOption('2025-01-01');
  const weeks = await change(page, { start: '2025-01-01', end: '2025-01-31', granularity: 'week' }, () => page.getByRole('button', { name: 'Xem tuần ISO trong kỳ', exact: true }).click());
  expect(weeks.timeline[0]).toMatchObject({ bucket: '2024-12-30', range_start: '2025-01-01', range_end: '2025-01-05' });
  expect((await option(page)).firstTooltip).toContain('2025-01-01 → 2025-01-05');
  await page.getByLabel('Chọn kỳ để xem chi tiết', { exact: true }).selectOption('2024-12-30');
  const partial = await change(page, { start: '2025-01-01', end: '2025-01-05', granularity: 'day' }, () => page.getByRole('button', { name: 'Xem ngày trong kỳ', exact: true }).click());
  expect(partial.timeline).toHaveLength(5);
  await change(page, { start: '2023-12-01', end: '2026-11-30', granularity: 'month' }, () => page.getByRole('button', { name: 'Về khoảng ban đầu', exact: true }).click());
  await change(page, { granularity: 'year' }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption('year'));
  await page.getByLabel('Chọn kỳ để xem chi tiết', { exact: true }).selectOption('2024-01-01');
  await change(page, { start: '2024-01-01', end: '2024-12-31', granularity: 'quarter' }, () => page.getByRole('button', { name: 'Xem quý trong năm', exact: true }).click());
  await page.getByLabel('Chọn kỳ để xem chi tiết', { exact: true }).selectOption('2024-01-01');
  await change(page, { start: '2024-01-01', end: '2024-03-31', granularity: 'month' }, () => page.getByRole('button', { name: 'Xem tháng trong quý', exact: true }).click());
  await change(page, { start: '2023-12-01', end: '2026-11-30', granularity: 'year' }, () => page.getByRole('button', { name: 'Về khoảng ban đầu', exact: true }).click());
  const full = await change(page, { granularity: 'day' }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption('day'));
  const before = await option(page), chart = page.locator('.movement-panel .chart');
  await chart.scrollIntoViewIfNeeded(); const bounds = (await chart.boundingBox())!; const requestCount = requests;
  await page.mouse.move(bounds.x + bounds.width - 20, bounds.y + bounds.height - 13); await page.mouse.down();
  await page.mouse.move(bounds.x + bounds.width * .6, bounds.y + bounds.height - 13, { steps: 12 }); await page.mouse.up();
  await expect.poll(async () => (await option(page)).zoom[0].end).toBeLessThan(99);
  expect(requests).toBe(requestCount);
  await expect(page.getByTestId('kpi-outbound')).toHaveText(new Intl.NumberFormat('vi-VN').format(full.metrics.outbound));
  const zoomed = await option(page);
  await change(page, { granularity: 'day' }, () => page.getByRole('button', { name: 'Làm mới', exact: true }).click());
  const refreshed = await option(page);
  expect(refreshed.instance).toBe(before.instance); expect(refreshed.zoom[0].end).toBeCloseTo(zoomed.zoom[0].end, 5);
  await page.getByRole('button', { name: 'Toàn khoảng trên biểu đồ', exact: true }).click();
  await expect.poll(async () => (await option(page)).zoom[0]).toEqual({ start: 0, end: 100 });
  expect((await option(page)).series[1].data.at(-1)).toBe(full.timeline.at(-1).outbound);
  const rolling = '[aria-label="Xuất kho và trung bình trượt"]';
  expect((await option(page, rolling)).series).toHaveLength(1);
  await page.getByLabel('Trung bình 7 ngày', { exact: true }).check(); await page.getByLabel('Trung bình 30 ngày', { exact: true }).check();
  const ma = await option(page, rolling);
  expect(ma.series).toHaveLength(3);
  expect(ma.series[1].data).toEqual(full.historical.daily.map((r: any) => r.ma7 == null ? null : Number(r.ma7)));
  expect(ma.series[2].data).toEqual(full.historical.daily.map((r: any) => r.ma30 == null ? null : Number(r.ma30)));
  expect(ma.series[1].data.slice(0, 5)).toEqual(Array(5).fill(null)); expect(ma.series[2].data.slice(0, 28)).toEqual(Array(28).fill(null));
  await page.getByLabel('Trung bình 7 ngày', { exact: true }).uncheck(); await page.getByLabel('Trung bình 30 ngày', { exact: true }).uncheck();
  expect((await option(page, rolling)).series).toHaveLength(1);
  const final = page.waitForResponse(response => response.url().includes('/reports?') && new URL(response.url()).searchParams.get('granularity') === 'month');
  await page.getByLabel('Nhóm theo', { exact: true }).selectOption('year'); await page.getByLabel('Nhóm theo', { exact: true }).selectOption('week'); await page.getByLabel('Nhóm theo', { exact: true }).selectOption('month');
  expect((await (await final).json()).granularity).toBe('month');
  await expect(page.getByRole('heading', { name: 'Nhập – xuất theo tháng', exact: true })).toBeVisible();
  expect((await option(page)).labels).toHaveLength(36);
  const foreign = execFileSync('docker', ['exec', 'ai-ims-history-postgres-1', 'psql', '-U', 'ai_ims_migrator', '-d', 'ai_ims_demo_v3', '-At', '-c', "SELECT id FROM warehouses WHERE code='WH002'"], { encoding: 'utf8' }).trim();
  expect((await page.request.get(`${api}/api/v1/reports?warehouse_id=${foreign}`, { headers })).status()).toBe(403);
  await page.screenshot({ path: info.outputPath('scoped-drill-ma.png'), fullPage: true });
  save(info, ['VIS11', 'VIS12', 'VIS13', 'VIS15', 'VIS17', 'VIS19'], { parentPeriod: parent.period, clippedWeek: weeks.timeline[0], febDays: feb.timeline.length, zoomed: zoomed.zoom, refreshInstancePreserved: true, requests });
});

test('VIS18/20/21: empty/error/environment and compact responsive real rendering', async ({ page, browser }, info) => {
  await login(page);
  await page.getByLabel('Từ ngày', { exact: true }).fill('2000-01-01');
  const empty = await change(page, { start: '2000-01-01', end: '2000-01-07', granularity: 'day' }, () => page.getByLabel('Đến ngày', { exact: true }).fill('2000-01-07'));
  expect(empty.metrics.posted_count).toBe(0); expect((await option(page)).series[0].data).toEqual(Array(7).fill(0));
  await expect(page.locator('.chart-empty')).toBeVisible();
  const zeroWeeks = await change(page, { granularity: 'week' }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption('week'));
  expect(zeroWeeks.timeline.every((r: any) => r.inbound === 0 && r.outbound === 0)).toBe(true);
  const invalid = page.waitForResponse(response => response.url().includes('/reports?') && response.status() === 400);
  await page.getByLabel('Từ ngày', { exact: true }).fill('2000-01-08'); await invalid;
  await expect(page.getByRole('alert')).toBeVisible(); await expect(page.locator('.movement-panel')).toHaveCount(0);
  await change(page, { start: '2023-12-01', granularity: 'week' }, () => page.getByLabel('Khoảng thời gian', { exact: true }).selectOption('historical'));
  await change(page, { granularity: 'month' }, () => page.getByLabel('Nhóm theo', { exact: true }).selectOption('auto'));
  const geometry = [];
  for (const [width, height] of [[900, 650], [1440, 940]]) {
    await page.setViewportSize({ width, height });
    await expect.poll(async () => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    const chart = await option(page); expect(chart.labels).toHaveLength(36);
    const bounds = (await page.locator('.movement-panel .chart').boundingBox())!; expect(bounds.width).toBeGreaterThan(300);
    geometry.push({ width, height, chartWidth: bounds.width });
    await page.screenshot({ path: info.outputPath(`historical-${width}.png`), fullPage: true });
  }
  const context = await browser.newContext({ baseURL: 'http://127.0.0.1:5173', viewport: { width: 1707, height: 1018 }, deviceScaleFactor: 1.5 });
  const highDpi = await context.newPage(); await login(highDpi);
  await change(highDpi, { start: '2023-12-01', granularity: 'month' }, () => highDpi.getByLabel('Khoảng thời gian', { exact: true }).selectOption('historical'));
  expect((await option(highDpi)).labels).toHaveLength(36);
  expect(await highDpi.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await highDpi.screenshot({ path: info.outputPath('historical-hidpi.png'), fullPage: true }); await context.close();
  expect(execFileSync('docker', ['inspect', 'ai-ims-history-backend-1', '--format', '{{index .Config.Labels "com.docker.compose.project"}}'], { encoding: 'utf8' }).trim()).toBe('ai-ims-history');
  try {
    execFileSync('docker', ['stop', '--time', '5', 'ai-ims-history-backend-1'], { stdio: 'pipe' });
    await page.getByRole('button', { name: 'Làm mới', exact: true }).click();
    await expect(page.getByRole('alert')).toBeVisible(); await expect(page.locator('.movement-panel')).toHaveCount(0);
  } finally {
    execFileSync('docker', ['start', 'ai-ims-history-backend-1'], { stdio: 'pipe' });
    await expect.poll(async () => { try { return (await page.request.get(api + '/ready')).status(); } catch { return 0; } }, { timeout: 20000 }).toBe(200);
  }
  await change(page, { granularity: 'month' }, () => page.getByRole('button', { name: 'Thử lại', exact: true }).click());
  await change(page, { start: '2026-11-01', end: '2026-11-30', granularity: 'day' }, () => page.getByLabel('Khoảng thời gian', { exact: true }).selectOption('month').then(() => page.getByLabel('Từ ngày', { exact: true }).fill('2026-11-01')).then(() => page.getByLabel('Đến ngày', { exact: true }).fill('2026-11-30')));
  expect((await option(page)).labels).toHaveLength(30);
  save(info, ['VIS18', 'VIS20', 'VIS21'], { geometry, highDpi: 1.5, zeroWeekBuckets: zeroWeeks.timeline.length, invalidRejected: true, actualBackendOfflineAndRecovered: true });
});
