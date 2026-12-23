import { expect, test } from '@playwright/test';
import { credentials } from './credentials';

test('Tra tiếp theo bảng vừa xem, về đúng mã, rồi bắt đầu hội thoại mới', async ({ page }) => {
  const url = process.env.SCOPE_QA_URL;
  const mode = process.env.CONSUMER_QA_QWEN;
  test.skip(!url || !/^http:\/\/127\.0\.0\.1:\d+$/.test(url) || !['local', 'offline'].includes(mode ?? ''),
    'Chỉ dùng API của bản sao kiểm thử.');
  test.setTimeout(180000);
  const writes: string[] = [];
  await page.route('**/api/v1/**', async route => {
    const request = route.request();
    const { pathname, search } = new URL(request.url());
    if (request.method() !== 'GET' && !['/api/v1/auth/gmail', '/api/v1/agent/query', '/api/v1/storage/simulate'].includes(pathname)) {
      writes.push(pathname);
      return route.abort();
    }
    await route.fulfill({ response: await route.fetch({ url: url + pathname + search, timeout: 35000 }) });
  });
  const user = credentials('staff');
  await page.goto('/');
  await page.fill('[name=gmail]', user.gmail);
  await page.fill('[name=password]', user.password);
  await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
  await page.locator('nav[aria-label="Điều hướng chính"]').getByText('Trợ lý dữ liệu', { exact: true }).click();
  const field = page.getByLabel('Câu hỏi về kho', { exact: true });
  let previous: string | undefined;
  async function ask(query: string) {
    await field.fill(query);
    const pending = page.waitForResponse(r => r.url().endsWith('/api/v1/agent/query'), { timeout: 35000 });
    await field.press('Enter');
    const response = await pending;
    expect(response.status()).toBe(200);
    const sent = response.request().postDataJSON();
    expect(sent.previous_request_id).toBe(previous);
    expect(sent).not.toHaveProperty('history');
    const result = await response.json();
    previous = result.trace.context_available ? result.trace.request_id : undefined;
    await expect(page.locator('.message').last()).toContainText(query);
    await expect(field).toHaveValue('');
    return result;
  }

  const count = await ask('Có bao nhiêu loại sản phẩm?');
  expect(count.trace.context_available).toBe(true);
  const list = await ask('Liệt kê ra');
  expect(list.trace.context_used).toBe(true);
  if (mode === 'local') expect(list.trace.model_steps[0]).toMatchObject({ intent: 'List', stage: 'INTENT_CLASSIFICATION' });
  const first = await ask('Lấy 5 cái đầu');
  const table = page.locator('.message').last().locator('table tbody tr');
  await expect(table).toHaveCount(5);
  const next = await ask('Tiếp');
  await expect(table).toHaveCount(5);
  const rows = next.data[0].data.positions;
  expect(rows.page).toBe(2);
  expect(rows.records[0].sku).not.toBe(first.data[0].data.positions.records[0].sku);
  const item = rows.records[1];
  await expect(table.nth(1)).toContainText(item.sku);
  const detail = await ask('Mặt hàng thứ 2 còn bao nhiêu?');
  expect(detail.data[0].scope.sku).toBe(item.sku);
  expect(detail.answer).toContain(item.sku);
  expect(detail.data[0].data.metrics.current_quantity).toBe(item.quantity);
  const location = await ask('Nó nằm ở đâu?');
  expect(location.trace.executed_tools).toEqual(['get_storage']);
  expect(location.data[0].data.total_quantity).toBe(item.quantity);
  const third = await ask('Còn dòng thứ 3?');
  expect(third.data[0].scope.sku).toBe(rows.records[2].sku);
  const preview = await ask('Xuất 1 cái mã đó');
  expect(preview.transaction_proposal.items[0].sku).toBe(rows.records[2].sku);
  expect(preview.transaction_proposal.items[0].quantity).toBe(1);
  await expect(page.getByRole('button', { name: 'Kiểm tra phiếu', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Hội thoại mới', exact: true }).click();
  previous = undefined;
  await expect(page.locator('.message')).toHaveCount(0);
  const empty = await ask('Mã thứ 2 còn bao nhiêu?');
  expect(empty.status).toBe('NEEDS_CLARIFICATION');
  expect(empty.data).toEqual([]);
  await ask('Xuất hàng');
  const draft = await ask('SP001');
  const checked = await ask('Còn bao nhiêu?');
  expect(checked.draft_context).toEqual(draft.draft_context);
  expect(checked.data[0].scope.sku).toBe('SP001');
  const proposal = await ask('5');
  expect(proposal.transaction_proposal.items[0]).toMatchObject({ sku: 'SP001', quantity: 5 });
  if (mode === 'local') {
    await page.getByRole('button', { name: 'Hội thoại mới', exact: true }).click();
    previous = undefined;
    const all = await ask('cho tôi xem kho còn những gì');
    expect(all.data[0].data.positions.total).toBe(count.data[0].data.metrics.inventory_positions);
    const low = await ask('có gì sắp cạn không');
    expect(low.data[0].scope.status).toBe('LOW_STOCK');
    const high = await ask('thế còn hàng dư');
    expect(high.data[0].scope.status).toBe('OVERSTOCK');
    const outside = await ask('hôm nay trời mưa ko');
    expect(outside.data).toEqual([]);
    expect(outside.trace.tool_attempts).toBe(0);
  }
  expect(writes).toEqual([]);
});
