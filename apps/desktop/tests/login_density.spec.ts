import { test, expect } from '@playwright/test';
import { writeFileSync } from 'node:fs';

test('login remains compact and usable at minimum, standard and 150 percent desktop scale', async ({ browser }) => {
  const measurements = [];
  for (const [width, height, scale] of [[900, 650, 1], [1440, 940, 1], [1707, 1018, 1.5]]) {
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: scale });
    const page = await context.newPage();
    await page.goto('/');
    const form = page.locator('.login-form form');
    const input = page.getByLabel('Tên đăng nhập', { exact: true });
    const button = page.getByRole('button', { name: 'Đăng nhập', exact: true });
    await expect(input).toBeVisible();
    await expect(button).toBeVisible();
    await expect(page.locator('.login-story h1')).toHaveText('TechSupply');
    await expect(page.locator('.login-story>p')).toHaveText('Quản lý nhập, xuất và tồn kho.');
    await expect(page.getByText('TECHSUPPLY VIỆT NAM', { exact: true })).toHaveCount(0);
    const geometry = await page.evaluate(() => {
      const form = document.querySelector('.login-form>div')!;
      const heading = document.querySelector('.login-story h1')!;
      const input = document.querySelector('.login-form input')!;
      const button = document.querySelector('.login-form button')!;
      const bounds = form.getBoundingClientRect();
      return { formWidth: bounds.width, formTop: bounds.top, formBottom: bounds.bottom, inputHeight: input.getBoundingClientRect().height, buttonHeight: button.getBoundingClientRect().height, headlineSize: parseFloat(getComputedStyle(heading).fontSize), overflowX: document.documentElement.scrollWidth > innerWidth, overflowY: document.documentElement.scrollHeight > innerHeight, titlebarHeight: getComputedStyle(document.documentElement).getPropertyValue('--titlebar-height').trim() };
    });
    expect(geometry.formWidth).toBeLessThanOrEqual(320);
    expect(geometry.inputHeight).toBeLessThanOrEqual(38);
    expect(geometry.buttonHeight).toBeLessThanOrEqual(38);
    expect(geometry.headlineSize).toBeLessThanOrEqual(40);
    expect(geometry.formTop).toBeGreaterThanOrEqual(0);
    expect(geometry.formBottom).toBeLessThanOrEqual(height);
    expect(geometry.overflowX || geometry.overflowY).toBe(false);
    await input.fill('admin');
    await page.getByLabel('Mật khẩu', { exact: true }).fill('');
    await button.click();
    expect(await form.evaluate(element => (element as HTMLFormElement).checkValidity())).toBe(false);
    await input.fill('');
    await page.screenshot({ path: `../../artifacts/test-results/login-compact-${width}-${scale}.png`, fullPage: true });
    measurements.push({ width, height, scale, ...geometry });
    await context.close();
  }
  writeFileSync('../../artifacts/test-results/login-density.json', JSON.stringify({ status: 'PASS', measurements, note: 'Actual Chromium rendering including deviceScaleFactor 1.5; titlebar native behavior verified separately.' }, null, 2));
});
