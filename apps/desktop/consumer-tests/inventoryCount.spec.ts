import { expect, test } from '@playwright/test';
import { credentials } from './credentials';

test('Câu hỏi đếm hàng trả lời đúng chỉ tiêu kể cả khi mất Qwen', async ({ page }) => {
  const url = process.env.SCOPE_QA_URL;
  const mode = process.env.CONSUMER_QA_QWEN;
  test.skip(!url || !/^http:\/\/127\.0\.0\.1:\d+$/.test(url) || !['local', 'offline'].includes(mode ?? ''),
    'Chỉ dùng API của bản sao kiểm thử.');
  test.setTimeout(120000);
  const writes: string[] = [];
  await page.route('**/api/v1/**', async route => {
    const request = route.request();
    const { pathname, search } = new URL(request.url());
    if (request.method() !== 'GET' && !['/api/v1/auth/gmail', '/api/v1/agent/query', '/api/v1/storage/simulate'].includes(pathname)) {
      writes.push(pathname);
      return route.abort();
    }
    const response = await route.fetch({ url: url + pathname + search, timeout: 35000 });
    await route.fulfill({ response });
  });
  const user = credentials('staff');
  await page.goto('/');
  await page.fill('[name=gmail]', user.gmail);
  await page.fill('[name=password]', user.password);
  await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
  await page.locator('nav[aria-label="Điều hướng chính"]').getByText('Trợ lý dữ liệu', { exact: true }).click();
  const format = (value: number) => value.toLocaleString('vi-VN');
  for (const [query, measure] of [
    ['có bao nhiêu loại sản phẩm', 'SKUS_AND_CATEGORIES'],
    ['hiện tại có bao nhiêu sản phẩm', 'UNITS_AND_SKUS'],
    ['Kho có bao nhiêu sản phẩm đang thiếu hàng?', 'ALERT_SKUS'],
  ]) {
    const field = page.getByLabel('Câu hỏi về kho', { exact: true });
    await field.fill(query);
    const pending = page.waitForResponse(r => r.url().endsWith('/api/v1/agent/query'), { timeout: 35000 });
    await field.press('Enter');
    const response = await pending;
    expect(response.status()).toBe(200);
    const result = await response.json();
    expect(result.trace.inventory_count).toBe(measure);
    expect(result.trace.executed_tools).toEqual([measure === 'ALERT_SKUS' ? 'get_inventory_alerts' : 'get_inventory_summary']);
    const metrics = result.data[0].data.metrics;
    const expected = measure === 'SKUS_AND_CATEGORIES'
      ? `Có ${format(metrics.total_skus)} mã sản phẩm (SKU) được theo dõi, thuộc ${format(metrics.total_categories)} nhóm hàng.`
      : measure === 'UNITS_AND_SKUS'
        ? `Hiện còn ${format(metrics.current_quantity)} đơn vị hàng. Có ${format(metrics.total_skus)} mã sản phẩm (SKU) được theo dõi.`
        : `Có ${format(metrics.alert_skus)} mã sản phẩm dưới mức tồn tối thiểu.`;
    expect(result.answer).toBe(expected);
    const message = page.locator('.message').filter({ hasText: query }).last();
    await expect(message.locator('.agent-answer')).toHaveText(expected);
    await expect(message.locator('.agent-answer')).toBeVisible();
    expect(await message.innerText()).not.toMatch(/AI chưa tạo|Giá trị tồn|Vị trí dư|\.000000/);
    const source = message.locator('details').first();
    if (mode === 'local') {
      expect(result.model_status).toBe('used');
      expect(result.trace.llm_calls).toBe(1);
      expect(result.model_answer).not.toMatch(/\d|cần nhập|tự động trừ/iu);
      await expect(message.locator('.agent-model')).toBeHidden();
      await source.locator('summary').first().click();
      await expect(message.locator('.agent-model')).toBeVisible();
      if (measure === 'ALERT_SKUS') await expect(source.locator('table')).toBeVisible();
      await source.locator('summary').first().click();
    } else {
      expect(result.model_status).toBe('degraded');
      expect(result.trace.llm_calls).toBe(0);
      expect(['MODEL_UNAVAILABLE', 'MODEL_TIMEOUT']).toContain(result.fallback_reason);
      await message.getByText('Xem quá trình tra cứu', { exact: true }).click();
      await expect(message.getByText(/AI fallback/)).toBeVisible();
    }
  }
  const field = page.getByLabel('Câu hỏi về kho', { exact: true });
  await field.fill('Liệt kê sản phẩm thiếu hàng');
  const pending = page.waitForResponse(r => r.url().endsWith('/api/v1/agent/query'), { timeout: 35000 });
  await field.press('Enter');
  const list = await (await pending).json();
  expect(list.trace.inventory_count).toBeUndefined();
  expect(list.model_status).toBe(mode === 'local' ? 'used' : 'degraded');
  const message = page.locator('.message').last();
  await expect(message.locator('table')).toBeVisible();
  await expect(message.locator('.agent-answer')).toContainText('vị trí dưới mức tồn tối thiểu');
  expect(await message.innerText()).not.toMatch(/AI chưa tạo|Vị trí dư/);
  expect(writes).toEqual([]);
});
