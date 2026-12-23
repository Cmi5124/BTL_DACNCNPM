import {expect,test} from '@playwright/test';
import {credentials} from './credentials';

for(const user of ['staff','manager']){
  test('GUIDE '+user+' receives role-specific steps and no automatic write',async({page})=>{
    const {gmail,password}=credentials(user);
    const writes:string[]=[];
    page.on('request',req=>{
      if(req.method()!=='GET'&&/\/(transactions|agent\/confirm|storage\/transfers)/.test(req.url()))writes.push(req.url());
    });
    await page.goto('/');
    await page.fill('[name=gmail]',gmail);
    await page.fill('[name=password]',password);
    const initial=page.waitForResponse(res=>res.url().endsWith('/storage/simulate')&&res.status()===200);
    await page.getByRole('button',{name:'Đăng nhập',exact:true}).click();
    if(user==='manager') await page.locator('nav[aria-label="Điều hướng chính"]').getByText('Điều hành kho').click();
    const data=await (await initial).json();
    const guide=page.locator('.ops-guide');
    await expect(guide).toBeVisible();
    const review=guide.getByRole('button',{name:'Xem trước phiếu chờ'});
    const pending=data.pending_inbound;
    if(pending.documents){
      await expect(guide).toContainText(pending.quantity.toLocaleString('vi-VN')+' đơn vị');
      if(process.env.CONSUMER_QA_PENDING==='1'){
        expect(pending.quantity).toBe(200);
        expect(pending.documents).toBe(1);
        await expect(page.getByRole('button',{name:'Chuẩn bị phiếu nhập'})).toHaveCount(0);
      }
      if(user==='staff'){
        await expect(review).toHaveCount(0);
        await expect(guide).toContainText('Nhờ quản lý');
      } else await expect(review).toBeVisible();
    }else expect(process.env.CONSUMER_QA_PENDING).not.toBe('1');
    await page.screenshot({path:(process.env.FLOOR_SCREENSHOTS||'../../artifacts/consumer-47-qa/guide/')+'guide-'+user+'.png'});
    const response=page.waitForResponse(res=>res.url().endsWith('/agent/query'));
    const preview=user==='manager'&&pending.documents>0;
    await (preview?review:guide.getByText('Hỏi trợ lý về '+data.sku)).click();
    const result=await response;
    expect(result.status()).toBe(200);
    expect(result.request().postDataJSON()).toMatchObject({sku:data.sku,warehouse_id:data.warehouse_id,draft_context:null});
    const answer=await result.json();
    if(preview){
      expect(answer.transaction_action).toMatchObject({action:'post',requires_confirmation:true,code:pending.first_code});
      await expect(page.getByText('Xem trước duyệt phiếu',{exact:true})).toBeVisible();
    } else {
      expect(answer.data.some((s:{authority:string})=>s.authority==='LIVE_DATABASE')).toBe(true);
      await expect(page.getByText('Kiểm tra tồn kho hiện tại của '+data.sku,{exact:true})).toBeVisible();
    }
    console.log('Guide',user,data.sku,'pending',pending.quantity,answer.status,answer.model_status,answer.fallback_reason,answer.trace.llm_calls);
    expect(writes).toEqual([]);
  });
}
