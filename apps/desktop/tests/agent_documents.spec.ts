import { test, expect, type Page } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';

const root=fileURLToPath(new URL('../../../',import.meta.url));
const config=Object.fromEntries(readFileSync(join(root,'.env.agent-test'),'utf8').split(/\r?\n/).filter(line=>line.includes('=')).map(line=>[line.slice(0,line.indexOf('=')),line.slice(line.indexOf('=')+1)]));
function sql(query: string) {
  expect(config.POSTGRES_DB).toBe('ai_ims_test');
  const meta=JSON.parse(execFileSync('docker',['inspect','ai-ims-agent-test-postgres-1'],{encoding:'utf8'}))[0];
  expect(meta.Config.Labels['com.docker.compose.project']).toBe('ai-ims-agent-test');
  return JSON.parse(execFileSync('docker',['exec','-i','ai-ims-agent-test-postgres-1','psql','-X','-U','ai_ims_migrator','-d','ai_ims_test','-At','-v','ON_ERROR_STOP=1'],{input:query,encoding:'utf8'}));
}
function snapshot() {return sql("SELECT json_build_object('docs',(SELECT count(*) FROM stock_transactions),'moves',(SELECT count(*) FROM stock_movements),'units',(SELECT sum(quantity) FROM inventory));");}
async function login(page: Page) {
  await page.goto('/');await page.getByLabel('Tên đăng nhập',{exact:true}).fill('staff');await page.getByLabel('Mật khẩu',{exact:true}).fill(config.SEED_PASSWORD);
  await page.getByRole('button',{name:'Đăng nhập',exact:true}).click();await page.getByRole('button',{name:'Trợ lý dữ liệu',exact:true}).click();
}
test('OUT proposal needs confirmation and Enter respects newline and IME',async({page},info)=>{
  test.skip(!info.config.configFile?.includes('documents'),'Explicit isolated stock-document config only');
  const before=snapshot();const firstSkus=sql("SELECT json_agg(sku ORDER BY sku) FROM (SELECT sku FROM products WHERE active ORDER BY sku,id LIMIT 5) first_five;");await login(page);let sends=0;
  page.on('request',request=>{if(request.url().endsWith('/agent/query'))sends+=1;});
  const field=page.getByLabel('Câu hỏi về kho',{exact:true});
  await field.fill('Xuất 5 mã đầu tiên');await field.press('Shift+Enter');expect(await field.inputValue()).toContain('\n');expect(sends).toBe(0);
  await field.dispatchEvent('keydown',{key:'Enter',isComposing:true,keyCode:229});expect(sends).toBe(0);
  await field.fill('xuất 5 mặt hàng với 5 mã đầu tiên, số lượng 5, cơ sở hn, nhà cung cấp số 1');
  const reply=page.waitForResponse(response=>response.url().endsWith('/agent/query'));await field.press('Enter');const result=await (await reply).json();
  expect(result.transaction_proposal.kind).toBe('OUT');expect(result.transaction_proposal.items.map((item:{sku:string})=>item.sku)).toEqual(firstSkus);
  await expect(page.getByRole('button',{name:'Kiểm tra phiếu',exact:true})).toBeVisible();expect(sends).toBe(1);expect(snapshot()).toEqual(before);
  await page.getByRole('button',{name:'Kiểm tra phiếu',exact:true}).click();let dialog=page.getByRole('dialog');await expect(dialog).toHaveAccessibleName('Lập phiếu xuất kho');
  await expect(dialog.getByLabel('Số lượng dòng 1',{exact:true})).toHaveValue('5');await expect(dialog.getByLabel('Nhà cung cấp',{exact:true})).toHaveCount(0);
  await dialog.getByRole('button',{name:'Đóng',exact:true}).click();expect(snapshot()).toEqual(before);
  await page.getByRole('button',{name:'Kiểm tra phiếu',exact:true}).click();dialog=page.getByRole('dialog');
  const created=page.waitForResponse(response=>response.url().endsWith('/api/v1/transactions')&&response.request().method()==='POST');
  await dialog.getByRole('button',{name:'Tạo và gửi phê duyệt',exact:true}).click();const id=(await (await created).json()).id;
  await expect(dialog).toHaveCount(0);await expect(page.getByRole('button',{name:'Đã tạo phiếu từ yêu cầu này',exact:true})).toBeDisabled();
  const after=snapshot();expect(after.docs).toBe(before.docs+1);expect(after.moves).toBe(before.moves);expect(after.units).toBe(before.units);
  const document=sql(`SELECT json_build_object('status',t.status,'kind',t.kind,'lines',(SELECT count(*) FROM stock_transaction_items WHERE transaction_id=t.id),'quantity',(SELECT sum(quantity) FROM stock_transaction_items WHERE transaction_id=t.id)) FROM stock_transactions t WHERE id='${id}';`);
  expect(document).toEqual({status:'PENDING',kind:'OUT',lines:5,quantity:25});
  await page.screenshot({path:info.outputPath('out-confirmed.png'),fullPage:true});
  writeFileSync(info.outputPath('proof.json'),JSON.stringify({status:'PASS',before,after,document,transaction:id,realAPI:true,stockChanged:false},null,2));
  await page.getByRole('button',{name:'Đăng xuất',exact:true}).click();
});

