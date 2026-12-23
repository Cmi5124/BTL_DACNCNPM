import { expect, test } from '@playwright/test';
import { credentials } from './credentials';

for (const role of ['staff', 'manager']) {
  test('Giải thích SKU theo nguồn đã duyệt · ' + role, async ({ page }) => {
    const url = process.env.SCOPE_QA_URL;
    const mode = process.env.CONSUMER_QA_QWEN;
    test.skip(!url || !/^http:\/\/127\.0\.0\.1:\d+$/.test(url) || !['local', 'offline'].includes(mode ?? ''),
      'Chỉ chạy với bản sao QA và cấu hình Qwen riêng.');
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
    const user = credentials(role);
    await page.goto('/');
    await page.fill('[name=gmail]', user.gmail);
    await page.fill('[name=password]', user.password);
    await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
    await expect(page.locator('nav[aria-label="Điều hướng chính"]')).toBeVisible();
    await page.locator('nav[aria-label="Điều hướng chính"]').getByText('Trợ lý dữ liệu', { exact: true }).click();
    const queries = mode === 'local' ? ['SKU là gì?', 'sku la gi', 'Giải thích SKU'] : ['SKU là gì?'];
    for (const query of queries) {
      const field = page.getByLabel('Câu hỏi về kho', { exact: true });
      await field.fill(query);
      const pending = page.waitForResponse(r => r.url().endsWith('/api/v1/agent/query'), { timeout: 35000 });
      await field.press('Enter');
      const response = await pending;
      expect(response.status()).toBe(200);
      const result = await response.json();
      expect(result.trace.executed_tools).toEqual(['get_knowledge']);
      expect(result.trace.retrieval.chunks[0].knowledge_id).toBe('K1-SKU');
      expect(result.trace.llm_attempts).toBe(1);
      expect(result.answer).toContain('SKU là mã định danh');
      const message = page.locator('.message').filter({ hasText: query }).last();
      await expect(message).toBeVisible();
      if (mode === 'local') {
        expect(result.model_status).toBe('used');
        expect(result.fallback_reason).toBeNull();
        expect(result.trace.llm_calls).toBe(1);
        expect(result.trace.model_steps[0].output_tokens).toBeGreaterThan(0);
        expect(result.model_answer).toMatch(/^SKU là mã .*?(hàng hóa|mặt hàng|sản phẩm)[^.!?]*\.$/u);
        expect(result.model_answer).not.toMatch(/hóa đơn|products\.sku|[\d*]/iu);
        await expect(message.locator('.agent-model')).toHaveText(result.model_answer);
        await expect(message.locator('.agent-answer')).toBeHidden();
        await message.locator('summary').first().click();
      } else {
        expect(result.model_status).toBe('degraded');
        expect(['MODEL_UNAVAILABLE', 'MODEL_TIMEOUT']).toContain(result.fallback_reason);
        expect(result.trace.llm_calls).toBe(0);
        await expect(message.getByText(/AI chưa tạo được phần giải thích/)).toBeVisible();
        expect(result.model_answer).toBeNull();
        await expect(message.locator('.agent-model')).toHaveCount(0);
      }
      await expect(message.locator('.agent-answer')).toBeVisible();
      await expect(message.locator('.agent-answer')).toHaveText(result.answer);
      console.log(role, query, result.model_status, result.model_answer, result.trace.model_steps[0]);
    }
    expect(writes).toEqual([]);
  });
}
