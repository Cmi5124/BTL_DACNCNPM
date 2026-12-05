import { test, expect } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { randomInt, randomUUID } from 'node:crypto';

test('UI refresh: real API, numbered pagination, dated posting and independent SQL report proof', async ({ page, request }) => {
  const configuration = Object.fromEntries(readFileSync('../../.env.test', 'utf8').split(/\r?\n/).filter(line => line.includes('=')).map(line => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]));
  expect(configuration.APP_ENV).toBe('test');
  expect(configuration.POSTGRES_DB).toBe('ai_ims_test');
  await page.goto('/');
  await expect(page.getByText('Kết nối backend cục bộ · PostgreSQL · AI chạy local', { exact: true })).toHaveCount(0);
  await expect(page.getByText('Sử dụng tài khoản được quản trị viên cấp.', { exact: true })).toHaveCount(0);
  await page.getByLabel('Tên đăng nhập', { exact: true }).fill('admin');
  await page.getByLabel('Mật khẩu', { exact: true }).fill(configuration.SEED_PASSWORD);
  const loginResponse = page.waitForResponse(response => response.url().endsWith('/auth/login'));
  await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
  let response = await loginResponse;
  if (response.status() === 429) {
    await new Promise(resolve => setTimeout(resolve, 61000));
    const retry = page.waitForResponse(response => response.url().endsWith('/auth/login'));
    await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
    response = await retry;
  }
  expect(response.status()).toBe(200);
  const token = String((await response.json()).token);
  const headers = { Authorization: `Bearer ${token}` };
  const base = 'http://127.0.0.1:18080/api/v1';
  async function create(path: string, data: unknown) {
    const result = await request.post(base + path, { headers, data });
    expect(result.status()).toBe(200);
    return result.json();
  }
  const run = randomUUID().slice(0, 8);
  const categoryName = `UI proof ${run}`;
  const category = await create('/categories', { code: `UIP-${run}`, name: categoryName });
  const products = [];
  for (let index = 0; index < 27; index++) products.push(await create('/products', { sku: `UIP-${run}-${String(index).padStart(2, '0')}`, name: `Proof product ${index}`, category_id: category.id, purchase_price: '123456.654321' }));
  const warehouses = await (await request.get(base + '/warehouses', { headers })).json();
  const warehouse = warehouses.items.find((row: { code: string }) => row.code === 'WH001').id;
  await expect(page.getByTestId('kpi-current_quantity')).toBeVisible();
  await expect(page.locator('.demo-tag')).toHaveCount(0);
  await page.getByRole('button', { name: 'Làm mới', exact: true }).click();
  await page.getByRole('button', { name: 'Sản phẩm', exact: true }).click();
  await page.getByLabel('Tìm kiếm', { exact: true }).fill(`UIP-${run}`);
  await page.getByLabel('Số dòng mỗi trang').selectOption('10');
  await expect(page.locator('tbody tr')).toHaveCount(10);
  await expect(page.locator('.pagination-summary')).toContainText('27');
  await page.getByLabel('Đến trang', { exact: true }).fill('3');
  await page.getByRole('button', { name: 'Đi', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Trang 3', exact: true })).toHaveAttribute('aria-current', 'page');
  await expect(page.locator('tbody tr')).toHaveCount(7);
  await page.screenshot({ path: '../../artifacts/test-results/ui-pagination.png', fullPage: true });
  await page.getByRole('button', { name: 'Trang đầu', exact: true }).click();
  await expect(page.locator('tbody tr')).toHaveCount(10);

  await page.getByRole('button', { name: 'Nhập kho', exact: true }).click();
  await page.getByRole('button', { name: 'Lập phiếu', exact: true }).click();
  await expect(page.getByLabel('Ngày giờ nghiệp vụ')).toBeVisible();
  await page.getByLabel('Ngày giờ nghiệp vụ').fill('2026-11-03T09:17');
  await page.getByRole('button', { name: 'Đóng', exact: true }).click();
  await page.getByRole('button', { name: 'Báo cáo nhập – xuất', exact: true }).click();
  await page.getByLabel('Lọc theo danh mục', { exact: true }).selectOption(category.id);
  await page.getByLabel('Từ ngày', { exact: true }).fill('2026-11-01');
  await page.getByLabel('Đến ngày', { exact: true }).fill('2026-11-30');
  await expect(page.getByTestId('kpi-inbound')).toHaveText('0');
  await expect(page.getByTestId('kpi-inventory_value')).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Chi tiết nhập – xuất – tồn' })).toBeVisible();
  const quantity = randomInt(17, 90);
  const doc = await create('/transactions', { warehouse_id: warehouse, kind: 'IN', notes: `UI proof ${run}`, occurred_at: '2026-11-03T09:17:00+07:00', items: [{ product_id: products[0].id, quantity, unit_cost: '123456.654321' }] });
  await create(`/transactions/${doc.id}/submit`, {});
  const beforePosting = page.waitForResponse(r => r.url().includes('/reports?') && r.request().method() === 'GET');
  await page.getByRole('button', { name: 'Làm mới', exact: true }).click();
  expect((await (await beforePosting).json()).metrics.inbound).toBe(0);
  await expect(page.getByTestId('kpi-inbound')).toHaveText('0');
  await expect(page.getByRole('button', { name: 'Làm mới', exact: true })).toBeEnabled();
  await create(`/transactions/${doc.id}/post`, {});
  const pendingReport = page.waitForResponse(r => r.url().includes('/reports?') && r.request().method() === 'GET');
  await page.getByRole('button', { name: 'Làm mới', exact: true }).click();
  const actualReport = await (await pendingReport).json();
  await expect(page.getByTestId('kpi-inbound')).toHaveText(String(quantity));
  await expect(page.getByTestId('kpi-closing_stock')).toHaveText(String(quantity));
  const directSql = `SELECT coalesce(sum(quantity_delta),0) FROM stock_movements WHERE product_id='${products[0].id}' AND warehouse_id='${warehouse}'`;
  const sqlQuantity = Number(execFileSync('docker', ['exec', 'ai-ims-test-postgres-1', 'psql', '-U', 'ai_ims_migrator', '-d', 'ai_ims_test', '-At', '-c', directSql], { encoding: 'utf8' }).trim());
  expect(sqlQuantity).toBe(quantity);
  expect(actualReport.metrics.inbound).toBe(sqlQuantity);
  expect(actualReport.product_report[0].closing_stock).toBe(sqlQuantity);
  for (const granularity of ['month', 'year', 'day']) {
    const pending = page.waitForResponse(r => r.url().includes('/reports?') && r.url().includes(`granularity=${granularity}`));
    await page.getByLabel('Nhóm theo', { exact: true }).selectOption(granularity);
    const grouped = await (await pending).json();
    expect(grouped.timeline.reduce((sum: number, row: { inbound: number }) => sum + row.inbound, 0)).toBe(quantity);
    await expect(page.getByTestId('kpi-inbound')).toHaveText(String(quantity));
  }
  await page.screenshot({ path: '../../artifacts/test-results/ui-report-proof.png', fullPage: true });
  writeFileSync('../../artifacts/test-results/ui-report-proof.json', JSON.stringify({ status: 'PASS', run, quantityGeneratedAfterAppLogin: quantity, transactionId: doc.id, directSql, sqlQuantity, apiReport: actualReport, renderedInbound: await page.getByTestId('kpi-inbound').innerText(), renderedClosing: await page.getByTestId('kpi-closing_stock').innerText(), mockedRoutes: 0 }, null, 2));
  await page.getByRole('button', { name: 'Tổng quan kho hàng', exact: true }).click();
  await expect(page.getByTestId('kpi-inventory_value')).toBeVisible();
  await page.screenshot({ path: '../../artifacts/test-results/ui-donuts.png', fullPage: true });
});
