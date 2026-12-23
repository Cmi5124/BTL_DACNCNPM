import { expect, test } from '@playwright/test';
import { credentials } from './credentials';

for (const role of ['staff', 'manager', 'admin']) {
  test('Personal account and report scope · ' + role, async ({ page }) => {
    const url = process.env.SCOPE_QA_URL;
    test.skip(!url || !/^http:\/\/127\.0\.0\.1:\d+$/.test(url), 'Chỉ chạy trên bản sao QA.');
    await page.route('**/api/v1/**', async route => {
      const request = new URL(route.request().url());
      const response = await route.fetch({ url: url + request.pathname + request.search });
      await route.fulfill({ response });
    });
    const user = credentials(role);
    const errors: string[] = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.goto('/');
    await page.fill('[name=gmail]', user.gmail);
    await page.fill('[name=password]', user.password);
    const snapshot = role === 'admin' ? null : page.waitForResponse(r => r.url().endsWith('/storage/simulate') && r.status() === 200);
    await page.getByRole('button', { name: 'Đăng nhập' }).click();
    const menu = page.locator('nav[aria-label="Điều hướng chính"]');
    await expect(menu).toBeVisible();
    const permissions: Record<string, boolean> = {
      'Người dùng': role === 'admin', 'Nhật ký kiểm toán': role === 'admin',
      'Tổng quan kho hàng': role === 'admin', 'Báo cáo nhập – xuất': role !== 'admin',
      'Trợ lý dữ liệu': role !== 'admin', 'Chờ phê duyệt': role !== 'staff',
      'Nhập kho': role === 'staff', 'Xuất kho': role === 'staff',
    };
    for (const [title, allowed] of Object.entries(permissions)) {
      await expect(menu.getByText(title, { exact: true })).toHaveCount(allowed ? 1 : 0);
    }
    if (role === 'manager') await menu.getByText('Điều hành kho').click();
    if (snapshot) {
      const detail = await (await snapshot).json();
      await expect(page.locator('.ops-advice h2')).toContainText(detail.sku);
      await expect(page.locator('.ops-stats b').nth(2)).toHaveText(detail.out_28.toLocaleString('vi-VN'));
      await expect(page.locator('.sim [role=alert]')).toHaveCount(0);
      if (role === 'manager') await expect(page.getByText('Chuẩn bị phiếu nhập')).toHaveCount(0);
    }
    await menu.getByText('Tài khoản cá nhân').click();
    const input = page.getByLabel('Tên hiển thị', {exact:true});
    const save = page.getByRole('button', { name: 'Lưu tên hiển thị' });
    await input.fill('   ');
    await expect(save).toBeDisabled();
    await input.fill(({staff:'Nhân viên kho Hà Nội',manager:'Quản lý khu vực Hà Nội',admin:'Quản trị hệ thống'})[role]!);
    await expect(save).toBeEnabled();
    await save.click();
    await expect(page.getByText('Đã cập nhật tên hiển thị.')).toBeVisible();
    if (role === 'staff') await page.screenshot({path:process.env.SCOPE_OUT+'/account.png'});
    await menu.getByText(role === 'admin' ? 'Tổng quan kho hàng' : 'Báo cáo nhập – xuất').click();
    await page.getByLabel('Khoảng thời gian').selectOption('custom');
    await page.getByLabel('Từ ngày', {exact:true}).fill('2026-11-01');
    await page.getByLabel('Đến ngày', {exact:true}).fill('2026-12-31');
    if (role !== 'admin') await expect(page.getByTestId('kpi-inbound')).toBeVisible();
    if (role === 'staff') {
      await expect(page.getByTestId('kpi-inbound')).toHaveText('2');
      await expect(page.getByTestId('kpi-outbound')).toHaveText('3');
      await expect(page.getByTestId('kpi-opening_stock')).toHaveCount(0);
      await page.locator('h1').click();
      await page.screenshot({path:process.env.SCOPE_OUT+'/personal.png'});
      await page.getByRole('button', {name:'Theo thời gian',exact:true}).click();
      await expect(page.getByText('Đầu kỳ', {exact:true})).toHaveCount(0);
    } else if (role === 'manager') {
      await expect(page.getByTestId('kpi-opening_stock')).toBeVisible();
    }
    if (role === 'manager') await expect(page.getByLabel('Lọc theo kho').locator('option')).toHaveCount(2);
    if (role === 'admin') {
      const tabs=page.getByRole('group',{name:'Tổng quan theo khu vực'});
      await expect(tabs.locator('button')).toHaveCount(3);
      const counts=[];
      for(const name of ['Hà Nội','Hồ Chí Minh','Toàn hệ thống']){
        await tabs.getByRole('button',{name}).click();
        await expect(page.locator('h1')).toContainText(name);
        await expect(page.getByTestId('kpi-current_quantity')).toBeVisible();
        counts.push(Number((await page.getByTestId('kpi-current_quantity').innerText()).replace(/\D/g,'')));
        if(name==='Hà Nội') await page.screenshot({path:process.env.SCOPE_OUT+'/region.png'});
      }
      expect(counts[0]+counts[1]).toEqual(counts[2]);
    }
    expect(errors).toEqual([]);
  });
}

