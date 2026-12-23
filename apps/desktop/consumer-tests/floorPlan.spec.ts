import { expect,test,type Page } from '@playwright/test';
import {credentials} from './credentials';
import type { Snapshot } from '../src/lib/scenarios';


const username='[name=gmail]';
const endpoint='/api/v1/storage/locations';
const output=process.env.FLOOR_SCREENSHOTS || '../../artifacts/consumer-47-qa/floor/';
async function login(page:Page,user='staff'){
  const {gmail,password}=credentials(user);
  await page.goto('/');
  await page.fill(username,gmail);
  await page.fill('[name=password]',password);
  const result=page.waitForResponse(r=>r.url().endsWith('/storage/simulate') && r.status()===200);
  await page.getByRole('button',{name:'Đăng nhập'}).click();
  await expect(page.locator('.ops-advice')).toBeVisible();
  return await (await result).json() as Snapshot;
}

test('MAP01 whole floor matches every bin and current details across 2D and 3D',async({page})=>{
  const data=await login(page);
  const writes:string[]=[];
  page.on('request',r=>{if(r.url().includes('/api/v1/')&&r.method()!=='GET')writes.push(r.method());});
  await page.getByRole('button',{name:'Sơ đồ toàn kho'}).click();
  const tiles=page.locator('.floor-rack button');
  await expect(tiles).toHaveCount(data.bins.length);
  expect(data.bins.length).toBeGreaterThan(100);
  const names=await tiles.evaluateAll(els=>els.map(el=>el.getAttribute('aria-label')!.split(' · ')[0]));
  expect(names.sort()).toEqual(data.bins.map(b=>b.code).sort());
  await expect(page.getByLabel('Mặt hàng',{exact:true})).toHaveCount(0);
  const used=data.bins.reduce((a,b)=>a+b.used,0), capacity=data.bins.reduce((a,b)=>a+b.capacity,0);
  await expect(page.getByLabel('Sức chứa đã dùng')).toHaveAttribute('value',String(used));
  await expect(page.getByLabel('Sức chứa đã dùng')).toHaveAttribute('max',String(capacity));
  await page.screenshot({path:output+'floor-2d.png',fullPage:true});
  const stocked=data.bins.find(b=>b.others.length>0)!;
  await page.getByRole('button',{name:new RegExp('^'+stocked.code)}).click();
  await expect(page.locator('.floor-contents')).toContainText(stocked.others[0].sku);
  await page.getByRole('button',{name:'3D',exact:true}).click();
  await expect(page.getByLabel('Sơ đồ kho 3D')).toBeVisible();
  await expect(page.getByLabel('Chọn mã ô')).toHaveValue(stocked.code);
  await page.getByLabel('Phóng to').click();
  await expect(page.locator('.sim-hint')).toContainText('125%');
  await page.getByLabel('Đặt lại góc nhìn').click();
  await page.screenshot({path:output+'floor-3d.png',fullPage:true});
  await page.getByRole('button',{name:'2D',exact:true}).click();
  await expect(page.locator('.floor-rack [aria-pressed=true]')).toHaveCount(1);
  const vacant=data.bins.find(b=>!b.used)!;
  await page.getByRole('button',{name:new RegExp('^'+vacant.code)}).press('Enter');
  await expect(page.locator('.floor-contents')).toContainText('Chưa có hàng');
  await page.getByLabel('Bỏ chọn ô').click();
  await expect(page.locator('.floor-contents')).toHaveCount(0);
  expect(writes).toEqual([]);
  console.log('MAP01',names.length,'bins',used,'/',capacity,stocked.code,stocked.others[0].sku,vacant.code);
});

test('MAP02 staff scope, mobile layout and logout',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  const data=await login(page,'staff');
  const read:string[]=[];
  page.on('request',r=>{
    const u=new URL(r.url());
    if (u.pathname===endpoint) read.push(u.searchParams.get('warehouse_id')!);
  });
  await page.getByRole('button',{name:'Sơ đồ toàn kho'}).click();
  await expect(page.getByLabel('Kho đang xem').locator('option')).toHaveCount(1);
  await expect(page.locator('.floor-rack button')).toHaveCount(data.bins.length);
  expect(new Set(read)).toEqual(new Set([data.warehouse_id]));
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.screenshot({path:output+'floor-mobile.png',fullPage:true});
  await page.locator('.floor-rack button').last().click();
  await expect(page.locator('.floor-contents')).toBeInViewport();
  await page.getByLabel('Bỏ chọn ô').click();
  await page.getByLabel('Đăng xuất').click();
  await expect(page.locator(username)).toBeVisible();
  await expect(page.locator('.floor-layout')).toHaveCount(0);
});

test('MAP03 switch warehouse and reject broken, missing and foreign pages before recovering',async({page})=>{
  const data=await login(page,'staffMulti');
  const picker=page.getByRole('combobox',{name:'Kho đang xem',exact:true});
  await picker.selectOption({value:data.donor!.id});
  await page.getByRole('button',{name:'Sơ đồ toàn kho'}).click();
  await expect(picker).toHaveValue(data.donor!.id);
  const cells=page.locator('.floor-rack button');
  await expect(cells.first()).toHaveAttribute('aria-label',/^WH002-/);
  await cells.first().click();
  await expect(page.locator('.floor-contents')).toBeVisible();
  await picker.selectOption({value:data.warehouse_id});
  await expect(cells.first()).toHaveAttribute('aria-label',/^WH001-/);
  await expect(page.locator('.floor-contents')).toHaveCount(0);
  const refresh=page.getByRole('button',{name:'Làm mới'});
  const pageTwo='**/storage/locations?*page=2';
  for (const mode of ['offline','missing','foreign']){
    await page.route(pageTwo,async route=>{
      if (mode==='offline') return route.abort();
      const response=await route.fetch();
      const json=await response.json();
      if(mode==='missing') json.items.pop();
      else json.items[0].warehouse_id=data.donor!.id;
      await route.fulfill({response,json});
    });
    await refresh.click();
    await expect(page.getByRole('alert')).toBeVisible();
    await expect(cells).toHaveCount(0);
    await page.unroute(pageTwo);
    await refresh.click();
    await expect(cells).toHaveCount(data.bins.length);
  }
  await page.getByRole('button',{name:'Điều hành kho'}).click();
  await expect(page.locator('.ops-advice')).toBeVisible();
  await expect(picker).toHaveValue(data.warehouse_id);
});
