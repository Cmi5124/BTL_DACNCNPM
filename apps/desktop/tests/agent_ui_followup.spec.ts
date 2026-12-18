import { test, expect, type Page } from '@playwright/test';
import { readFileSync, existsSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
const root=fileURLToPath(new URL('../../../',import.meta.url));

test('Qwen tables use real intent classification and show authorized list rows',async({page},info)=>{
  test.skip(!info.config.configFile?.includes('followup'),'Dedicated historical follow-up config');await login(page);await page.getByRole('button',{name:'Trợ lý dữ liệu',exact:true}).click();let writes=0;
  page.on('request',r=>{if(r.method()==='POST'&&(r.url().includes('/transactions')||r.url().endsWith('/agent/confirm')))writes++;});
  async function ask(query:string){await page.getByLabel('Câu hỏi về kho',{exact:true}).fill(query);const waiting=page.waitForResponse(r=>r.url().endsWith('/agent/query'),{timeout:35000});await page.getByLabel('Câu hỏi về kho',{exact:true}).press('Enter');const response=await waiting;expect(response.status()).toBe(200);return response.json();}
  const ranking=await ask('Sản phẩm nào bán chạy nhất trong thời điểm hiện tại');expect(ranking.planner).toBe('model_intent_backend_validated');expect(ranking.trace.model_proposed_tools).toEqual(['get_top_outbound_products']);expect(ranking.trace.rule_selected_tools).toEqual([]);expect(ranking.trace.llm_calls).toBeGreaterThanOrEqual(1);
  const oracle=JSON.parse(execFileSync('docker',['exec','ai-ims-history-postgres-1','psql','-X','-U','ai_ims_migrator','-d','ai_ims_demo_v3','-At','-c',"SELECT json_agg(row_to_json(r)) FROM (SELECT p.sku,p.name,sum(-m.quantity_delta)::bigint quantity FROM stock_movements m JOIN products p ON p.id=m.product_id WHERE m.quantity_delta<0 AND m.occurred_at>='2026-11-01T00:00:00+07:00'::timestamptz AND m.occurred_at<'2026-12-01T00:00:00+07:00'::timestamptz GROUP BY p.sku,p.name ORDER BY quantity DESC,p.sku LIMIT 10) r;"],{encoding:'utf8'}));
  const rows=ranking.data[0].data.ranking.records;expect(rows.map((r:{sku:string;name:string;quantity:number})=>({sku:r.sku,name:r.name,quantity:r.quantity}))).toEqual(oracle);
  const table=page.locator('.message').last().getByRole('table');await expect(table).toBeVisible();await expect(table.getByRole('row')).toHaveCount(oracle.length+1);await expect(table.getByRole('columnheader',{name:'Sản phẩm',exact:true})).toBeVisible();
  for(const row of oracle){const tr=table.getByRole('row').filter({has:page.getByRole('cell',{name:row.sku,exact:true})});await expect(tr.getByRole('cell',{name:row.name,exact:true})).toBeVisible();await expect(tr.getByRole('cell',{name:new Intl.NumberFormat('vi-VN').format(row.quantity),exact:true})).toBeVisible();}
  await page.screenshot({path:info.outputPath('top-outbound-table.png'),fullPage:true});
  const restock=await ask('cho tôi biết những mã hàng cần mua bù');expect(restock.trace.model_proposed_tools).toEqual(['get_restock_recommendations']);await expect(page.locator('.message').last().getByRole('table')).toBeVisible();
  await page.setViewportSize({width:1000,height:940});await expect(page.locator('.message').last().getByRole('columnheader',{name:'Cần bổ sung',exact:true})).toBeVisible();expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1)).toBe(true);expect(writes).toBe(0);
  await page.screenshot({path:info.outputPath('restock-table-narrow.png'),fullPage:true});writeFileSync(info.outputPath('tables-proof.json'),JSON.stringify({status:'PASS',ranking,restock,oracle,businessWrites:writes},null,2));await page.getByRole('button',{name:'Đăng xuất',exact:true}).click();
});
async function login(page:Page){
  const config=Object.fromEntries(readFileSync(join(root,'.env.historical'),'utf8').split(/\r?\n/).filter(line=>line.includes('=')).map(line=>[line.slice(0,line.indexOf('=')),line.slice(line.indexOf('=')+1)]));
  expect(config.POSTGRES_DB).toBe('ai_ims_demo_v3');const secret=join(root,'.secrets/historical/demo_login_password');
  await page.goto('/');await page.getByLabel('Tên đăng nhập',{exact:true}).fill('admin');await page.getByLabel('Mật khẩu',{exact:true}).fill(existsSync(secret)?readFileSync(secret,'utf8').trim():config.SEED_PASSWORD);await page.getByRole('button',{name:'Đăng nhập',exact:true}).click();await expect(page.getByTestId('kpi-current_quantity')).toBeVisible();
}
test('colloquial stock commands clarify and five low positions match live SQL',async({page},info)=>{
  test.skip(!info.config.configFile?.includes('followup'),'Dedicated historical follow-up config');await login(page);await page.getByRole('button',{name:'Trợ lý dữ liệu',exact:true}).click();
  let writes=0;
  page.on('request',r=>{if(r.method()==='POST'&&r.url().includes('/transactions'))writes++;});
  async function ask(query:string){await page.getByLabel('Câu hỏi về kho',{exact:true}).fill(query);const wait=page.waitForResponse(r=>r.url().endsWith('/agent/query'),{timeout:35000});await page.getByLabel('Câu hỏi về kho',{exact:true}).press('Enter');const response=await wait;expect(response.status()).toBe(200);const result=await response.json();await expect(page.locator('.message').last()).toContainText(result.answer);return result;}
  const create=await ask('tạo 1 bản xuất kho');expect(create.status).toBe('NEEDS_CLARIFICATION');expect(create.data).toEqual([]);expect(create.trace.llm_calls).toBe(0);expect(create.answer).toContain('phiếu xuất');
  const low=await ask('cho t 5 vị trí thiếu đầu tiên');expect(low.trace.executed_tools).toEqual(['get_inventory_alerts']);const positions=low.data[0].data.positions;expect(positions.returned).toBe(5);expect(positions.limit).toBe(5);
  const oracle=JSON.parse(execFileSync('docker',['exec','ai-ims-history-postgres-1','psql','-X','-U','ai_ims_migrator','-d','ai_ims_demo_v3','-At','-c',"SELECT json_agg(row_to_json(r)) FROM (SELECT p.sku,w.code warehouse_code,i.quantity FROM inventory i JOIN products p ON p.id=i.product_id JOIN warehouses w ON w.id=i.warehouse_id WHERE i.quantity<i.minimum_stock ORDER BY p.sku,w.code LIMIT 5) r;"],{encoding:'utf8'}));
  expect(positions.records.map((r:{sku:string;warehouse_code:string;quantity:number})=>({sku:r.sku,warehouse_code:r.warehouse_code,quantity:r.quantity}))).toEqual(oracle);
  for(const row of oracle){const line=page.locator('.message').last().locator('.agent-result tbody tr').filter({has:page.getByRole('cell',{name:row.sku,exact:true})}).filter({has:page.getByRole('cell',{name:row.warehouse_code,exact:true})});await expect(line).toHaveCount(1);}
  expect(writes).toBe(0);await page.screenshot({path:info.outputPath('agent-natural-language.png'),fullPage:true});writeFileSync(info.outputPath('agent-proof.json'),JSON.stringify({status:'PASS',create,low,oracle,businessWrites:writes},null,2));await page.getByRole('button',{name:'Đăng xuất',exact:true}).click();
});

