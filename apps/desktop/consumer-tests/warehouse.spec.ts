import { expect,test,type Page } from '@playwright/test';
import { mkdirSync,writeFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import type { Snapshot } from '../src/lib/scenarios';

import {credentials} from './credentials';
const path='/api/v1/storage/simulate';
const output='../../artifacts/consumer-47-qa/operations/';
mkdirSync(output,{recursive:true});
async function login(page:Page,user='staff') {
  const {gmail,password}=credentials(user);
  await page.goto('/');
  await page.fill('[name=gmail]',gmail);
  await page.fill('[name=password]',password);
  const result=page.waitForResponse(res=>res.url().endsWith(path) && res.status()===200);
  await page.getByRole('button',{name:'Đăng nhập'}).click();
  await expect(page.locator('.sim-map')).toBeVisible();
  return await (await result).json() as Snapshot;
}
test('WEB01 current inventory, camera, 2D and consistent advice',async({page})=>{
  const issues:string[]=[];
  page.on('pageerror',e=>issues.push(e.message));
  const data=await login(page);
  expect(data.bins).toHaveLength(144);
  expect(data.bins.reduce((n,b)=>n+b.quantity,0)).toBe(data.opening);
  await expect(page.locator('.ops-stats b')).toHaveText([String(data.opening),String(data.minimum),
    String(data.out_28),data.out_28?String(Math.max(0,data.opening-Math.round(data.out_28/2))):'—']);
  const stats=await page.locator('.ops-stats b').allTextContents();
  await expect(page.getByText('Chạy mô phỏng')).toHaveCount(0);
  await expect(page.locator('.sim input')).toHaveCount(0);
  const canvas=page.getByLabel('Sơ đồ kho 3D');
  await expect(canvas).toBeVisible();
  await page.screenshot({path:output+'3d.png'});
  await canvas.hover();
  const y=await page.evaluate(()=>scrollY);
  await page.mouse.wheel(0,-120);
  await expect(page.locator('.sim-hint')).toContainText('116%');
  expect(await page.evaluate(()=>scrollY)).toBe(y);
  const before=await canvas.evaluate((c:HTMLCanvasElement)=>c.toDataURL());
  await page.mouse.down();
  await page.mouse.move(710,410,{steps:5});
  await page.mouse.up();
  await expect.poll(async()=>await canvas.evaluate((c:HTMLCanvasElement)=>c.toDataURL())!==before).toBe(true);
  await page.getByLabel('Đặt lại góc nhìn').click();
  await page.getByRole('button',{name:'2D'}).click();
  await expect(page.getByLabel('Sơ đồ kho 2D')).toBeVisible();
  expect(await page.locator('.ops-stats b').allTextContents()).toEqual(stats);
  expect(issues).toEqual([]);
});
test('WEB02 priority list and prefilled receipt without writes',async({page})=>{
  const data=await login(page);
  const writes:string[]=[];
  page.on('request',r=>{if(r.method()!=='GET'&&r.url().includes('/transactions'))writes.push(r.url());});
  const alerts=page.locator('.ops-list button');
  await expect(alerts.first()).toHaveAttribute('aria-pressed','true');
  await expect(page.locator('.ops-advice')).toContainText(data.sku);
  const need=(await page.locator('.ops-next strong').innerText()).match(/(\d+)/)![1];
  await page.getByRole('button',{name:'Chuẩn bị phiếu nhập'}).click();
  await expect(page.locator('[role=dialog] select[name=warehouse_id]')).toHaveValue(data.warehouse_id);
  await expect(page.getByLabel('Số lượng dòng 1')).toHaveValue(need);
  await expect(page.locator('[role=dialog]')).toContainText('Lập phiếu nhập kho');
  await page.locator('[role=dialog] [aria-label^=Đóng]').first().click();
  await alerts.nth(1).click();
  await expect(page.locator('.ops-advice')).not.toContainText(data.sku);
  await expect(page.locator('.sim-map')).toBeVisible();
  const fullProduct=data.sku;
  await page.route('**'+path,async route=>{
    const response=await route.fetch();
    const snapshot=await response.json() as Snapshot;
    const json=snapshot.sku===fullProduct
      ? {...snapshot,bins:snapshot.bins.map(b=>({...b,compatible:false}))}
      : {...snapshot,opening:snapshot.opening+1};
    await route.fulfill({response,json}).catch(()=>{ /* Strict Mode can abort the first request */ });
  });
  await alerts.first().click();
  await expect(page.locator('.ops-next')).toContainText('Chưa có chỗ phù hợp');
  await expect(page.getByRole('button',{name:'Chuẩn bị phiếu nhập'})).toHaveCount(0);
  await alerts.nth(1).click();
  await expect(page.getByRole('alert')).toContainText('Số liệu giữa hai lần đọc đã thay đổi');
  await expect(page.locator('.ops-advice')).toHaveCount(0);
  expect(writes).toEqual([]);
  console.log('WEB02',data.sku,data.opening,data.minimum,data.out_28,need,await alerts.count());
});
test('WEB03 narrow viewport, new SKU, another warehouse, offline recovery',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  const data=await login(page,'staffMulti');
  await page.getByRole('combobox',{name:'Mặt hàng',exact:true}).selectOption({index:47});
  await expect(page.locator('.ops-advice h2')).toContainText('SP048');
  const pending=page.waitForResponse(r=>r.url().endsWith(path) && r.status()===200 && r.request().postDataJSON().warehouse_id===data.donor!.id);
  await page.getByRole('combobox',{name:'Kho đang xem',exact:true}).selectOption({index:1});
  expect((await (await pending).json()).warehouse_id).toBe(data.donor!.id);
  await expect(page.locator('.sim-bin')).toContainText('WH002');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.screenshot({path:output+'mobile.png'});
  await page.route('**'+path,r=>r.abort());
  await page.getByRole('button',{name:'Làm mới'}).click();
  await expect(page.getByRole('alert')).toBeVisible();
  await expect(page.locator('.sim-map')).toHaveCount(0);
  await page.unroute('**'+path);
  await page.getByRole('button',{name:'Làm mới'}).click();
  await expect(page.locator('.sim-map')).toBeVisible();
});
test('WEB04 staff cannot view another warehouse or request a donor',async({page})=>{
  const data=await login(page,'staff');
  expect(data.donor).toBeNull();
  await expect(page.getByRole('combobox',{name:'Kho đang xem',exact:true}).locator('option')).toHaveCount(1);
  await expect(page.locator('.ops-advice')).not.toContainText('Có thể hỏi');
  });
