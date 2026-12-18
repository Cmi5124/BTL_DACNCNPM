import { test, expect } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import { join } from 'node:path';
const root = fileURLToPath(new URL('../../../', import.meta.url));
test('conversation prepares a scoped issue and explicit role confirmation approves or rejects', async ({ page }, info) => {
  test.skip(!info.config.configFile?.includes('conversation'), 'Isolated conversation fixture only');
  const config = Object.fromEntries(readFileSync(join(root, '.env.agent-test'), 'utf8').split(/\r?\n/).filter(s => s.includes('=')).map(s => [s.slice(0, s.indexOf('=')), s.slice(s.indexOf('=') + 1)]));
  expect(config.POSTGRES_DB).toBe('ai_ims_test'); expect(config.API_PORT).toBe('18084');
  function sql(query: string) { return execFileSync('docker', ['exec', 'ai-ims-agent-test-postgres-1', 'psql', '-X', '-U', 'ai_ims_migrator', '-d', 'ai_ims_test', '-At', '-c', query], { encoding: 'utf8' }).trim(); }
  expect(sql('SELECT current_database()')).toBe('ai_ims_test');
  const base = 'http://127.0.0.1:18084/api/v1';
  const auth = await page.request.post(base + '/auth/login', { data: { username: 'admin', password: config.SEED_PASSWORD } }); expect(auth.ok()).toBe(true); const token = (await auth.json()).token;
  async function api(path: string, data?: unknown) { const response = data === undefined ? await page.request.get(base + path, { headers: { Authorization: 'Bearer ' + token } }) : await page.request.post(base + path, { headers: { Authorization: 'Bearer ' + token }, data }); expect(response.ok()).toBe(true); return response.json(); }
  const warehouse = (await api('/warehouses?page_size=100')).items.find((r: { code: string }) => r.code === 'WH001');
  const category = (await api('/categories?page_size=100')).items.find((r: { active: boolean }) => r.active);
  const sku = 'SP' + Date.now().toString().slice(-10), name = 'Conversation fixture ' + sku;
  const product = await api('/products', { sku, name, category_id: category.id, purchase_price: '100', active: true });
  async function pending(kind: string, quantity: number) { const result = await api('/transactions', { kind, warehouse_id: warehouse.id, notes: name, items: [{ product_id: product.id, quantity, unit_cost: '100' }] }); await api('/transactions/' + result.id + '/submit', {}); return result.id as string; }
  const receipt = await pending('IN', 6); await api('/transactions/' + receipt + '/post', {});
  const stock = () => Number(sql("SELECT quantity FROM inventory WHERE product_id='" + product.id + "'::uuid AND warehouse_id='" + warehouse.id + "'::uuid")); expect(stock()).toBe(6);
  async function login(username: string) { await page.goto('/'); await page.getByLabel('Tên đăng nhập', { exact: true }).fill(username); await page.getByLabel('Mật khẩu', { exact: true }).fill(config.SEED_PASSWORD); await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click(); await expect(page.getByTestId('kpi-current_quantity')).toBeVisible(); await page.getByRole('button', { name: 'Trợ lý dữ liệu', exact: true }).click(); }
  async function ask(query: string) { await page.getByLabel('Câu hỏi về kho', { exact: true }).fill(query); const waiting = page.waitForResponse(r => r.url().endsWith('/agent/query')); await page.getByLabel('Câu hỏi về kho', { exact: true }).press('Enter'); const response = await waiting; expect(response.status()).toBe(200); return response.json(); }
  await login('staff'); let confirms = 0, creates = 0;
  page.on('request', r => { if (r.method() === 'POST' && r.url().endsWith('/agent/confirm')) confirms++; if (r.method() === 'POST' && r.url().endsWith('/transactions')) creates++; });
  const start = await ask('xuất hàng'); expect(start.draft_context.warehouse).toBe('WH001');
  const item = await ask(sku); expect(item.answer).toContain('còn 6');
  const proposal = await ask('2'); expect(proposal.transaction_proposal.items[0].quantity).toBe(2); expect(stock()).toBe(6); expect(creates).toBe(0);
  await page.screenshot({ path: info.outputPath('conversation-proposal.png'), fullPage: true });
  await page.getByRole('button', { name: 'Kiểm tra phiếu', exact: true }).click();
  const created = page.waitForResponse(r => r.request().method() === 'POST' && r.url().endsWith('/transactions'));
  await page.getByRole('button', { name: 'Tạo và gửi phê duyệt', exact: true }).click(); const issue = (await (await created).json()).id;
  await expect(page.getByRole('status')).toContainText('chờ phê duyệt'); expect(stock()).toBe(6); expect(creates).toBe(1);
  const code = (await api('/transactions/' + issue)).code;
  const forbidden = await ask('duyệt phiếu ' + code); expect(forbidden.status).toBe('FORBIDDEN_ACTION'); expect(confirms).toBe(0);
  await page.getByRole('button', { name: 'Đăng xuất', exact: true }).click(); await login('admin');
  const review = await ask('duyệt phiếu ' + code); expect(review.transaction_action.id).toBe(issue); expect(stock()).toBe(6); expect(confirms).toBe(0);
  await page.getByRole('button', { name: 'Kiểm tra để duyệt', exact: true }).click(); expect(confirms).toBe(0);
  await page.getByRole('button', { name: 'Xác nhận duyệt', exact: true }).click(); await expect(page.getByRole('status')).toContainText('Đã duyệt phiếu'); expect(stock()).toBe(4); expect(confirms).toBe(1);
  const rejectId = await pending('OUT', 1), rejectCode = (await api('/transactions/' + rejectId)).code;
  await ask('từ chối phiếu ' + rejectCode); await page.getByRole('button', { name: 'Kiểm tra để từ chối', exact: true }).click(); expect(stock()).toBe(4); expect(confirms).toBe(1);
  await page.getByRole('button', { name: 'Xác nhận từ chối', exact: true }).click(); await expect(page.getByRole('status')).toContainText('Đã từ chối phiếu'); expect(stock()).toBe(4); expect(confirms).toBe(2);
  expect((await api('/transactions/' + rejectId)).status).toBe('CANCELLED');
  expect(Number(sql("SELECT count(*) FROM stock_movements WHERE transaction_id='" + issue + "'::uuid"))).toBe(1);
  expect(Number(sql("SELECT count(*) FROM stock_movements WHERE transaction_id='" + rejectId + "'::uuid"))).toBe(0);
  await page.screenshot({ path: info.outputPath('conversation-confirmation.png'), fullPage: true });
  writeFileSync(info.outputPath('proof.json'), JSON.stringify({ status: 'PASS', sku, start, item, proposal, review, issue, rejectId, stockBefore: 6, stockAfter: 4, confirms, creates }, null, 2));
  await page.getByRole('button', { name: 'Đăng xuất', exact: true }).click();
});
