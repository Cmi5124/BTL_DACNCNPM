import { expect,test,type Page } from '@playwright/test';
import { mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import type { Snapshot } from '../src/lib/scenarios';

const pass=readFileSync('../../.secrets/historical/demo_login_password','utf8').trim();
const path='/api/v1/storage/simulate';
const output='../../artifacts/consumer-47-qa/';
mkdirSync(output,{recursive:true});
async function login(page:Page,user='admin') {
  await page.goto('/');
  await page.fill('[name=username]',user);
  await page.fill('[name=password]',pass);
  const result=page.waitForResponse(res=>res.url().endsWith(path) && res.status()===200);
  await page.getByRole('button',{name:'Đăng nhập'}).click();
  await expect(page.locator('.sim-map')).toBeVisible();
  return await (await result).json() as Snapshot;
}
test('WEB01 opening, daily totals, 3D camera and 2D replay',async({page})=>{
  const issues:string[]=[];
  page.on('pageerror',e=>issues.push(e.message));
  page.on('request',r=>{if(r.method()!=='GET' && ![path,'/api/v1/auth/login'].includes(new URL(r.url()).pathname))issues.push('Unexpected write');});
  const data=await login(page);
  writeFileSync(output+'daily.json',JSON.stringify(data.scenario.timeline.map(({changes,...totals})=>totals),null,2));
  expect(data.bins).toHaveLength(144);
  expect(data.sku).toBe('SP001');
  expect(data.bins.reduce((n,b)=>n+b.quantity,0)).toBe(data.opening);
  const quantities=data.bins.map(b=>b.quantity);
  for(const d of data.scenario.timeline) {
    expect(d.demand).toBe(15);
    expect(d.closing).toBe(d.opening+d.inbound-d.outbound);
    expect(d.shortage).toBe(d.demand-d.outbound);
    for(const c of d.changes) quantities[c.index]+=c.delta;
    expect(Math.min(...quantities)).toBeGreaterThanOrEqual(0);
    expect(quantities.reduce((x,y)=>x+y,0)).toBe(d.closing);
  }
  console.log('WEB01',JSON.stringify({opening:data.opening,inbound:data.scenario.inbound,outbound:data.scenario.outbound,shortage:data.scenario.shortage,first:data.scenario.first_shortage,closing:data.scenario.closing}));
  await page.getByRole('button',{name:'Chạy mô phỏng'}).click();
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
  await page.getByRole('button',{name:'Phát',exact:true}).click();
  await expect(page.getByLabel('Ngày mô phỏng')).toHaveValue('1');
  await page.getByRole('button',{name:'Dừng',exact:true}).click();
  await page.getByLabel('Ngày mô phỏng').fill('7');
  const stats=await page.locator('.sim-stats b').allTextContents();
  expect(stats.map(Number)).toEqual([data.scenario.timeline[6].opening,data.scenario.timeline[6].inbound,15,data.scenario.timeline[6].closing,0]);
  await page.getByRole('button',{name:'2D'}).click();
  await expect(page.getByLabel('Sơ đồ kho 2D')).toBeVisible();
  await expect(page.getByLabel('Ngày mô phỏng')).toHaveValue('7');
  expect(await page.locator('.sim-stats b').allTextContents()).toEqual(stats);
  expect(issues).toEqual([]);
});
test('WEB02 all ten studies, selection, routing and supply pause',async({page})=>{
  const data=await login(page);
  const studies=page.getByRole('combobox',{name:'Bài toán',exact:true});
  const panel=page.locator('.sim-study');
  await expect(studies.locator('option')).toHaveCount(10);
  for(const id of [1,2,3,4,5,6,7,9,10,8]){
    await studies.selectOption(String(id));
    await expect(panel.locator('h2')).toHaveText((await studies.locator('option:checked').innerText()).split(' · ').slice(1).join(' · '));
    if(id===1) {
      await page.getByLabel('Dài kiện (cm)').fill('1000');
      await expect(panel.locator('.sim-pair').last()).toContainText('60');
    }
    if(id===2){
      await page.getByRole('button',{name:'2D'}).click();
      await page.evaluate(()=>scrollTo(0,0));
      await page.screenshot({path:output+'2d.png'});
      await panel.getByText('Xóa tuyến').click();
      const c=page.getByLabel('Sơ đồ kho 2D');
      const box=(await c.boundingBox())!;
      const scale=Math.min((box.width-42)/19.5,(box.height-36)/22.2);
      await c.click({position:{x:box.width/2+(16.3-9.75)*scale,y:box.height/2+(15.4-11.1)*scale}});
      await expect(page.getByLabel('Kệ đang xem')).toHaveValue('D-2-2');
      await panel.getByRole('button',{name:'Thêm kệ D-2-2',exact:true}).click();
      await expect(panel.getByText('1 / 8')).toBeVisible();
    }
    if(id===3 && data.scenario.first_shortage) await panel.getByText('Xem ngày thiếu đầu tiên',{exact:false}).click();
    if(id===4)await expect(panel.locator('tbody tr')).toHaveCount(2);
    if(id===5)await expect(panel.locator('tbody tr').first()).toBeVisible();
    if(id===6)await expect(panel.locator('tbody tr')).toHaveCount(5);
    if(id===7)await expect(panel.locator('tbody tr')).toHaveCount(8);
    if(id===9)await expect(panel).toContainText(data.donor!.name);
    if(id===10)await expect(panel.locator('tbody tr')).toHaveCount(2);
    if(id===8){
      await panel.getByText('Dừng giao trong kỳ').click();
      await expect(panel).toContainText('Ngoài kỳ');
      await expect(page.locator('.sim-chart tbody tr').last().locator('td').last()).toHaveText('60');
    }
    console.log('WEB02',id,(await panel.locator('.sim-result,.sim-pair,tbody tr').allInnerTexts()).join(' / ').replaceAll('\n',' ').slice(0,250));
  }
});
test('WEB03 narrow viewport, new SKU, another warehouse, offline recovery',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  const data=await login(page);
  await page.getByRole('combobox',{name:'Mặt hàng',exact:true}).selectOption({index:47});
  await expect(page.locator('.sim-chart h2')).toContainText('SP048');
  const pending=page.waitForResponse(r=>r.url().endsWith(path) && r.status()===200 && r.request().postDataJSON().warehouse_id===data.donor!.id);
  await page.getByRole('combobox',{name:'Kho đang xem',exact:true}).selectOption({index:1});
  expect((await (await pending).json()).warehouse_id).toBe(data.donor!.id);
  await expect(page.locator('.sim-bin')).toContainText('WH002');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.screenshot({path:output+'mobile.png'});
  await page.route('**'+path,r=>r.abort());
  await page.getByRole('button',{name:'Chạy mô phỏng'}).click();
  await expect(page.getByRole('alert')).toBeVisible();
  await expect(page.locator('.sim-map')).toHaveCount(0);
  await page.unroute('**'+path);
  await page.getByRole('button',{name:'Chạy mô phỏng'}).click();
  await expect(page.locator('.sim-map')).toBeVisible();
});
test('WEB04 staff cannot view another warehouse or request a donor',async({page})=>{
  const data=await login(page,'staff');
  expect(data.donor).toBeNull();
  await expect(page.getByRole('combobox',{name:'Kho đang xem',exact:true}).locator('option')).toHaveCount(1);
  await page.getByRole('combobox',{name:'Bài toán',exact:true}).selectOption('9');
  await expect(page.locator('.sim-study')).toContainText('Cần quyền xem hai kho');
});
test('API01 anonymous, warehouse boundaries, invalid plans and maximum horizon',async({request})=>{
  async function auth(username:string) {
    const res=await request.post('/api/v1/auth/login',{data:{username,password:pass}});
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
  const repeated=await Promise.all(Array.from({length:12},()=>request.post(path,{headers:admin,data:plan})));
  expect(repeated.map(r=>r.status())).toEqual(Array(12).fill(200));
  console.log('API01 repeated',repeated.length,'OK');
  for(const invalid of [{days:0},{receipt_day:2},{daily_out:0},{demand_pct:501},{donor_id:first},{delay:-1}]) {
    await check(Object.keys(invalid)[0],admin,invalid,400);
  }
  await check('unexpected field',admin,{write:true},422);
  const max=await check('maximum',admin,{days:90,receipt_day:90,receipt:1000000,daily_out:1000000,demand_pct:500,delay:90},200);
  const {scenario}=await max.json();
  expect(scenario.timeline.length).toBe(90);
  expect(scenario.pending).toBe(1000000);
  expect(scenario.shortage+scenario.outbound).toBe(450000000);
  await check('body >64KiB',admin,{payload:'x'.repeat(66000)},413);
  const excess=await check('over capacity',admin,{daily_out:0,receipt:1000000},200);
  const {scenario:large}=await excess.json();
  expect(large.rejected).toBeGreaterThan(0);
  expect(large.rejected+large.inbound).toBe(1000000);
  console.log('API01 accepted',large.inbound,'rejected',large.rejected);
  expect((await request.post('/api/v1/auth/logout',{headers:staff})).status()).toBeLessThan(300);
  await check('revoked session',staff,{},401);
});

test('NF01 local latency, concurrent isolation, reproducible responses',async({request})=>{
  const res=await request.post('/api/v1/auth/login',{data:{username:'admin',password:pass}});
  expect(res.status()).toBe(200);
  const headers={Authorization:'Bearer '+(await res.json()).token};
  const warehouses=(await (await request.get('/api/v1/warehouses',{headers})).json()).items;
  const products=(await (await request.get('/api/v1/products',{headers})).json()).items;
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

test('NF02 stale response, keyboard, invalid input, large screen and session exit',async({page})=>{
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
  await expect(page.locator('.sim-chart h2')).toContainText('SP003');
  await page.waitForTimeout(750);
  await expect(page.locator('.sim-chart h2')).toContainText('SP003');
  await expect(page.locator('.sim-map')).not.toContainText(initial.name);
  const slider=page.getByLabel('Ngày mô phỏng');
  await slider.focus();
  await slider.press('ArrowRight');
  await expect(slider).toHaveValue('1');
  let requests=0;
  page.on('request',r=>{if(r.url().endsWith(path))requests++;});
  const days=page.getByLabel('Số ngày',{exact:true});
  await days.fill('91');
  await page.getByRole('button',{name:'Chạy mô phỏng'}).click();
  expect(await days.evaluate((e:HTMLInputElement)=>e.validity.rangeOverflow)).toBe(true);
  expect(requests).toBe(0);
  await page.getByLabel('Đăng xuất').click();
  await expect(page.locator('[name=username]')).toBeVisible();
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
  await page.getByRole('button',{name:'Chạy mô phỏng'}).click();
  await sent;
  await page.clock.fastForward(41000);
  release();
  await expect(page.getByRole('alert')).toContainText('quá thời gian chờ');
  await expect(page.locator('.sim-map')).toHaveCount(0);
  await page.getByRole('button',{name:'Chạy mô phỏng'}).click();
  await expect(page.locator('.sim-map')).toBeVisible();
});