async function sector(page:Page,chartIndex:number,name?:string){
  return page.evaluate(async({chartIndex,name})=>{
    const source=await(await fetch('/src/Chart.tsx')).text();const path=source.match(/from\s+["']([^"']*echarts_core[^"']*)["']/)?.[1];if(!path)throw new Error('Observed ECharts module path missing');
    const charts=await import(/* @vite-ignore */path);const nodes=document.querySelectorAll('.share-grid .chart');const chart=charts.getInstanceByDom(nodes[chartIndex]);if(!chart)throw new Error('Chart missing');
    const series=chart.getModel().getSeriesByIndex(0);const data=series.getData();let index=0;for(let i=0;i<data.count();i++)if(data.getName(i)===name)index=i;
    const layout=data.getItemLayout(index);const angle=(layout.startAngle+layout.endAngle)/2,radius=(layout.r+layout.r0)/2;const box=nodes[chartIndex].getBoundingClientRect();const point=chart.getOption().series[0].data[index];
    return {x:box.left+layout.cx+Math.cos(angle)*radius,y:box.top+layout.cy+Math.sin(angle)*radius,index,name:point.name,value:point.exact??point.value,renderMode:chart.getOption().tooltip[0].renderMode};
  },{chartIndex,name});
}
test('donut tooltip shows full names and money above the center without clipping',async({page},info)=>{
  test.skip(!info.config.configFile?.includes('followup'),'Dedicated historical follow-up config');await login(page);const checks=[];
  for(const width of [1440,1000]){
    await page.setViewportSize({width,height:940});const chart=page.locator('.share-grid .chart').first();await chart.scrollIntoViewIfNeeded();await expect(chart.locator('canvas')).toBeVisible();
    for(const name of ['Linh kiện','Thiết bị văn phòng']){
      const point=await sector(page,0,name);expect(point.renderMode).toBe('html');await page.mouse.move(point.x,point.y);
      const tooltip=page.locator('body > .donut-tooltip').filter({visible:true});await expect(tooltip).toBeVisible();await expect(tooltip.locator('.donut-tooltip-name')).toHaveText(point.name);
      const amount=new Intl.NumberFormat('vi-VN',{style:'currency',currency:'VND',maximumFractionDigits:0}).format(Number(point.value));await expect(tooltip.locator('.donut-tooltip-value')).toHaveText(amount);
      const geometry=await tooltip.evaluate(el=>{const rect=el.getBoundingClientRect();return{x:rect.x,right:rect.right,y:rect.y,bottom:rect.bottom,scroll:el.scrollWidth,client:el.clientWidth,z:Number(getComputedStyle(el).zIndex),viewport:innerWidth,height:innerHeight};});
      expect(geometry.x).toBeGreaterThanOrEqual(0);expect(geometry.right).toBeLessThanOrEqual(geometry.viewport);expect(geometry.y).toBeGreaterThanOrEqual(0);expect(geometry.bottom).toBeLessThanOrEqual(geometry.height);expect(geometry.scroll).toBeLessThanOrEqual(geometry.client+1);expect(geometry.z).toBeGreaterThan(5);
      checks.push({width,name,amount,geometry});await page.screenshot({path:info.outputPath(`tooltip-${width}-${point.index}.png`)});await page.mouse.move(0,0);
    }
  }
  // A controlled display-only hostile label checks escaping; no database data is changed.
  await page.evaluate(async()=>{const source=await(await fetch('/src/Chart.tsx')).text();const path=source.match(/from\s+["']([^"']*echarts_core[^"']*)["']/)?.[1];if(!path)throw new Error('Module path missing');const charts=await import(/* @vite-ignore */path);const chart=charts.getInstanceByDom(document.querySelector('.share-grid .chart'));const option=chart.getOption();option.series[0].data[0].name='<script>window.tooltipInjected=true</script>';chart.setOption({series:[{data:option.series[0].data}]});chart.dispatchAction({type:'showTip',seriesIndex:0,dataIndex:0});});
  await expect(page.locator('body > .donut-tooltip').filter({visible:true}).locator('.donut-tooltip-name')).toHaveText('<script>window.tooltipInjected=true</script>');expect(await page.locator('.donut-tooltip script').count()).toBe(0);expect(await page.evaluate(()=>(window as typeof window&{tooltipInjected?:boolean}).tooltipInjected)).toBeUndefined();
  writeFileSync(info.outputPath('tooltip-proof.json'),JSON.stringify({status:'PASS',checks,hostileLabelEscaped:true,businessWrites:0},null,2));await page.getByRole('button',{name:'Đăng xuất',exact:true}).click();
});