test('API01 anonymous, warehouse boundaries, invalid plans and maximum horizon',async({request})=>{
  async function auth(username:string) {
    const res=await request.post('/api/v1/auth/gmail',{data:credentials(username)});
    expect(res.status()).toBe(200);
    return {Authorization:'Bearer '+(await res.json()).token};
  }
  const admin=await auth('admin'), staff=await auth('staff'), manager=await auth('manager2');
  const warehouses=(await (await request.get('/api/v1/warehouses',{headers:admin})).json()).items;
  const products=(await (await request.get('/api/v1/products',{headers:admin})).json()).items;
  const first=warehouses.find((x:{code:string})=>x.code==='WH001').id;
  const second=warehouses.find((x:{code:string})=>x.code==='WH002').id;
  const plan={warehouse_id:first,product_id:products[0].id,days:1,daily_out:1,receipt:0,receipt_day:1,delay:0,demand_pct:100};
  async function check(name:string,headers:Record<string,string>,patch:object,status:number) {
    const response=await request.post(path,{headers,data:{...plan,...patch}});
    console.log('API01',name,response.status());
    expect(response.status()).toBe(status);
    return response;
  }
  await check('anonymous',{}, {},401);
  await check('outside scope',staff,{warehouse_id:second},403);
  await check('unauthorized donor',staff,{donor_id:second},403);
  await check('own warehouse',staff,{},200);
  await check('manager2 own warehouse',manager,{warehouse_id:second},200);
  await check('manager2 outside scope',manager,{},403);
  await check('admin has no operator view',admin,{},403);
  const repeated=await Promise.all(Array.from({length:12},()=>request.post(path,{headers:staff,data:plan})));
  expect(repeated.map(r=>r.status())).toEqual(Array(12).fill(200));
  console.log('API01 repeated',repeated.length,'OK');
  for(const invalid of [{days:0},{receipt_day:2},{daily_out:0},{demand_pct:501},{donor_id:first},{delay:-1}]) {
    await check(Object.keys(invalid)[0],staff,invalid,400);
  }
  await check('unexpected field',staff,{write:true},422);
  const max=await check('maximum',staff,{days:90,receipt_day:90,receipt:1000000,daily_out:1000000,demand_pct:500,delay:90},200);
  const {scenario}=await max.json();
  expect(scenario.timeline.length).toBe(90);
  expect(scenario.pending).toBe(1000000);
  expect(scenario.shortage+scenario.outbound).toBe(450000000);
  await check('body >64KiB',staff,{payload:'x'.repeat(66000)},413);
  const excess=await check('over capacity',staff,{daily_out:0,receipt:1000000},200);
  const {scenario:large}=await excess.json();
  expect(large.rejected).toBeGreaterThan(0);
  expect(large.rejected+large.inbound).toBe(1000000);
  console.log('API01 accepted',large.inbound,'rejected',large.rejected);
  expect((await request.post('/api/v1/auth/logout',{headers:staff})).status()).toBeLessThan(300);
  await check('revoked session',staff,{},401);
});

