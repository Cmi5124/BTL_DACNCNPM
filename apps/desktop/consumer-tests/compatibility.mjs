// Run separately from the normal Chromium suite. See docs/dev/CONSUMER_WEB.md.
import { chromium, firefox, webkit, devices, expect } from '@playwright/test';
import { readFileSync, mkdirSync, appendFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import assert from 'node:assert/strict';

const project=fileURLToPath(new URL('../../../',import.meta.url));
const password=readFileSync(join(project,'.secrets/historical/demo_login_password'),'utf8').trim();
const output=join(project,'artifacts/consumer-47-qa','compat-'+new Date().toISOString().replace(/[-:.]/g,''));
mkdirSync(output,{recursive:true});
console.log(output);
const desktop={viewport:{width:1366,height:768}};
const tests=[
  ['Firefox',firefox,{},desktop],
  ['Edge',chromium,{channel:'msedge'},desktop],
  ['WebKit',webkit,{},desktop],
  ['WebKit-touch',webkit,{},devices['iPhone 13']],
  ['WebKit-landscape',webkit,{},devices['iPhone 13 landscape']],
  ['WebKit-tablet',webkit,{},devices['iPad (gen 7)']],
  ['Edge-touch',chromium,{channel:'msedge'},devices['Pixel 7']],
];
for(const [label,engine,options,device] of tests) {
  const info={label,started:new Date().toISOString(),passed:false};
  let browser;
  const errors=[];
  let step='start';
  try {
    assert.ok(device?.viewport);
    browser=await engine.launch({...options,headless:true});
    const page=await browser.newPage({...device,locale:'vi-VN',reducedMotion:'reduce'});
    page.setDefaultTimeout(9500);
    info.version=browser.version();
    info.size=device.viewport.width+'x'+device.viewport.height;
    info.input=device.hasTouch?'touch emulation':'mouse';
    const click=(locator,position)=>device.hasTouch?locator.tap({position}):locator.click({position});
    page.on('pageerror',e=>errors.push(e.name));
    step='login';
    await page.goto('http://127.0.0.1:5174/');
    await page.fill('[name=username]','admin');
    await page.fill('[name=password]',password);
    const initial=page.waitForResponse(r=>r.url().endsWith('/storage/simulate') && r.status()===200);
    await click(page.getByRole('button',{name:'Đăng nhập'}));
    const data=await (await initial).json();
    step='3D';
    const canvas=page.getByLabel('Sơ đồ kho 3D');
    await expect(canvas).toBeVisible();
    const viewport=await page.evaluate(()=>[document.documentElement.clientWidth,document.documentElement.scrollWidth,navigator.maxTouchPoints]);
    info.layout=viewport;
    assert.ok(viewport[1]<=viewport[0]);
    // The Windows WebKit port can report zero physical touch points under
    // emulation. Verify the delivered input on the map instead.
    await page.evaluate(()=>{
      window.mapInputs=[];
      for(const name of ['pointerdown','touchstart']) {
        document.addEventListener(name,e=>{
          if(e.target instanceof HTMLCanvasElement && e.target.closest('.sim-stage'))
            window.mapInputs.push([e.type,e.pointerType ?? 'touch',e.isTrusted]);
        },true);
      }
    });
    step='zoom';
    await click(page.getByLabel('Phóng to'));
    await expect(page.locator('.sim-hint')).toContainText('125%');
    await click(page.getByLabel('Xoay kho'));
    await click(page.getByLabel('Đặt lại góc nhìn'));
    step='day';
    const slider=page.getByLabel('Ngày mô phỏng');
    await slider.fill('7');
    const d=data.scenario.timeline[6];
    const expected=[d.opening,d.inbound,d.outbound,d.closing,d.shortage].map(String);
    await expect(page.locator('.sim-stats b')).toHaveText(expected);
    info.day7=expected.join('/');
    step='2D';
    await click(page.getByRole('button',{name:'2D',exact:true}));
    const flat=page.getByLabel('Sơ đồ kho 2D');
    await expect(flat).toBeVisible();
    await expect(slider).toHaveValue('7');
    await expect(page.locator('.sim-stats b')).toHaveText(expected);
    step='bin';
    await flat.scrollIntoViewIfNeeded();
    const box=await flat.boundingBox();
    const scale=Math.min((box.width-42)/19.5,(box.height-36)/22.2);
    await click(flat,{x:box.width/2+(16.3-9.75)*scale,y:box.height/2+(15.4-11.1)*scale});
    info.events=await page.evaluate(()=>window.mapInputs);
    assert.ok(info.events.some(([,type,trusted])=>trusted && type===(device.hasTouch?'touch':'mouse')));
    await expect(page.getByLabel('Kệ đang xem')).toHaveValue('D-2-2');
    info.rack=await page.getByLabel('Kệ đang xem').inputValue();
    await page.locator('.sim-map').screenshot({path:join(output,label+'.png'),animations:'disabled'});
    step='3D again';
    await click(page.getByRole('button',{name:'3D',exact:true}));
    await expect(canvas).toBeVisible();
    await expect(page.getByLabel('Kệ đang xem')).toHaveValue('D-2-2');
    await expect(slider).toHaveValue('7');
    step='logout';
    await click(page.getByLabel('Đăng xuất'));
    await expect(page.locator('[name=username]')).toBeVisible();
    assert.deepEqual(errors,[]);
    info.passed=true;
  } catch(e) {
    process.exitCode=1;
    info.failure=step;
    info.reason=e.message.replaceAll(password,'[redacted]').slice(0,300);
  } finally {
    if(browser) await browser.close();
    info.finished=new Date().toISOString();
    appendFileSync(join(output,'run.jsonl'),JSON.stringify(info)+'\n');
    console.log(JSON.stringify(info));
  }
}