test('IN preview preserves line quantities and submit retry reuses one draft',async({page},info)=>{
  test.skip(!info.config.configFile?.includes('documents'),'Explicit isolated stock-document config only');
  const before=snapshot();await login(page);let failed=false;
  let reached!:()=>void;const waiting=new Promise<void>(resolve=>{reached=resolve;});
  let release!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve;});
  await page.route('**/transactions/*/submit',async route=>{
    if(!failed){failed=true;reached();await gate;await route.fulfill({status:503,contentType:'application/json',body:JSON.stringify({error:{message:'Lỗi phụ thuộc được mô phỏng; gửi lại phiếu'}})});}else await route.continue();
  });
  const field=page.getByLabel('Câu hỏi về kho',{exact:true});await field.fill('Nhập SP001 2, SP002 3 kho WH001 đơn giá 100000 nhà cung cấp số 1');
  const response=page.waitForResponse(r=>r.url().endsWith('/agent/query'));await field.press('Enter');const result=await (await response).json();expect(result.transaction_proposal.kind).toBe('IN');
  await page.getByRole('button',{name:'Kiểm tra phiếu',exact:true}).click();const dialog=page.getByRole('dialog');
  await expect(dialog.getByLabel('Số lượng dòng 1',{exact:true})).toHaveValue('2');await expect(dialog.getByLabel('Số lượng dòng 2',{exact:true})).toHaveValue('3');await expect(dialog.getByLabel('Đơn giá dòng 1',{exact:true})).toHaveValue('100000');
  expect(snapshot()).toEqual(before);await dialog.getByRole('button',{name:'Tạo và gửi phê duyệt',exact:true}).click();await waiting;
  await dialog.getByRole('button',{name:'Đóng',exact:true}).click();await expect(dialog).toBeVisible();release();
  await expect(dialog.getByRole('alert')).toContainText('Lỗi phụ thuộc');
  const draft=snapshot();expect(draft.docs).toBe(before.docs+1);expect(draft.moves).toBe(before.moves);
  const realSubmit=page.waitForResponse(r=>r.url().includes('/submit')&&r.status()===200);await dialog.getByRole('button',{name:'Gửi lại phiếu chờ phê duyệt',exact:true}).click();const submitted=await (await realSubmit).json();await expect(dialog).toHaveCount(0);
  const after=snapshot();expect(after.docs).toBe(draft.docs);expect(after.moves).toBe(before.moves);expect(after.units).toBe(before.units);
  const document=sql(`SELECT json_build_object('status',t.status,'kind',t.kind,'supplier',t.supplier_id,'lines',(SELECT json_agg(json_build_object('sku',p.sku,'quantity',i.quantity,'cost',i.unit_cost::text) ORDER BY p.sku) FROM stock_transaction_items i JOIN products p ON p.id=i.product_id WHERE transaction_id=t.id)) FROM stock_transactions t WHERE id='${submitted.id}';`);
  expect(document.status).toBe('PENDING');expect(document.kind).toBe('IN');expect(document.supplier).toBe(result.transaction_proposal.supplier_id);expect(document.lines.map((row:{quantity:number})=>row.quantity)).toEqual([2,3]);
  await page.screenshot({path:info.outputPath('in-confirmed.png'),fullPage:true});writeFileSync(info.outputPath('proof.json'),JSON.stringify({status:'PASS',before,draft,after,document,controlledSubmitFailure:true,actualFinalSubmit:true},null,2));
  await page.getByRole('button',{name:'Đăng xuất',exact:true}).click();
});
