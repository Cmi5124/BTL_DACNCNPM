import { test, expect } from '@playwright/test';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';

test('real local Qwen explanation, scoped STAFF facts and no cross-role or external answer', async ({ page }, info) => {
  test.skip(!info.config.configFile?.includes('internal-ai'), 'Explicit historical local-model config only');
  const root=fileURLToPath(new URL('../../../',import.meta.url));
  const cfg=Object.fromEntries(readFileSync(join(root,'.env.historical'),'utf8').split(/\r?\n/).filter(line=>line.includes('=')).map(line=>[line.slice(0,line.indexOf('=')),line.slice(line.indexOf('=')+1)]));
  expect(cfg.POSTGRES_DB).toBe('ai_ims_demo_v3');
  const loginOverride=join(root,'.secrets/historical/demo_login_password');
  const loginPassword=existsSync(loginOverride)?readFileSync(loginOverride,'utf8').trim():cfg.SEED_PASSWORD;
  await page.goto('/');await page.getByLabel('Tên đăng nhập',{exact:true}).fill('staff');await page.getByLabel('Mật khẩu',{exact:true}).fill(loginPassword);
  await page.getByRole('button',{name:'Đăng nhập',exact:true}).click();await expect(page.getByRole('button',{name:'Trợ lý dữ liệu',exact:true})).toBeVisible();
  await expect(page.getByRole('button',{name:'Chờ phê duyệt',exact:true})).toHaveCount(0);await expect(page.getByRole('button',{name:'Người dùng',exact:true})).toHaveCount(0);
  await page.getByRole('button',{name:'Trợ lý dữ liệu',exact:true}).click();
  const observations:unknown[]=[];
  async function ask(query:string,expected=200){
    await page.getByLabel('Câu hỏi về kho',{exact:true}).fill(query);
    const pending=page.waitForResponse(r=>r.url().endsWith('/api/v1/agent/query'),{timeout:35000});
    await page.getByRole('button',{name:'Gửi câu hỏi',exact:true}).click();const response=await pending;expect(response.status()).toBe(expected);
    const result=await response.json();observations.push({query,result});if(expected===200)await expect(page.locator('.message').last()).toContainText(result.answer);return result;
  }
  const concept=await ask('SKU là gì?');expect(concept.model_status).toBe('used');expect(concept.trace.llm_calls).toBe(1);expect(concept.trace.model_steps[0].output_tokens).toBeGreaterThan(0);
  await expect(page.locator('.message').last().locator('.agent-model')).toContainText(concept.model_answer);
  const count=await ask('hiện tại có bao nhiêu sản phẩm');
  const oracle=JSON.parse(execFileSync('docker',['exec','ai-ims-history-postgres-1','psql','-U','ai_ims_migrator','-d','ai_ims_demo_v3','-At','-c',"SELECT json_build_object('skus',count(DISTINCT product_id),'units',sum(quantity)) FROM inventory WHERE warehouse_id IN (SELECT warehouse_id FROM user_warehouses WHERE user_id=(SELECT id FROM users WHERE username='staff'))"],{encoding:'utf8'}));
  expect(count.data[0].data.metrics.total_skus).toBe(oracle.skus);expect(count.data[0].data.metrics.current_quantity).toBe(oracle.units);
  if(count.model_status==='used')expect(count.model_answer).not.toMatch(/\d/);else expect(count.model_status).toBe('degraded');
  const outside=await ask('Thủ đô nước Pháp là gì?');expect(outside.status).toBe('OUT_OF_DOMAIN');expect(outside.trace.llm_attempts).toBe(0);
  const denied=await ask('Duyệt phiếu');expect(denied.status).toBe('FORBIDDEN_ACTION');expect(denied.trace.llm_attempts).toBe(0);
  await ask('Tồn kho WH002',403);
  await page.screenshot({path:info.outputPath('staff-real-local-ai.png'),fullPage:true});
  writeFileSync(info.outputPath('real-local-ai-evidence.json'),JSON.stringify({status:'PASS',actualModel:true,mockedRoutes:0,businessMutations:0,oracle,observations},null,2));
});