test('ADMIN xem, duyệt và từ chối phiếu nhập, xuất', async ({ page }) => {
  const url = process.env.SCOPE_QA_URL;
  test.skip(!url || !/^http:\/\/127\.0\.0\.1:\d+$/.test(url) || !process.env.SCOPE_REVIEWS,
    'Chỉ chạy với phiếu trên bản sao QA.');
  const cases: { path: string; code: string; delta: number }[] = JSON.parse(process.env.SCOPE_REVIEWS!);
  expect(cases).toHaveLength(4);
  const writes: string[] = [];
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.route('**/api/v1/**', async route => {
    const request = new URL(route.request().url());
    if (route.request().method() === 'POST' && request.pathname.includes('/transactions/')) {
      writes.push(request.pathname);
    }
    const response = await route.fetch({ url: url + request.pathname + request.search });
    await route.fulfill({ response });
  });
  const user = credentials('admin');
  await page.goto('/');
  await page.fill('[name=gmail]', user.gmail);
  await page.fill('[name=password]', user.password);
  await page.getByRole('button', { name: 'Đăng nhập' }).click();
  await page.locator('nav').getByText('Chờ phê duyệt', { exact: true }).click();
  const dialog = page.getByRole('dialog');
  for (const [i, entry] of cases.entries()) {
    const row = page.getByRole('row').filter({ hasText: entry.code });
    await expect(row).toBeVisible();
    await row.getByText('Xem phân bổ').click();
    await expect(dialog).toContainText('SP001');
    await dialog.getByRole('button', {name: 'Đóng', exact: true}).click();
    const action = row.getByRole('button', {name: entry.delta ? 'Duyệt' : 'Từ chối', exact: true});
    await action.click();
    await expect(dialog).toContainText(entry.code);
    await dialog.getByRole('button', {name: 'Đóng', exact: true}).click();
    await expect(row).toBeVisible();
    expect(writes).toHaveLength(i);
    await action.click();
    await expect(dialog).toContainText('SP001');
    const endpoint = '/api/v1/' + entry.path + (entry.delta ? '/post' : '/cancel');
    const reply = page.waitForResponse(r => r.url().endsWith(endpoint) && r.request().method() === 'POST');
    const refreshed = page.waitForResponse(async r => {
      if (!r.url().includes('/transactions?') || r.status() !== 200 ||
          new URL(r.url()).searchParams.get('status') !== 'PENDING') return false;
      const queue = await r.json();
      return !queue.items.some((item: {code: string}) => item.code === entry.code);
    });
    await dialog.getByRole('button', {name: entry.delta ? 'Xác nhận duyệt' : 'Xác nhận từ chối'}).click();
    expect((await reply).status()).toBe(200);
    await refreshed;
    await expect(dialog).toHaveCount(0);
    await expect(row).toHaveCount(0);
    expect(writes).toHaveLength(i + 1);
    expect(writes[i]).toBe(endpoint);
  }
  await page.unrouteAll({behavior: 'wait'});
  expect(errors).toEqual([]);
});
