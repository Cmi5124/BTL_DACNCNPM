import { chromium } from '@playwright/test';
import { readFileSync } from 'node:fs';
const password = readFileSync('../../.env.test', 'utf8').split(/\r?\n/).find(line => line.startsWith('SEED_PASSWORD=')).slice('SEED_PASSWORD='.length);
const deadline = setTimeout(() => { console.error('Diagnostic wall-clock timeout'); process.exit(2); }, 20000);
const browser = await chromium.launch();
const page = await browser.newPage();
page.on('pageerror', error => console.error('PAGE_ERROR', error.message));
try {
  console.log('NAVIGATE'); await page.goto('http://127.0.0.1:5173');
  console.log('LOGIN'); await page.getByLabel('Tên đăng nhập', { exact: true }).fill('admin'); await page.getByLabel('Mật khẩu', { exact: true }).fill(password); await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
  await page.getByTestId('kpi-current_quantity').waitFor({ timeout: 10000 });
  console.log('DASHBOARD_READY'); await page.getByRole('button', { name: 'Sản phẩm', exact: true }).click({ timeout: 5000 });
  console.log('PRODUCT_NAV_CLICKED'); await page.getByRole('heading', { name: 'Sản phẩm', exact: true }).waitFor({ timeout: 5000 });
  console.log('PRODUCTS_READY'); await page.getByRole('button', { name: 'Tạo mới', exact: true }).click({ timeout: 5000 });
  console.log('CREATE_DIALOG_READY');
} finally { await browser.close(); clearTimeout(deadline); }