test('NF01 local latency, concurrent isolation, reproducible responses',async({request})=>{
  const res=await request.post('/api/v1/auth/gmail',{data:credentials('staffMulti')});
  expect(res.status()).toBe(200);
  const headers={Authorization:'Bearer '+(await res.json()).token};
  const warehouses=(await (await request.get('/api/v1/warehouses',{headers})).json()).items;
  const products=(await (await request.get('/api/v1/products',{headers})).json()).items;
  expect(warehouses).toHaveLength(2);
  const plans=warehouses.map((w:{id:string},i:number)=>({
    warehouse_id:w.id,product_id:products[0].id,days:i===0?14:90,daily_out:10,receipt:60,receipt_day:4,delay:3,demand_pct:150
  }));
  const samples:{at:string;mode:string;seq:number;days:number;ms:number;status:number;bytes:number;consistent:boolean}[]=[];
  const references:string[]=[];
  async function once(mode:string,seq:number,i:number) {
    const at=new Date().toISOString();
    const start=performance.now();
    const response=await request.post(path,{headers,data:plans[i],timeout:12000});
    const bytes=await response.body();
    const ms=+(performance.now()-start).toFixed(2);
    const status=response.status();
    expect(status).toBe(200);
    const {as_of, ...snapshot}=JSON.parse(bytes.toString('utf8'));
    expect(as_of).toBeTruthy();
    expect(snapshot.warehouse_id).toBe(plans[i].warehouse_id);
    const stable=JSON.stringify(snapshot);
    if(mode==='warmup')references[i]=stable;
    else {
      const consistent=stable===references[i];
      samples.push({at,mode,seq,days:plans[i].days,ms,status,bytes:bytes.length,consistent});
      expect(consistent).toBe(true);
    }
  }
  for(const i of [0,1])await once('warmup',i,i);
  for(let seq=1;seq<=20;seq++)await once('serial',seq,0);
  for(let wave=0;wave<5;wave++)
    await Promise.all(Array.from({length:6},(_,i)=>once('parallel',wave*6+i+1,i%2)));
  writeFileSync(output+'performance.json',JSON.stringify(samples,null,2));
  for(const mode of ['serial','parallel']){
    const values=samples.filter(v=>v.mode===mode).map(v=>v.ms).sort((a,b)=>a-b);
    console.log('NF01',mode,values.length,'p50',values[Math.ceil(values.length*.5)-1],
      'p95',values[Math.ceil(values.length*.95)-1],'max',values.at(-1));
  }
});

test('NF02 stale response, keyboard, large screen and session exit',async({page})=>{
  await page.setViewportSize({width:1920,height:1080});
  const initial=await login(page);
  await page.route('**'+path,async route=>{
    const response=await route.fetch();
    await new Promise(resolve=>setTimeout(resolve,550));
    await route.fulfill({response}).catch(()=>{ /* superseded request aborted by the page */ });
  },{times:1});
  const selector=page.getByRole('combobox',{name:'Mặt hàng',exact:true});
  const delayed=page.waitForRequest(r=>r.url().endsWith(path));
  await selector.selectOption({index:1});
  await delayed;
  await selector.selectOption({index:2});
  await expect(page.locator('.ops-advice h2')).toContainText('SP003');
  await page.waitForTimeout(750);
  await expect(page.locator('.ops-advice h2')).toContainText('SP003');
  await expect(page.locator('.sim-map')).not.toContainText(initial.name);
  await selector.focus();
  await selector.press('ArrowDown');
  await expect(page.locator('.ops-advice h2')).toContainText('SP004');
  await page.getByLabel('Đăng xuất').click();
  await expect(page.locator('[name=gmail]')).toBeVisible();
  await expect(page.locator('.sim')).toHaveCount(0);
});

test('NF03 simulated request timeout and recovery without stale results',async({page})=>{
  await page.clock.install();
  await login(page);
  let release!:()=>void;
  const hold=new Promise<void>(resolve=>{release=resolve;});
  await page.route('**'+path,async route=>{
    await hold;
    await route.abort().catch(()=>{ /* the client timed out */ });
  },{times:1});
  const sent=page.waitForRequest(r=>r.url().endsWith(path));
  const lists=['products','suppliers','warehouses','categories'].map(resource=>
    page.waitForResponse(r=>r.url().includes('/api/v1/'+resource+'?') && r.status()===200));
  await page.getByRole('button',{name:'Làm mới'}).click();
  await sent;
  // Let the independent product/supplier refresh finish before advancing the simulation timer.
  await Promise.all(lists);
  await page.clock.fastForward(41000);
  release();
  await expect(page.locator('.sim').getByRole('alert')).toContainText('quá thời gian chờ');
  await expect(page.locator('.sim-map')).toHaveCount(0);
  await page.getByRole('button',{name:'Làm mới'}).click();
  await expect(page.locator('.sim-map')).toBeVisible();
});
